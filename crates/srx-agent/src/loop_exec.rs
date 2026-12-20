//! Live multi-turn tool-calling agent loop with root-confined workspace tools and Cedar gating.

use crate::{
    AccountHandle, AgentError, BlobDigest, CacheRetention, CheckpointLedger, HashAnchoredEdit,
    InboxMode, LoopThrashGuard, MemoryCasStore, PromptAssembler, PromptBudget, SessionInbox,
    ToolExecJournal, apply_hash_anchored_edit, compute_line_anchor, sha256_blob,
};
use serde::{Deserialize, Serialize};
use srx_llm::{CancelToken, GrammarConstraint, LlmRequest, LlmTransport, ModelIntent};
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CedarPolicyEngine, EgressTier, PolicyContext,
    PolicyEngine, PolicyRequest, SandboxTier, SurfaceKind, TrustRank,
};
use srx_proto::{ContentDigest, IdempotencyKey, SessionId};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

const MAX_READ_BYTES: usize = 256 * 1024;
const MAX_LIST_ENTRIES: usize = 500;
const MAX_GREP_MATCHES: usize = 200;
const MAX_CMD_OUTPUT_BYTES: usize = 64 * 1024;

/// Runtime configuration for [`AgentLoopRunner`].
#[derive(Clone, Debug)]
pub struct AgentLoopConfig {
    pub workspace_root: PathBuf,
    pub model_id: String,
    pub max_turns: u32,
    pub max_output_tokens: u32,
    pub autonomy: AutonomyMode,
    pub sandbox: SandboxTier,
    pub egress: EgressTier,
    pub agent_mode: AgentMode,
    pub session_id: SessionId,
    pub account: AccountHandle,
    pub system_prompt: String,
}

impl AgentLoopConfig {
    /// Returns safe defaults bound to `workspace_root` and `model_id`.
    pub fn for_workspace(workspace_root: PathBuf, model_id: impl Into<String>) -> Self {
        Self {
            workspace_root,
            model_id: model_id.into(),
            max_turns: 8,
            max_output_tokens: 1024,
            autonomy: AutonomyMode::PairXp,
            sandbox: SandboxTier::Tier2OsSandbox,
            egress: EgressTier::AirgapLocal,
            agent_mode: AgentMode::Build,
            session_id: SessionId([0xA1u8; 16]),
            account: AccountHandle("local-agent".to_owned()),
            system_prompt: "You are Sharbh. Use concise tools and respond in plain English."
                .to_owned(),
        }
    }
}

/// One structured tool call parsed from an assistant turn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
}

/// Incremental lifecycle event emitted by [`AgentLoopRunner::run_prompt`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentTurnEvent {
    TurnStarted {
        turn: u32,
    },
    AssistantDelta {
        turn: u32,
        text: String,
    },
    ToolRequested {
        turn: u32,
        call: AgentToolCall,
    },
    ToolCompleted {
        turn: u32,
        id: String,
        name: String,
        ok: bool,
        summary: String,
    },
    ToolDenied {
        turn: u32,
        id: String,
        name: String,
        reason: String,
    },
    TurnFinished {
        turn: u32,
        final_text: String,
    },
    Halted {
        turn: u32,
        reason: String,
    },
}

/// Final outcome returned when the agent loop completes or halts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentRunOutcome {
    pub final_text: String,
    pub turns: u32,
    pub tool_calls_executed: u32,
    pub checkpoint_count: usize,
    pub halted: bool,
    pub events: Vec<AgentTurnEvent>,
}

/// Root-confined workspace tool executor with CAS pre-image checkpoints.
pub struct BuiltinWorkspaceTools {
    root: PathBuf,
    pub cas: MemoryCasStore,
    pub checkpoints: CheckpointLedger,
    checkpoint_count: usize,
}

impl BuiltinWorkspaceTools {
    /// Creates workspace tools confined under canonicalized `workspace_root`.
    pub fn new(workspace_root: &Path) -> Result<Self, AgentError> {
        let root = std::fs::canonicalize(workspace_root).map_err(|e| AgentError::PolicyDenied {
            reason: format!("invalid workspace root: {e}"),
        })?;
        Ok(Self {
            root,
            cas: MemoryCasStore::new(),
            checkpoints: CheckpointLedger::new(),
            checkpoint_count: 0,
        })
    }

    /// Returns the number of CAS pre-image checkpoints captured.
    pub fn checkpoint_count(&self) -> usize {
        self.checkpoint_count
    }

    /// Returns the canonical workspace root path.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolves a relative path strictly inside `self.root`, rejecting escapes and symlinks out.
    pub fn confine_path(&self, rel: &str, must_exist: bool) -> Result<PathBuf, String> {
        if rel.is_empty() {
            return Err("path cannot be empty".to_owned());
        }
        let candidate = Path::new(rel);
        if candidate.is_absolute() {
            return Err(format!("absolute path rejected: {rel}"));
        }
        for comp in candidate.components() {
            match comp {
                Component::ParentDir | Component::Prefix(_) | Component::RootDir => {
                    return Err(format!("path escapes workspace root: {rel}"));
                }
                Component::CurDir | Component::Normal(_) => {}
            }
        }
        let joined = self.root.join(candidate);
        if must_exist {
            let canon =
                std::fs::canonicalize(&joined).map_err(|e| format!("cannot access {rel}: {e}"))?;
            if !canon.starts_with(&self.root) {
                return Err(format!("symlink escapes workspace root: {rel}"));
            }
            return Ok(canon);
        }
        // Walk up to the nearest existing ancestor and verify it stays inside `self.root`.
        let mut cur = joined.as_path();
        while !cur.exists() {
            match cur.parent() {
                Some(parent) => cur = parent,
                None => return Err(format!("invalid path: {rel}")),
            }
        }
        let canon_ancestor =
            std::fs::canonicalize(cur).map_err(|e| format!("cannot inspect ancestor: {e}"))?;
        if !canon_ancestor.starts_with(&self.root) {
            return Err(format!("symlink ancestor escapes workspace root: {rel}"));
        }
        Ok(joined)
    }

    /// Executes one named built-in tool and returns `(ok, output_text)`.
    pub fn execute(&mut self, turn: u64, name: &str, args: &serde_json::Value) -> (bool, String) {
        match name {
            "read_file" => self.tool_read_file(args),
            "list_dir" => self.tool_list_dir(args),
            "grep_files" => self.tool_grep_files(args),
            "edit_file" => self.tool_edit_file(turn, args),
            "write_file" => self.tool_write_file(turn, args),
            "run_command" => self.tool_run_command(args),
            other => (false, format!("unknown tool: {other}")),
        }
    }

    fn tool_read_file(&self, args: &serde_json::Value) -> (bool, String) {
        let Some(rel) = args.get("path").and_then(serde_json::Value::as_str) else {
            return (false, "missing required string argument 'path'".to_owned());
        };
        let path = match self.confine_path(rel, true) {
            Ok(p) => p,
            Err(e) => return (false, e),
        };
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => return (false, format!("read failed for {rel}: {e}")),
        };
        if bytes.len() > MAX_READ_BYTES {
            return (
                false,
                format!("file exceeds {MAX_READ_BYTES} byte limit: {rel}"),
            );
        }
        let text = String::from_utf8_lossy(&bytes);
        let start = args
            .get("start_line")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(1)
            .max(1) as usize;
        let end = args
            .get("end_line")
            .and_then(serde_json::Value::as_u64)
            .map(|n| n as usize)
            .unwrap_or(usize::MAX);
        let mut out = String::new();
        for (idx, line) in text.lines().enumerate() {
            let line_no = idx + 1;
            if line_no < start || line_no > end {
                continue;
            }
            let (_hash, tag) = compute_line_anchor(line);
            let tag_str = std::str::from_utf8(&tag).unwrap_or("000");
            out.push_str(&format!("{line_no}:{tag_str}| {line}\n"));
        }
        (true, out)
    }

    fn tool_list_dir(&self, args: &serde_json::Value) -> (bool, String) {
        let rel = args
            .get("path")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(".");
        let dir = if rel == "." {
            self.root.clone()
        } else {
            match self.confine_path(rel, true) {
                Ok(p) => p,
                Err(e) => return (false, e),
            }
        };
        let rd = match std::fs::read_dir(&dir) {
            Ok(r) => r,
            Err(e) => return (false, format!("list_dir failed for {rel}: {e}")),
        };
        let mut names = Vec::new();
        for entry in rd.flatten() {
            if names.len() >= MAX_LIST_ENTRIES {
                break;
            }
            let mut label = entry.file_name().to_string_lossy().into_owned();
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                label.push('/');
            }
            names.push(label);
        }
        names.sort();
        (true, names.join("\n"))
    }

    fn tool_grep_files(&self, args: &serde_json::Value) -> (bool, String) {
        let Some(pattern) = args.get("pattern").and_then(serde_json::Value::as_str) else {
            return (
                false,
                "missing required string argument 'pattern'".to_owned(),
            );
        };
        if pattern.is_empty() {
            return (false, "pattern cannot be empty".to_owned());
        }
        let rel = args
            .get("path")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(".");
        let start_dir = if rel == "." {
            self.root.clone()
        } else {
            match self.confine_path(rel, true) {
                Ok(p) => p,
                Err(e) => return (false, e),
            }
        };
        let mut matches = Vec::new();
        grep_walk(&self.root, &start_dir, pattern, &mut matches);
        (true, matches.join("\n"))
    }

    fn tool_edit_file(&mut self, turn: u64, args: &serde_json::Value) -> (bool, String) {
        let Some(rel) = args.get("path").and_then(serde_json::Value::as_str) else {
            return (false, "missing required string argument 'path'".to_owned());
        };
        let Some(line) = args
            .get("line")
            .and_then(serde_json::Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
        else {
            return (false, "missing required integer argument 'line'".to_owned());
        };
        let Some(anchor_str) = args.get("anchor").and_then(serde_json::Value::as_str) else {
            return (
                false,
                "missing required string argument 'anchor'".to_owned(),
            );
        };
        let Some(replacement) = args.get("replacement").and_then(serde_json::Value::as_str) else {
            return (
                false,
                "missing required string argument 'replacement'".to_owned(),
            );
        };
        if anchor_str.len() != 3 {
            return (false, "anchor must be exactly 3 characters".to_owned());
        }
        let path = match self.confine_path(rel, true) {
            Ok(p) => p,
            Err(e) => return (false, e),
        };
        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => return (false, format!("read failed for {rel}: {e}")),
        };
        let lines: Vec<&str> = raw.lines().collect();
        let Some(target_line) = line.checked_sub(1).and_then(|i| lines.get(i as usize)) else {
            return (false, format!("line {line} out of range in {rel}"));
        };
        let (expected_hash, expected_tag) = compute_line_anchor(target_line);
        let mut supplied_tag = [0u8; 3];
        supplied_tag.copy_from_slice(anchor_str.as_bytes());
        let edit = HashAnchoredEdit {
            file_id: rel.to_owned(),
            start_line: line,
            end_line: line,
            expected_line_hash: expected_hash,
            expected_tag: supplied_tag,
            replacement: replacement.to_owned(),
        };
        let outcome = match apply_hash_anchored_edit(&raw, &edit, 0) {
            Ok(o) => o,
            Err((err, _mode, _anchors)) => {
                let tag_s = std::str::from_utf8(&expected_tag).unwrap_or("000");
                return (false, format!("{err}; expected anchor {tag_s}"));
            }
        };
        if self
            .checkpoints
            .record(&self.cas, turn, rel, raw.as_bytes())
            .is_ok()
        {
            self.checkpoint_count = self.checkpoint_count.saturating_add(1);
        }
        if let Err(e) = std::fs::write(&path, outcome.updated_content.as_bytes()) {
            return (false, format!("write failed for {rel}: {e}"));
        }
        (true, format!("edited {rel} line {line}"))
    }

    fn tool_write_file(&mut self, turn: u64, args: &serde_json::Value) -> (bool, String) {
        let Some(rel) = args.get("path").and_then(serde_json::Value::as_str) else {
            return (false, "missing required string argument 'path'".to_owned());
        };
        let Some(content) = args.get("content").and_then(serde_json::Value::as_str) else {
            return (
                false,
                "missing required string argument 'content'".to_owned(),
            );
        };
        let path = match self.confine_path(rel, false) {
            Ok(p) => p,
            Err(e) => return (false, e),
        };
        if path.exists()
            && let Ok(prev) = std::fs::read(&path)
            && self.checkpoints.record(&self.cas, turn, rel, &prev).is_ok()
        {
            self.checkpoint_count = self.checkpoint_count.saturating_add(1);
        }
        if let Some(parent) = path.parent()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            return (false, format!("mkdir failed for {rel}: {e}"));
        }
        if let Err(e) = std::fs::write(&path, content.as_bytes()) {
            return (false, format!("write failed for {rel}: {e}"));
        }
        (true, format!("wrote {} bytes to {rel}", content.len()))
    }

    fn tool_run_command(&self, args: &serde_json::Value) -> (bool, String) {
        let Some(program) = args.get("program").and_then(serde_json::Value::as_str) else {
            return (
                false,
                "missing required string argument 'program'".to_owned(),
            );
        };
        let cmd_args: Vec<String> = args
            .get("args")
            .and_then(serde_json::Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let output = match Command::new(program)
            .args(&cmd_args)
            .current_dir(&self.root)
            .output()
        {
            Ok(o) => o,
            Err(e) => return (false, format!("command failed: {e}")),
        };
        let mut combined = output.stdout;
        combined.extend_from_slice(&output.stderr);
        if combined.len() > MAX_CMD_OUTPUT_BYTES {
            combined.truncate(MAX_CMD_OUTPUT_BYTES);
        }
        let text = String::from_utf8_lossy(&combined).into_owned();
        (output.status.success(), text)
    }
}

fn grep_walk(root: &Path, dir: &Path, pattern: &str, out: &mut Vec<String>) {
    if out.len() >= MAX_GREP_MATCHES {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= MAX_GREP_MATCHES {
            return;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == ".git" || name == "target" {
            continue;
        }
        let path = entry.path();
        if let Ok(ft) = entry.file_type() {
            if ft.is_dir() {
                grep_walk(root, &path, pattern, out);
            } else if ft.is_file()
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .into_owned();
                for (idx, line) in text.lines().enumerate() {
                    if line.contains(pattern) {
                        out.push(format!("{rel}:{}: {line}", idx + 1));
                        if out.len() >= MAX_GREP_MATCHES {
                            return;
                        }
                    }
                }
            }
        }
    }
}

/// Extracts tool calls from either a JSON `{"tool_calls":[...]}` envelope or ```` ```srx-tool ```` blocks.
pub fn extract_tool_calls(assistant_text: &str) -> Vec<AgentToolCall> {
    let trimmed = assistant_text.trim();
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed)
        && let Some(calls) = parse_tool_call_value(&val)
    {
        return calls;
    }
    let mut out = Vec::new();
    let mut rest = assistant_text;
    let fence = "```srx-tool";
    while let Some(start) = rest.find(fence) {
        let after = &rest[start + fence.len()..];
        let Some(end) = after.find("```") else {
            break;
        };
        let block = after[..end].trim();
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(block)
            && let Some(mut parsed) = parse_tool_call_value(&val)
        {
            out.append(&mut parsed);
        }
        rest = &after[end + 3..];
    }
    out
}

fn parse_tool_call_value(val: &serde_json::Value) -> Option<Vec<AgentToolCall>> {
    if let Some(arr) = val.get("tool_calls").and_then(serde_json::Value::as_array) {
        let mut calls = Vec::new();
        for (idx, item) in arr.iter().enumerate() {
            if let Some(call) = parse_one_call(item, idx) {
                calls.push(call);
            }
        }
        if !calls.is_empty() {
            return Some(calls);
        }
    }
    if let Some(arr) = val.as_array() {
        let mut calls = Vec::new();
        for (idx, item) in arr.iter().enumerate() {
            if let Some(call) = parse_one_call(item, idx) {
                calls.push(call);
            }
        }
        if !calls.is_empty() {
            return Some(calls);
        }
    }
    parse_one_call(val, 0).map(|c| vec![c])
}

fn parse_one_call(item: &serde_json::Value, idx: usize) -> Option<AgentToolCall> {
    if let Some(func) = item.get("function") {
        let name = func.get("name").and_then(serde_json::Value::as_str)?;
        let id = item
            .get("id")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| format!("call-{idx}"));
        let arguments = match func.get("arguments") {
            Some(serde_json::Value::String(s)) => {
                serde_json::from_str(s).unwrap_or_else(|_| serde_json::json!({ "raw": s }))
            }
            Some(v) => v.clone(),
            None => serde_json::json!({}),
        };
        return Some(AgentToolCall {
            id,
            name: name.to_owned(),
            arguments,
        });
    }
    let name = item.get("name").and_then(serde_json::Value::as_str)?;
    let id = item
        .get("id")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| format!("call-{idx}"));
    let arguments = item
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    Some(AgentToolCall {
        id,
        name: name.to_owned(),
        arguments,
    })
}

/// Multi-turn streaming agent runner bounded by Cedar policy, CAS undo, and loop-thrash guards.
pub struct AgentLoopRunner<T: LlmTransport> {
    transport: T,
    pub config: AgentLoopConfig,
    policy: CedarPolicyEngine,
    pub tools: BuiltinWorkspaceTools,
    pub journal: ToolExecJournal,
    thrash: LoopThrashGuard,
    pub inbox: SessionInbox,
    assembler: PromptAssembler,
}

impl<T: LlmTransport> AgentLoopRunner<T> {
    /// Creates a new runner targeting `config.workspace_root`.
    pub fn new(transport: T, config: AgentLoopConfig) -> Result<Self, AgentError> {
        let tools = BuiltinWorkspaceTools::new(&config.workspace_root)?;
        let policy = CedarPolicyEngine::new([0u8; 32]).map_err(|e| AgentError::PolicyDenied {
            reason: e.to_string(),
        })?;
        Ok(Self {
            transport,
            config,
            policy,
            tools,
            journal: ToolExecJournal::new(),
            thrash: LoopThrashGuard::new(),
            inbox: SessionInbox::new(),
            assembler: PromptAssembler::new(),
        })
    }

    /// Executes a multi-turn prompt loop until completion, cancellation, or guard halt.
    pub async fn run_prompt<F>(
        &mut self,
        user_prompt: &str,
        cancel: CancelToken,
        mut on_event: F,
    ) -> Result<AgentRunOutcome, AgentError>
    where
        F: FnMut(&AgentTurnEvent) + Send,
    {
        let assembled = self.assembler.assemble(
            PromptBudget::Minimal,
            &self.config.system_prompt,
            &[],
            "Follow ASD-STE100 and stay inside the workspace root.",
        )?;
        let mut messages = vec![
            serde_json::json!({ "role": "system", "content": assembled.system_prompt }),
            serde_json::json!({ "role": "user", "content": user_prompt }),
        ];
        let mut events = Vec::new();
        let mut tool_calls_executed = 0u32;
        let max_turns = self.config.max_turns.max(1);

        for turn in 1..=max_turns {
            if cancel.is_cancelled() {
                let ev = AgentTurnEvent::Halted {
                    turn,
                    reason: "cancelled".to_owned(),
                };
                on_event(&ev);
                events.push(ev);
                return Ok(AgentRunOutcome {
                    final_text: String::new(),
                    turns: turn,
                    tool_calls_executed,
                    checkpoint_count: self.tools.checkpoint_count(),
                    halted: true,
                    events,
                });
            }
            let start_ev = AgentTurnEvent::TurnStarted { turn };
            on_event(&start_ev);
            events.push(start_ev);

            let messages_json =
                serde_json::to_string(&messages).unwrap_or_else(|_| "[]".to_owned());
            let mut key_bytes = [0u8; 16];
            key_bytes[..4].copy_from_slice(&turn.to_le_bytes());
            let req = LlmRequest {
                session: self.config.session_id,
                idempotency_key: IdempotencyKey(key_bytes),
                prefix_hash: BlobDigest(ContentDigest([0u8; 32])),
                model_id: self.config.model_id.clone(),
                intent: ModelIntent::Standard,
                cache_retention: CacheRetention::Default,
                grammar: GrammarConstraint::None,
                max_output_tokens: self.config.max_output_tokens,
                messages_json,
            };

            let (chunks, _usage) = self
                .transport
                .stream(&self.config.account, req, cancel.clone())
                .await
                .map_err(|e| AgentError::GoalHalted {
                    reason: e.to_string(),
                })?;

            let mut assistant_text = String::new();
            for chunk in chunks {
                if !chunk.text_delta.is_empty() {
                    let delta_ev = AgentTurnEvent::AssistantDelta {
                        turn,
                        text: chunk.text_delta.clone(),
                    };
                    on_event(&delta_ev);
                    events.push(delta_ev);
                    assistant_text.push_str(&chunk.text_delta);
                }
            }

            let calls = extract_tool_calls(&assistant_text);
            if calls.is_empty() {
                let done_ev = AgentTurnEvent::TurnFinished {
                    turn,
                    final_text: assistant_text.clone(),
                };
                on_event(&done_ev);
                events.push(done_ev);
                return Ok(AgentRunOutcome {
                    final_text: assistant_text,
                    turns: turn,
                    tool_calls_executed,
                    checkpoint_count: self.tools.checkpoint_count(),
                    halted: false,
                    events,
                });
            }

            messages.push(serde_json::json!({ "role": "assistant", "content": assistant_text }));
            for (idx, call) in calls.into_iter().enumerate() {
                let req_ev = AgentTurnEvent::ToolRequested {
                    turn,
                    call: call.clone(),
                };
                on_event(&req_ev);
                events.push(req_ev);

                if let Err(reason) = self.evaluate_tool_policy(&call) {
                    let deny_ev = AgentTurnEvent::ToolDenied {
                        turn,
                        id: call.id.clone(),
                        name: call.name.clone(),
                        reason: reason.clone(),
                    };
                    on_event(&deny_ev);
                    events.push(deny_ev);
                    messages.push(serde_json::json!({
                        "role": "user",
                        "content": format!("tool_denied {}: {reason}", call.name),
                    }));
                    continue;
                }

                let mut exec_key = [0u8; 16];
                exec_key[..4].copy_from_slice(&turn.to_le_bytes());
                exec_key[4..8].copy_from_slice(&(idx as u32).to_le_bytes());
                self.journal
                    .mark_dispatched(IdempotencyKey(exec_key), &call.name);
                let (ok, output) = self
                    .tools
                    .execute(u64::from(turn), &call.name, &call.arguments);
                self.journal
                    .mark_completed(IdempotencyKey(exec_key), sha256_blob(output.as_bytes()).0);
                tool_calls_executed = tool_calls_executed.saturating_add(1);

                let summary: String = output.chars().take(160).collect();
                let done_ev = AgentTurnEvent::ToolCompleted {
                    turn,
                    id: call.id.clone(),
                    name: call.name.clone(),
                    ok,
                    summary,
                };
                on_event(&done_ev);
                events.push(done_ev);

                messages.push(serde_json::json!({
                    "role": "user",
                    "content": format!("tool_result {} (ok={ok}):\n{output}", call.name),
                }));

                if !ok {
                    let err_digest = sha256_blob(output.as_bytes()).0.0;
                    if let Err(halt_err) = self.thrash.record_error(err_digest) {
                        let ev = AgentTurnEvent::Halted {
                            turn,
                            reason: halt_err.to_string(),
                        };
                        on_event(&ev);
                        events.push(ev);
                        return Ok(AgentRunOutcome {
                            final_text: String::new(),
                            turns: turn,
                            tool_calls_executed,
                            checkpoint_count: self.tools.checkpoint_count(),
                            halted: true,
                            events,
                        });
                    }
                }
            }

            // Drain any steering message at the safe tool boundary.
            while self.inbox.has_pending_steer() {
                if let Some(msg) = self.inbox.pop_next()
                    && msg.mode == InboxMode::Steer
                {
                    messages.push(serde_json::json!({
                        "role": "user",
                        "content": format!("[steer] {}", msg.text),
                    }));
                }
            }
        }

        let ev = AgentTurnEvent::Halted {
            turn: max_turns,
            reason: format!("reached max_turns ({max_turns})"),
        };
        on_event(&ev);
        events.push(ev);
        Ok(AgentRunOutcome {
            final_text: String::new(),
            turns: max_turns,
            tool_calls_executed,
            checkpoint_count: self.tools.checkpoint_count(),
            halted: true,
            events,
        })
    }

    fn evaluate_tool_policy(&self, call: &AgentToolCall) -> Result<(), String> {
        let (action, resource_type, resource_id, action_risk) = match call.name.as_str() {
            "read_file" | "list_dir" | "grep_files" => {
                let path = call
                    .arguments
                    .get("path")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or(".");
                ("ReadFile", "File", path, ActionRisk::ReadOnly)
            }
            "edit_file" | "write_file" => {
                let path = call
                    .arguments
                    .get("path")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or(".");
                ("WriteFile", "File", path, ActionRisk::LocalReversible)
            }
            "run_command" => {
                let prog = call
                    .arguments
                    .get("program")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("cmd");
                ("ExecCommand", "Tool", prog, ActionRisk::LocalStateWrite)
            }
            other => ("InvokeTool", "Tool", other, ActionRisk::LocalStateWrite),
        };
        let req = PolicyRequest {
            principal_type: "Agent".to_owned(),
            principal_id: "srx-agent".to_owned(),
            action: action.to_owned(),
            resource_type: resource_type.to_owned(),
            resource_id: resource_id.to_owned(),
            context: PolicyContext {
                session_id: self.config.session_id,
                autonomy_mode: self.config.autonomy,
                sandbox_tier: self.config.sandbox,
                egress_tier: self.config.egress,
                agent_mode: self.config.agent_mode,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                target_is_pinned_llm_provider: false,
                source_trust_rank: TrustRank::OperatorSigned,
                action_risk,
                human_approved: false,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: false,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: SurfaceKind::Cli,
                peer_role: "owner".to_owned(),
                peer_verified: true,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: None,
                declassification: None,
            },
        };
        let decision = self
            .policy
            .evaluate(&req, 1)
            .map_err(|e| format!("policy evaluation failed: {e}"))?;
        if !decision.cedar_allow || decision.cedar_forbid {
            return Err(decision
                .deny_reason
                .unwrap_or_else(|| "denied by Cedar policy".to_owned()));
        }
        Ok(())
    }
}

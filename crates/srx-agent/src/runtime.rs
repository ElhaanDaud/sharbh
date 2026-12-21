//! Compaction guard, inbox steer/queue, tool journal, `/goal`, loop thrash, forge, and `/report`.

use crate::{
    AgentError, ForgeKind, InboxMode, MemoryCasStore, PreCompressHook, PreCompressSnapshot,
    ToolExecRecord, ToolExecState, goal::digest_hex, prompt::cached_secret_matcher,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_policy::{ScrubStatus, SecretMatcher};
use srx_proto::{ContentDigest, EgressTier, IdempotencyKey, ReportDraft, SessionId, Sha256Digest};
use std::collections::{BTreeMap, VecDeque};

/// Shrink factors for overflow retries (`V-AGT-15`).
pub const OVERFLOW_RETRY_FACTORS: [f64; 4] = [0.85, 0.70, 0.50, 0.35];
/// Default maximum rounds for `/goal` in `v0.1.0` (`V-AGT-22`).
pub const V01_GOAL_MAX_ROUNDS: u32 = 10;
/// Default maximum consecutive stalls for `/goal` in `v0.1.0` (`V-AGT-22`).
pub const V01_GOAL_MAX_STALLS: u32 = 3;
/// Identical error threshold before [`LoopThrashGuard`] halts (`V-AGT-25`).
pub const MAX_IDENTICAL_ERRORS: u32 = 3;
/// Edit-revert cycle threshold before [`LoopThrashGuard`] halts (`V-AGT-25`).
pub const MAX_EDIT_REVERT_CYCLES: u32 = 4;

/// Provider-ceiling guard and proportional anti-spiral breaker (`U-06`, `V-AGT-12, 15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactionGuard {
    pub provider_context_limit: u32,
    pub safety_margin_tokens: u32,
    pub trigger_tokens: u32,
    pub max_compactions_per_turn: u8,
    pub turn_compaction_count: u8,
}

impl CompactionGuard {
    /// Computes the proportional compaction lead `clamp(round(effective * 0.20), 4_096, 60_000)`.
    pub fn proportional_trigger(effective_window: u32) -> u32 {
        let raw = ((u64::from(effective_window) * 20 + 50) / 100) as u32;
        raw.clamp(4_096, 60_000)
    }

    /// Creates a guard clamped below `provider_context_limit`.
    pub fn for_window(provider_context_limit: u32, safety_margin_tokens: u32) -> Self {
        let effective = provider_context_limit.saturating_sub(safety_margin_tokens);
        let raw_trigger = Self::proportional_trigger(effective);
        let trigger_tokens = raw_trigger.min(effective.max(1));
        Self {
            provider_context_limit,
            safety_margin_tokens,
            trigger_tokens,
            max_compactions_per_turn: 2,
            turn_compaction_count: 0,
        }
    }

    /// Resets the per-turn compaction counter at the start of a new turn.
    pub fn reset_turn(&mut self) {
        self.turn_compaction_count = 0;
    }

    /// Returns the usable token budget minus the safety margin.
    pub fn effective_window(&self) -> u32 {
        self.provider_context_limit
            .saturating_sub(self.safety_margin_tokens)
            .max(1)
    }

    /// Returns the token count at which background compaction starts before saturation.
    pub fn saturation_threshold_tokens(&self) -> u32 {
        self.effective_window()
            .saturating_sub(self.trigger_tokens)
            .max(1)
    }

    /// Computes the target token count for reactive overflow retry `attempt_idx`.
    pub fn overflow_target_tokens(&self, current_tokens: u32, attempt_idx: usize) -> Option<u32> {
        let factor = *OVERFLOW_RETRY_FACTORS.get(attempt_idx)?;
        let base = current_tokens.min(self.effective_window());
        Some(((base as f64) * factor).round().max(1.0) as u32)
    }

    /// Executes `hook` if `current_tokens >= trigger_tokens` and checks the anti-spiral breaker.
    pub async fn try_compact<H: PreCompressHook + ?Sized>(
        &mut self,
        hook: &H,
        session_id: SessionId,
        current_tokens: u32,
        invariants: Vec<String>,
        open_task_ids: Vec<String>,
    ) -> Result<Option<PreCompressSnapshot>, AgentError> {
        if current_tokens < self.trigger_tokens {
            return Ok(None);
        }
        self.invoke_with_breaker(hook, session_id, invariants, open_task_ids)
            .await
    }

    /// Executes `hook` when `current_tokens` reaches [`Self::saturation_threshold_tokens`].
    pub async fn try_compact_at_saturation<H: PreCompressHook + ?Sized>(
        &mut self,
        hook: &H,
        session_id: SessionId,
        current_tokens: u32,
        invariants: Vec<String>,
        open_task_ids: Vec<String>,
    ) -> Result<Option<PreCompressSnapshot>, AgentError> {
        if current_tokens < self.saturation_threshold_tokens() {
            return Ok(None);
        }
        self.invoke_with_breaker(hook, session_id, invariants, open_task_ids)
            .await
    }

    async fn invoke_with_breaker<H: PreCompressHook + ?Sized>(
        &mut self,
        hook: &H,
        session_id: SessionId,
        invariants: Vec<String>,
        open_task_ids: Vec<String>,
    ) -> Result<Option<PreCompressSnapshot>, AgentError> {
        if self.turn_compaction_count >= self.max_compactions_per_turn {
            return Err(AgentError::CompactionSpiral {
                count: self.turn_compaction_count,
            });
        }
        self.turn_compaction_count = self.turn_compaction_count.saturating_add(1);
        let snap = hook
            .snapshot_before_compress(session_id, invariants, open_task_ids)
            .await?;
        Ok(Some(snap))
    }
}

/// One `Steer` or `Queue` operator message (`V-AGT-07, 16`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InboxMessage {
    pub mode: InboxMode,
    pub text: String,
}

/// Session inbox that separates `Steer` interrupts from `Queue` appends.
#[derive(Debug, Default)]
pub struct SessionInbox {
    steer: VecDeque<InboxMessage>,
    queue: VecDeque<InboxMessage>,
}

impl SessionInbox {
    /// Creates an empty session inbox.
    pub fn new() -> Self {
        Self::default()
    }

    /// Enqueues a message according to its [`InboxMode`].
    pub fn push(&mut self, mode: InboxMode, text: impl Into<String>) {
        let msg = InboxMessage {
            mode,
            text: text.into(),
        };
        match mode {
            InboxMode::Steer => self.steer.push_back(msg),
            InboxMode::Queue => self.queue.push_back(msg),
        }
    }

    /// Drains the next `Steer` interrupt at a safe tool boundary before queued items.
    pub fn pop_next(&mut self) -> Option<InboxMessage> {
        self.steer.pop_front().or_else(|| self.queue.pop_front())
    }

    /// Returns `true` when an active `Steer` interrupt awaits safe ingestion.
    pub fn has_pending_steer(&self) -> bool {
        !self.steer.is_empty()
    }
}

/// Crash-recovery journal that prevents duplicate side effects (`V-AGT-20`).
#[derive(Debug, Default)]
pub struct ToolExecJournal {
    rows: BTreeMap<[u8; 16], ToolExecRecord>,
}

impl ToolExecJournal {
    /// Creates an empty execution journal.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records tool dispatch before side-effect execution.
    pub fn mark_dispatched(&mut self, key: IdempotencyKey, tool_name: impl Into<String>) {
        self.rows.entry(key.0).or_insert(ToolExecRecord {
            idempotency_key: key,
            tool_name: tool_name.into(),
            state: ToolExecState::Dispatched,
        });
    }

    /// Marks one dispatched entry completed with its output digest.
    pub fn mark_completed(&mut self, key: IdempotencyKey, digest: ContentDigest) {
        if let Some(row) = self.rows.get_mut(&key.0) {
            row.state = ToolExecState::Completed { digest };
        }
    }

    /// Reconciles all open `Dispatched` entries during crash recovery and does not run them again.
    pub fn reconcile_open(&mut self) -> usize {
        let mut count = 0usize;
        for row in self.rows.values_mut() {
            if matches!(row.state, ToolExecState::Dispatched) {
                row.state = ToolExecState::Reconciled {
                    note: "recovered after crash; manual verification required".to_owned(),
                };
                count += 1;
            }
        }
        count
    }

    /// Returns one journal entry by idempotency key.
    pub fn get(&self, key: &IdempotencyKey) -> Option<&ToolExecRecord> {
        self.rows.get(&key.0)
    }

    /// Returns `true` when `key` already exists in any journal state.
    pub fn has_record(&self, key: &IdempotencyKey) -> bool {
        self.rows.contains_key(&key.0)
    }

    /// Returns all journal records in deterministic key order.
    pub fn records(&self) -> Vec<ToolExecRecord> {
        self.rows.values().cloned().collect()
    }

    /// Restores a journal from persisted records without overwriting duplicate keys.
    pub fn from_records(records: Vec<ToolExecRecord>) -> Self {
        let mut rows = BTreeMap::new();
        for rec in records {
            rows.entry(rec.idempotency_key.0).or_insert(rec);
        }
        Self { rows }
    }
}

/// `/goal` autonomous loop guard (`V-AGT-22`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalLoopGuard {
    pub max_rounds: u32,
    pub max_stalls: u32,
    pub rounds: u32,
    pub consecutive_stalls: u32,
}

impl Default for GoalLoopGuard {
    fn default() -> Self {
        Self {
            max_rounds: V01_GOAL_MAX_ROUNDS,
            max_stalls: V01_GOAL_MAX_STALLS,
            rounds: 0,
            consecutive_stalls: 0,
        }
    }
}

impl GoalLoopGuard {
    /// Returns a durable snapshot for daemon restarts.
    pub fn snapshot(&self) -> Self {
        self.clone()
    }

    /// Restores a durable [`GoalLoopGuard`] snapshot for `/goal` clamped to `v0.1.0` caps.
    pub fn from_snapshot(mut snap: Self) -> Self {
        snap.max_rounds = snap.max_rounds.clamp(1, V01_GOAL_MAX_ROUNDS);
        snap.max_stalls = snap.max_stalls.clamp(1, V01_GOAL_MAX_STALLS);
        snap
    }

    /// Advances one loop round and halts on round cap or stall cap.
    pub fn record_round(&mut self, made_progress: bool) -> Result<(), AgentError> {
        self.rounds = self.rounds.saturating_add(1);
        if self.rounds > self.max_rounds {
            return Err(AgentError::GoalHalted {
                reason: format!("round cap {} exceeded", self.max_rounds),
            });
        }
        if made_progress {
            self.consecutive_stalls = 0;
        } else {
            self.consecutive_stalls = self.consecutive_stalls.saturating_add(1);
            if self.consecutive_stalls >= self.max_stalls {
                return Err(AgentError::GoalHalted {
                    reason: format!("stalled for {} turns", self.consecutive_stalls),
                });
            }
        }
        Ok(())
    }
}

/// Durable snapshot for [`LoopThrashGuard`] persisted across restarts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoopThrashSnapshot {
    pub last_error_hash: Option<[u8; 32]>,
    pub identical_error_count: u32,
    pub edit_revert_cycles: u32,
}

/// Intra-task loop-thrash detector (`V-AGT-25`).
#[derive(Debug, Default)]
pub struct LoopThrashGuard {
    last_error_hash: Option<[u8; 32]>,
    identical_error_count: u32,
    edit_revert_cycles: u32,
}

impl LoopThrashGuard {
    /// Creates an empty loop-thrash detector.
    pub fn new() -> Self {
        Self::default()
    }

    /// Captures a durable snapshot of error and edit-revert counters.
    pub fn snapshot(&self) -> LoopThrashSnapshot {
        LoopThrashSnapshot {
            last_error_hash: self.last_error_hash,
            identical_error_count: self.identical_error_count,
            edit_revert_cycles: self.edit_revert_cycles,
        }
    }

    /// Restores a [`LoopThrashGuard`] from a persisted snapshot.
    pub fn from_snapshot(snap: LoopThrashSnapshot) -> Self {
        Self {
            last_error_hash: snap.last_error_hash,
            identical_error_count: snap.identical_error_count,
            edit_revert_cycles: snap.edit_revert_cycles,
        }
    }

    /// Records one error digest and halts after `3` consecutive identical hashes.
    pub fn record_error(&mut self, error_hash: [u8; 32]) -> Result<(), AgentError> {
        if self.last_error_hash == Some(error_hash) {
            self.identical_error_count = self.identical_error_count.saturating_add(1);
        } else {
            self.last_error_hash = Some(error_hash);
            self.identical_error_count = 1;
        }
        if self.identical_error_count >= MAX_IDENTICAL_ERRORS {
            return Err(AgentError::LoopThrash {
                reason: format!("{} identical error hashes", self.identical_error_count),
            });
        }
        Ok(())
    }

    /// Records one edit-revert cycle and halts after `4` cycles.
    pub fn record_edit_revert(&mut self) -> Result<(), AgentError> {
        self.edit_revert_cycles = self.edit_revert_cycles.saturating_add(1);
        if self.edit_revert_cycles >= MAX_EDIT_REVERT_CYCLES {
            return Err(AgentError::LoopThrash {
                reason: format!("{} edit-revert cycles", self.edit_revert_cycles),
            });
        }
        Ok(())
    }
}

/// Policy for origin pins and Azure API version fallback (`V-AGT-23`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForgeOriginPolicy {
    pub kind: ForgeKind,
    pub pinned_origin: String,
    pub api_version: String,
}

impl ForgeOriginPolicy {
    /// Rejects redirects that leave `pinned_origin`.
    pub fn check_redirect(&self, target_url: &str) -> Result<(), AgentError> {
        let Some(pinned) = parse_origin(&self.pinned_origin) else {
            return Err(AgentError::OriginMismatch {
                target: target_url.to_owned(),
            });
        };
        let Some(target) = parse_origin(target_url) else {
            return Err(AgentError::OriginMismatch {
                target: target_url.to_owned(),
            });
        };
        if pinned != target {
            return Err(AgentError::OriginMismatch {
                target: target_url.to_owned(),
            });
        }
        Ok(())
    }

    /// Returns fallback versions for the Azure DevOps API (`7.1 -> 6.1 -> 5.1`).
    pub fn azure_fallback_version(current: &str) -> Option<&'static str> {
        match current {
            "7.1" => Some("6.1"),
            "6.1" => Some("5.1"),
            _ => None,
        }
    }
}

fn parse_origin(url: &str) -> Option<(String, String, u16)> {
    if url.is_empty()
        || url
            .chars()
            .any(|c| c == '\0' || c.is_whitespace() || c.is_control())
    {
        return None;
    }
    let (scheme_raw, rest) = url.split_once("://")?;
    let scheme = scheme_raw.to_ascii_lowercase();
    let default_port = match scheme.as_str() {
        "http" => 80u16,
        "https" => 443u16,
        _ => return None,
    };
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() || authority.contains('@') || authority.contains('\\') {
        return None;
    }
    let (host_raw, port) = if let Some(after_open) = authority.strip_prefix('[') {
        let (ipv6, tail) = after_open.split_once(']')?;
        if ipv6.is_empty() {
            return None;
        }
        let port = if tail.is_empty() {
            default_port
        } else {
            let port_str = tail.strip_prefix(':')?;
            let p = port_str.parse::<u16>().ok()?;
            if p == 0 {
                return None;
            }
            p
        };
        (format!("[{ipv6}]"), port)
    } else if let Some((h, port_str)) = authority.rsplit_once(':') {
        if h.is_empty() || h.contains(':') {
            return None;
        }
        let p = port_str.parse::<u16>().ok()?;
        if p == 0 {
            return None;
        }
        (h.to_owned(), p)
    } else {
        (authority.to_owned(), default_port)
    };
    if host_raw.is_empty() {
        return None;
    }
    Some((scheme, host_raw.to_ascii_lowercase(), port))
}

/// Validation outcome for a `/report` draft (`V-AGT-27`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportRoute {
    OfflineBundle { body_sha256: Sha256Digest },
    ReadyToSubmit { body_sha256: Sha256Digest },
}

/// Guards `/report` payloads against secret leakage, unconfirmed bodies, and airgap egress (`V-AGT-27`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ReportDraftGuard;

impl ReportDraftGuard {
    /// Computes canonical SHA-256 digest of a report body.
    pub fn body_digest(body: &str) -> Sha256Digest {
        let digest = Sha256::digest(body.as_bytes());
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest);
        Sha256Digest(out)
    }

    /// Validates secret redaction, digest confirmation, and egress mode.
    pub fn validate(
        draft: &ReportDraft,
        confirmed_sha256: &Sha256Digest,
        egress_tier: EgressTier,
    ) -> Result<ReportRoute, AgentError> {
        let matcher = cached_secret_matcher();
        if matches!(
            matcher.scan(draft.rendered_body.as_bytes()),
            ScrubStatus::SecretFound { .. }
        ) || matches!(
            matcher.scan(draft.title.as_bytes()),
            ScrubStatus::SecretFound { .. }
        ) || draft
            .crate_scope
            .as_deref()
            .is_some_and(|s| matches!(matcher.scan(s.as_bytes()), ScrubStatus::SecretFound { .. }))
            || draft
                .labels
                .iter()
                .any(|l| matches!(matcher.scan(l.as_bytes()), ScrubStatus::SecretFound { .. }))
        {
            return Err(AgentError::SecretBlocked);
        }

        let actual = draft.body_sha256();
        if &actual != confirmed_sha256 {
            return Err(AgentError::DigestMismatch);
        }

        if egress_tier == EgressTier::AirgapLocal {
            Ok(ReportRoute::OfflineBundle {
                body_sha256: actual,
            })
        } else {
            Ok(ReportRoute::ReadyToSubmit {
                body_sha256: actual,
            })
        }
    }
}

/// Input specification for one `v0.1.0` two-stage blind `/hyperplan` run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HyperplanRequest {
    pub topic: String,
    pub epic: Option<String>,
    pub egress_tier: EgressTier,
    pub private_repo_snippets: Vec<String>,
    pub external_query: Option<String>,
    pub dry_run: bool,
}

/// Stage 1 scout output that pairs a raw transcript with a sanitized Stage 1b brief.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoutArtifact {
    pub scout_id: String,
    pub external: bool,
    pub raw_transcript: String,
    pub sanitized_brief: String,
}

/// Blind Stage 2 cold audit input constructed strictly from sanitized briefs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage2AuditInput {
    pub topic: String,
    pub brief_cas_digests: Vec<ContentDigest>,
    pub sanitized_briefs: Vec<String>,
}

/// Deterministic output produced by [`HyperplanRuntime::execute`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HyperplanOutcome {
    pub stage1_raw_cas_digests: Vec<ContentDigest>,
    pub stage1b_brief_cas_digests: Vec<ContentDigest>,
    pub stage2_prompt: String,
    pub verify_receipt_ext_jcs: String,
    pub availability_hold: bool,
    pub systemic_fault_increment: bool,
    pub tainted_sources: Vec<ContentDigest>,
}

/// Clean-room two-stage blind `/hyperplan` runtime (`V-SWM-02`, `V-SWM-04`, `V-SWM-06`).
#[derive(Clone, Copy, Debug, Default)]
pub struct HyperplanRuntime;

impl HyperplanRuntime {
    /// Builds an outbound query for External Scouts with no private repository context.
    pub fn build_external_scout_prompt(req: &HyperplanRequest) -> Result<String, AgentError> {
        let query = req
            .external_query
            .as_deref()
            .unwrap_or(req.topic.as_str())
            .trim();
        let matcher = cached_secret_matcher();
        if matcher.scan(query.as_bytes()) != ScrubStatus::Clean {
            return Err(AgentError::SecretBlocked);
        }
        let norm_query = normalize_snippet(query);
        for snippet in &req.private_repo_snippets {
            let norm_snip = normalize_snippet(snippet);
            if !norm_snip.is_empty() && norm_query.contains(&norm_snip) {
                return Err(AgentError::PolicyDenied {
                    reason: "private repo snippet leaked into external scout query".to_owned(),
                });
            }
        }
        Ok(format!(
            "Public literature and specification research query (zero private repo context): {query}"
        ))
    }

    /// Executes the two-stage blind firewall pipeline and stores raw transcripts only in CAS.
    pub fn execute(
        req: &HyperplanRequest,
        cas: &MemoryCasStore,
        scouts: &[ScoutArtifact],
    ) -> Result<HyperplanOutcome, AgentError> {
        let matcher = cached_secret_matcher();
        let airgap = req.egress_tier == EgressTier::AirgapLocal;
        let mut availability_hold = airgap;

        if matcher.scan(req.topic.as_bytes()) != ScrubStatus::Clean {
            return Err(AgentError::SecretBlocked);
        }
        if !airgap && scouts.iter().any(|s| s.external) {
            let _ = Self::build_external_scout_prompt(req)?;
        }

        // Validate scout IDs, secret scans, and private snippet isolation before CAS writes.
        let norm_snippets: Vec<String> = req
            .private_repo_snippets
            .iter()
            .map(|s| normalize_snippet(s))
            .filter(|s| !s.is_empty())
            .collect();
        for scout in scouts {
            if airgap && scout.external {
                continue;
            }
            if matcher.scan(scout.scout_id.as_bytes()) != ScrubStatus::Clean
                || matcher.scan(scout.sanitized_brief.as_bytes()) != ScrubStatus::Clean
            {
                return Err(AgentError::SecretBlocked);
            }
            if scout.external {
                let norm_brief = normalize_snippet(&scout.sanitized_brief);
                if norm_snippets
                    .iter()
                    .any(|s| norm_brief.contains(s.as_str()))
                {
                    return Err(AgentError::PolicyDenied {
                        reason: "private repo snippet leaked into external scout brief".to_owned(),
                    });
                }
            }
        }

        let mut stage1_raw_cas_digests = Vec::new();
        let mut stage1b_brief_cas_digests = Vec::new();
        let mut sanitized_briefs = Vec::new();
        let mut tainted_sources = Vec::new();

        for scout in scouts {
            if airgap && scout.external {
                availability_hold = true;
                continue;
            }
            let raw_digest = cas.put_sync(scout.raw_transcript.as_bytes())?.0;
            stage1_raw_cas_digests.push(raw_digest);

            let brief_digest = cas.put_sync(scout.sanitized_brief.as_bytes())?.0;
            stage1b_brief_cas_digests.push(brief_digest);
            if scout.external {
                tainted_sources.push(brief_digest);
            }
            sanitized_briefs.push(format!("[{}] {}", scout.scout_id, scout.sanitized_brief));
        }

        let audit_input = Stage2AuditInput {
            topic: req.topic.clone(),
            brief_cas_digests: stage1b_brief_cas_digests.clone(),
            sanitized_briefs,
        };

        let mut stage2_prompt = format!(
            "Stage 2 blind cold audit\nTopic: {}\nBriefs:\n",
            audit_input.topic
        );
        for brief in &audit_input.sanitized_briefs {
            stage2_prompt.push_str("- ");
            stage2_prompt.push_str(brief);
            stage2_prompt.push('\n');
        }

        let brief_hex: Vec<String> = audit_input
            .brief_cas_digests
            .iter()
            .map(|d| digest_hex(&d.0))
            .collect();
        let verify_receipt_ext_jcs = srx_kernel::to_jcs(&serde_json::json!({
            "stage": "stage2",
            "blind_firewall": true,
            "input_cas_digests": brief_hex,
            "availability_hold": availability_hold,
        }))
        .map_err(|e| AgentError::PolicyDenied {
            reason: format!("jcs serialize failed: {e}"),
        })?;

        Ok(HyperplanOutcome {
            stage1_raw_cas_digests,
            stage1b_brief_cas_digests,
            stage2_prompt,
            verify_receipt_ext_jcs,
            availability_hold,
            systemic_fault_increment: false,
            tainted_sources,
        })
    }

    /// Verifies that no raw Stage 1 transcript or raw CAS digest leaked into Stage 2 outputs.
    pub fn assert_blind_firewall_intact(
        outcome: &HyperplanOutcome,
        raw_transcripts: &[&str],
    ) -> Result<(), AgentError> {
        for raw in raw_transcripts {
            if !raw.is_empty()
                && (outcome.stage2_prompt.contains(raw)
                    || outcome.verify_receipt_ext_jcs.contains(raw))
            {
                return Err(AgentError::PolicyDenied {
                    reason: "raw stage1 transcript leaked into stage2".to_owned(),
                });
            }
        }
        for raw_digest in &outcome.stage1_raw_cas_digests {
            let hex = digest_hex(&raw_digest.0);
            if outcome.verify_receipt_ext_jcs.contains(&hex) || outcome.stage2_prompt.contains(&hex)
            {
                return Err(AgentError::PolicyDenied {
                    reason: "raw stage1 CAS digest leaked into stage2 output".to_owned(),
                });
            }
        }
        Ok(())
    }
}

fn normalize_snippet(input: &str) -> String {
    input
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn derive_worker_plan_key(topic: &str, existing_keys: &[String]) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in topic.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
        if slug.len() >= 20 {
            break;
        }
    }
    let trimmed = slug.trim_matches('-');
    let base = if trimmed.is_empty() {
        "t-proposal".to_owned()
    } else {
        format!("t-{trimmed}")
    };
    let base_valid = if srx_kernel::is_valid_plan_key(&base) {
        base
    } else {
        "t-proposal".to_owned()
    };
    if !existing_keys.iter().any(|k| k == &base_valid) {
        return base_valid;
    }
    for suffix in 2u32..=999 {
        let suffix_s = format!("-{suffix}");
        let mut prefix = base_valid.clone();
        let max_base = 32usize.saturating_sub(suffix_s.len());
        while prefix.len() > max_base {
            prefix.pop();
        }
        let candidate = format!("{}{}", prefix.trim_end_matches('-'), suffix_s);
        if srx_kernel::is_valid_plan_key(&candidate)
            && !existing_keys.iter().any(|k| k == &candidate)
        {
            return candidate;
        }
    }
    base_valid
}

fn derive_uuidv7_id(topic: &str, key: &str, now_ns: i64) -> srx_proto::PlanItemId {
    let ms = if now_ns <= 0 {
        1u64
    } else {
        (now_ns as u64) / 1_000_000
    };
    let mut hasher = Sha256::new();
    hasher.update(b"srx.hyperplan.uuidv7.v1");
    hasher.update(now_ns.to_le_bytes());
    hasher.update(key.as_bytes());
    hasher.update(topic.as_bytes());
    let digest = hasher.finalize();
    let mut bytes = [0u8; 16];
    let ts_bytes = ms.to_be_bytes();
    bytes[..6].copy_from_slice(&ts_bytes[2..8]);
    bytes[6..16].copy_from_slice(&digest[..10]);
    bytes[6] = (bytes[6] & 0x0f) | 0x70; // RFC 9562 version 7
    bytes[8] = (bytes[8] & 0x3f) | 0x80; // RFC 9562 variant 10
    srx_proto::PlanItemId(bytes)
}

fn truncate_utf8_bytes(raw: &str, max_bytes: usize) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if out.len() + ch.len_utf8() > max_bytes {
            break;
        }
        out.push(ch);
    }
    out
}

/// Runs the two-stage blind `/hyperplan` worker pipeline and synthesizes a validated [`srx_proto::PlanProposalBatch`].
pub fn execute_hyperplan_worker(
    req: &srx_proto::HyperplanWorkerRequest,
    now_ns: i64,
) -> Result<srx_proto::HyperplanWorkerResponse, AgentError> {
    let topic_trimmed = req.topic.trim();
    let topic = if topic_trimmed.is_empty() {
        "Hyperplan proposal"
    } else {
        topic_trimmed
    };

    let mut private_repo_snippets = Vec::new();
    for node in req.map_nodes.iter().take(16) {
        let path = node.file_path.trim();
        if !path.is_empty() && path.contains('/') {
            private_repo_snippets.push(path.to_owned());
        }
    }
    private_repo_snippets.sort();
    private_repo_snippets.dedup();

    let hp_req = HyperplanRequest {
        topic: topic.to_owned(),
        epic: req.epic.clone(),
        egress_tier: req.egress_tier,
        private_repo_snippets,
        external_query: Some(topic.to_owned()),
        dry_run: req.dry_run,
    };

    let mut arch_raw = format!("stage1_raw_local_arch topic={topic}\n");
    let mut arch_paths = Vec::new();
    for node in req.map_nodes.iter().take(8) {
        let entry = format!("{}:{}", node.file_path, node.line.max(1));
        arch_raw.push_str("raw_node=");
        arch_raw.push_str(&entry);
        arch_raw.push('\n');
        arch_paths.push(entry);
    }
    let arch_brief = if arch_paths.is_empty() {
        format!("Scoped architecture brief for topic: {topic}.")
    } else {
        format!(
            "Scoped architecture brief for topic: {topic}. Relevant paths: {}.",
            arch_paths.join(", ")
        )
    };

    let key = derive_worker_plan_key(topic, &req.existing_keys);
    let verify_raw = format!(
        "stage1_raw_local_verify existing_count={} candidate_key={key}\n",
        req.existing_keys.len()
    );
    let verify_brief = format!(
        "Validation brief: derived non-colliding key {key} across {} existing items.",
        req.existing_keys.len()
    );

    let mut scouts = vec![
        ScoutArtifact {
            scout_id: "local-arch-scout".to_owned(),
            external: false,
            raw_transcript: arch_raw,
            sanitized_brief: arch_brief,
        },
        ScoutArtifact {
            scout_id: "local-verify-scout".to_owned(),
            external: false,
            raw_transcript: verify_raw,
            sanitized_brief: verify_brief,
        },
    ];

    let ext_raw = if req.egress_tier == EgressTier::AirgapLocal {
        "stage1_raw_external_skipped_airgap".to_owned()
    } else {
        let ext_prompt = HyperplanRuntime::build_external_scout_prompt(&hp_req)?;
        format!("stage1_raw_external_query={ext_prompt}")
    };
    scouts.push(ScoutArtifact {
        scout_id: "external-spec-scout".to_owned(),
        external: true,
        raw_transcript: ext_raw,
        sanitized_brief: format!("Public spec research summary for topic: {topic}."),
    });

    let cas = MemoryCasStore::new();
    let outcome = HyperplanRuntime::execute(&hp_req, &cas, &scouts)?;
    let raw_refs: Vec<&str> = scouts.iter().map(|s| s.raw_transcript.as_str()).collect();
    HyperplanRuntime::assert_blind_firewall_intact(&outcome, &raw_refs)?;

    let title = truncate_utf8_bytes(topic, srx_kernel::MAX_TITLE_BYTES);
    let epic = req
        .epic
        .as_deref()
        .filter(|ep| srx_kernel::is_valid_plan_key(ep))
        .map(str::to_owned);
    let id = derive_uuidv7_id(topic, &key, now_ns);
    let entries = vec![srx_proto::PlanProposalEntry {
        expected_blake3: None,
        op: srx_proto::PlanOp::CreateTask {
            id,
            key,
            kind: srx_proto::PlanKind::Task,
            title,
            priority: Some(srx_proto::PlanPriority::P2),
            epic,
            depends_on: Vec::new(),
            labels: vec!["hyperplan".to_owned()],
            body_cas: outcome.stage1b_brief_cas_digests.first().copied(),
        },
    }];
    let bundle_blake3 =
        srx_kernel::DefaultPlanEngine::compute_bundle_blake3(&entries, &outcome.tainted_sources)
            .map_err(|e| AgentError::PolicyDenied {
                reason: format!("compute_bundle_blake3 failed: {e}"),
            })?;
    let batch = srx_proto::PlanProposalBatch {
        entries,
        tainted_sources: outcome.tainted_sources.clone(),
        bundle_blake3,
    };
    srx_kernel::DefaultPlanEngine
        .validate_proposal_batch(&batch, &[], &BTreeMap::new())
        .map_err(|conflicts| AgentError::PolicyDenied {
            reason: format!(
                "synthesized batch failed validation ({} conflicts)",
                conflicts.len()
            ),
        })?;

    Ok(srx_proto::HyperplanWorkerResponse {
        batch,
        stage1_raw_cas_digests: outcome.stage1_raw_cas_digests,
        stage1b_brief_cas_digests: outcome.stage1b_brief_cas_digests,
        verify_receipt_ext_jcs: outcome.verify_receipt_ext_jcs,
        availability_hold: outcome.availability_hold,
        systemic_fault_increment: outcome.systemic_fault_increment,
    })
}

/// Dispatches an inference intent stream to `srxd` over `worker.sock` without linking `srx-llm`.
#[cfg(unix)]
pub async fn dispatch_intent(
    client: &crate::ipc::AgentIpcClient,
    req: srx_proto::LlmInferRequest,
    trace_ctx: Option<(srx_proto::TraceId, srx_proto::SpanId)>,
) -> Result<tokio::sync::mpsc::Receiver<Result<srx_proto::LlmInferChunk, AgentError>>, AgentError> {
    client.infer_stream(req, trace_ctx).await
}

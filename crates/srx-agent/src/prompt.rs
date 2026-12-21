//! Minimal prompt assembly, Zone 0 freeze, instruction dedup, taint lanes, and rules.

use crate::{AgentError, BlobDigest, CacheRetention, PromptBudget, RuleApplyMode, sha256_blob};
use srx_kernel::ConfigLayer;
use srx_proto::{ActionRisk, TrustRank};
use std::collections::BTreeSet;

/// Maximum hello-tax token budget in [`PromptBudget::Minimal`] (`V-AGT-01`).
pub const MINIMAL_HELLO_TAX_TOKENS: u32 = 1_000;
/// Maximum inline Zone 0 `SKILL.md` stubs.
pub const MAX_INLINE_SKILL_STUBS: usize = 8;
/// Maximum combined token budget for inline Zone 0 `SKILL.md` stubs.
pub const MAX_INLINE_SKILL_TOKENS: u32 = 600;

/// Instruction document payload sent either in full or as a digest reference (`V-AGT-06`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstructionPayload {
    Full { digest: BlobDigest, body: String },
    DigestRef { digest: BlobDigest },
}

/// Compact inline `SKILL.md` stub entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillStub {
    pub name: String,
    pub summary: String,
    /// Manual-only door/skill stubs consume zero Zone 0 tokens and zero overflow slots.
    pub manual_only: bool,
}

impl SkillStub {
    /// Creates an auto-discoverable inline skill stub.
    pub fn new(name: impl Into<String>, summary: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            summary: summary.into(),
            manual_only: false,
        }
    }

    /// Creates a manual-invocation-only skill stub excluded from Zone 0 assembly.
    pub fn manual(name: impl Into<String>, summary: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            summary: summary.into(),
            manual_only: true,
        }
    }
}

/// Assembled Zone 0 prompt snapshot verifying hello-tax and prefix freeze (`V-AGT-01, 06, 14`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssembledPrompt {
    pub system_prompt: String,
    pub inline_skills: Vec<SkillStub>,
    pub overflow_skill_count: usize,
    pub frozen_tools: Vec<String>,
    pub instruction: InstructionPayload,
    pub estimated_tokens: u32,
}

/// Tracks SHA-256 instruction blobs and frozen Zone 0 `tools[]`.
#[derive(Debug, Default)]
pub struct PromptAssembler {
    seen_instruction_digests: BTreeSet<BlobDigest>,
    frozen_tools: Vec<String>,
}

impl PromptAssembler {
    /// Creates an assembler with canonical lazy Zone 0 tools (`mcp_search`, `mcp_invoke`).
    pub fn new() -> Self {
        Self {
            seen_instruction_digests: BTreeSet::new(),
            frozen_tools: vec![
                "mcp_search".to_owned(),
                "mcp_invoke".to_owned(),
                "skill_search".to_owned(),
                "read_cas_span".to_owned(),
            ],
        }
    }

    /// Returns the immutable Zone 0 tool list (`V-AGT-14`).
    pub fn frozen_tools(&self) -> &[String] {
        &self.frozen_tools
    }

    /// Assembles one prompt while enforcing hello-tax caps and SHA-256 instruction dedup.
    pub fn assemble(
        &mut self,
        budget: PromptBudget,
        system_prompt: &str,
        skills: &[SkillStub],
        instruction_body: &str,
    ) -> Result<AssembledPrompt, AgentError> {
        let auto_skills: Vec<&SkillStub> = skills.iter().filter(|s| !s.manual_only).collect();
        let mut inline_skills = Vec::new();
        let mut skill_tokens: u32 = 0;
        for skill in &auto_skills {
            let cost = approx_tokens(&skill.name) + approx_tokens(&skill.summary);
            if inline_skills.len() >= MAX_INLINE_SKILL_STUBS
                || skill_tokens.saturating_add(cost) > MAX_INLINE_SKILL_TOKENS
            {
                break;
            }
            skill_tokens = skill_tokens.saturating_add(cost);
            inline_skills.push((*skill).clone());
        }
        let overflow_skill_count = auto_skills.len().saturating_sub(inline_skills.len());

        let digest = sha256_blob(instruction_body.as_bytes());
        let already_seen = self.seen_instruction_digests.contains(&digest);
        let instruction = if already_seen {
            InstructionPayload::DigestRef { digest }
        } else {
            InstructionPayload::Full {
                digest,
                body: instruction_body.to_owned(),
            }
        };

        let instr_tokens = match &instruction {
            InstructionPayload::Full { body, .. } => approx_tokens(body),
            InstructionPayload::DigestRef { .. } => 8,
        };
        let total = approx_tokens(system_prompt)
            .saturating_add(skill_tokens)
            .saturating_add(approx_tokens(
                "mcp_search mcp_invoke skill_search read_cas_span",
            ))
            .saturating_add(instr_tokens);

        if budget == PromptBudget::Minimal && total >= MINIMAL_HELLO_TAX_TOKENS {
            return Err(AgentError::PromptBudgetExceeded { tokens: total });
        }
        if !already_seen {
            self.seen_instruction_digests.insert(digest);
        }

        Ok(AssembledPrompt {
            system_prompt: system_prompt.to_owned(),
            inline_skills,
            overflow_skill_count,
            frozen_tools: self.frozen_tools.clone(),
            instruction,
            estimated_tokens: total,
        })
    }
}

/// Ephemeral `/btw` side query output (`V-AGT-04`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BtwResponse {
    pub cache_retention: CacheRetention,
    pub answer: String,
    pub mutated_transcript: bool,
}

/// Runs ephemeral `/btw` queries without mutating the main session transcript.
#[derive(Clone, Copy, Debug, Default)]
pub struct BtwRunner;

impl BtwRunner {
    /// Returns a side-query response pinned to [`CacheRetention::None`].
    pub fn run(question: &str, transcript_len_before: usize) -> (BtwResponse, usize) {
        let resp = BtwResponse {
            cache_retention: CacheRetention::None,
            answer: format!("side-query: {}", question.trim()),
            mutated_transcript: false,
        };
        (resp, transcript_len_before)
    }
}

/// Three non-mixing `TrustRank` lanes (`V-AGT-13`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TaintLane {
    /// Trusted operator and verified artifacts.
    LaneA,
    /// Repository and tool outputs.
    LaneB,
    /// Untrusted external inputs (CAS stub only).
    LaneC,
}

/// Monotonic taint latch carried across compaction, `/fork`, and `/btw` (`V-AGT-13`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaintTracker {
    lane: TaintLane,
    min_rank: TrustRank,
}

impl Default for TaintTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl TaintTracker {
    /// Creates an untainted tracker starting in `LaneA`.
    pub fn new() -> Self {
        Self {
            lane: TaintLane::LaneA,
            min_rank: TrustRank::OperatorSigned,
        }
    }

    /// Latches taint monotonically from `rank`.
    pub fn observe(&mut self, rank: TrustRank) {
        let incoming = match rank {
            TrustRank::UntrustedExternal => TaintLane::LaneC,
            TrustRank::RepoUnverified | TrustRank::ToolOutput => TaintLane::LaneB,
            TrustRank::VerifiedArtifact | TrustRank::OperatorSigned => TaintLane::LaneA,
        };
        if incoming > self.lane {
            self.lane = incoming;
        }
        if rank < self.min_rank {
            self.min_rank = rank;
        }
    }

    /// Returns the latched lane.
    pub fn lane(&self) -> TaintLane {
        self.lane
    }

    /// Returns `true` when `LaneC` requires CAS-stub-only isolation.
    pub fn lane_c_stub_only(&self) -> bool {
        self.lane == TaintLane::LaneC
    }

    /// Forks the taint latch cleanly without dropping taint.
    pub fn fork(&self) -> Self {
        *self
    }

    /// Checks whether an external profile may execute `requested_risk`.
    pub fn allow_escalation(&self, requested_risk: ActionRisk) -> Result<(), AgentError> {
        if self.min_rank == TrustRank::UntrustedExternal
            && matches!(
                requested_risk,
                ActionRisk::ExternalMutation | ActionRisk::DestructiveOrPrivilege
            )
        {
            return Err(AgentError::PolicyDenied {
                reason: "untrusted profile cannot escalate privileges".to_owned(),
            });
        }
        Ok(())
    }
}

/// Cross-agent profile discovery policy (defaults to disabled, `V-AGT-05, 19`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredProfile {
    pub source_dir: String,
    pub name: String,
    pub requested_sandbox_tier: u8,
    pub trust_rank: TrustRank,
}

/// Opt-in discovery guard for `.claude/agents`, `.codex/agents`, and `.cursor/agents`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CrossAgentDiscovery {
    pub enabled: bool,
}

impl CrossAgentDiscovery {
    /// Loads a discovered profile tagged strictly as `UntrustedExternal`.
    pub fn load_profile(
        &self,
        source_dir: &str,
        name: &str,
        requested_sandbox_tier: u8,
    ) -> Result<DiscoveredProfile, AgentError> {
        if !self.enabled {
            return Err(AgentError::PolicyDenied {
                reason: "cross_agent_discovery defaults to false".to_owned(),
            });
        }
        if requested_sandbox_tier == 0 || requested_sandbox_tier > 2 {
            return Err(AgentError::PolicyDenied {
                reason: format!(
                    "untrusted profile {name} cannot request sandbox tier {requested_sandbox_tier}"
                ),
            });
        }
        if name.is_empty()
            || name.contains('/')
            || name.contains('\\')
            || name.contains("..")
            || name.contains('\0')
        {
            return Err(AgentError::PolicyDenied {
                reason: format!("invalid profile name: {name}"),
            });
        }
        let normalized_dir = source_dir.replace('\\', "/");
        let trimmed_dir = normalized_dir.trim_end_matches('/');
        let valid_dir = !trimmed_dir.contains('\0')
            && !trimmed_dir.split('/').any(|seg| seg == "..")
            && (matches!(
                trimmed_dir,
                ".claude/agents" | ".codex/agents" | ".cursor/agents"
            ) || trimmed_dir.ends_with("/.claude/agents")
                || trimmed_dir.ends_with("/.codex/agents")
                || trimmed_dir.ends_with("/.cursor/agents"));
        if !valid_dir {
            return Err(AgentError::PolicyDenied {
                reason: format!("unsupported discovery directory: {source_dir}"),
            });
        }
        Ok(DiscoveredProfile {
            source_dir: source_dir.to_owned(),
            name: name.to_owned(),
            requested_sandbox_tier,
            trust_rank: TrustRank::UntrustedExternal,
        })
    }
}

/// One scoped repository rule loaded strictly from committed `HEAD` (`U-02`, `V-AGT-10`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedRule {
    pub path: String,
    pub mode: RuleApplyMode,
    pub layer: ConfigLayer,
    pub trust_rank: TrustRank,
    pub body: String,
}

/// Filters rules loaded from `TrustedRepoHead` (ignoring dirty working-tree files).
#[derive(Clone, Copy, Debug, Default)]
pub struct RuleLoader;

impl RuleLoader {
    /// Wraps committed `HEAD` rule bytes with `TrustedRepoHead` and `RepoUnverified`.
    pub fn from_committed_head(path: &str, mode: RuleApplyMode, body: &str) -> ScopedRule {
        ScopedRule {
            path: path.to_owned(),
            mode,
            layer: ConfigLayer::TrustedRepoHead,
            trust_rank: TrustRank::RepoUnverified,
            body: body.to_owned(),
        }
    }

    /// Returns `true` when `rule` applies to `target_path`.
    pub fn matches_path(rule: &ScopedRule, target_path: &str) -> bool {
        match &rule.mode {
            RuleApplyMode::AlwaysApply => true,
            RuleApplyMode::GlobMatch { globs } => {
                globs.iter().any(|g| simple_glob_match(g, target_path))
            }
            RuleApplyMode::Relevance | RuleApplyMode::Manual => false,
        }
    }
}

fn simple_glob_match(pattern: &str, path: &str) -> bool {
    if let Some(suffix) = pattern.strip_prefix("**/*") {
        return path.ends_with(suffix);
    }
    if let Some(prefix) = pattern.strip_suffix("/**") {
        let prefix = prefix.trim_end_matches('/');
        if prefix.is_empty() {
            return true;
        }
        return path == prefix || path.starts_with(&format!("{prefix}/"));
    }
    if let Some(ext) = pattern.strip_prefix("*.") {
        return path.ends_with(&format!(".{ext}"));
    }
    path == pattern
}

/// Approximate token estimator shared by `srx-agent`.
pub fn approx_tokens(text: &str) -> u32 {
    let words = text.split_whitespace().count();
    let chars = text.chars().count().div_ceil(4);
    words.max(chars).min(u32::MAX as usize) as u32
}

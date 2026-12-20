//! Compaction guard, inbox steer/queue, tool journal, `/goal`, loop thrash, forge, and `/report`.

use crate::{
    AgentError, ForgeKind, InboxMode, PreCompressHook, PreCompressSnapshot, ToolExecRecord,
    ToolExecState,
};
use sha2::{Digest, Sha256};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{ContentDigest, EgressTier, IdempotencyKey, ReportDraft, SessionId, Sha256Digest};
use std::collections::{BTreeMap, VecDeque};

/// Overflow retry shrink factors (`V-AGT-15`).
pub const OVERFLOW_RETRY_FACTORS: [f64; 4] = [0.85, 0.70, 0.50, 0.35];
/// Default `v0.1.0` `/goal` max round cap (`V-AGT-22`).
pub const V01_GOAL_MAX_ROUNDS: u32 = 10;
/// Default `v0.1.0` `/goal` max consecutive stall cap (`V-AGT-22`).
pub const V01_GOAL_MAX_STALLS: u32 = 3;
/// Identical error threshold before [`LoopThrashGuard`] halts (`V-AGT-25`).
pub const MAX_IDENTICAL_ERRORS: u32 = 3;
/// Edit-revert cycle threshold before [`LoopThrashGuard`] halts (`V-AGT-25`).
pub const MAX_EDIT_REVERT_CYCLES: u32 = 4;

/// Provider-ceiling guard and proportional anti-spiral breaker (`U-06`, `V-AGT-12, 15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactionGuard {
    pub provider_context_limit: u32,
    pub safety_margin_tokens: u32,
    pub trigger_tokens: u32,
    pub max_compactions_per_turn: u8,
    pub turn_compaction_count: u8,
}

impl CompactionGuard {
    /// Computes the proportional compaction trigger `clamp(round(effective * 0.20), 4_096, 60_000)`.
    pub fn proportional_trigger(effective_window: u32) -> u32 {
        let raw = ((effective_window as f64) * 0.20).round() as u32;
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

    /// Executes `hook` if compaction is due and checks the anti-spiral breaker.
    pub async fn try_compact<H: PreCompressHook>(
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

/// One queued or steering operator message (`V-AGT-07, 16`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InboxMessage {
    pub mode: InboxMode,
    pub text: String,
}

/// Session inbox separating `Steer` interrupts from `Queue` appends.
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

/// Crash-recovery journal preventing duplicate side effects (`V-AGT-20`).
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

    /// Reconciles all open `Dispatched` entries on crash recovery without re-executing them.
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
}

/// `/goal` autonomous loop guard (`V-AGT-22`).
#[derive(Clone, Debug)]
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

/// Origin-pinning and Azure API version negotiation policy (`V-AGT-23`).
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

    /// Negotiates Azure DevOps API fallback versions (`7.1 -> 6.1 -> 5.1`).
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

/// Outcome of validating a `/report` draft (`V-AGT-27`).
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

    /// Validates secret scrubbing, digest confirmation, and egress mode.
    pub fn validate(
        draft: &ReportDraft,
        confirmed_sha256: &Sha256Digest,
        egress_tier: EgressTier,
    ) -> Result<ReportRoute, AgentError> {
        let matcher = LinearSecretMatcher::new();
        if matches!(
            matcher.scan(draft.rendered_body.as_bytes()),
            ScrubStatus::SecretFound { .. }
        ) || matches!(
            matcher.scan(draft.title.as_bytes()),
            ScrubStatus::SecretFound { .. }
        ) {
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

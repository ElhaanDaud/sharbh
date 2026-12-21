//! Mode audit records, `/goal` contracts, `/btw` outcomes, compaction reports, and snapshots.

use crate::{
    AgentError, AgentTurnEvent, BlobDigest, CacheRetention, CompactionGuard, GoalLoopGuard,
    InboxMessage, LoopThrashSnapshot, PreCompressSnapshot, TaintLane, ToolExecRecord,
    cas::FileTurnCheckpoint, prompt::cached_secret_matcher,
};
use serde::{Deserialize, Serialize};
use srx_kernel::{AuditCategory, AuditOutboxEntry, OutboxSeq};
use srx_llm::LlmError;
use srx_policy::{AgentMode, SecretMatcher};
use srx_proto::{ContentDigest, SessionId, TrustRank};
use std::collections::hash_map::RandomState;
use std::collections::{BTreeMap, VecDeque};
use std::hash::{BuildHasher, Hasher};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// Current schema version for [`AgentSessionSnapshot`].
pub const SESSION_SNAPSHOT_SCHEMA_VERSION: u32 = 1;
/// Maximum file size for a persisted session snapshot (`16 MiB`).
pub const MAX_SNAPSHOT_FILE_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum content digests retained per file for edit-revert checks (`V-AGT-25`).
pub const MAX_FILE_HISTORY_DIGESTS: usize = 16;
/// Maximum distinct file keys tracked for edit-revert checks (`V-AGT-25`).
pub const MAX_TRACKED_HISTORY_FILES: usize = 256;
/// Maximum tool calls parsed from one assistant turn.
pub const MAX_TOOL_CALLS_PER_TURN: usize = 16;
/// Maximum serialized byte size for `/btw` side-query context.
pub const MAX_BTW_CONTEXT_BYTES: usize = 512 * 1024;
/// Read-only tool allowlist enforced alongside Cedar Invariant 9 in `Plan` and `Explore`.
pub const READ_ONLY_TOOLS: &[&str] = &["read_file", "list_dir", "grep_files", "read_cas_span"];

/// Authority that requests an [`AgentMode`] change (`FF-019`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModeTransitionAuthority {
    Operator,
    Agent,
}

/// Canonical audit record for one [`AgentMode`] change (`FF-019`, `K-INV-12`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModeTransitionRecord {
    pub seq: u64,
    pub session_id: SessionId,
    pub from_mode: AgentMode,
    pub to_mode: AgentMode,
    pub authority: ModeTransitionAuthority,
    pub actor: String,
    pub reason: String,
    pub timestamp_ns: i64,
    pub payload_jcs: String,
}

/// One typed entry inside the runner session transcript (`FF-024`, `FF-026`, `V-AGT-13`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TranscriptEntry {
    pub role: String,
    pub content: String,
    /// Pinned Zone 0 system prompt and policy rules. Compaction preserves these entries.
    pub pinned_zone0: bool,
    pub taint_lane: TaintLane,
    pub trust_rank: TrustRank,
    /// Always `Some` for `TaintLane::LaneC` entries. Content stays CAS-stub-only.
    pub cas_digest: Option<BlobDigest>,
}

/// Thread-safe handle for concurrent `Steer` and `Queue` injection (`V-AGT-07`).
#[derive(Clone, Debug, Default)]
pub struct SteerHandle {
    pending: Arc<Mutex<VecDeque<InboxMessage>>>,
}

impl SteerHandle {
    /// Queues one high-priority `Steer` interrupt for the next safe tool boundary.
    pub fn push_steer(&self, text: impl Into<String>) {
        if let Ok(mut guard) = self.pending.lock() {
            guard.push_front(InboxMessage {
                mode: crate::InboxMode::Steer,
                text: text.into(),
            });
        }
    }

    /// Queues one normal-priority `Queue` message.
    pub fn push_queue(&self, text: impl Into<String>) {
        if let Ok(mut guard) = self.pending.lock() {
            guard.push_back(InboxMessage {
                mode: crate::InboxMode::Queue,
                text: text.into(),
            });
        }
    }

    /// Returns `true` when at least one `Steer` interrupt awaits ingestion.
    pub fn has_pending_steer(&self) -> bool {
        self.pending
            .lock()
            .map(|guard| guard.iter().any(|m| m.mode == crate::InboxMode::Steer))
            .unwrap_or(false)
    }

    /// Drains all pending `Steer` interrupts in FIFO order.
    pub fn drain_steer(&self) -> Vec<String> {
        let Ok(mut guard) = self.pending.lock() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut keep = VecDeque::new();
        while let Some(msg) = guard.pop_front() {
            if msg.mode == crate::InboxMode::Steer {
                out.push(msg.text);
            } else {
                keep.push_back(msg);
            }
        }
        *guard = keep;
        out
    }
}

/// Explicit opt-in request for `/goal` autonomous execution (`FF-023`, `V-AGT-22`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalStartRequest {
    pub goal_prompt: String,
    /// Fail-closed gate. The caller must set `true` from explicit operator `/goal` input.
    pub explicit_user_opt_in: bool,
    pub initiated_by: String,
    /// Clamped to `1..=V01_GOAL_MAX_ROUNDS` (`10`).
    pub max_rounds: Option<u32>,
    /// Clamped to `1..=V01_GOAL_MAX_STALLS` (`3`).
    pub max_stalls: Option<u32>,
    /// Completion marker checked when a round emits zero tool calls. Default: `"GOAL_COMPLETE"`.
    pub completion_marker: Option<String>,
    /// Spend cap in micro-USD. Default: `BreakerConfig::default().task_usd_cap.0`.
    pub spend_cap_micros: Option<u64>,
}

/// Typed halt reason emitted by `AgentLoopRunner::run_goal` (`FF-023`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoalHaltReason {
    RoundCapExceeded { max_rounds: u32 },
    StallCapExceeded { consecutive_stalls: u32 },
    PolicyDenied { tool: String, reason: String },
    LoopThrash { reason: String },
    BreakerTripped { reason: String },
    SpendCapExceeded { spent_micros: u64, cap_micros: u64 },
    CompactionSpiral { count: u8 },
    Cancelled,
    TransportError { detail: String },
}

/// Final structured outcome of `AgentLoopRunner::run_goal` (`FF-023`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalRunOutcome {
    pub completed: bool,
    pub rounds_executed: u32,
    pub consecutive_stalls: u32,
    pub total_tool_calls: u32,
    pub spent_usd_micros: u64,
    pub final_text: String,
    pub halt_reason: Option<GoalHaltReason>,
    pub events: Vec<AgentTurnEvent>,
}

/// Result of one ephemeral `/btw` side query (`FF-024`, `V-AGT-04`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BtwOutcome {
    pub answer: String,
    pub cache_retention: CacheRetention,
    pub mutated_transcript: bool,
    pub tool_calls_executed: u32,
    pub transcript_len_before: usize,
    pub transcript_len_after: usize,
    pub taint_lane: TaintLane,
}

/// Result of one compaction pass (`FF-026`, `V-AGT-12`, `V-AGT-15`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactionReport {
    pub pre_compress_snapshot: PreCompressSnapshot,
    pub tokens_before: u32,
    pub tokens_after: u32,
    pub dropped_entries: usize,
    pub preserved_zone0_entries: usize,
    pub taint_lane: TaintLane,
    pub cache_retention: CacheRetention,
    pub overflow_attempt: Option<u8>,
}

/// Integrity-checked durable session snapshot (`FF-023`, `V-AGT-20`, `V-AGT-25`, `K-INV-12`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentSessionSnapshot {
    pub schema_version: u32,
    pub session_id: SessionId,
    pub agent_mode: AgentMode,
    pub transcript: Vec<TranscriptEntry>,
    pub taint_lane: TaintLane,
    pub taint_min_rank: TrustRank,
    pub goal_guard: GoalLoopGuard,
    pub thrash_guard: LoopThrashSnapshot,
    pub compaction_guard: CompactionGuard,
    pub file_content_history: BTreeMap<String, Vec<BlobDigest>>,
    pub stale_retries_by_file: BTreeMap<String, u8>,
    pub tool_journal: Vec<ToolExecRecord>,
    pub checkpoints: Vec<FileTurnCheckpoint>,
    pub mode_audit_log: Vec<ModeTransitionRecord>,
    pub spent_usd_micros: u64,
    pub run_counter: u64,
    pub goal_round: u32,
    pub next_audit_seq: u64,
    pub lane_c_digests: Vec<BlobDigest>,
    pub paused_on_restore: bool,
    pub snapshot_sha256: ContentDigest,
}

/// Returns `true` when `err` indicates provider context-window overflow.
pub fn is_context_overflow_error(err: &LlmError) -> bool {
    let msg = err.to_string().to_ascii_lowercase();
    let explicit_overflow = msg.contains("context_length_exceeded")
        || msg.contains("maximum context length")
        || msg.contains("prompt is too long")
        || msg.contains("too many tokens")
        || msg.contains("context window");
    if explicit_overflow {
        return true;
    }
    let is_http_400 = msg.contains("http status 400") || msg.contains("http 400");
    is_http_400
        && (msg.contains("context")
            || msg.contains("token")
            || msg.contains("too long")
            || msg.contains("length"))
}

/// Formats bytes as lowercase hexadecimal text.
pub(crate) fn digest_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Decodes a fixed-length lowercase or uppercase hex string into a byte vector.
pub(crate) fn decode_hex(hex: &str, expected_bytes: usize) -> Option<Vec<u8>> {
    if hex.len() != expected_bytes * 2 || !hex.is_ascii() {
        return None;
    }
    let bytes = hex.as_bytes();
    let mut out = Vec::with_capacity(expected_bytes);
    for chunk in bytes.as_chunks::<2>().0 {
        let hi = hex_nibble(chunk[0])?;
        let lo = hex_nibble(chunk[1])?;
        out.push((hi << 4) | lo);
    }
    Some(out)
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Returns current Unix wall-clock time in nanoseconds, clamped to `i64::MAX`.
pub(crate) fn current_unix_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(1)
}

/// Generates a unique `SessionId` per runner with no extra crate dependencies.
pub(crate) fn generate_session_id() -> SessionId {
    static SID_SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SID_SEQ.fetch_add(1, Ordering::Relaxed);
    let rs = RandomState::new();
    let mut h = rs.build_hasher();
    h.write_u64(seq);
    h.write_u32(std::process::id());
    h.write_i64(current_unix_ns());
    let rand_word = h.finish();
    let seed = format!(
        "srx-session:{rand_word:016x}:{}:{seq}:{}",
        std::process::id(),
        current_unix_ns()
    );
    let digest = crate::sha256_blob(seed.as_bytes()).0.0;
    let mut id = [0u8; 16];
    id.copy_from_slice(&digest[..16]);
    SessionId(id)
}

/// Recursively redacts all string keys and values inside a JSON value (`K-INV-12`).
pub(crate) fn redact_json_value(val: &serde_json::Value) -> serde_json::Value {
    let matcher = cached_secret_matcher();
    match val {
        serde_json::Value::String(s) => serde_json::Value::String(matcher.redact(s).0),
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.iter().map(redact_json_value).collect())
        }
        serde_json::Value::Object(map) => {
            let mut out = serde_json::Map::with_capacity(map.len());
            for (k, v) in map {
                let (rk, _) = matcher.redact(k);
                out.insert(rk, redact_json_value(v));
            }
            serde_json::Value::Object(out)
        }
        other => other.clone(),
    }
}

/// Builds a deterministic RFC 4122-shaped UUID string from the first 16 bytes of a digest without extra crates.
fn format_uuid_from_bytes(raw: &[u8; 32]) -> String {
    let mut b = [0u8; 16];
    b.copy_from_slice(&raw[..16]);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex = digest_hex(&b);
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// Constructs an [`AuditOutboxEntry`] with no direct `uuid` crate dependency.
pub(crate) fn build_audit_outbox_entry(
    outbox_seq: u64,
    seed_digest: &[u8; 32],
    category: AuditCategory,
    actor: &str,
    payload_jcs: &str,
    created_ns: i64,
) -> Result<AuditOutboxEntry, AgentError> {
    let event_id = format_uuid_from_bytes(seed_digest);
    let raw = serde_json::json!({
        "outbox_seq": OutboxSeq(outbox_seq),
        "event_id": event_id,
        "category": category,
        "actor": actor,
        "payload_jcs": payload_jcs,
        "created_ns": created_ns,
    });
    serde_json::from_value(raw).map_err(|e| AgentError::PolicyDenied {
        reason: format!("audit entry build failed: {e}"),
    })
}

/// Writes `bytes` atomically through a sibling temporary file, `sync_all`, and rename.
pub(crate) fn atomic_write_file(
    path: &Path,
    bytes: &[u8],
    owner_only_0600: bool,
) -> Result<(), String> {
    use std::io::Write;
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .ok_or_else(|| "write target has no parent directory".to_owned())?;
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let rs = RandomState::new();
    let mut h = rs.build_hasher();
    h.write_u64(seq);
    h.write_u32(pid);
    h.write_i64(current_unix_ns());
    let nonce = h.finish();
    let tmp = parent.join(format!(".srx-tmp-{pid}-{seq}-{nonce:016x}"));
    let existing_perms = std::fs::symlink_metadata(path)
        .ok()
        .map(|m| m.permissions());
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    if owner_only_0600 {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts
        .open(&tmp)
        .map_err(|e| format!("temporary file create failed: {e}"))?;
    let write_res = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| format!("temporary file write failed: {e}"));
    drop(file);
    if let Err(err) = write_res {
        let _ = std::fs::remove_file(&tmp);
        return Err(err);
    }
    if owner_only_0600 {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
        }
    } else if let Some(perms) = existing_perms {
        let _ = std::fs::set_permissions(&tmp, perms);
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("atomic rename failed: {e}"));
    }
    #[cfg(unix)]
    if let Ok(dir) = std::fs::File::open(parent) {
        let _ = dir.sync_all();
    }
    Ok(())
}

/// Computes canonical SHA-256 digest of `snap` with `snapshot_sha256` zeroed.
pub(crate) fn compute_snapshot_digest(
    snap: &AgentSessionSnapshot,
) -> Result<ContentDigest, AgentError> {
    let mut copy = snap.clone();
    copy.snapshot_sha256 = ContentDigest([0u8; 32]);
    let val = serde_json::to_value(&copy).map_err(|e| AgentError::PolicyDenied {
        reason: format!("snapshot value encode failed: {e}"),
    })?;
    let jcs = srx_kernel::to_jcs(&val).map_err(|e| AgentError::PolicyDenied {
        reason: format!("snapshot jcs failed: {e}"),
    })?;
    Ok(crate::sha256_blob(jcs.as_bytes()).0)
}

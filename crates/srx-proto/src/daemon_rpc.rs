//! Canonical live control-plane RPC commands and payloads for `srxd`, `srx`, `srx-tui`, and UIs.

use crate::{ActionRisk, EgressTier, TrustRank};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

// Core daemon RPC opcodes (0x0010..=0x001F).
pub const CMD_PING: u16 = 0x0010;
pub const CMD_DOCTOR: u16 = 0x0011;
pub const CMD_CONFIG_SHOW: u16 = 0x0012;
pub const CMD_POLICY_EVAL: u16 = 0x0013;
pub const CMD_PLAN_GRAPH: u16 = 0x0014;
pub const CMD_HOOK_STATUS: u16 = 0x0015;
pub const CMD_SHUTDOWN: u16 = 0x0016;

// Worktree RPC opcodes (0x0020..=0x002F).
pub const CMD_WORKTREE_CREATE: u16 = 0x0020;
pub const CMD_WORKTREE_LIST: u16 = 0x0021;
pub const CMD_WORKTREE_STATUS: u16 = 0x0022;
pub const CMD_WORKTREE_UPDATE_CARD: u16 = 0x0023;
pub const CMD_WORKTREE_REMOVE: u16 = 0x0024;
pub const CMD_WORKTREE_DIFF: u16 = 0x0025;

// Orchestration RPC opcodes (0x0030..=0x003F).
pub const CMD_RUN_CREATE: u16 = 0x0030;
pub const CMD_RUN_LIST: u16 = 0x0031;
pub const CMD_TASK_CREATE: u16 = 0x0032;
pub const CMD_TASK_UPDATE: u16 = 0x0033;
pub const CMD_TASK_LIST: u16 = 0x0034;
pub const CMD_WORKER_START: u16 = 0x0035;
pub const CMD_WORKER_DONE: u16 = 0x0036;
pub const CMD_MAILBOX_SEND: u16 = 0x0037;
pub const CMD_MAILBOX_CHECK: u16 = 0x0038;
pub const CMD_GATE_CREATE: u16 = 0x0039;
pub const CMD_GATE_RESOLVE: u16 = 0x003A;
pub const CMD_GATE_LIST: u16 = 0x003B;
pub const CMD_RUN_UPDATE: u16 = 0x003C;

// Live PTY session RPC opcodes (0x0040..=0x004F).
pub const CMD_SESSION_SPAWN: u16 = 0x0040;
pub const CMD_SESSION_LIST: u16 = 0x0041;
pub const CMD_SESSION_WRITE: u16 = 0x0042;
pub const CMD_SESSION_READ: u16 = 0x0043;
pub const CMD_SESSION_RESIZE: u16 = 0x0044;
pub const CMD_SESSION_KILL: u16 = 0x0045;

// Approval and pairing RPC opcodes (0x0050..=0x005F).
pub const CMD_APPROVAL_LIST: u16 = 0x0050;
pub const CMD_APPROVAL_DECIDE: u16 = 0x0051;
pub const CMD_PAIR_CREATE: u16 = 0x0052;
pub const CMD_PAIR_LIST: u16 = 0x0053;
pub const CMD_PAIR_REVOKE: u16 = 0x0054;

// Out-of-process worker RPC opcodes (scoped in reserved `rpc_kind` ranges).
pub const CMD_MCP_STATUS: u16 = 0x0340;
pub const CMD_MCP_PROBE: u16 = 0x0341;
pub const CMD_MCP_GRANT: u16 = 0x0342;
pub const CMD_MCP_REVOKE: u16 = 0x0343;
pub const CMD_MCP_GRANTS_LIST: u16 = 0x0344;
pub const CMD_MCP_CALL: u16 = 0x0345;
pub const CMD_INDEX_STATUS: u16 = 0x0801;
pub const CMD_VERIFY_SELF_TEST: u16 = 0x0900;
pub const CMD_VERIFY_STATUS: u16 = 0x0901;
pub const CMD_RELAY_STATUS: u16 = 0x0D60;
pub const CMD_RELAY_PROBE: u16 = 0x0D61;

/// Structured error body returned on `FrameFlags::ERROR` responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RpcErrorPayload {
    pub code: String,
    pub message: String,
}

/// ORCA-parity worktree board status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorktreeCardState {
    Todo,
    InProgress,
    InReview,
    Completed,
}

impl WorktreeCardState {
    /// Returns the kebab-case string representation.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in-progress",
            Self::InReview => "in-review",
            Self::Completed => "completed",
        }
    }
}

/// Request to create an isolated Git worktree card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeCreateReq {
    pub slug: String,
    pub branch: Option<String>,
    pub base_ref: Option<String>,
    pub cow_seed: bool,
}

/// Persisted worktree metadata record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeRecord {
    pub id: String,
    pub slug: String,
    pub branch: String,
    pub path: String,
    pub base_ref: String,
    pub card_state: WorktreeCardState,
    pub created_ns: i64,
    pub updated_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeStatusReq {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeStatusResp {
    pub record: WorktreeRecord,
    pub exists: bool,
    pub dirty_files: u32,
    pub head_oid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeCardUpdateReq {
    pub id: String,
    pub card_state: WorktreeCardState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeRemoveReq {
    pub id: String,
    pub force: bool,
}

/// Request to read a bounded unified Git diff for one worktree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeDiffReq {
    pub id: String,
    #[serde(default)]
    pub cached: bool,
}

/// Bounded unified Git diff payload returned for one worktree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorktreeDiffResp {
    pub worktree_id: String,
    pub diff_utf8: String,
    pub truncated: bool,
}

/// Orchestration task lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OrchTaskStatus {
    Pending,
    Ready,
    Dispatched,
    Completed,
    Failed,
    Blocked,
}

impl OrchTaskStatus {
    /// Returns the kebab-case string representation.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Ready => "ready",
            Self::Dispatched => "dispatched",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Blocked => "blocked",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunCreateReq {
    pub name: String,
    pub worktree_id: Option<String>,
    pub max_depth: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunRecord {
    pub id: String,
    pub name: String,
    pub worktree_id: Option<String>,
    pub max_depth: u32,
    pub status: String,
    pub created_ns: i64,
}

/// Request to update a run lifecycle status (`active`, `stopped`, or `completed`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunUpdateReq {
    pub run_id: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskCreateReq {
    pub run_id: String,
    pub title: String,
    pub spec: String,
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskUpdateReq {
    pub task_id: String,
    pub status: OrchTaskStatus,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskListReq {
    pub run_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRecord {
    pub id: String,
    pub run_id: String,
    pub title: String,
    pub spec: String,
    pub depends_on: Vec<String>,
    pub status: OrchTaskStatus,
    pub note: Option<String>,
    pub created_ns: i64,
    pub updated_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerStartReq {
    pub run_id: String,
    pub task_id: String,
    pub worktree_id: Option<String>,
    pub agent: String,
    pub command: Vec<String>,
    pub parent_depth: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DispatchRecord {
    pub dispatch_id: String,
    pub run_id: String,
    pub task_id: String,
    pub worktree_id: Option<String>,
    pub session_id: Option<String>,
    pub agent: String,
    pub depth: u32,
    pub status: String,
    pub summary: Option<String>,
    pub created_ns: i64,
    pub settled_ns: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerDoneReq {
    pub task_id: String,
    pub dispatch_id: String,
    pub outcome: OrchTaskStatus,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MailboxSendReq {
    pub run_id: String,
    pub sender: String,
    pub recipient: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MailboxCheckReq {
    pub run_id: String,
    pub recipient: String,
    pub mark_read: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MailboxMessage {
    pub id: String,
    pub run_id: String,
    pub sender: String,
    pub recipient: String,
    pub body: String,
    pub read: bool,
    pub created_ns: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GateStatus {
    Open,
    Resolved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateCreateReq {
    pub run_id: String,
    pub task_id: Option<String>,
    pub question: String,
    pub options: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateResolveReq {
    pub gate_id: String,
    pub actor: String,
    pub decision: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateResolveResp {
    pub gate: GateRecord,
    pub conflict: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateListReq {
    pub run_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateRecord {
    pub id: String,
    pub run_id: String,
    pub task_id: Option<String>,
    pub question: String,
    pub options: Vec<String>,
    pub status: GateStatus,
    pub decision: Option<String>,
    pub resolved_by: Option<String>,
    pub note: Option<String>,
    pub created_ns: i64,
    pub resolved_ns: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionSpawnReq {
    pub worktree_id: Option<String>,
    pub cwd: Option<String>,
    pub program: Option<String>,
    pub args: Vec<String>,
    pub cols: Option<u16>,
    pub rows: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveSessionInfo {
    pub session_id: String,
    pub worktree_id: Option<String>,
    pub cwd: String,
    pub program: String,
    pub pid: u32,
    pub cols: u16,
    pub rows: u16,
    pub last_seq: u64,
    pub alive: bool,
    pub exit_code: Option<i32>,
    pub created_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionWriteReq {
    pub session_id: String,
    pub data_utf8: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionReadReq {
    pub session_id: String,
    pub after_seq: u64,
    pub max_bytes: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionReadResp {
    pub session_id: String,
    pub next_seq: u64,
    pub data_utf8: String,
    pub alive: bool,
    pub exit_code: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionResizeReq {
    pub session_id: String,
    pub cols: u16,
    pub rows: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionKillReq {
    pub session_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingApprovalRecord {
    pub id: String,
    pub session_id: Option<String>,
    pub title: String,
    pub scope: String,
    pub status: String,
    pub created_ns: i64,
    pub decided_ns: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalDecideReq {
    pub approval_id: String,
    pub allow: bool,
    pub actor: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairCreateReq {
    pub surface: String,
    pub ttl_secs: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedDeviceRecord {
    pub id: String,
    pub surface: String,
    pub ticket_code: String,
    pub revoked: bool,
    pub created_ns: i64,
    pub expires_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairRevokeReq {
    pub device_id: String,
}

/// Response returned by `CMD_INDEX_STATUS` (`0x0801`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexStatusResp {
    pub worker_found: bool,
    pub db_present: bool,
    pub chunks: u64,
    pub vecs: u64,
    pub status_line: String,
}

/// Response returned by `CMD_VERIFY_SELF_TEST` (`0x0900`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifySelfTestResp {
    pub ok: bool,
    pub worker_found: bool,
    pub summary: String,
    pub elapsed_ms: u64,
}

/// Response returned by `CMD_VERIFY_STATUS` (`0x0901`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyStatusResp {
    pub worker_found: bool,
    pub worker_version: Option<String>,
    pub cache_db_present: bool,
    pub advisory_db_present: bool,
}

/// Response returned by `CMD_RELAY_STATUS` (`0x0D60`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelayStatusResp {
    pub worker_found: bool,
    pub worker_version: Option<String>,
    pub egress_tier: EgressTier,
    pub relay_allowed: bool,
    pub paired_devices: u32,
}

/// Response returned by `CMD_RELAY_PROBE` (`0x0D61`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelayProbeResp {
    pub ok: bool,
    pub worker_found: bool,
    pub egress_tier: EgressTier,
    pub summary: String,
}

/// Optional filter request for `CMD_MCP_PROBE` (`0x0341`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpProbeReq {
    #[serde(default)]
    pub server_id: Option<String>,
}

/// Per-server MCP stdio diagnostic snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpServerStatusDto {
    pub server_id: String,
    pub pinned: bool,
    pub binary_present: bool,
    pub lifecycle: String,
    pub tool_count: u32,
    pub last_probe_ok: Option<bool>,
    pub last_elapsed_ms: Option<u64>,
    pub last_error: Option<String>,
    pub stderr_tail: Option<String>,
}

/// Scrubbed MCP tool metadata summary returned by `CMD_MCP_STATUS` and `CMD_MCP_PROBE`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpToolStubDto {
    pub server_id: String,
    pub name: String,
    pub description: String,
}

/// Response returned by `CMD_MCP_STATUS` (`0x0340`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpStatusResp {
    pub protocol_version: String,
    pub server_count: u32,
    pub healthy_count: u32,
    pub total_tools: u32,
    pub servers: Vec<McpServerStatusDto>,
    pub tools: Vec<McpToolStubDto>,
    pub last_diagnostic: Option<String>,
}

/// Response returned by `CMD_MCP_PROBE` (`0x0341`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpProbeResp {
    pub ok: bool,
    pub protocol_version: String,
    pub probed_count: u32,
    pub healthy_count: u32,
    pub total_tools: u32,
    pub elapsed_ms: u64,
    pub summary: String,
    pub servers: Vec<McpServerStatusDto>,
    pub tools: Vec<McpToolStubDto>,
}

/// Request payload for `CMD_MCP_GRANT` (`0x0342`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpGrantReq {
    pub session_id: String,
    pub server_id: String,
    pub tool_name: String,
    #[serde(default)]
    pub max_risk: Option<ActionRisk>,
    #[serde(default)]
    pub ttl_secs: Option<u64>,
}

/// Active per-session MCP tool grant summary returned by `CMD_MCP_GRANT` and `CMD_MCP_GRANTS_LIST`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpGrantDto {
    pub session_id: String,
    pub server_id: String,
    pub tool_name: String,
    pub schema_digest_hex: String,
    pub tool_fingerprint_hex: String,
    pub max_risk: ActionRisk,
    pub granted_ns: i64,
    pub expires_ns: i64,
}

/// Request payload for `CMD_MCP_REVOKE` (`0x0343`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpRevokeReq {
    pub session_id: String,
    #[serde(default)]
    pub server_id: Option<String>,
    #[serde(default)]
    pub tool_name: Option<String>,
}

/// Response returned by `CMD_MCP_REVOKE` (`0x0343`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpRevokeResp {
    pub revoked_count: u32,
    pub remaining_grants: u32,
}

/// Optional filter request for `CMD_MCP_GRANTS_LIST` (`0x0344`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpGrantsListReq {
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub server_id: Option<String>,
}

/// Response returned by `CMD_MCP_GRANTS_LIST` (`0x0344`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpGrantsListResp {
    pub grants: Vec<McpGrantDto>,
}

/// Request payload for `CMD_MCP_CALL` (`0x0345`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpCallReq {
    pub session_id: String,
    pub server_id: String,
    pub tool_name: String,
    #[serde(default)]
    pub arguments_json: Option<String>,
    #[serde(default)]
    pub agent_mode: Option<String>,
    #[serde(default)]
    pub action_risk: Option<ActionRisk>,
    #[serde(default)]
    pub tainted_by_untrusted_read: bool,
    #[serde(default)]
    pub action_consumes_tainted_input: bool,
    #[serde(default)]
    pub human_approved: bool,
    #[serde(default)]
    pub expected_schema_digest_hex: Option<String>,
}

/// Response returned by `CMD_MCP_CALL` (`0x0345`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpCallResp {
    pub ok: bool,
    pub server_id: String,
    pub tool_name: String,
    pub session_id: String,
    pub schema_digest_hex: String,
    pub tool_fingerprint_hex: String,
    pub trust_rank: TrustRank,
    pub policy_verdict: String,
    pub result_json: String,
    pub truncated: bool,
    pub redacted_secrets: u32,
    pub elapsed_ms: u64,
    pub error: Option<String>,
    pub stderr_tail: Option<String>,
}

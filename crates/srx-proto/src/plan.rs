//! Git-native `plan/` Markdown + Mermaid project management contracts.

use crate::{ContentDigest, DeclassificationReceipt, EgressTier, Sha256Digest};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Immutable UUIDv7 identifier for Git-native `plan/` items (distinct from execution `TaskId`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(transparent)]
pub struct PlanItemId(pub [u8; 16]);

/// Wire enums `PlanKind`, `PlanStatus`, and `PlanPriority` encode as `u8` via `serde_repr`.
/// `srx-kernel` maps lowercase TOML strings to these enums through an internal TOML DTO.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum PlanKind {
    Epic = 1,
    Task = 2,
    Bug = 3,
    Chore = 4,
}

/// Coarse durable status stored inside `plan/` item metadata.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum PlanStatus {
    Backlog = 0,
    Todo = 1,
    InProgress = 2,
    InReview = 3,
    Blocked = 4,
    Done = 5,
    Cancelled = 6,
}

/// Priority level stored inside `plan/` item metadata.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum PlanPriority {
    P0 = 0,
    P1 = 1,
    P2 = 2,
    P3 = 3,
}

/// Lightweight metadata summary kept in `srxd` RAM without task body bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanItemSummary {
    pub schema_version: u16,
    pub id: PlanItemId,
    pub key: String,
    pub kind: PlanKind,
    pub title: String,
    pub git_status: PlanStatus,
    pub priority: PlanPriority,
    pub epic: Option<String>,
    pub depends_on: Vec<String>,
    pub labels: Vec<String>,
    pub frontmatter_sha256: Sha256Digest,
    pub content_blake3: ContentDigest,
}

/// Dependency edge between two resolved `plan/` items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanEdge {
    pub from: PlanItemId,
    pub to: PlanItemId,
    pub cycle_conflict: bool,
}

/// Quarantine diagnostic for malformed files, unresolved edges, or dependency cycles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanDiagnostic {
    pub key_or_path: String,
    pub code: String,
    pub line: u32,
    pub col: u32,
    pub message: String,
}

/// Closed mutable scalar fields for `PlanOp::SetScalarField`.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(u8)]
pub enum PlanScalarField {
    Title = 1,
    Status = 2,
    Priority = 3,
    Epic = 4,
    Labels = 5,
}

/// Structured mutation or proposal emitted by CLI, UI, or read-only `Plan` agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum PlanOp {
    CreateTask {
        id: PlanItemId,
        key: String,
        kind: PlanKind,
        title: String,
        #[serde(default)]
        priority: Option<PlanPriority>,
        #[serde(default)]
        epic: Option<String>,
        #[serde(default)]
        depends_on: Vec<String>,
        #[serde(default)]
        labels: Vec<String>,
        #[serde(default)]
        body_cas: Option<ContentDigest>,
    },
    SetScalarField {
        id: PlanItemId,
        field: PlanScalarField,
        value_json: String,
    },
    AddDep {
        id: PlanItemId,
        blocker: PlanItemId,
    },
    RemoveDep {
        id: PlanItemId,
        blocker: PlanItemId,
    },
    PatchBody {
        id: PlanItemId,
        body_diff: String,
    },
}

/// Compare-and-swap plan mutation request guarded by full-file BLAKE3 digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanMutateRequest {
    pub expected_blake3: ContentDigest,
    pub op: PlanOp,
}

/// Diagnostic payload emitted when disk frontmatter or body drifts from an active lease.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanOverlayMismatch {
    pub plan_item_id: PlanItemId,
    pub expected_frontmatter_sha256: Sha256Digest,
    pub expected_content_blake3: ContentDigest,
    pub actual_content_blake3: ContentDigest,
}

/// Derived UI badge separating durable Git status from ephemeral runtime overlay state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectivePlanBadge {
    pub id: PlanItemId,
    pub git_status: PlanStatus,
    pub live_overlay_state: Option<String>,
    pub overlay_mismatch: bool,
}

/// One atomic proposal item inside [`PlanProposalBatch`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanProposalEntry {
    pub expected_blake3: Option<ContentDigest>,
    pub op: PlanOp,
}

/// Read-only planning proposal batch (`rpc_kind::PLAN_PROPOSE = 0x0133`, `CapFlags::PLAN_V1`).
/// Task prose stays in CAS referenced by `PlanOp::CreateTask::body_cas` to respect `INLINE_PAYLOAD_CAP`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanProposalBatch {
    pub entries: Vec<PlanProposalEntry>,
    pub tainted_sources: Vec<ContentDigest>,
    pub bundle_blake3: ContentDigest,
}

/// Request applying a validated [`PlanProposalBatch`] with optional declassification proof.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanProposalApplyRequest {
    pub batch: PlanProposalBatch,
    pub declassification: Option<DeclassificationReceipt>,
}

/// Conflict record returned when an entry fails validation or compare-and-swap digest checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanProposalConflict {
    pub entry_index: u32,
    pub key_or_path: String,
    pub code: String,
    pub message: String,
}

/// Result of attempting to apply a [`PlanProposalBatch`] under `.plan.lock`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum PlanProposalApplyResponse {
    Applied {
        applied_count: u32,
        bundle_blake3: ContentDigest,
    },
    Conflict {
        conflicts: Vec<PlanProposalConflict>,
    },
}

/// Live RPC request for `rpc_kind::PLAN_PROPOSE` (`0x0133`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanProposeRequest {
    pub topic: String,
    #[serde(default)]
    pub epic: Option<String>,
    #[serde(default)]
    pub budget_micro_usd: Option<u64>,
    #[serde(default)]
    pub max_rounds: Option<u32>,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub council: bool,
    #[serde(default)]
    pub batch: Option<PlanProposalBatch>,
}

/// Live RPC response for `rpc_kind::PLAN_PROPOSE` (`0x0133`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanProposeResponse {
    pub run_id: [u8; 16],
    pub dry_run: bool,
    pub availability_hold: bool,
    pub valid: bool,
    pub conflicts: Vec<PlanProposalConflict>,
    pub batch: PlanProposalBatch,
}

/// Live RPC request for offline workspace `/map` queries (`rpc_kind::INDEX_RANGE_START`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapRpcRequest {
    pub query: String,
    #[serde(default)]
    pub max_depth: u8,
}

/// One file node returned by offline `/map` over IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapRpcNode {
    pub file_path: String,
    pub kind: String,
    pub line: u32,
}

/// Live RPC response for offline workspace `/map` queries (`rpc_kind::INDEX_RANGE_START`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapRpcResponse {
    pub completeness: String,
    pub offline_capable: bool,
    pub total_scanned: u32,
    pub nodes: Vec<MapRpcNode>,
}

/// Out-of-process worker request handed from `srxd` to `srx-agent hyperplan --stdin-json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HyperplanWorkerRequest {
    pub topic: String,
    #[serde(default)]
    pub epic: Option<String>,
    pub egress_tier: EgressTier,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub council: bool,
    #[serde(default)]
    pub map_nodes: Vec<MapRpcNode>,
    #[serde(default)]
    pub existing_keys: Vec<String>,
}

/// Out-of-process worker response returned by `srx-agent hyperplan --stdin-json` to `srxd`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HyperplanWorkerResponse {
    pub batch: PlanProposalBatch,
    #[serde(default)]
    pub stage1_raw_cas_digests: Vec<ContentDigest>,
    #[serde(default)]
    pub stage1b_brief_cas_digests: Vec<ContentDigest>,
    pub verify_receipt_ext_jcs: String,
    pub availability_hold: bool,
    pub systemic_fault_increment: bool,
}

/// One task declaration inside a `/work` DAG dispatch manifest (`FF-135`, `CapFlags::SWARM_V1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkTaskSpec {
    pub key: String,
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub owned_globs: Vec<String>,
    pub verify_cmd: String,
}

/// Human-approved batch manifest for multi-task `/work` DAG fan-out (`FF-135`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkDispatchManifest {
    pub epic_key: String,
    pub tasks: Vec<WorkTaskSpec>,
    pub max_concurrency: u8,
    pub budget_micro_usd: u64,
}

/// Configuration for a unified persistent `/loop` run (`FF-135`, merging `FF-023` `/goal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoopConfigDto {
    pub verify_cmd: String,
    pub max_generations: u32,
    pub max_attempts_per_generation: u32,
    pub max_stalls: u32,
    pub task_usd_cap_micros: u64,
}

/// Bounded failure-digest handoff emitted when `/loop` advances to a fresh generation session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FailureDigestHandoff {
    pub task_key: String,
    pub generation: u32,
    pub attempt: u32,
    pub exit_code: i32,
    pub error_hash: [u8; 32],
    pub summary: String,
    #[serde(default)]
    pub failing_paths: Vec<String>,
}

/// Live RPC request for `rpc_kind::SWARM_WORK_DISPATCH` (`0x0138`, `FF-135`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkDispatchRequest {
    pub manifest: WorkDispatchManifest,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub preset: Option<String>,
}

/// Live RPC response for `rpc_kind::SWARM_WORK_DISPATCH` (`0x0138`, `FF-135`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkDispatchResponse {
    pub run_id: [u8; 16],
    pub valid: bool,
    pub dry_run: bool,
    pub concurrency_cap: u8,
    pub low_memory_warning: bool,
    #[serde(default)]
    pub waves: Vec<Vec<String>>,
    #[serde(default)]
    pub task_results: Vec<WorkTaskExecutionDto>,
    #[serde(default)]
    pub error: Option<String>,
}

/// Live RPC request for `rpc_kind::SWARM_LOOP_START` (`0x0139`, `FF-135`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoopStartRequest {
    pub task_key: String,
    pub config: LoopConfigDto,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub preset: Option<String>,
}

/// Live RPC response for `rpc_kind::SWARM_LOOP_START` (`0x0139`, `FF-135`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoopStartResponse {
    pub run_id: [u8; 16],
    pub session_id: [u8; 16],
    pub task_key: String,
    pub generation: u32,
    pub max_generations: u32,
    pub max_attempts_per_generation: u32,
    pub dry_run: bool,
    pub accepted: bool,
    #[serde(default)]
    pub converged: bool,
    #[serde(default)]
    pub ticks_executed: u32,
    #[serde(default)]
    pub final_exit_code: Option<i32>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub error: Option<String>,
}

/// Execution summary for one `/work` DAG task inside a wave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkTaskExecutionDto {
    pub task_key: String,
    pub wave_index: u32,
    pub passed: bool,
    pub exit_code: i32,
    pub duration_ms: u64,
    #[serde(default)]
    pub summary: String,
}

/// Out-of-process worker request handed from `srxd` to `srx-agent work-wave --stdin-json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkWaveWorkerRequest {
    pub run_id: [u8; 16],
    pub epic_key: String,
    pub wave_index: u32,
    pub task: WorkTaskSpec,
    pub workspace_root: String,
    #[serde(default)]
    pub dry_run: bool,
}

/// Out-of-process worker response returned by `srx-agent work-wave --stdin-json` to `srxd`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkWaveWorkerResponse {
    pub task_key: String,
    pub wave_index: u32,
    pub exit_code: i32,
    #[serde(default)]
    pub stdout_summary: String,
    #[serde(default)]
    pub stderr_summary: String,
    pub duration_ms: u64,
    pub passed: bool,
    #[serde(default)]
    pub error: Option<String>,
}

/// Out-of-process worker request handed from `srxd` to `srx-agent loop-tick --stdin-json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoopTickWorkerRequest {
    pub run_id: [u8; 16],
    pub session_id: [u8; 16],
    pub task_key: String,
    pub config: LoopConfigDto,
    pub workspace_root: String,
    #[serde(default)]
    pub dry_run: bool,
}

/// Out-of-process worker response returned by `srx-agent loop-tick --stdin-json` to `srxd`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoopTickWorkerResponse {
    pub task_key: String,
    pub final_generation: u32,
    pub final_attempt: u32,
    pub final_session_id: [u8; 16],
    pub status: String,
    pub exit_code: i32,
    pub converged: bool,
    pub ticks_executed: u32,
    pub spent_micro_usd: u64,
    #[serde(default)]
    pub handoff: Option<FailureDigestHandoff>,
    #[serde(default)]
    pub error: Option<String>,
}

/// Subscription filter for `rpc_kind::SWARM_EVENT_SUBSCRIBE` (`0x013A`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwarmEventSubscribeRequest {
    #[serde(default)]
    pub run_id: Option<[u8; 16]>,
    #[serde(default)]
    pub max_events: u32,
}

/// Push frame payload emitted on `rpc_kind::SWARM_EVENT_PUSH` (`0x013B`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwarmPushEvent {
    pub seq: u64,
    pub run_id: [u8; 16],
    pub kind: String,
    pub task_key: String,
    pub wave_index: u32,
    pub generation: u32,
    pub attempt: u32,
    pub status: String,
    #[serde(default)]
    pub exit_code: Option<i32>,
    #[serde(default)]
    pub summary: String,
    pub timestamp_ns: i64,
}

/// JSON-friendly summary of one `plan/tasks/*.md` item for `rpc_kind::PLAN_LIST` (`0x0130`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanListItem {
    pub key: String,
    pub kind: String,
    pub title: String,
    pub status: String,
    pub priority: String,
    #[serde(default)]
    pub epic: Option<String>,
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    pub content_blake3_hex: String,
}

/// Live RPC response for `rpc_kind::PLAN_LIST` (`0x0130`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanListResponse {
    pub items: Vec<PlanListItem>,
    pub diagnostics: Vec<PlanDiagnostic>,
}

/// Request payload for `rpc_kind::PLAN_GET` (`0x0131`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanGetRequest {
    pub key: String,
}

/// Live RPC response for `rpc_kind::PLAN_GET` (`0x0131`) with bounded Markdown body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanGetResponse {
    pub item: PlanListItem,
    pub body_markdown: String,
    #[serde(default)]
    pub truncated: bool,
}

/// Key-based mutation request for `rpc_kind::PLAN_MUTATE` (`0x0132`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum PlanMutationOp {
    CreateTask {
        key: String,
        title: String,
        #[serde(default)]
        kind: Option<String>,
        #[serde(default)]
        status: Option<String>,
        #[serde(default)]
        priority: Option<String>,
        #[serde(default)]
        epic: Option<String>,
        #[serde(default)]
        depends_on: Vec<String>,
        #[serde(default)]
        labels: Vec<String>,
    },
    SetStatus {
        key: String,
        status: String,
        #[serde(default)]
        expected_blake3_hex: Option<String>,
    },
    AddDep {
        key: String,
        blocker_key: String,
        #[serde(default)]
        expected_blake3_hex: Option<String>,
    },
    RemoveDep {
        key: String,
        blocker_key: String,
        #[serde(default)]
        expected_blake3_hex: Option<String>,
    },
    UpdateTask {
        key: String,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        priority: Option<String>,
        #[serde(default)]
        body_markdown: Option<String>,
        #[serde(default)]
        expected_blake3_hex: Option<String>,
    },
    DeleteTask {
        key: String,
        #[serde(default)]
        expected_blake3_hex: Option<String>,
    },
}

/// Live RPC response for `rpc_kind::PLAN_MUTATE` (`0x0132`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanMutationResponse {
    pub item: PlanListItem,
    pub diagnostics: Vec<PlanDiagnostic>,
    pub readme_synced: bool,
    #[serde(default)]
    pub deleted: bool,
}

//! Audit ledger, transactional outbox, database branch, and checkpoint contracts.

use crate::{
    ByteOffset, CampaignId, ChangeId, CheckpointId, KernelError, Oid, OutboxSeq, Sha256Digest,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditCategory {
    TaskLifecycle,
    LeaseEvent,
    CheckpointEvent,
    BreakerEvent,
    OracleReceipt,
    PolicyDecision,
    InboxEvent,
    WorkerHealth,
    OperatorOverride,
    ConfigDrift,
    Attestation,
    Tombstone,
    BlobTransfer,
    PluginEvent,
    OfflineTransfer,
    ProximityDtn,
    MeshEvent,
    ProtectedHumanSave,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuditOutboxEntry {
    pub outbox_seq: OutboxSeq,
    pub event_id: Uuid,
    pub category: AuditCategory,
    pub actor: String,
    pub payload_jcs: String,
    pub created_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuditEvent {
    pub seq: u64,
    pub event_id: Uuid,
    pub category: AuditCategory,
    pub actor: String,
    pub payload_jcs: String,
    pub prev_row_hash: Sha256Digest,
    pub row_hash: Sha256Digest,
    pub created_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DbBranchSnapshot {
    pub provider: String,
    pub branch_ref: String,
    pub base_digest: Sha256Digest,
    pub created_ns: i64,
}

pub trait AuditLedger: Send + Sync {
    fn append_idempotent(&self, entry: &AuditOutboxEntry) -> Result<AuditEvent, KernelError>;
    fn verify_chain(&self, from_seq: u64, to_seq: Option<u64>) -> Result<u64, KernelError>;
    fn head_hash(&self) -> Result<(u64, Sha256Digest), KernelError>;
}

pub trait OutboxRelay: Send + Sync {
    fn drain_batch(&self, limit: usize, now_ns: i64) -> Result<u64, KernelError>;
    fn pending_count(&self) -> Result<u64, KernelError>;
}

pub trait OracleBudgetStore: Send + Sync {
    fn reserve_probe(
        &self,
        campaign_id: CampaignId,
        suite_id: &str,
        now_ns: i64,
    ) -> Result<u64, KernelError>;
    fn record_receipt(
        &self,
        campaign_id: CampaignId,
        suite_id: &str,
        verdict_jcs: &str,
        now_ns: i64,
    ) -> Result<Uuid, KernelError>;
}

pub trait IndexCacheStamp: Send + Sync {
    fn verify_or_mark_rebuild(
        &self,
        expected_schema: u32,
        expected_vec_version: &str,
        expected_tokenizer: u32,
    ) -> Result<bool, KernelError>;
}

pub trait DbBranchProvider: Send + Sync {
    fn create_snapshot(&self, tag: &str) -> Result<DbBranchSnapshot, KernelError>;
    fn restore_snapshot(&self, snap: &DbBranchSnapshot) -> Result<(), KernelError>;
    fn delete_snapshot(&self, snap: &DbBranchSnapshot) -> Result<(), KernelError>;
    fn list_orphans(&self, active_refs: &[String]) -> Result<Vec<DbBranchSnapshot>, KernelError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckpointPhase {
    Preparing,
    Committed,
    RollingBack,
    Reverted,
    Degraded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectClass {
    Reversible,
    NonReversible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HolisticCheckpoint {
    pub checkpoint_id: CheckpointId,
    pub parent_checkpoint_id: Option<CheckpointId>,
    pub campaign_id: CampaignId,
    pub change_id: ChangeId,
    pub worktree_oid: Oid,
    pub session_log_offset: ByteOffset,
    pub sqlite_snapshot_id: String,
    pub db_branch: Option<DbBranchSnapshot>,
    pub effect_class: EffectClass,
    pub phase: CheckpointPhase,
    pub created_ns: i64,
    pub updated_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GcReport {
    pub removed_db_branches: u64,
    pub removed_sqlite_snapshots: u64,
    pub removed_shadow_trees: u64,
    pub removed_cas_blobs: u64,
    pub marked_degraded: u64,
    pub skipped_active: u64,
}

pub trait CheckpointCoordinator: Send + Sync {
    fn begin_checkpoint(
        &self,
        draft: &HolisticCheckpoint,
        now_ns: i64,
    ) -> Result<HolisticCheckpoint, KernelError>;
    fn commit_checkpoint(
        &self,
        id: CheckpointId,
        now_ns: i64,
    ) -> Result<HolisticCheckpoint, KernelError>;
    fn revert_to_checkpoint(
        &self,
        id: CheckpointId,
        actor: &str,
        now_ns: i64,
    ) -> Result<HolisticCheckpoint, KernelError>;
    fn mark_degraded(
        &self,
        id: CheckpointId,
        reason: &str,
        now_ns: i64,
    ) -> Result<HolisticCheckpoint, KernelError>;
    fn run_orphan_gc(&self, now_ns: i64) -> Result<GcReport, KernelError>;
}

/// Additive input record for appending a row into `srx-audit.db` `verify_receipts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwarmVerifyReceiptInput {
    pub envelope_id: Uuid,
    pub change_id: ChangeId,
    pub lane: String,
    pub bucket: String,
    pub evidence_tier: u8,
    pub assurance_rank: u8,
    pub disposition: u8,
    pub status_tag: String,
    pub verdict: String,
    pub attribution: String,
    pub read_only_ok: bool,
    pub pre_tree_sha384: crate::Sha384Digest,
    pub post_tree_sha384: crate::Sha384Digest,
    pub ext_jcs: String,
    pub created_ns: i64,
}

/// Additive input record for appending a row into `srx-audit.db` `compute_receipts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwarmComputeReceiptInput {
    pub receipt_id: Uuid,
    pub idempotency_key: crate::IdempotencyKey,
    pub leg_id: String,
    pub request_digest: Sha256Digest,
    pub change_id: ChangeId,
    pub class: String,
    pub target_id: String,
    pub target_kind: String,
    pub platform_os: String,
    pub platform_arch: String,
    pub input_digest: Sha256Digest,
    pub output_digest: Option<Sha256Digest>,
    pub exit_code: Option<i32>,
    pub availability_hold: bool,
    pub duration_ms: u64,
    pub llm_ms: u64,
    pub remote_compute_ms: u64,
    pub queue_ms: u64,
    pub human_wait_ms: u64,
    pub local_tool_ms: u64,
    pub cost_micro_usd: crate::MicroUsd,
    pub ext_jcs: String,
    pub created_ns: i64,
}

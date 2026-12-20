//! Host resource lease broker and proactive inbox contracts.

use crate::{IdempotencyKey, IncidentAlert, KernelError, Sha256Digest, TaskId, WorkerId};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ResourcePriority {
    Batch = 1,
    Foreground = 2,
    Interactive = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceClass {
    CpuRssBytes,
    GpuVramBytes,
    CodecSlots,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PressureLevel {
    Nominal,
    Elevated,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceRequest {
    pub holder_id: WorkerId,
    pub task_id: Option<TaskId>,
    pub priority: ResourcePriority,
    pub cpu_rss_bytes: u64,
    pub gpu_vram_bytes: u64,
    pub codec_slots: u32,
    pub ttl_ns: i64,
    pub parent_grant_id: Option<Uuid>,
    pub enqueued_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceGrant {
    pub grant_id: Uuid,
    pub holder_id: WorkerId,
    pub effective_priority: ResourcePriority,
    pub cpu_rss_bytes: u64,
    pub gpu_vram_bytes: u64,
    pub codec_slots: u32,
    pub parent_grant_id: Option<Uuid>,
    pub expires_ns: i64,
    pub soft_unload_sent_ns: Option<i64>,
}

pub trait ResourceLeaseBroker: Send + Sync {
    fn request_slot(
        &self,
        req: &ResourceRequest,
        now_ns: i64,
    ) -> Result<Option<ResourceGrant>, KernelError>;
    fn release_slot(&self, grant_id: Uuid, now_ns: i64) -> Result<(), KernelError>;
    fn update_pressure(
        &self,
        level: PressureLevel,
        now_ns: i64,
    ) -> Result<Vec<WorkerId>, KernelError>;
    fn reclaim_expired_donations(&self, now_ns: i64) -> Result<u64, KernelError>;
    fn promote_aged_batch(&self, now_ns: i64) -> Result<u64, KernelError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InboxSource {
    ScheduledBrief,
    Webhook,
    McpPush,
    VcsEvent,
    LocalTimer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InboxDisposition {
    Accepted,
    AwaitingApproval,
    Denied,
    Deduplicated,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InboxEvent {
    pub event_id: Uuid,
    pub idempotency_key: IdempotencyKey,
    pub source: InboxSource,
    pub sender_id: String,
    pub tainted_external: bool,
    pub payload_sha256: Sha256Digest,
    pub payload_ref: String,
    pub incident_alert: Option<IncidentAlert>,
    pub expires_ns: i64,
    pub received_ns: i64,
}

pub trait ProactiveInbox: Send + Sync {
    fn ingest(&self, event: &InboxEvent, now_ns: i64) -> Result<InboxDisposition, KernelError>;
    fn approve(
        &self,
        event_id: Uuid,
        operator_actor: &str,
        now_ns: i64,
    ) -> Result<TaskId, KernelError>;
    fn expire_stale(&self, now_ns: i64) -> Result<u64, KernelError>;
}

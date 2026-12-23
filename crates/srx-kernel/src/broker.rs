//! Host resource lease broker and proactive inbox contracts.

use crate::{IdempotencyKey, IncidentAlert, KernelError, Sha256Digest, TaskId, WorkerId};
use serde::{Deserialize, Serialize};
pub use srx_proto::{LeaseState, MemoryPressureSample, PressureLevel};
use uuid::Uuid;

const CRITICAL_AVAILABLE_BYTES: u64 = 1536 * 1024 * 1024;
const ELEVATED_AVAILABLE_BYTES: u64 = 3072 * 1024 * 1024;
const CRITICAL_PSI_BPS: u16 = 2500;
const ELEVATED_PSI_BPS: u16 = 500;

/// Classifies an OS memory-pressure sample into `Nominal`, `Elevated`, or `Critical`.
pub fn classify_pressure(sample: &MemoryPressureSample) -> PressureLevel {
    if sample.available_bytes < CRITICAL_AVAILABLE_BYTES
        || sample.psi_some_avg10_bps >= CRITICAL_PSI_BPS
    {
        PressureLevel::Critical
    } else if sample.available_bytes < ELEVATED_AVAILABLE_BYTES
        || sample.psi_some_avg10_bps >= ELEVATED_PSI_BPS
    {
        PressureLevel::Elevated
    } else {
        PressureLevel::Nominal
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ResourcePriority {
    BackgroundIo = 0,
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
    pub pid: Option<u32>,
    pub single_gpu_cap: bool,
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
    pub granted_ns: i64,
    pub pid: Option<u32>,
    pub state: LeaseState,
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
    fn list_active_grants(&self, now_ns: i64) -> Result<Vec<ResourceGrant>, KernelError>;
}

/// Deterministic lease holder ID for preemptible `UiEffects` (`Batch = 1`, `design/morph.md`).
pub const WORKER_ID_UI_EFFECTS: WorkerId =
    WorkerId(Uuid::from_bytes(srx_proto::WORKER_ID_UI_EFFECTS_BYTES));

/// Split UI lease class keeping core UX non-preemptible and effects strictly below `P-13` LLMs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UiLeaseClass {
    UiCore,
    UiEffects,
}

impl UiLeaseClass {
    /// Returns the broker priority for this UI lease class.
    pub const fn priority(self) -> ResourcePriority {
        match self {
            Self::UiCore => ResourcePriority::Interactive,
            Self::UiEffects => ResourcePriority::Batch,
        }
    }

    /// Returns whether this UI lease class permits `30 s` aging promotion.
    pub const fn allow_age_promotion(self) -> bool {
        match self {
            Self::UiCore | Self::UiEffects => false,
        }
    }
}

/// Constructs a preemptible `UiEffects` lease request (`Batch = 1`, `single_gpu_cap = false`).
pub fn ui_effects_request(
    cpu_rss_bytes: u64,
    gpu_vram_bytes: u64,
    ttl_ns: i64,
    now_ns: i64,
    pid: Option<u32>,
) -> ResourceRequest {
    ResourceRequest {
        holder_id: WORKER_ID_UI_EFFECTS,
        task_id: None,
        priority: UiLeaseClass::UiEffects.priority(),
        cpu_rss_bytes,
        gpu_vram_bytes,
        codec_slots: 0,
        ttl_ns,
        parent_grant_id: None,
        enqueued_ns: now_ns,
        pid,
        single_gpu_cap: false,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(available_mib: u64, psi_bps: u16) -> MemoryPressureSample {
        MemoryPressureSample {
            available_bytes: available_mib * 1024 * 1024,
            total_bytes: 16 * 1024 * 1024 * 1024,
            psi_some_avg10_bps: psi_bps,
            cgroup_current_bytes: None,
        }
    }

    #[test]
    fn pressure_threshold_classification() {
        assert_eq!(classify_pressure(&sample(3072, 0)), PressureLevel::Nominal);
        assert_eq!(
            classify_pressure(&sample(3072, 499)),
            PressureLevel::Nominal
        );
        assert_eq!(classify_pressure(&sample(3071, 0)), PressureLevel::Elevated);
        assert_eq!(
            classify_pressure(&sample(1536, 500)),
            PressureLevel::Elevated
        );
        assert_eq!(
            classify_pressure(&sample(1536, 2499)),
            PressureLevel::Elevated
        );
        assert_eq!(classify_pressure(&sample(1535, 0)), PressureLevel::Critical);
        assert_eq!(
            classify_pressure(&sample(8192, 2500)),
            PressureLevel::Critical
        );
    }
}

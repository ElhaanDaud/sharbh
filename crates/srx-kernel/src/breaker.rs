//! Five non-rewindable circuit breaker types and frozen defaults.

use crate::{CampaignId, Generation, KernelError, MicroUsd, TaskId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BreakerKind {
    AttemptCap,
    TaskUsdCap,
    CampaignUsdCap,
    SystemicFaultStreak,
    RollingCleanRate,
}

impl BreakerKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AttemptCap => "AttemptCap",
            Self::TaskUsdCap => "TaskUsdCap",
            Self::CampaignUsdCap => "CampaignUsdCap",
            Self::SystemicFaultStreak => "SystemicFaultStreak",
            Self::RollingCleanRate => "RollingCleanRate",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BreakerStatus {
    Closed,
    Open,
    HalfOpen,
}

impl BreakerStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Closed => "Closed",
            Self::Open => "Open",
            Self::HalfOpen => "HalfOpen",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BreakerConfig {
    pub attempt_cap: u32,
    pub task_usd_cap: MicroUsd,
    pub campaign_usd_cap: MicroUsd,
    pub systemic_fault_streak: u32,
    pub rolling_clean_rate_min: f64,
    pub rolling_window_n: u32,
    pub rolling_min_samples: u32,
}

impl Default for BreakerConfig {
    fn default() -> Self {
        Self {
            attempt_cap: 3,
            task_usd_cap: MicroUsd(5_000_000),
            campaign_usd_cap: MicroUsd(50_000_000),
            systemic_fault_streak: 3,
            rolling_clean_rate_min: 0.65,
            rolling_window_n: 20,
            rolling_min_samples: 8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BreakerState {
    pub scope_id: String,
    pub kind: BreakerKind,
    pub status: BreakerStatus,
    pub current_value: f64,
    pub threshold_value: f64,
    pub sample_count: u32,
    pub trip_reason: Option<String>,
    pub updated_ns: i64,
}

pub trait BreakerLedger: Send + Sync {
    fn check_dispatch_allowed(
        &self,
        campaign_id: CampaignId,
        task_id: TaskId,
    ) -> Result<(), KernelError>;
    fn record_attempt(
        &self,
        task_id: TaskId,
        generation: Generation,
        now_ns: i64,
    ) -> Result<BreakerState, KernelError>;
    fn record_spend(
        &self,
        campaign_id: CampaignId,
        task_id: TaskId,
        cost: MicroUsd,
        now_ns: i64,
    ) -> Result<Vec<BreakerState>, KernelError>;
    fn record_fault(
        &self,
        campaign_id: CampaignId,
        is_rate_limit: bool,
        reason: &str,
        now_ns: i64,
    ) -> Result<BreakerState, KernelError>;
    fn clear_fault_streak(&self, campaign_id: CampaignId, now_ns: i64) -> Result<(), KernelError>;
    fn record_task_outcome(
        &self,
        campaign_id: CampaignId,
        clean: bool,
        now_ns: i64,
    ) -> Result<BreakerState, KernelError>;
    fn operator_reset(
        &self,
        scope_id: &str,
        kind: BreakerKind,
        actor: &str,
        reason: &str,
        now_ns: i64,
    ) -> Result<BreakerState, KernelError>;
}

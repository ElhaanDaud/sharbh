//! Single-active lease records, worker crash quarantine helpers, and port leases.

use crate::{Generation, KernelError, LeaseId, NodeState, TaskId, WorkerId};
use serde::{Deserialize, Serialize};

/// Sliding window for worker crash quarantine (`60 s`).
pub const WORKER_CRASH_WINDOW_NS: i64 = 60_000_000_000;

/// Crash count inside [`WORKER_CRASH_WINDOW_NS`] that triggers quarantine.
pub const WORKER_QUARANTINE_THRESHOLD: usize = 5;

/// Exponential restart backoff steps (`200 ms`, `2 s`, `10 s`, `30 s` cap).
pub const BACKOFF_STEPS_NS: [i64; 4] = [200_000_000, 2_000_000_000, 10_000_000_000, 30_000_000_000];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeaseRecord {
    pub lease_id: LeaseId,
    pub task_id: TaskId,
    pub worker_id: WorkerId,
    pub generation: Generation,
    pub fencing_token: u64,
    pub acquired_ns: i64,
    pub expires_ns: i64,
    pub heartbeat_ns: i64,
    pub released_ns: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkerState {
    Idle,
    Active,
    Backoff,
    Quarantined,
    Evicted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerHealth {
    pub worker_id: WorkerId,
    pub role: String,
    pub state: WorkerState,
    pub crash_timestamps_ns: Vec<i64>,
    pub backoff_step: u8,
    pub next_eligible_ns: i64,
    pub quarantine_reason: Option<String>,
}

/// Applies one worker crash using the `5`-in-`60 s` sliding-window quarantine rule.
pub fn apply_worker_crash(health: &mut WorkerHealth, reason: &str, now_ns: i64) {
    let cutoff = now_ns.saturating_sub(WORKER_CRASH_WINDOW_NS);
    health.crash_timestamps_ns.retain(|&ts| ts >= cutoff);
    health.crash_timestamps_ns.push(now_ns);

    if health.crash_timestamps_ns.len() >= WORKER_QUARANTINE_THRESHOLD {
        health.state = WorkerState::Quarantined;
        health.quarantine_reason = Some(reason.to_owned());
        health.backoff_step = 3;
        health.next_eligible_ns = i64::MAX;
    } else {
        health.state = WorkerState::Backoff;
        let idx = (health.crash_timestamps_ns.len().saturating_sub(1)).min(3);
        health.backoff_step = idx as u8;
        health.next_eligible_ns = now_ns.saturating_add(BACKOFF_STEPS_NS[idx]);
    }
}

pub trait TaskLeaseStore: Send + Sync {
    fn claim_lease(
        &self,
        task_id: TaskId,
        worker_id: WorkerId,
        ttl_ns: i64,
        now_ns: i64,
    ) -> Result<LeaseRecord, KernelError>;
    fn renew_lease(
        &self,
        lease_id: LeaseId,
        fencing_token: u64,
        ttl_ns: i64,
        now_ns: i64,
    ) -> Result<LeaseRecord, KernelError>;
    fn release_lease(
        &self,
        lease_id: LeaseId,
        fencing_token: u64,
        outcome: NodeState,
        now_ns: i64,
    ) -> Result<(), KernelError>;
    fn reclaim_expired(&self, now_ns: i64) -> Result<u64, KernelError>;
    fn record_worker_crash(
        &self,
        worker_id: WorkerId,
        reason: &str,
        now_ns: i64,
    ) -> Result<WorkerHealth, KernelError>;
    fn clear_quarantine(
        &self,
        worker_id: WorkerId,
        operator_actor: &str,
        now_ns: i64,
    ) -> Result<(), KernelError>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortLease {
    pub lease_id: LeaseId,
    pub worktree_id: String,
    pub port: u16,
    pub env_var: String,
    pub allocated_ns: i64,
    pub released_ns: Option<i64>,
}

pub trait PortLeaseRegistry: Send + Sync {
    fn allocate_port(
        &self,
        worktree_id: &str,
        env_var: &str,
        now_ns: i64,
    ) -> Result<PortLease, KernelError>;
    fn release_port(&self, lease_id: LeaseId, now_ns: i64) -> Result<(), KernelError>;
    fn release_worktree(&self, worktree_id: &str, now_ns: i64) -> Result<u64, KernelError>;
    fn list_active(&self, worktree_id: &str) -> Result<Vec<PortLease>, KernelError>;
}

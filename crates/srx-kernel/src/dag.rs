//! Task DAG IR, transactional idempotency types, kernel error enum, and cycle detection.

use crate::{
    BreakerKind, CampaignId, CheckpointId, Generation, IdempotencyKey, LeaseId, ResourcePriority,
    Sha256Digest, TaskId, WorkerId,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum NodeKind {
    Plan,
    Edit,
    Build,
    Verify,
    OracleProbe,
    Review,
    RefineryMerge,
    Checkpoint,
    InboxTrigger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EdgeKind {
    DependsOn,
    BlocksMerge,
    ReworkOf,
    TriggeredBy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeState {
    Pending,
    Ready,
    Leased,
    Succeeded,
    Failed,
    Quarantined,
    Cancelled,
    Skipped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReworkPolicy {
    pub max_generations: u32,
    pub max_attempts_per_generation: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DagNode {
    pub task_id: TaskId,
    pub campaign_id: CampaignId,
    pub change_id: crate::ChangeId,
    pub kind: NodeKind,
    pub state: NodeState,
    pub generation: Generation,
    pub attempt: u32,
    pub rework_of: Option<TaskId>,
    pub rework_policy: ReworkPolicy,
    pub priority: ResourcePriority,
    pub payload_sha256: Sha256Digest,
    pub created_ns: i64,
    pub updated_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DagEdge {
    pub campaign_id: CampaignId,
    pub from_task: TaskId,
    pub to_task: TaskId,
    pub kind: EdgeKind,
    pub created_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskSubmission {
    pub idempotency_key: IdempotencyKey,
    pub request_sha256: Sha256Digest,
    pub ttl_ns: i64,
    pub node: DagNode,
    pub edges: Vec<DagEdge>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IdempotencyOutcome {
    Committed {
        task_id: TaskId,
        generation: Generation,
    },
    Replayed {
        task_id: TaskId,
        generation: Generation,
    },
    Conflict {
        existing_sha256: Sha256Digest,
    },
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum KernelError {
    #[error("idempotency conflict for key {0:?}")]
    IdempotencyConflict(IdempotencyKey),
    #[error("cycle detected in task dag for campaign {0:?}")]
    DagCycle(CampaignId),
    #[error("task {0:?} already holds an active lease")]
    LeaseHeld(TaskId),
    #[error("lease {0:?} expired or fenced")]
    LeaseFenced(LeaseId),
    #[error("worker {0:?} is quarantined until {1}")]
    WorkerQuarantined(WorkerId, i64),
    #[error("circuit breaker {0:?} is open")]
    BreakerOpen(BreakerKind),
    #[error("checkpoint {0:?} is not committed")]
    CheckpointNotCommitted(CheckpointId),
    #[error("policy denied action: {0}")]
    PolicyDenied(String),
    #[error("approval required: {0}")]
    ApprovalRequired(String),
    #[error("configuration cannot weaken security key: {0}")]
    ConfigWeakenDenied(String),
    #[error("plan validation error: {0}")]
    PlanInvalid(String),
    #[error("storage fault: {0}")]
    Storage(String),
}

/// Hard cap for `/loop` or `/goal` generations persisted on one `DagNode`.
pub const MAX_LOOP_GENERATIONS: u32 = 50;

/// Constructs a synthetic `NodeKind::Plan` node used for `/hyperplan` or `/loop` runs.
pub fn new_synthetic_plan_node(
    task_id: TaskId,
    campaign_id: CampaignId,
    change_id: crate::ChangeId,
    payload_sha256: Sha256Digest,
    max_attempts_per_generation: u32,
    now_ns: i64,
) -> DagNode {
    DagNode {
        task_id,
        campaign_id,
        change_id,
        kind: NodeKind::Plan,
        state: NodeState::Ready,
        generation: Generation(1),
        attempt: 0,
        rework_of: None,
        rework_policy: ReworkPolicy {
            max_generations: MAX_LOOP_GENERATIONS,
            max_attempts_per_generation,
        },
        priority: ResourcePriority::Interactive,
        payload_sha256,
        created_ns: now_ns,
        updated_ns: now_ns,
    }
}

/// Advances a `DagNode`'s iteration generation and resets its per-generation retry counter.
pub fn advance_loop_generation(node: &mut DagNode, now_ns: i64) -> Result<Generation, KernelError> {
    let cap = node.rework_policy.max_generations.min(MAX_LOOP_GENERATIONS);
    if node.generation.0 >= cap {
        return Err(KernelError::PlanInvalid(format!(
            "generation cap {cap} reached for task {:?}",
            node.task_id
        )));
    }
    node.generation = Generation(node.generation.0.saturating_add(1));
    node.attempt = 0;
    node.updated_ns = now_ns;
    Ok(node.generation)
}

/// Returns `true` when the directed graph formed by `nodes` and `edges` contains a cycle.
pub fn has_cycle(nodes: &[TaskId], edges: &[(TaskId, TaskId)]) -> bool {
    let mut all_nodes: BTreeSet<TaskId> = nodes.iter().copied().collect();
    for &(from, to) in edges {
        if from == to {
            return true;
        }
        all_nodes.insert(from);
        all_nodes.insert(to);
    }

    let mut indegree: BTreeMap<TaskId, usize> = all_nodes.iter().map(|&n| (n, 0)).collect();
    let mut adj: BTreeMap<TaskId, Vec<TaskId>> = BTreeMap::new();
    for &(from, to) in edges {
        adj.entry(from).or_default().push(to);
        if let Some(d) = indegree.get_mut(&to) {
            *d += 1;
        }
    }

    let mut queue: VecDeque<TaskId> = indegree
        .iter()
        .filter_map(|(&node, &deg)| if deg == 0 { Some(node) } else { None })
        .collect();
    let mut visited = 0usize;
    while let Some(cur) = queue.pop_front() {
        visited += 1;
        if let Some(nexts) = adj.get(&cur) {
            for &next in nexts {
                if let Some(deg) = indegree.get_mut(&next) {
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(next);
                    }
                }
            }
        }
    }
    visited != all_nodes.len()
}

pub trait DagStore: Send + Sync {
    fn submit_task(
        &self,
        sub: &TaskSubmission,
        now_ns: i64,
    ) -> Result<IdempotencyOutcome, KernelError>;
    fn get_node(&self, task_id: TaskId) -> Result<Option<DagNode>, KernelError>;
    fn transition_node(
        &self,
        task_id: TaskId,
        expected: NodeState,
        next: NodeState,
        lease_id: Option<LeaseId>,
        now_ns: i64,
    ) -> Result<DagNode, KernelError>;
    fn spawn_rework(
        &self,
        original_task: TaskId,
        new_node: &DagNode,
        idempotency_key: &IdempotencyKey,
        request_sha256: Sha256Digest,
        now_ns: i64,
    ) -> Result<IdempotencyOutcome, KernelError>;
    fn list_ready(
        &self,
        campaign_id: CampaignId,
        limit: usize,
    ) -> Result<Vec<DagNode>, KernelError>;
}

pub trait WorkflowRunner: Send + Sync {
    fn enqueue_campaign(
        &self,
        campaign_id: CampaignId,
        nodes: &[DagNode],
        edges: &[DagEdge],
        now_ns: i64,
    ) -> Result<(), KernelError>;
    fn cancel_campaign(
        &self,
        campaign_id: CampaignId,
        actor: &str,
        now_ns: i64,
    ) -> Result<(), KernelError>;
}

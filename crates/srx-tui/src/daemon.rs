//! Optional non-blocking `srxd` live-state sync bridge for `srx-tui`.

use crate::app::TuiApp;
use srx_kit::{SlashDispatchEnvelope, SwarmSlashCommand};
#[cfg(unix)]
use srx_proto::{
    CMD_APPROVAL_LIST, CMD_SESSION_LIST, CMD_WORKTREE_LIST, LiveSessionInfo, LocalRpcClient,
    PendingApprovalRecord, SocketPlane, WorktreeRecord, rpc_kind,
};
use srx_proto::{
    MapRpcRequest, MapRpcResponse, PlanProposalApplyRequest, PlanProposalApplyResponse,
    PlanProposalBatch, PlanProposeRequest, PlanProposeResponse,
};
use std::path::{Path, PathBuf};

/// Polls a live `srxd` daemon's `client.sock` and projects worktrees, sessions, and approvals.
#[derive(Debug, Clone)]
pub struct DaemonBridge {
    state_dir: PathBuf,
    last_pending_approvals: Option<usize>,
}

impl DaemonBridge {
    /// Creates a bridge bound to `state_dir`.
    pub fn new(state_dir: PathBuf) -> Self {
        Self {
            state_dir,
            last_pending_approvals: None,
        }
    }

    /// Returns the daemon state directory path.
    pub fn state_dir(&self) -> &Path {
        &self.state_dir
    }

    /// Pulls live worktree, session, and approval state into `app` if `srxd` is reachable.
    #[cfg(unix)]
    pub fn sync_into(&mut self, app: &mut TuiApp) -> bool {
        let sock = self.state_dir.join("client.sock");
        let Ok(mut client) = LocalRpcClient::connect(&sock, SocketPlane::Client) else {
            return false;
        };

        let mut lines = Vec::new();
        if let Ok(bytes) = client.call_raw(CMD_WORKTREE_LIST, Vec::new())
            && let Ok(worktrees) = serde_json::from_slice::<Vec<WorktreeRecord>>(&bytes)
        {
            for wt in worktrees {
                lines.push(format!("wt:{} [{}]", wt.slug, wt.card_state.as_str()));
            }
        }
        if let Ok(bytes) = client.call_raw(CMD_SESSION_LIST, Vec::new())
            && let Ok(sessions) = serde_json::from_slice::<Vec<LiveSessionInfo>>(&bytes)
        {
            for s in sessions {
                let state = if s.alive { "alive" } else { "exited" };
                lines.push(format!("pty:{} ({state})", s.program));
            }
        }
        if !lines.is_empty() {
            app.sessions = lines;
        }
        if let Ok(bytes) = client.call_raw(CMD_APPROVAL_LIST, Vec::new())
            && let Ok(approvals) = serde_json::from_slice::<Vec<PendingApprovalRecord>>(&bytes)
        {
            let pending = approvals.iter().filter(|a| a.status == "pending").count();
            if self.last_pending_approvals != Some(pending) {
                self.last_pending_approvals = Some(pending);
                if pending > 0 {
                    app.chat_lines
                        .push(format!("[srxd] {pending} pending approval(s)"));
                }
            }
        }
        true
    }

    #[cfg(not(unix))]
    pub fn sync_into(&mut self, _app: &mut TuiApp) -> bool {
        false
    }

    /// Sends `rpc_kind::PLAN_PROPOSE` (`0x0133`) to `srxd`'s `client.sock`.
    #[cfg(unix)]
    pub fn propose_plan(&self, req: &PlanProposeRequest) -> Result<PlanProposeResponse, String> {
        self.call_json(rpc_kind::PLAN_PROPOSE, req)
    }

    #[cfg(not(unix))]
    pub fn propose_plan(&self, _req: &PlanProposeRequest) -> Result<PlanProposeResponse, String> {
        Err("live UDS TUI client requires Unix".to_owned())
    }

    /// Sends `rpc_kind::PLAN_PROPOSE_APPLY` (`0x0137`) to `srxd`'s `client.sock`.
    #[cfg(unix)]
    pub fn apply_plan_proposal(
        &self,
        req: &PlanProposalApplyRequest,
    ) -> Result<PlanProposalApplyResponse, String> {
        self.call_json(rpc_kind::PLAN_PROPOSE_APPLY, req)
    }

    #[cfg(not(unix))]
    pub fn apply_plan_proposal(
        &self,
        _req: &PlanProposalApplyRequest,
    ) -> Result<PlanProposalApplyResponse, String> {
        Err("live UDS TUI client requires Unix".to_owned())
    }

    /// Sends offline `/map` query (`rpc_kind::INDEX_RANGE_START`) to `srxd`'s `client.sock`.
    #[cfg(unix)]
    pub fn query_map(&self, req: &MapRpcRequest) -> Result<MapRpcResponse, String> {
        self.call_json(rpc_kind::INDEX_RANGE_START, req)
    }

    #[cfg(not(unix))]
    pub fn query_map(&self, _req: &MapRpcRequest) -> Result<MapRpcResponse, String> {
        Err("live UDS TUI client requires Unix".to_owned())
    }

    /// Executes a parsed swarm slash envelope against `srxd` and updates `app`.
    pub fn dispatch_swarm_into(
        &self,
        app: &mut TuiApp,
        env: &SlashDispatchEnvelope,
    ) -> Result<String, String> {
        match env.command {
            SwarmSlashCommand::Map | SwarmSlashCommand::Scout => {
                let resp = self.query_map(&MapRpcRequest {
                    query: env.args.topic.clone(),
                    max_depth: 4,
                })?;
                let summary = format!(
                    "[srxd] map completeness={} offline={} scanned={} nodes={}",
                    resp.completeness,
                    resp.offline_capable,
                    resp.total_scanned,
                    resp.nodes.len()
                );
                app.chat_lines.push(summary.clone());
                for node in &resp.nodes {
                    app.dag_lines.push(node.file_path.clone());
                }
                Ok(summary)
            }
            SwarmSlashCommand::Hyperplan | SwarmSlashCommand::Brainstorm => {
                let resp = self.propose_plan(&PlanProposeRequest {
                    topic: env.args.topic.clone(),
                    epic: env.args.epic.clone(),
                    budget_micro_usd: env.args.budget_micro_usd,
                    max_rounds: env.args.max_rounds,
                    dry_run: env.args.dry_run,
                    batch: None,
                })?;
                app.open_proposal_review(resp.batch.clone(), env.expanded_from_alias.clone());
                let summary = format!(
                    "[srxd] proposal valid={} availability_hold={} entries={}",
                    resp.valid,
                    resp.availability_hold,
                    resp.batch.entries.len()
                );
                app.chat_lines.push(summary.clone());
                Ok(summary)
            }
            SwarmSlashCommand::PlanReview => {
                let Some(review) = &app.proposal_review else {
                    return Err("no active proposal review".to_owned());
                };
                Ok(review.render_diff_summary())
            }
            SwarmSlashCommand::Work => {
                let summary = format!(
                    "[srxd] work queued epic={} preset={} dry_run={}",
                    env.args.epic.as_deref().unwrap_or("none"),
                    env.args.preset.as_deref().unwrap_or("default"),
                    env.args.dry_run
                );
                app.chat_lines.push(summary.clone());
                Ok(summary)
            }
            SwarmSlashCommand::Loop => {
                let summary = format!(
                    "[srxd] loop queued verify={} preset={} dry_run={}",
                    env.args.verify_cmd.as_deref().unwrap_or("none"),
                    env.args.preset.as_deref().unwrap_or("default"),
                    env.args.dry_run
                );
                app.chat_lines.push(summary.clone());
                Ok(summary)
            }
        }
    }

    /// Validates and applies the active `PlanProposalReviewModel` against `srxd`.
    pub fn apply_active_proposal(
        &self,
        app: &mut TuiApp,
        refreshed_batch: Option<PlanProposalBatch>,
    ) -> Result<PlanProposalApplyResponse, String> {
        let apply_req = {
            let Some(review) = app.proposal_review.as_ref() else {
                return Err("no active proposal review".to_owned());
            };
            review
                .build_apply_request(refreshed_batch)
                .map_err(|e| e.to_string())?
        };
        let resp = self.apply_plan_proposal(&apply_req)?;
        if let PlanProposalApplyResponse::Applied { applied_count, .. } = &resp {
            app.discard_proposal_review();
            app.chat_lines
                .push(format!("[srxd] applied {applied_count} plan item(s)"));
        }
        Ok(resp)
    }

    #[cfg(unix)]
    fn call_json<Req: serde::Serialize, Resp: serde::de::DeserializeOwned>(
        &self,
        kind: u16,
        req: &Req,
    ) -> Result<Resp, String> {
        let sock = self.state_dir.join("client.sock");
        let mut client = LocalRpcClient::connect(&sock, SocketPlane::Client)
            .map_err(|e| format!("cannot connect to srxd at {}: {e}", sock.display()))?;
        let body = serde_json::to_vec(req).map_err(|e| e.to_string())?;
        let raw = client.call_raw(kind, body).map_err(|e| e.to_string())?;
        serde_json::from_slice(&raw).map_err(|e| format!("invalid srxd response JSON: {e}"))
    }
}

//! Optional non-blocking `srxd` live-state sync bridge for `srx-tui`.

use crate::app::TuiApp;
#[cfg(unix)]
use srx_proto::{
    CMD_APPROVAL_LIST, CMD_SESSION_LIST, CMD_WORKTREE_LIST, LiveSessionInfo, LocalRpcClient,
    PendingApprovalRecord, SocketPlane, WorktreeRecord,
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
}

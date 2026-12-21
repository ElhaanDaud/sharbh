//! Optional non-blocking `srxd` live-state sync bridge for `srx-ui`.

use crate::shell::DesktopShell;
#[cfg(unix)]
use srx_proto::{
    CMD_APPROVAL_LIST, CMD_SESSION_LIST, CMD_WORKTREE_LIST, LocalRpcClient, PendingApprovalRecord,
    SocketPlane,
};
use srx_proto::{LiveSessionInfo, WorktreeRecord};
use std::path::{Path, PathBuf};

/// Read-only snapshot of live `srxd` state projected into [`DesktopShell`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DaemonSnapshot {
    pub connected: bool,
    pub worktrees: Vec<WorktreeRecord>,
    pub sessions: Vec<LiveSessionInfo>,
    pub pending_approvals: usize,
}

/// Polls a local `srxd` daemon's `client.sock` for worktrees, sessions, and approvals.
#[derive(Debug, Clone)]
pub struct UiDaemonBridge {
    state_dir: PathBuf,
}

impl UiDaemonBridge {
    /// Creates a daemon bridge bound to `state_dir`.
    pub fn new(state_dir: PathBuf) -> Self {
        Self { state_dir }
    }

    /// Returns the daemon state directory path.
    pub fn state_dir(&self) -> &Path {
        &self.state_dir
    }

    /// Queries `srxd` over local IPC and returns an offline snapshot when unreachable.
    #[cfg(unix)]
    pub fn poll(&self) -> DaemonSnapshot {
        let sock = self.state_dir.join("client.sock");
        let Ok(mut client) = LocalRpcClient::connect(&sock, SocketPlane::Client) else {
            return DaemonSnapshot::default();
        };

        let mut snapshot = DaemonSnapshot {
            connected: true,
            ..DaemonSnapshot::default()
        };
        if let Ok(bytes) = client.call_raw(CMD_WORKTREE_LIST, Vec::new())
            && let Ok(worktrees) = serde_json::from_slice::<Vec<WorktreeRecord>>(&bytes)
        {
            snapshot.worktrees = worktrees;
        }
        if let Ok(bytes) = client.call_raw(CMD_SESSION_LIST, Vec::new())
            && let Ok(sessions) = serde_json::from_slice::<Vec<LiveSessionInfo>>(&bytes)
        {
            snapshot.sessions = sessions;
        }
        if let Ok(bytes) = client.call_raw(CMD_APPROVAL_LIST, Vec::new())
            && let Ok(approvals) = serde_json::from_slice::<Vec<PendingApprovalRecord>>(&bytes)
        {
            snapshot.pending_approvals = approvals.iter().filter(|a| a.status == "pending").count();
        }
        snapshot
    }

    /// Returns an offline snapshot on non-Unix platforms.
    #[cfg(not(unix))]
    pub fn poll(&self) -> DaemonSnapshot {
        DaemonSnapshot::default()
    }

    /// Updates `shell.daemon_snapshot` and returns whether `srxd` was reachable.
    pub fn sync_into(&self, shell: &mut DesktopShell) -> bool {
        shell.daemon_snapshot = self.poll();
        shell.daemon_snapshot.connected
    }
}

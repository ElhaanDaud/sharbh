//! Zero-dependency synchronous `srxd` local Unix IPC bridge for `srx-web`.
//!
//! Avoids `tokio`, `srxd`, and `rusqlite` dependencies so `srx-web` remains `wasm32`-clean.

use crate::error::WebError;
use serde::Serialize;
use srx_proto::{
    ApprovalDecideReq, PendingApprovalRecord, RunRecord, RunUpdateReq, WorktreeRecord,
};
use std::path::Path;

/// Maximum records returned per daemon snapshot list (`worktrees`, `runs`, `approvals`).
pub const MAX_DAEMON_ITEMS: usize = 128;
const MAX_ID_BYTES: usize = 128;
const MAX_NOTE_BYTES: usize = 512;

fn validate_identifier(val: &str, label: &str) -> Result<(), WebError> {
    if val.trim().is_empty() || val.len() > MAX_ID_BYTES || val.chars().any(char::is_control) {
        return Err(WebError::BadRequest(format!(
            "Invalid {label}: must be 1..={MAX_ID_BYTES} bytes with no control characters."
        )));
    }
    Ok(())
}

fn validate_approval_req(req: &ApprovalDecideReq) -> Result<(), WebError> {
    validate_identifier(&req.approval_id, "approval_id")?;
    validate_identifier(&req.actor, "actor")?;
    if let Some(note) = req.note.as_deref()
        && (note.len() > MAX_NOTE_BYTES || note.chars().any(char::is_control))
    {
        return Err(WebError::BadRequest(format!(
            "Invalid note: must be <= {MAX_NOTE_BYTES} bytes with no control characters."
        )));
    }
    Ok(())
}

fn validate_run_req(req: &RunUpdateReq) -> Result<(), WebError> {
    validate_identifier(&req.run_id, "run_id")?;
    if !matches!(req.status.as_str(), "active" | "stopped" | "completed") {
        return Err(WebError::BadRequest(format!(
            "Invalid run status '{}'. Expected active, stopped, or completed.",
            req.status
        )));
    }
    Ok(())
}

/// Live control-plane snapshot fetched from `srxd` over `client.sock`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct DaemonSnapshot {
    pub connected: bool,
    pub status_message: String,
    pub worktrees: Vec<WorktreeRecord>,
    pub runs: Vec<RunRecord>,
    pub approvals: Vec<PendingApprovalRecord>,
}

#[cfg(unix)]
mod unix {
    use super::{DaemonSnapshot, MAX_DAEMON_ITEMS};
    use crate::error::WebError;
    use serde::de::DeserializeOwned;
    use srx_policy::{LinearSecretMatcher, SecretMatcher};
    use srx_proto::{
        ApprovalDecideReq, CMD_APPROVAL_DECIDE, CMD_APPROVAL_LIST, CMD_PING, CMD_RUN_LIST,
        CMD_RUN_UPDATE, CMD_WORKTREE_LIST, LocalRpcClient, PendingApprovalRecord, RunRecord,
        RunUpdateReq, SocketPlane, WorktreeRecord,
    };
    use std::os::unix::fs::FileTypeExt;
    use std::path::{Component, Path};

    fn connect(state_dir: &Path) -> Result<LocalRpcClient, WebError> {
        if state_dir.to_string_lossy().chars().any(char::is_control)
            || state_dir
                .components()
                .any(|c| matches!(c, Component::ParentDir))
        {
            return Err(WebError::Forbidden(
                "Daemon state directory path is invalid.".to_owned(),
            ));
        }
        let dir_meta = std::fs::symlink_metadata(state_dir).map_err(|_| {
            WebError::Forbidden("Daemon state directory is unavailable.".to_owned())
        })?;
        if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
            return Err(WebError::Forbidden(
                "Daemon state directory must be a non-symlink directory.".to_owned(),
            ));
        }
        let sock = state_dir.join("client.sock");
        if let Ok(sock_meta) = std::fs::symlink_metadata(&sock)
            && (sock_meta.file_type().is_symlink() || !sock_meta.file_type().is_socket())
        {
            return Err(WebError::Forbidden(
                "Daemon client.sock must be a real Unix socket.".to_owned(),
            ));
        }
        LocalRpcClient::connect(&sock, SocketPlane::Client)
            .map_err(|e| WebError::BadRequest(format!("srxd unavailable: {e}")))
    }

    fn call_json<T: DeserializeOwned>(
        client: &mut LocalRpcClient,
        cmd: u16,
        body: &[u8],
    ) -> Result<T, WebError> {
        let raw = client
            .call_raw(cmd, body.to_vec())
            .map_err(|e| WebError::BadRequest(format!("srxd RPC error ({cmd:#06x}): {e}")))?;
        serde_json::from_slice(&raw)
            .map_err(|e| WebError::BadRequest(format!("srxd JSON decode error ({cmd:#06x}): {e}")))
    }

    pub fn query_snapshot(state_dir: Option<&Path>) -> DaemonSnapshot {
        let Some(dir) = state_dir else {
            return DaemonSnapshot {
                connected: false,
                status_message: "Standalone mode (pass --state-dir to bridge live srxd)".to_owned(),
                ..DaemonSnapshot::default()
            };
        };
        let mut client = match connect(dir) {
            Ok(c) => c,
            Err(e) => {
                return DaemonSnapshot {
                    connected: false,
                    status_message: e.to_string(),
                    ..DaemonSnapshot::default()
                };
            }
        };
        if let Err(e) = client.call_raw(CMD_PING, Vec::new()) {
            return DaemonSnapshot {
                connected: false,
                status_message: format!("srxd ping failed: {e}"),
                ..DaemonSnapshot::default()
            };
        }
        let matcher = LinearSecretMatcher::new();
        let mut worktrees: Vec<WorktreeRecord> =
            call_json(&mut client, CMD_WORKTREE_LIST, b"{}").unwrap_or_default();
        worktrees.truncate(MAX_DAEMON_ITEMS);
        for wt in &mut worktrees {
            wt.slug = matcher.redact(&wt.slug).0;
            wt.branch = matcher.redact(&wt.branch).0;
        }
        let mut runs: Vec<RunRecord> =
            call_json(&mut client, CMD_RUN_LIST, b"{}").unwrap_or_default();
        runs.truncate(MAX_DAEMON_ITEMS);
        for run in &mut runs {
            run.name = matcher.redact(&run.name).0;
        }
        let mut approvals: Vec<PendingApprovalRecord> =
            call_json(&mut client, CMD_APPROVAL_LIST, b"{}").unwrap_or_default();
        approvals.truncate(MAX_DAEMON_ITEMS);
        for ap in &mut approvals {
            ap.title = matcher.redact(&ap.title).0;
            ap.scope = matcher.redact(&ap.scope).0;
        }
        DaemonSnapshot {
            connected: true,
            status_message: "Connected to srxd (client.sock)".to_owned(),
            worktrees,
            runs,
            approvals,
        }
    }

    pub fn decide_approval(
        state_dir: &Path,
        req: &ApprovalDecideReq,
    ) -> Result<PendingApprovalRecord, WebError> {
        let mut client = connect(state_dir)?;
        let body = serde_json::to_vec(req)
            .map_err(|e| WebError::BadRequest(format!("Invalid approval payload: {e}")))?;
        call_json(&mut client, CMD_APPROVAL_DECIDE, &body)
    }

    pub fn update_run(state_dir: &Path, req: &RunUpdateReq) -> Result<RunRecord, WebError> {
        if !matches!(req.status.as_str(), "active" | "stopped" | "completed") {
            return Err(WebError::BadRequest(format!(
                "Invalid run status '{}'. Expected active, stopped, or completed.",
                req.status
            )));
        }
        let mut client = connect(state_dir)?;
        let body = serde_json::to_vec(req)
            .map_err(|e| WebError::BadRequest(format!("Invalid run update payload: {e}")))?;
        call_json(&mut client, CMD_RUN_UPDATE, &body)
    }
}

/// Fetches a live control-plane snapshot from `srxd`, degrading gracefully when standalone/offline.
pub fn query_daemon_snapshot(state_dir: Option<&Path>) -> DaemonSnapshot {
    #[cfg(unix)]
    {
        unix::query_snapshot(state_dir)
    }
    #[cfg(not(unix))]
    {
        let _ = state_dir;
        DaemonSnapshot {
            connected: false,
            status_message: "Local Unix IPC unavailable on this target.".to_owned(),
            ..DaemonSnapshot::default()
        }
    }
}

/// Submits an Operator approval decision (`CMD_APPROVAL_DECIDE`) to `srxd`.
pub fn decide_daemon_approval(
    state_dir: &Path,
    req: &ApprovalDecideReq,
) -> Result<PendingApprovalRecord, WebError> {
    validate_approval_req(req)?;
    #[cfg(unix)]
    {
        unix::decide_approval(state_dir, req)
    }
    #[cfg(not(unix))]
    {
        let _ = (state_dir, req);
        Err(WebError::Forbidden(
            "Local Unix IPC unavailable on this target.".to_owned(),
        ))
    }
}

/// Updates an orchestration run lifecycle status (`CMD_RUN_UPDATE`) on `srxd`.
pub fn update_daemon_run(state_dir: &Path, req: &RunUpdateReq) -> Result<RunRecord, WebError> {
    validate_run_req(req)?;
    #[cfg(unix)]
    {
        unix::update_run(state_dir, req)
    }
    #[cfg(not(unix))]
    {
        let _ = (state_dir, req);
        Err(WebError::Forbidden(
            "Local Unix IPC unavailable on this target.".to_owned(),
        ))
    }
}

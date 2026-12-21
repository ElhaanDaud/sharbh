//! Zero-dependency synchronous `srxd` local Unix IPC bridge for `srx-web`.
//!
//! Avoids `tokio`, `srxd`, and `rusqlite` dependencies so `srx-web` remains `wasm32`-clean.

use crate::error::WebError;
use serde::Serialize;
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::{
    ApprovalDecideReq, IndexStatusResp, LiveSessionInfo, PendingApprovalRecord, RelayProbeResp,
    RelayStatusResp, RunRecord, RunUpdateReq, SessionKillReq, SessionReadReq, SessionReadResp,
    SessionSpawnReq, SessionWriteReq, VerifySelfTestResp, VerifyStatusResp, WorktreeDiffReq,
    WorktreeDiffResp, WorktreeRecord,
};
use std::path::Path;

/// Maximum records returned per daemon snapshot list (`worktrees`, `runs`, `approvals`, `sessions`).
pub const MAX_DAEMON_ITEMS: usize = 128;
/// Maximum UTF-8 payload accepted by a single PTY write RPC (`4096` bytes).
pub const MAX_PTY_WRITE_BYTES: usize = 4096;
const MAX_ID_BYTES: usize = 128;
const MAX_NOTE_BYTES: usize = 512;
const MAX_PROGRAM_BYTES: usize = 256;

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

fn validate_spawn_req(req: &SessionSpawnReq) -> Result<(), WebError> {
    if let Some(wt) = req.worktree_id.as_deref() {
        validate_identifier(wt, "worktree_id")?;
    }
    if let Some(prog) = req.program.as_deref()
        && (prog.len() > MAX_PROGRAM_BYTES || prog.chars().any(char::is_control))
    {
        return Err(WebError::BadRequest(format!(
            "Invalid program: must be <= {MAX_PROGRAM_BYTES} bytes with no control characters."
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
    pub sessions: Vec<LiveSessionInfo>,
    pub index_status: Option<IndexStatusResp>,
    pub verify_status: Option<VerifyStatusResp>,
    pub relay_status: Option<RelayStatusResp>,
}

/// Strips ANSI CSI/OSC escape sequences and unsafe control chars, then redacts secrets.
pub fn sanitize_terminal_output(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    // CSI sequence: ESC [ <0x20..=0x3F>* <0x40..=0x7E>
                    let _ = chars.next();
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    // OSC sequence: ESC ] ... (BEL or ESC \)
                    let _ = chars.next();
                    while let Some(next) = chars.next() {
                        if next == '\x07' {
                            break;
                        }
                        if next == '\x1b' && chars.peek() == Some(&'\\') {
                            let _ = chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    let _ = chars.next();
                }
                None => {}
            }
            continue;
        }
        if ch == '\n' || ch == '\t' || !ch.is_control() {
            cleaned.push(ch);
        }
    }
    let matcher = LinearSecretMatcher::new();
    let (redacted, _) = matcher.redact(&cleaned);
    redacted
}

#[cfg(unix)]
mod unix {
    use super::{DaemonSnapshot, MAX_DAEMON_ITEMS, MAX_PTY_WRITE_BYTES};
    use crate::error::WebError;
    use serde::de::DeserializeOwned;
    use srx_policy::{LinearSecretMatcher, SecretMatcher};
    use srx_proto::{
        ApprovalDecideReq, CMD_APPROVAL_DECIDE, CMD_APPROVAL_LIST, CMD_INDEX_STATUS, CMD_PING,
        CMD_RELAY_PROBE, CMD_RELAY_STATUS, CMD_RUN_LIST, CMD_RUN_UPDATE, CMD_SESSION_KILL,
        CMD_SESSION_LIST, CMD_SESSION_READ, CMD_SESSION_SPAWN, CMD_SESSION_WRITE,
        CMD_VERIFY_SELF_TEST, CMD_VERIFY_STATUS, CMD_WORKTREE_DIFF, CMD_WORKTREE_LIST,
        IndexStatusResp, LiveSessionInfo, LocalRpcClient, PendingApprovalRecord, RelayProbeResp,
        RelayStatusResp, RunRecord, RunUpdateReq, SessionKillReq, SessionReadReq, SessionReadResp,
        SessionSpawnReq, SessionWriteReq, SocketPlane, VerifySelfTestResp, VerifyStatusResp,
        WorktreeDiffReq, WorktreeDiffResp, WorktreeRecord,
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
        let mut sessions: Vec<LiveSessionInfo> =
            call_json(&mut client, CMD_SESSION_LIST, b"{}").unwrap_or_default();
        sessions.truncate(MAX_DAEMON_ITEMS);
        for sess in &mut sessions {
            sess.program = matcher.redact(&sess.program).0;
            sess.cwd = matcher.redact(&sess.cwd).0;
        }
        let mut index_status: Option<IndexStatusResp> =
            call_json(&mut client, CMD_INDEX_STATUS, &[]).ok();
        if let Some(ref mut idx) = index_status {
            idx.status_line = matcher.redact(&idx.status_line).0;
        }
        let mut verify_status: Option<VerifyStatusResp> =
            call_json(&mut client, CMD_VERIFY_STATUS, &[]).ok();
        if let Some(ref mut vst) = verify_status
            && let Some(ref ver) = vst.worker_version
        {
            vst.worker_version = Some(matcher.redact(ver).0);
        }
        let mut relay_status: Option<RelayStatusResp> =
            call_json(&mut client, CMD_RELAY_STATUS, &[]).ok();
        if let Some(ref mut rst) = relay_status
            && let Some(ref ver) = rst.worker_version
        {
            rst.worker_version = Some(matcher.redact(ver).0);
        }
        DaemonSnapshot {
            connected: true,
            status_message: "Connected to srxd (client.sock)".to_owned(),
            worktrees,
            runs,
            approvals,
            sessions,
            index_status,
            verify_status,
            relay_status,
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

    pub fn spawn_session(
        state_dir: &Path,
        req: &SessionSpawnReq,
    ) -> Result<LiveSessionInfo, WebError> {
        let mut client = connect(state_dir)?;
        let body = serde_json::to_vec(req)
            .map_err(|e| WebError::BadRequest(format!("Invalid session spawn payload: {e}")))?;
        call_json(&mut client, CMD_SESSION_SPAWN, &body)
    }

    pub fn read_session(
        state_dir: &Path,
        req: &SessionReadReq,
    ) -> Result<SessionReadResp, WebError> {
        let mut client = connect(state_dir)?;
        let body = serde_json::to_vec(req)
            .map_err(|e| WebError::BadRequest(format!("Invalid session read payload: {e}")))?;
        call_json(&mut client, CMD_SESSION_READ, &body)
    }

    pub fn write_session(state_dir: &Path, req: &SessionWriteReq) -> Result<(), WebError> {
        if req.data_utf8.len() > MAX_PTY_WRITE_BYTES {
            return Err(WebError::BadRequest(format!(
                "PTY write payload exceeds {MAX_PTY_WRITE_BYTES} bytes."
            )));
        }
        let mut client = connect(state_dir)?;
        let body = serde_json::to_vec(req)
            .map_err(|e| WebError::BadRequest(format!("Invalid session write payload: {e}")))?;
        client
            .call_raw(CMD_SESSION_WRITE, body)
            .map_err(|e| WebError::BadRequest(format!("srxd RPC error (0x0042): {e}")))?;
        Ok(())
    }

    pub fn kill_session(state_dir: &Path, req: &SessionKillReq) -> Result<(), WebError> {
        let mut client = connect(state_dir)?;
        let body = serde_json::to_vec(req)
            .map_err(|e| WebError::BadRequest(format!("Invalid session kill payload: {e}")))?;
        client
            .call_raw(CMD_SESSION_KILL, body)
            .map_err(|e| WebError::BadRequest(format!("srxd RPC error (0x0045): {e}")))?;
        Ok(())
    }

    pub fn fetch_worktree_diff(
        state_dir: &Path,
        req: &WorktreeDiffReq,
    ) -> Result<WorktreeDiffResp, WebError> {
        let mut client = connect(state_dir)?;
        let body = serde_json::to_vec(req)
            .map_err(|e| WebError::BadRequest(format!("Invalid worktree diff payload: {e}")))?;
        let mut resp: WorktreeDiffResp = call_json(&mut client, CMD_WORKTREE_DIFF, &body)?;
        resp.diff_utf8 = LinearSecretMatcher::new().redact(&resp.diff_utf8).0;
        Ok(resp)
    }

    pub fn run_verify_self_test(state_dir: &Path) -> Result<VerifySelfTestResp, WebError> {
        let mut client = connect(state_dir)?;
        let mut resp: VerifySelfTestResp = call_json(&mut client, CMD_VERIFY_SELF_TEST, &[])?;
        resp.summary = LinearSecretMatcher::new().redact(&resp.summary).0;
        Ok(resp)
    }

    pub fn run_relay_probe(state_dir: &Path) -> Result<RelayProbeResp, WebError> {
        let mut client = connect(state_dir)?;
        let mut resp: RelayProbeResp = call_json(&mut client, CMD_RELAY_PROBE, &[])?;
        resp.summary = LinearSecretMatcher::new().redact(&resp.summary).0;
        Ok(resp)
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

/// Spawns a live PTY session (`CMD_SESSION_SPAWN`) on `srxd`.
pub fn spawn_daemon_session(
    state_dir: &Path,
    req: &SessionSpawnReq,
) -> Result<LiveSessionInfo, WebError> {
    validate_spawn_req(req)?;
    #[cfg(unix)]
    {
        unix::spawn_session(state_dir, req)
    }
    #[cfg(not(unix))]
    {
        let _ = (state_dir, req);
        Err(WebError::Forbidden(
            "Local Unix IPC unavailable on this target.".to_owned(),
        ))
    }
}

/// Reads bounded output from a live PTY session (`CMD_SESSION_READ`) on `srxd`.
pub fn read_daemon_session(
    state_dir: &Path,
    req: &SessionReadReq,
) -> Result<SessionReadResp, WebError> {
    validate_identifier(&req.session_id, "session_id")?;
    #[cfg(unix)]
    {
        unix::read_session(state_dir, req)
    }
    #[cfg(not(unix))]
    {
        let _ = (state_dir, req);
        Err(WebError::Forbidden(
            "Local Unix IPC unavailable on this target.".to_owned(),
        ))
    }
}

/// Writes bounded UTF-8 input (`<= MAX_PTY_WRITE_BYTES`) to a live PTY session (`CMD_SESSION_WRITE`).
pub fn write_daemon_session(state_dir: &Path, req: &SessionWriteReq) -> Result<(), WebError> {
    validate_identifier(&req.session_id, "session_id")?;
    #[cfg(unix)]
    {
        unix::write_session(state_dir, req)
    }
    #[cfg(not(unix))]
    {
        let _ = (state_dir, req);
        Err(WebError::Forbidden(
            "Local Unix IPC unavailable on this target.".to_owned(),
        ))
    }
}

/// Terminates a live PTY session (`CMD_SESSION_KILL`) on `srxd`.
pub fn kill_daemon_session(state_dir: &Path, req: &SessionKillReq) -> Result<(), WebError> {
    validate_identifier(&req.session_id, "session_id")?;
    #[cfg(unix)]
    {
        unix::kill_session(state_dir, req)
    }
    #[cfg(not(unix))]
    {
        let _ = (state_dir, req);
        Err(WebError::Forbidden(
            "Local Unix IPC unavailable on this target.".to_owned(),
        ))
    }
}

/// Fetches a bounded unified Git diff (`CMD_WORKTREE_DIFF`) for a worktree from `srxd`.
pub fn fetch_daemon_worktree_diff(
    state_dir: &Path,
    req: &WorktreeDiffReq,
) -> Result<WorktreeDiffResp, WebError> {
    validate_identifier(&req.id, "worktree_id")?;
    #[cfg(unix)]
    {
        unix::fetch_worktree_diff(state_dir, req)
    }
    #[cfg(not(unix))]
    {
        let _ = (state_dir, req);
        Err(WebError::Forbidden(
            "Local Unix IPC unavailable on this target.".to_owned(),
        ))
    }
}

/// Runs the out-of-process `srx-verify` self-test (`CMD_VERIFY_SELF_TEST`) on `srxd`.
pub fn run_daemon_verify_self_test(state_dir: &Path) -> Result<VerifySelfTestResp, WebError> {
    #[cfg(unix)]
    {
        unix::run_verify_self_test(state_dir)
    }
    #[cfg(not(unix))]
    {
        let _ = state_dir;
        Err(WebError::Forbidden(
            "Local Unix IPC unavailable on this target.".to_owned(),
        ))
    }
}

/// Runs the out-of-process `srx-relay` probe (`CMD_RELAY_PROBE`) on `srxd`.
pub fn run_daemon_relay_probe(state_dir: &Path) -> Result<RelayProbeResp, WebError> {
    #[cfg(unix)]
    {
        unix::run_relay_probe(state_dir)
    }
    #[cfg(not(unix))]
    {
        let _ = state_dir;
        Err(WebError::Forbidden(
            "Local Unix IPC unavailable on this target.".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::sanitize_terminal_output;

    #[test]
    fn sanitize_strips_ansi_and_redacts_secrets() {
        let raw = "\x1b[32mOK\x1b[0m\t\x1b]0;title\x07\x1b[2Jtoken=sk-1234567890abcdefghijklmnop\x08\r\nnext";
        let out = sanitize_terminal_output(raw);
        assert!(out.contains("OK\t"), "unexpected output: {out:?}");
        assert!(out.contains("\nnext"), "unexpected output: {out:?}");
        assert!(!out.contains('\x1b'));
        assert!(!out.contains('\x07'));
        assert!(!out.contains('\x08'));
        assert!(!out.contains("title"));
        assert!(!out.contains("sk-1234567890abcdefghijklmnop"));
    }
}

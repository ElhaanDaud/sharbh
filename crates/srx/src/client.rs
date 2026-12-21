//! Live Unix-socket RPC client helpers and automatic `srxd` startup for `srx`.

use serde::Serialize;
use serde::de::DeserializeOwned;
#[cfg(unix)]
use srx_proto::{CMD_PING, ErrorPayload, LocalRpcClient, ProtoError, SocketPlane};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Structured RPC error preserving `ErrorPayload.code` for CLI exit-code mapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RpcClientError {
    pub code: Option<String>,
    pub message: String,
}

impl fmt::Display for RpcClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.code {
            Some(c) => write!(f, "{c}: {}", self.message),
            None => write!(f, "{}", self.message),
        }
    }
}

#[cfg(unix)]
fn parse_proto_error(err: ProtoError) -> RpcClientError {
    if let ProtoError::Io(ref raw) = err
        && let Ok(payload) = serde_json::from_str::<ErrorPayload>(raw)
    {
        return RpcClientError {
            code: Some(payload.code),
            message: payload.message,
        };
    }
    RpcClientError {
        code: None,
        message: err.to_string(),
    }
}

/// Sends a typed JSON RPC request and preserves structured [`ErrorPayload`] codes.
#[cfg(unix)]
pub fn rpc_call_structured<Req: Serialize, Resp: DeserializeOwned>(
    state_dir: &Path,
    plane: SocketPlane,
    kind: u16,
    req: &Req,
) -> Result<Resp, RpcClientError> {
    let sock = match plane {
        SocketPlane::Admin => state_dir.join("admin.sock"),
        _ => state_dir.join("client.sock"),
    };
    let mut client = LocalRpcClient::connect(&sock, plane).map_err(|e| RpcClientError {
        code: None,
        message: format!(
            "cannot connect to srxd at {} ({e}); run `srx daemon start`",
            sock.display()
        ),
    })?;
    let body = serde_json::to_vec(req).map_err(|e| RpcClientError {
        code: Some("bad_request".to_owned()),
        message: e.to_string(),
    })?;
    let resp_bytes = client.call_raw(kind, body).map_err(parse_proto_error)?;
    serde_json::from_slice(&resp_bytes).map_err(|e| RpcClientError {
        code: None,
        message: format!("invalid srxd response JSON: {e}"),
    })
}

/// Sends an empty-body RPC request and preserves structured [`ErrorPayload`] codes.
#[cfg(unix)]
pub fn rpc_call_empty_structured<Resp: DeserializeOwned>(
    state_dir: &Path,
    plane: SocketPlane,
    kind: u16,
) -> Result<Resp, RpcClientError> {
    let sock = match plane {
        SocketPlane::Admin => state_dir.join("admin.sock"),
        _ => state_dir.join("client.sock"),
    };
    let mut client = LocalRpcClient::connect(&sock, plane).map_err(|e| RpcClientError {
        code: None,
        message: format!(
            "cannot connect to srxd at {} ({e}); run `srx daemon start`",
            sock.display()
        ),
    })?;
    let resp_bytes = client
        .call_raw(kind, Vec::new())
        .map_err(parse_proto_error)?;
    serde_json::from_slice(&resp_bytes).map_err(|e| RpcClientError {
        code: None,
        message: format!("invalid srxd response JSON: {e}"),
    })
}

#[cfg(not(unix))]
pub fn rpc_call_structured<Req: Serialize, Resp: DeserializeOwned>(
    _state_dir: &Path,
    _plane: srx_proto::SocketPlane,
    _kind: u16,
    _req: &Req,
) -> Result<Resp, RpcClientError> {
    Err(RpcClientError {
        code: None,
        message: "live Windows Named Pipe client lands in Phase 1B".to_owned(),
    })
}

#[cfg(not(unix))]
pub fn rpc_call_empty_structured<Resp: DeserializeOwned>(
    _state_dir: &Path,
    _plane: srx_proto::SocketPlane,
    _kind: u16,
) -> Result<Resp, RpcClientError> {
    Err(RpcClientError {
        code: None,
        message: "live Windows Named Pipe client lands in Phase 1B".to_owned(),
    })
}

/// Sends a typed JSON RPC request to `srxd`'s `client.sock` or `admin.sock`.
#[cfg(unix)]
pub fn rpc_call<Req: Serialize, Resp: DeserializeOwned>(
    state_dir: &Path,
    plane: SocketPlane,
    kind: u16,
    req: &Req,
) -> Result<Resp, String> {
    let sock = match plane {
        SocketPlane::Admin => state_dir.join("admin.sock"),
        _ => state_dir.join("client.sock"),
    };
    let mut client = LocalRpcClient::connect(&sock, plane).map_err(|e| {
        format!(
            "cannot connect to srxd at {} ({e}); run `srx daemon start`",
            sock.display()
        )
    })?;
    let body = serde_json::to_vec(req).map_err(|e| e.to_string())?;
    let resp_bytes = client.call_raw(kind, body).map_err(|e| e.to_string())?;
    serde_json::from_slice(&resp_bytes).map_err(|e| format!("invalid srxd response JSON: {e}"))
}

/// Sends an empty-body RPC request and returns the raw JSON bytes.
#[cfg(unix)]
pub fn rpc_call_empty<Resp: DeserializeOwned>(
    state_dir: &Path,
    plane: SocketPlane,
    kind: u16,
) -> Result<Resp, String> {
    let sock = match plane {
        SocketPlane::Admin => state_dir.join("admin.sock"),
        _ => state_dir.join("client.sock"),
    };
    let mut client = LocalRpcClient::connect(&sock, plane).map_err(|e| {
        format!(
            "cannot connect to srxd at {} ({e}); run `srx daemon start`",
            sock.display()
        )
    })?;
    let resp_bytes = client
        .call_raw(kind, Vec::new())
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&resp_bytes).map_err(|e| format!("invalid srxd response JSON: {e}"))
}

#[cfg(not(unix))]
pub fn rpc_call<Req: Serialize, Resp: DeserializeOwned>(
    _state_dir: &Path,
    _plane: srx_proto::SocketPlane,
    _kind: u16,
    _req: &Req,
) -> Result<Resp, String> {
    Err("live Windows Named Pipe client lands in Phase 1B".to_owned())
}

#[cfg(not(unix))]
pub fn rpc_call_empty<Resp: DeserializeOwned>(
    _state_dir: &Path,
    _plane: srx_proto::SocketPlane,
    _kind: u16,
) -> Result<Resp, String> {
    Err("live Windows Named Pipe client lands in Phase 1B".to_owned())
}

/// Starts `srxd` in the background if `client.sock` is not already reachable.
pub fn ensure_daemon_running(state_dir: &Path, workspace_root: &Path) -> Result<PathBuf, String> {
    let sock = state_dir.join("client.sock");
    #[cfg(unix)]
    if sock.exists()
        && LocalRpcClient::connect(&sock, SocketPlane::Client)
            .and_then(|mut c| c.call_raw(CMD_PING, Vec::new()))
            .is_ok()
    {
        return Ok(sock);
    }

    let srxd_bin = find_srxd_binary();
    std::fs::create_dir_all(state_dir).map_err(|e| e.to_string())?;
    let _child = Command::new(&srxd_bin)
        .arg("--state-dir")
        .arg(state_dir)
        .arg("--workspace")
        .arg(workspace_root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("failed to spawn {}: {e}", srxd_bin.display()))?;

    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        #[cfg(unix)]
        if sock.exists()
            && LocalRpcClient::connect(&sock, SocketPlane::Client)
                .and_then(|mut c| c.call_raw(CMD_PING, Vec::new()))
                .is_ok()
        {
            return Ok(sock);
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    Err(format!(
        "srxd did not become ready at {} within 3 s",
        sock.display()
    ))
}

fn find_srxd_binary() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let sibling = dir.join(if cfg!(windows) { "srxd.exe" } else { "srxd" });
        if sibling.is_file() {
            return sibling;
        }
    }
    PathBuf::from(if cfg!(windows) { "srxd.exe" } else { "srxd" })
}

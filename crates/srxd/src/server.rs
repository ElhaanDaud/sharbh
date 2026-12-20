//! Async Unix domain socket IPC server serving `client.sock` and `admin.sock` (`0o600`).

use crate::{DaemonError, DaemonRuntime};
use srx_proto::{
    ClientHello, FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, RpcEnvelope, RpcErrorPayload,
    SocketPlane, StreamSeqTracker, read_wire_frame, write_wire_frame,
};
use std::path::Path;
use std::sync::Arc;
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::Notify;

/// Serves both `client.sock` and `admin.sock` until `CMD_SHUTDOWN` or `shutdown_notify`.
#[cfg(unix)]
pub async fn serve_daemon(
    runtime: Arc<DaemonRuntime>,
    shutdown_notify: Arc<Notify>,
) -> Result<(), DaemonError> {
    let client_listener = bind_private_socket(&runtime.client_sock)?;
    let admin_listener = bind_private_socket(&runtime.admin_sock)?;

    loop {
        tokio::select! {
            _ = shutdown_notify.notified() => break,
            res = client_listener.accept() => {
                if let Ok((stream, _)) = res {
                    spawn_conn(stream, SocketPlane::Client, Arc::clone(&runtime), Arc::clone(&shutdown_notify));
                }
            }
            res = admin_listener.accept() => {
                if let Ok((stream, _)) = res {
                    spawn_conn(stream, SocketPlane::Admin, Arc::clone(&runtime), Arc::clone(&shutdown_notify));
                }
            }
        }
    }

    runtime.pty_mgr.kill_all();
    let _ = runtime.drain_outbox();
    let _ = std::fs::remove_file(&runtime.client_sock);
    let _ = std::fs::remove_file(&runtime.admin_sock);
    Ok(())
}

#[cfg(unix)]
fn bind_private_socket(path: &Path) -> Result<UnixListener, DaemonError> {
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
    let listener = UnixListener::bind(path)
        .map_err(|e| DaemonError::Io(format!("bind {}: {e}", path.display())))?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .map_err(|e| DaemonError::Io(format!("chmod {}: {e}", path.display())))?;
    Ok(listener)
}

#[cfg(unix)]
fn spawn_conn(
    stream: UnixStream,
    plane: SocketPlane,
    runtime: Arc<DaemonRuntime>,
    shutdown_notify: Arc<Notify>,
) {
    let Ok(std_stream) = stream.into_std() else {
        return;
    };
    let _ = std_stream.set_nonblocking(false);
    std::thread::spawn(move || {
        if let Err(err) = handle_connection(std_stream, plane, runtime, shutdown_notify) {
            let _ = err;
        }
    });
}

#[cfg(unix)]
fn handle_connection(
    mut stream: std::os::unix::net::UnixStream,
    plane: SocketPlane,
    runtime: Arc<DaemonRuntime>,
    shutdown_notify: Arc<Notify>,
) -> Result<(), DaemonError> {
    let mut recv_seq = StreamSeqTracker::new();
    let (_hdr, hello_env) = read_wire_frame(&mut stream, true, &mut recv_seq)
        .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
    if hello_env.kind != KIND_CLIENT_HELLO {
        return Err(DaemonError::BadRequest("expected ClientHello".to_owned()));
    }
    let hello: ClientHello = postcard::from_bytes(&hello_env.body_bytes)
        .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
    let (server_hello, _ready_hint) = DaemonRuntime::handshake(&hello)?;

    let server_hello_bytes =
        postcard::to_allocvec(&server_hello).map_err(|e| DaemonError::Io(e.to_string()))?;
    let sh_env = RpcEnvelope {
        proto_version: server_hello.negotiated,
        kind: KIND_SERVER_HELLO,
        body_bytes: server_hello_bytes,
        ext_bytes: Vec::new(),
    };
    write_wire_frame(&mut stream, plane, FrameFlags::empty(), 0, &sh_env, true)
        .map_err(|e| DaemonError::Io(e.to_string()))?;

    // Receive Ready frame (seq = 1).
    let (_ready_hdr, _ready_env) = read_wire_frame(&mut stream, true, &mut recv_seq)
        .map_err(|e| DaemonError::BadRequest(e.to_string()))?;

    let mut send_seq = 1u64;
    while let Ok((_hdr, env)) = read_wire_frame(&mut stream, false, &mut recv_seq) {
        let (flags, body, should_stop) = match runtime.handle_rpc(plane, &env) {
            Ok((bytes, stop)) => (FrameFlags::RESPONSE, bytes, stop),
            Err(err) => {
                let payload = RpcErrorPayload {
                    code: "rpc_error".to_owned(),
                    message: err.to_string(),
                };
                let bytes =
                    serde_json::to_vec(&payload).unwrap_or_else(|_| err.to_string().into_bytes());
                (FrameFlags::RESPONSE | FrameFlags::ERROR, bytes, false)
            }
        };
        let resp_env = RpcEnvelope {
            proto_version: server_hello.negotiated,
            kind: env.kind,
            body_bytes: body,
            ext_bytes: Vec::new(),
        };
        if write_wire_frame(&mut stream, plane, flags, send_seq, &resp_env, false).is_err() {
            break;
        }
        send_seq = send_seq.saturating_add(1);
        if should_stop {
            shutdown_notify.notify_waiters();
            break;
        }
    }
    Ok(())
}

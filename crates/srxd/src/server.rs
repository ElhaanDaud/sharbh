//! Async Unix domain socket IPC server serving `client.sock` and `admin.sock` (`0o600`).

#[cfg(unix)]
use crate::{DaemonError, DaemonRuntime};
#[cfg(unix)]
use srx_proto::{
    ClientHello, FrameFlags, KIND_CLIENT_HELLO, KIND_READY, KIND_SERVER_HELLO, LocalIpcTransport,
    PeerEvidence, Ready, RpcEnvelope, RpcErrorPayload, SocketPlane, StreamSeqTracker,
    UnixUdsTransport, read_wire_frame, write_wire_frame,
};
#[cfg(unix)]
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
#[cfg(unix)]
use tokio::net::{UnixListener, UnixStream};
#[cfg(unix)]
use tokio::sync::Notify;

/// Maximum concurrent client and admin IPC connections accepted by `srxd`.
pub const MAX_CONCURRENT_CONNS: usize = 64;
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

struct ConnSlotGuard(Arc<AtomicUsize>);

impl Drop for ConnSlotGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

fn try_acquire_conn_slot(counter: &Arc<AtomicUsize>) -> Option<ConnSlotGuard> {
    let mut cur = counter.load(Ordering::Relaxed);
    loop {
        if cur >= MAX_CONCURRENT_CONNS {
            return None;
        }
        match counter.compare_exchange_weak(cur, cur + 1, Ordering::AcqRel, Ordering::Relaxed) {
            Ok(_) => return Some(ConnSlotGuard(Arc::clone(counter))),
            Err(next) => cur = next,
        }
    }
}

/// Serves both `client.sock` and `admin.sock` until `CMD_SHUTDOWN` or `shutdown_notify`.
#[cfg(unix)]
pub async fn serve_daemon(
    runtime: Arc<DaemonRuntime>,
    shutdown_notify: Arc<Notify>,
) -> Result<(), DaemonError> {
    let client_listener = bind_private_socket(&runtime.client_sock)?;
    let admin_listener = bind_private_socket(&runtime.admin_sock)?;
    let active_conns = Arc::new(AtomicUsize::new(0));

    loop {
        tokio::select! {
            _ = shutdown_notify.notified() => break,
            res = client_listener.accept() => {
                if let Ok((stream, _)) = res {
                    spawn_conn(stream, SocketPlane::Client, Arc::clone(&runtime), Arc::clone(&shutdown_notify), Arc::clone(&active_conns));
                }
            }
            res = admin_listener.accept() => {
                if let Ok((stream, _)) = res {
                    spawn_conn(stream, SocketPlane::Admin, Arc::clone(&runtime), Arc::clone(&shutdown_notify), Arc::clone(&active_conns));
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
    if let Some(parent) = path.parent() {
        UnixUdsTransport::verify_private_dir(parent)
            .map_err(|e| DaemonError::Io(format!("verify socket dir {}: {e}", parent.display())))?;
    }
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        use std::os::unix::fs::FileTypeExt;
        if meta.file_type().is_symlink() || !meta.file_type().is_socket() {
            return Err(DaemonError::Io(format!(
                "refusing to remove non-socket path {}",
                path.display()
            )));
        }
        std::fs::remove_file(path)
            .map_err(|e| DaemonError::Io(format!("remove stale socket {}: {e}", path.display())))?;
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
    active_conns: Arc<AtomicUsize>,
) {
    let Some(slot) = try_acquire_conn_slot(&active_conns) else {
        return;
    };
    let Ok(std_stream) = stream.into_std() else {
        return;
    };
    let _ = std_stream.set_nonblocking(false);
    std::thread::spawn(move || {
        let _slot = slot;
        if let Err(err) = handle_connection(std_stream, plane, runtime, shutdown_notify) {
            let _ = err;
        }
    });
}

#[cfg(unix)]
fn verify_peer_uid(
    stream: &std::os::unix::net::UnixStream,
    state_dir: &Path,
) -> Result<(), DaemonError> {
    use std::os::unix::fs::MetadataExt;
    let owner_uid = std::fs::symlink_metadata(state_dir)
        .map_err(|e| DaemonError::Io(format!("stat state_dir: {e}")))?
        .uid();
    let evidence = UnixUdsTransport
        .query_peer_evidence(stream)
        .map_err(|e| DaemonError::BadRequest(format!("peer cred failed: {e}")))?;
    let peer_uid = match evidence {
        PeerEvidence::Linux { uid, .. } | PeerEvidence::MacOs { uid, .. } => uid,
        PeerEvidence::Windows { .. } => {
            return Err(DaemonError::BadRequest(
                "unexpected peer evidence".to_owned(),
            ));
        }
    };
    if peer_uid != owner_uid {
        return Err(DaemonError::BadRequest("peer uid mismatch".to_owned()));
    }
    Ok(())
}

#[cfg(unix)]
fn handle_connection(
    mut stream: std::os::unix::net::UnixStream,
    plane: SocketPlane,
    runtime: Arc<DaemonRuntime>,
    shutdown_notify: Arc<Notify>,
) -> Result<(), DaemonError> {
    verify_peer_uid(&stream, &runtime.config.state_dir)?;
    stream
        .set_read_timeout(Some(HANDSHAKE_TIMEOUT))
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    stream
        .set_write_timeout(Some(HANDSHAKE_TIMEOUT))
        .map_err(|e| DaemonError::Io(e.to_string()))?;

    let mut recv_seq = StreamSeqTracker::new();
    let (hello_hdr, hello_env) = read_wire_frame(&mut stream, true, &mut recv_seq)
        .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
    if hello_hdr.plane != plane {
        return Err(DaemonError::BadRequest(
            "ClientHello frame plane mismatch".to_owned(),
        ));
    }
    if hello_env.kind != KIND_CLIENT_HELLO {
        return Err(DaemonError::BadRequest("expected ClientHello".to_owned()));
    }
    let hello: ClientHello = postcard::from_bytes(&hello_env.body_bytes)
        .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
    if hello.plane != plane {
        return Err(DaemonError::BadRequest(
            "ClientHello body plane mismatch".to_owned(),
        ));
    }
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
    let (ready_hdr, ready_env) = read_wire_frame(&mut stream, true, &mut recv_seq)
        .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
    if ready_hdr.plane != plane || ready_env.kind != KIND_READY {
        return Err(DaemonError::BadRequest(
            "expected valid Ready frame".to_owned(),
        ));
    }
    let ready: Ready = postcard::from_bytes(&ready_env.body_bytes)
        .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
    if ready.negotiated != server_hello.negotiated {
        return Err(DaemonError::BadRequest(
            "Ready negotiated version mismatch".to_owned(),
        ));
    }

    let _ = stream.set_read_timeout(None);
    let _ = stream.set_write_timeout(None);

    let mut send_seq = 1u64;
    while let Ok((hdr, env)) = read_wire_frame(&mut stream, false, &mut recv_seq) {
        if hdr.plane != plane {
            break;
        }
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

//! Local IPC transport traits and platform adapters (`std` feature).

use crate::{PeerEvidence, ProtoError};

/// Owned OS IPC handle passed via ancillary messages.
#[cfg(unix)]
pub type OwnedIpcHandle = std::os::fd::OwnedFd;
/// Owned OS IPC handle passed via handle duplication.
#[cfg(windows)]
pub type OwnedIpcHandle = std::os::windows::io::OwnedHandle;

/// Local IPC transport trait implemented by Unix UDS and Windows Named Pipes.
pub trait LocalIpcTransport: Send + Sync {
    type Stream;

    /// Queries OS peer credentials and returns structured evidence.
    fn query_peer_evidence(&self, stream: &Self::Stream) -> Result<PeerEvidence, ProtoError>;

    /// Sends one framed payload and optional ancillary handles.
    fn send_frame(
        &self,
        stream: &Self::Stream,
        frame: &[u8],
        handles: &[OwnedIpcHandle],
    ) -> Result<(), ProtoError>;

    /// Receives one framed payload and any ancillary handles within `cap`.
    fn recv_frame(
        &self,
        stream: &Self::Stream,
        cap: usize,
    ) -> Result<(Vec<u8>, Vec<OwnedIpcHandle>), ProtoError>;
}

#[cfg(unix)]
fn map_sys_err(err: srx_proto_sys::SysIpcError) -> ProtoError {
    match err {
        srx_proto_sys::SysIpcError::TooManyFds { count, limit } => {
            ProtoError::TooManyFds { count, limit }
        }
        other => ProtoError::Io(other.to_string()),
    }
}

/// Unix domain socket transport backed by `srx-proto-sys`.
#[cfg(unix)]
#[derive(Debug, Default, Clone, Copy)]
pub struct UnixUdsTransport;

#[cfg(unix)]
impl UnixUdsTransport {
    /// Verifies that a socket parent directory is not a symlink and uses owner-only permissions.
    pub fn verify_private_dir(
        dir: &std::path::Path,
    ) -> Result<crate::SocketOwnershipProbe, ProtoError> {
        match srx_proto_sys::verify_private_socket_dir(dir).map_err(map_sys_err)? {
            srx_proto_sys::OsSocketProbe::UnixDir { dev, ino } => {
                Ok(crate::SocketOwnershipProbe::UnixDir { dev, ino })
            }
            srx_proto_sys::OsSocketProbe::WindowsPipe {
                instance_id,
                owner_sid_sha256,
            } => Ok(crate::SocketOwnershipProbe::WindowsPipe {
                instance_id,
                owner_sid_sha256,
            }),
        }
    }
}

#[cfg(unix)]
impl LocalIpcTransport for UnixUdsTransport {
    type Stream = std::os::unix::net::UnixStream;

    fn query_peer_evidence(&self, stream: &Self::Stream) -> Result<PeerEvidence, ProtoError> {
        match srx_proto_sys::query_unix_peer_cred(stream).map_err(map_sys_err)? {
            srx_proto_sys::OsPeerCred::Linux { pid, uid, gid } => {
                Ok(PeerEvidence::Linux { pid, uid, gid })
            }
            srx_proto_sys::OsPeerCred::MacOs {
                pid,
                uid,
                gid,
                audit_token,
            } => Ok(PeerEvidence::MacOs {
                pid,
                uid,
                gid,
                audit_token,
            }),
            srx_proto_sys::OsPeerCred::Windows { pid, user_sid } => {
                Ok(PeerEvidence::Windows { pid, user_sid })
            }
        }
    }

    fn send_frame(
        &self,
        stream: &Self::Stream,
        frame: &[u8],
        handles: &[OwnedIpcHandle],
    ) -> Result<(), ProtoError> {
        use std::os::fd::AsFd;
        if handles.len() > srx_proto_sys::MAX_ANCILLARY_FDS {
            return Err(ProtoError::TooManyFds {
                count: handles.len(),
                limit: srx_proto_sys::MAX_ANCILLARY_FDS,
            });
        }
        let borrowed: Vec<_> = handles.iter().map(AsFd::as_fd).collect();
        srx_proto_sys::send_with_fds(stream, frame, &borrowed).map_err(map_sys_err)
    }

    fn recv_frame(
        &self,
        stream: &Self::Stream,
        cap: usize,
    ) -> Result<(Vec<u8>, Vec<OwnedIpcHandle>), ProtoError> {
        let mut buf = vec![0u8; cap];
        let (len, fds) = srx_proto_sys::recv_with_fds(stream, &mut buf).map_err(map_sys_err)?;
        buf.truncate(len);
        Ok((buf, fds))
    }
}

/// Windows Named Pipe transport backed by `srx-proto-sys`.
#[cfg(windows)]
#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsPipeTransport;

#[cfg(windows)]
impl LocalIpcTransport for WindowsPipeTransport {
    type Stream = std::os::windows::io::OwnedHandle;

    fn query_peer_evidence(&self, stream: &Self::Stream) -> Result<PeerEvidence, ProtoError> {
        use std::os::windows::io::AsHandle;
        match srx_proto_sys::query_windows_pipe_peer(stream.as_handle())
            .map_err(|e| ProtoError::Io(e.to_string()))?
        {
            srx_proto_sys::OsPeerCred::Windows { pid, user_sid } => {
                Ok(PeerEvidence::Windows { pid, user_sid })
            }
            _ => Err(ProtoError::PeerAuthFailed {
                reason: "unexpected peer evidence variant",
            }),
        }
    }

    fn send_frame(
        &self,
        _stream: &Self::Stream,
        _frame: &[u8],
        _handles: &[OwnedIpcHandle],
    ) -> Result<(), ProtoError> {
        Err(ProtoError::Io("windows pipe frame io lands in 0B".into()))
    }

    fn recv_frame(
        &self,
        _stream: &Self::Stream,
        _cap: usize,
    ) -> Result<(Vec<u8>, Vec<OwnedIpcHandle>), ProtoError> {
        Err(ProtoError::Io("windows pipe frame io lands in 0B".into()))
    }
}

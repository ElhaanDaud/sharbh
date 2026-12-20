//! Workspace-group `srx-pty` handshake, `N-1` skew negotiation, and reconnect authentication.

use crate::{ProtoVersion, PtyError, SessionManifest};
use srx_proto::{ClientHello, HandshakeAuth, Ready, ReconnectSecret, ServerHello, SocketPlane};
use subtle::ConstantTimeEq;

/// Verifies protocol version compatibility (`N` and `N-1` accepted; `N-2` and major mismatch rejected).
pub fn negotiate_protocol_version(
    daemon: ProtoVersion,
    shim: ProtoVersion,
) -> Result<ProtoVersion, PtyError> {
    if daemon.major != shim.major {
        return Err(PtyError::ProtocolMajorMismatch { daemon, shim });
    }
    let diff = daemon.minor.abs_diff(shim.minor);
    if diff > 1 {
        return Err(PtyError::ProtocolSkewRejected { daemon, shim });
    }
    Ok(ProtoVersion {
        major: daemon.major,
        minor: daemon.minor.min(shim.minor),
    })
}

/// Validates a two-step HMAC-SHA256 `ReconnectSecret` challenge-response handshake.
pub fn verify_reconnect_handshake(
    secret: &ReconnectSecret,
    hello: &ClientHello,
    shim_version: ProtoVersion,
    daemon_nonce: &[u8; 32],
    ready: &Ready,
) -> Result<ServerHello, PtyError> {
    if hello.plane != SocketPlane::Worker && hello.plane != SocketPlane::Client {
        return Err(PtyError::ReconnectAuthFailed);
    }
    if hello.auth != HandshakeAuth::ReconnectChallenge {
        return Err(PtyError::ReconnectAuthFailed);
    }
    let negotiated = negotiate_protocol_version(hello.max_ver, shim_version)?;
    let expected_mac = secret
        .compute_challenge_mac(&hello.client_nonce, daemon_nonce)
        .map_err(|_| PtyError::ReconnectAuthFailed)?;
    let Some(provided_mac) = ready.reconnect_mac else {
        return Err(PtyError::ReconnectAuthFailed);
    };
    if !bool::from(expected_mac.ct_eq(&provided_mac)) {
        return Err(PtyError::ReconnectAuthFailed);
    }
    Ok(ServerHello {
        negotiated,
        daemon_nonce: *daemon_nonce,
        requires_reconnect_mac: true,
        session_caps: hello.client_caps,
    })
}

/// Serializes active session manifests for `CMD_LIST_MANIFESTS`.
pub fn encode_manifests(manifests: &[SessionManifest]) -> Result<Vec<u8>, PtyError> {
    postcard::to_allocvec(manifests).map_err(|e| PtyError::VtFailure {
        reason: e.to_string(),
    })
}

//! Peer identity, capability tokens, handshake messages, and RPC envelopes.

use crate::{ProtoError, ProtoVersion, SocketPlane};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use zeroize::ZeroizeOnDrop;

/// Platform-specific peer authentication evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum PeerEvidence {
    /// Linux `SO_PEERCRED` values.
    Linux { pid: u32, uid: u32, gid: u32 },
    /// macOS `LOCAL_PEERCRED`, `LOCAL_PEERPID`, and `LOCAL_PEERTOKEN` values.
    MacOs {
        pid: u32,
        uid: u32,
        gid: u32,
        audit_token: [u32; 8],
    },
    /// Windows Named Pipe client PID and token SID bytes.
    Windows { pid: u32, user_sid: Vec<u8> },
}

/// Ephemeral 256-bit capability token delivered only via inherited FD.
#[derive(ZeroizeOnDrop)]
pub struct CapabilityToken([u8; 32]);

impl CapabilityToken {
    /// Constructs a capability token from 32 raw bytes.
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Compares token bytes in constant time.
    pub fn ct_eq(&self, other: &[u8; 32]) -> bool {
        bool::from(self.0.ct_eq(other))
    }
}

/// Sealed OS-keyring daemon-to-shim reconnect secret.
#[derive(ZeroizeOnDrop)]
pub struct ReconnectSecret([u8; 32]);

impl ReconnectSecret {
    /// Constructs a reconnect secret from 32 raw bytes.
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Computes `HMAC-SHA256(secret, client_nonce || daemon_nonce)`.
    pub fn compute_challenge_mac(
        &self,
        client_nonce: &[u8; 32],
        daemon_nonce: &[u8; 32],
    ) -> Result<[u8; 32], ProtoError> {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;
        let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(&self.0).map_err(|_| {
            ProtoError::PeerAuthFailed {
                reason: "invalid hmac key",
            }
        })?;
        mac.update(client_nonce);
        mac.update(daemon_nonce);
        let digest = mac.finalize().into_bytes();
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest);
        Ok(out)
    }
}

/// Authentication method presented during handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum HandshakeAuth {
    /// Ephemeral capability token delivered over inherited `socketpair` FD.
    CapabilityTokenDigest([u8; 32]),
    /// Request a daemon challenge nonce for `ReconnectSecret` proof.
    ReconnectChallenge,
    /// Same-UID peer-credential-only check for `Client` or `Admin` sockets.
    OsPeerCredOnly,
}

/// Initial unauthenticated client or worker greeting (`<= 4 KiB`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClientHello {
    pub min_ver: ProtoVersion,
    pub max_ver: ProtoVersion,
    pub plane: SocketPlane,
    pub client_nonce: [u8; 32],
    pub client_caps: u64,
    pub auth: HandshakeAuth,
}

/// Daemon greeting or challenge response (`<= 4 KiB`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerHello {
    pub negotiated: ProtoVersion,
    pub daemon_nonce: [u8; 32],
    pub requires_reconnect_mac: bool,
    pub session_caps: u64,
}

/// Explicit handshake rejection sent before socket close.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reject {
    pub code: u16,
    pub detail: String,
}

/// Final handshake confirmation. Raw `ReconnectSecret` never crosses the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ready {
    pub negotiated: ProtoVersion,
    /// `HMAC-SHA256(reconnect_secret, client_nonce || daemon_nonce)` when reconnecting.
    pub reconnect_mac: Option<[u8; 32]>,
}

/// Version-enveloped RPC payload preserving `N-1` positional `postcard` skew.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RpcEnvelope {
    pub proto_version: ProtoVersion,
    /// Stable message kind identifier.
    pub kind: u16,
    /// Positional `postcard` bytes for `proto_major.0` baseline fields.
    pub body_bytes: Vec<u8>,
    /// Optional trailing TLV extension bytes.
    pub ext_bytes: Vec<u8>,
}

/// Authenticated peer context produced by handshake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerContext {
    pub plane: SocketPlane,
    pub evidence: PeerEvidence,
    pub negotiated: ProtoVersion,
    pub peer_id: String,
    pub same_uid_residual_risk: bool,
}

/// Shared memory ring descriptor passed over `SCM_RIGHTS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShmRingDesc {
    pub ring_id: u64,
    /// `0` = `ByteStreamRing`, `1` = `DoubleBufferedViewportV1`, `2` = `ReadOnlyBulkBlob`.
    pub ring_kind: u8,
    pub byte_len: u64,
    pub slot_count: u32,
    pub slot_bytes: u32,
    pub sealed_flags: u32,
}

/// Verifier trait separating OS credential lookup from token policy.
pub trait PeerAuthenticator: Send + Sync {
    /// Authenticates one peer using OS evidence and a presented token digest.
    fn authenticate(
        &self,
        plane: SocketPlane,
        evidence: &PeerEvidence,
        presented_token: &[u8; 32],
    ) -> Result<PeerContext, ProtoError>;
}

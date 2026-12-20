//! Shared mobile, tablet, and TV types plus coarse `postcard` C-ABI wire enums.

use serde::{Deserialize, Serialize};
use srx_proto::IdempotencyKey;
use thiserror::Error;

pub use srx_proto::{
    ApprovalCard, ApprovalDecision, ApprovalReceipt, EncryptedPushBox, HardwareSig,
    MAX_PUSH_BOX_BYTES, PairingTicket, PeerRole, ProtoVersion, PushEventKind, SurfaceKind,
    TransferManifest,
};

/// Frozen C-ABI version integer returned by `srx_abi_version()`.
pub const SRX_MOBILE_ABI_VERSION: u32 = 1;

/// Interactive prompt and blast-radius card required before mobile approval (`U-11`, `VER-SURF-24`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileApprovalCard {
    pub request_id: [u8; 16],
    pub scope_summary: String,
    pub impacted_files: u32,
    pub impacted_symbols: u32,
    pub prompt_options: Vec<String>,
    pub risk_badge: String,
    pub reversible: bool,
}

/// Hardware-backed biometric approval assertion (`VER-SURF-13`, `VER-SURF-24`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BiometricAssertion {
    pub device_id: [u8; 16],
    pub action_digest: [u8; 32],
    pub expires_ns: i64,
    pub signature: HardwareSig,
}

/// Tablet stylus sample point (`VER-SURF-14`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StylusPoint {
    pub x_px: f32,
    pub y_px: f32,
    pub pressure: f32,
    pub tilt_x_deg: f32,
    pub tilt_y_deg: f32,
    pub timestamp_ns: i64,
}

/// Tablet stylus stroke buffered offline (`VER-SURF-14`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StylusStroke {
    pub stroke_id: u64,
    pub doc_ref: String,
    pub points: Vec<StylusPoint>,
}

/// TV display resolution (`VER-SURF-15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TvResolution {
    P1080,
    Uhd4k,
}

/// TV overscan safe-area definition (minimum `5%` margin, `INV-SURF-11`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TvSafeArea {
    pub resolution: TvResolution,
    pub overscan_margin_pct: u8,
}

/// TV D-pad navigation input (`VER-SURF-15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DpadDirection {
    Up,
    Down,
    Left,
    Right,
    Select,
    Back,
}

/// Host mobile lifecycle phase delivered over `srx_mobile_lifecycle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum LifecyclePhase {
    Foreground = 0,
    BackgroundGrace = 1,
    SuspendNow = 2,
    NetworkChange = 3,
}

impl LifecyclePhase {
    /// Decodes a raw C-ABI phase byte.
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Foreground),
            1 => Some(Self::BackgroundGrace),
            2 => Some(Self::SuspendNow),
            3 => Some(Self::NetworkChange),
            _ => None,
        }
    }
}

/// Typed errors emitted by `srx-mobile`.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum MobileError {
    #[error("approval card missing scope or prompt options")]
    BlastRadiusMissing,
    #[error("pairing ticket expired")]
    PairingExpired,
    #[error("nonce or stroke already processed")]
    NonceReplayed,
    #[error("device key is revoked")]
    DeviceRevoked,
    #[error("biometric assertion is required for non-reversible action")]
    BiometricRequired,
    #[error("cryptographic signature verification failed")]
    InvalidSignature,
    #[error("offline approval requires a live nonce")]
    OfflineApprovalRequiresLiveNonce,
    #[error("TV remote cannot confirm non-reversible action")]
    TvRemoteConfirmRejected,
    #[error("push box exceeds 2,600-byte ceiling: {bytes}")]
    PushBoxTooLarge { bytes: usize },
    #[error("protocol version mismatch")]
    VersionMismatch,
    #[error("secret detected in outbound draft")]
    SecretBlocked,
    #[error("codec error: {0}")]
    Codec(String),
}

/// Coarse request envelope decoded by `srx_mobile_send_frame`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MobileRequest {
    Ping,
    NegotiateVersion {
        peer_min: ProtoVersion,
        peer_max: ProtoVersion,
    },
    PresentApprovalCard {
        card: MobileApprovalCard,
    },
    QueueOfflineDraft {
        idempotency_key: IdempotencyKey,
        body: String,
        requires_approval: bool,
    },
    SurfaceInfo {
        surface: SurfaceKind,
    },
}

/// Coarse response envelope returned by `srx_mobile_send_frame`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MobileResponse {
    Pong { abi_version: u32 },
    VersionNegotiated { version: ProtoVersion },
    ApprovalCardAccepted { request_id: [u8; 16] },
    DraftQueued { count: usize },
    SurfaceAck { surface: SurfaceKind },
}

/// Event emitted to host UIs via `srx_mobile_poll_event`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MobileEvent {
    LifecycleChanged { phase: LifecyclePhase },
    ApprovalReady { request_id: [u8; 16] },
    NetworkResetRequired,
    SuspendedCleanly,
}

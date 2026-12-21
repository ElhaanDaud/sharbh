//! Typed errors for the origin-isolated `srx-web` surface (`specs/surfaces.md` §6.8).

use thiserror::Error;

/// Fail-closed error variants mapped to `SRX-WEB-E01..E05` and HTTP status codes.
#[derive(Debug, Error)]
pub enum WebError {
    /// Browser lacks `crossOriginIsolated` (`COOP`/`COEP`) or `WebCrypto`.
    #[error("SRX-WEB-E01: Origin isolation is missing. Run loopback srx-tui or srx-ui instead.")]
    OriginIsolationMissing,
    /// Ticket or `/r/<slug>` is expired (`> 120 s`), replayed, rate-limited, or malformed.
    #[error("SRX-WEB-E02: Pairing ticket rejected: {0}")]
    PairingTicketRejected(String),
    /// Relay URL violates Worker `connect-src` allowlist or `AirgapLocal` closure.
    #[error("SRX-WEB-E03: Relay connection blocked: {0}")]
    RelayConnectBlocked(String),
    /// `Noise IK/XX` handshake or `SAS` confirmation failed.
    #[error("SRX-WEB-E04: Inner E2EE handshake failed: {0}")]
    InnerE2eeHandshakeFailed(String),
    /// Camera permission denied or stream initialization failed.
    #[error("SRX-WEB-E05: Camera access aborted: {0}. Paste the PairingTicket JSON manually.")]
    CameraAccessAborted(String),
    /// Request headers or body exceeded configured limits.
    #[error("Payload too large: {0}")]
    PayloadTooLarge(String),
    /// Request was malformed or exceeded bounds.
    #[error("Bad request: {0}")]
    BadRequest(String),
    /// Endpoint requires a valid ephemeral session token.
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    /// Static asset path escaped the confined root directory.
    #[error("Forbidden: {0}")]
    Forbidden(String),
    /// Policy engine error.
    #[error("Policy error: {0}")]
    Policy(String),
    /// Underlying I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl WebError {
    /// Returns the normative `SRX-WEB-*` error code when applicable.
    pub fn code(&self) -> &'static str {
        match self {
            Self::OriginIsolationMissing => "SRX-WEB-E01",
            Self::PairingTicketRejected(_) => "SRX-WEB-E02",
            Self::RelayConnectBlocked(_) => "SRX-WEB-E03",
            Self::InnerE2eeHandshakeFailed(_) => "SRX-WEB-E04",
            Self::CameraAccessAborted(_) => "SRX-WEB-E05",
            Self::PayloadTooLarge(_) => "SRX-WEB-PAYLOAD-TOO-LARGE",
            Self::BadRequest(_) => "SRX-WEB-BAD-REQUEST",
            Self::Unauthorized(_) => "SRX-WEB-UNAUTHORIZED",
            Self::Forbidden(_) => "SRX-WEB-FORBIDDEN",
            Self::Policy(_) => "SRX-WEB-POLICY",
            Self::Io(_) => "SRX-WEB-IO",
        }
    }

    /// Maps this error to an HTTP status code.
    pub fn http_status(&self) -> u16 {
        match self {
            Self::OriginIsolationMissing | Self::BadRequest(_) => 400,
            Self::PayloadTooLarge(_) => 413,
            Self::PairingTicketRejected(_) | Self::Unauthorized(_) => 401,
            Self::RelayConnectBlocked(_)
            | Self::InnerE2eeHandshakeFailed(_)
            | Self::Forbidden(_) => 403,
            Self::CameraAccessAborted(_) => 409,
            Self::Policy(_) | Self::Io(_) => 500,
        }
    }
}

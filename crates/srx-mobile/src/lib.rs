#![deny(rust_2018_idioms)]

//! Unified phone, tablet, and TV companion core exporting the frozen 8-symbol C-ABI (`srx-mobile`).

pub mod companion;
pub mod ffi;
pub mod security;
pub mod types;

pub use companion::{
    MAX_PREDICTIVE_CONFIRMED_BYTES, MAX_PREDICTIVE_SPECULATIVE_BYTES, MAX_SEEN_PUSH_BOXES,
    MAX_STYLUS_POINTS_PER_STROKE, MAX_STYLUS_STROKES, OfflineDraft, OfflineDraftQueue,
    PredictiveTerminalState, PushBoxDecryptor, StylusQueue, TvFocusController,
};
pub use ffi::{
    MAX_MOBILE_SESSIONS, SRX_MOBILE_ERR_DECODE, SRX_MOBILE_ERR_INTERNAL,
    SRX_MOBILE_ERR_INVALID_ARG, SRX_MOBILE_ERR_INVALID_HANDLE, SRX_MOBILE_ERR_PANIC, SRX_MOBILE_OK,
    srx_abi_version, srx_mobile_create, srx_mobile_destroy, srx_mobile_free_buf,
    srx_mobile_last_error, srx_mobile_lifecycle, srx_mobile_poll_event, srx_mobile_send_frame,
};
pub use security::{
    ApprovalVerifier, MAX_PAIRING_TTL_NS, MAX_TRACKED_NONCES, PairingGuard,
    approval_receipt_digest, biometric_assertion_digest, pairing_ticket_signing_bytes,
};
pub use types::{
    ApprovalCard, ApprovalDecision, ApprovalReceipt, BiometricAssertion, DpadDirection,
    EncryptedPushBox, HardwareSig, LifecyclePhase, MAX_PUSH_BOX_BYTES, MobileApprovalCard,
    MobileError, MobileEvent, MobileRequest, MobileResponse, PairingTicket, PeerRole, ProtoVersion,
    PushEventKind, SRX_MOBILE_ABI_VERSION, StylusPoint, StylusStroke, SurfaceKind,
    TransferManifest, TvResolution, TvSafeArea,
};

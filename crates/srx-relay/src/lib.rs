#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Self-hosted blind-TLS SNI relay, proxy dialer, and E2E push-box hub (`srx-relay`).

pub mod bridge;
pub mod config;
pub mod gateway;
pub mod proxy;
pub mod push;
pub mod sni;

use thiserror::Error;

pub use bridge::{
    BRIDGE_READ_TIMEOUT, BotBridgeEvent, BotBridgePlatform, BridgeConfig, BridgeRequest,
    BridgeResponse, MAX_BOT_BRIDGE_QUEUE, MAX_BOT_PAYLOAD_BYTES, MAX_BRIDGE_CONNS,
    MAX_BRIDGE_FRAME_BYTES, UpstreamProxy, parse_host_port, serve_bridge,
};
pub use config::{MAX_ALLOWED_CLIENT_HELLO_BYTES, MAX_ALLOWED_HANDSHAKE_TIMEOUT_MS, RelayConfig};
pub use gateway::{GatewayConfig, compute_websocket_accept, serve_gateway};
pub use proxy::{connect_via_http_proxy, connect_via_socks5_domain};
pub use push::{
    BlindMailbox, BlindMailboxEnvelope, BridgeSession, CHALLENGE_TTL_NS, EncryptedPushBox,
    InMemoryRelayHub, MAX_DEVICE_QUEUE_LEN, MAX_HUB_BOXES, MAX_INLINE_REPLIES,
    MAX_MAILBOX_CIPHERTEXT_BYTES, MAX_MAILBOX_ENVELOPES, MAX_MAILBOX_PER_RECIPIENT,
    MAX_MAILBOX_SEEN_IDS, MAX_PAIRING_NONCES, MAX_PAIRING_TTL_NS, MAX_PENDING_CHALLENGES,
    MAX_PUSH_BOX_BYTES, MAX_PUSH_BOX_TTL_NS, MAX_RATE_LIMIT_CLIENTS, MAX_REPLY_NONCES,
    MAX_SSE_SUBSCRIBERS, PairingRateLimiter, PushEventKind, RelayPushTransport, SseFanoutHub,
    clear_event_signing_bytes, clear_event_signing_bytes_v2, pairing_ticket_signing_bytes,
    push_box_aad, push_box_signing_bytes, seal_push_box, seal_push_box_x25519,
    verify_push_box_envelope,
};
pub use sni::{
    BlindTlsRelayServer, MAX_SNI_ROUTES, build_test_client_hello, build_test_pqc_client_hello,
    parse_client_hello_sni, validate_sni_hostname,
};

/// Typed errors emitted by `srx-relay` (`specs/collab.md` Section 6.2).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RelayError {
    #[error("push box exceeds 2,600-byte ceiling: {bytes}")]
    PushBoxTooLarge { bytes: usize },
    #[error("Ed25519 challenge proof rejected")]
    ChallengeFailed,
    #[error("replayed or expired nonce rejected")]
    NonceReplayed,
    #[error("subscriber exceeded byte backpressure ceiling")]
    BackpressureExceeded,
    #[error("inline reply cannot approve non-reversible action")]
    InlineApprovalForbidden,
    #[error("airgap policy blocked relay socket")]
    AirgapBlocked,
    #[error("invalid relay configuration: {detail}")]
    ConfigInvalid { detail: String },
    #[error("relay IO failed: {0}")]
    Io(String),
}

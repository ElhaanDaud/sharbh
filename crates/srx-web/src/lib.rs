#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Origin-isolated pure-Rust web workspace shell and loopback HTTP server (`app.sharbh.dev`).

pub mod error;
pub mod security;
pub mod server;
pub mod ui;

pub use error::WebError;
pub use security::{
    DOCUMENT_CSP, MAX_PAIRING_PER_IP, MAX_PAIRING_TTL_NS, MAX_SLUG_ENTRIES, WebAuthState,
    WebSecurityConfig, WebSession, WebSessionKey, WebSessionSummary, compute_sas_code,
    document_headers, is_loopback_bind, mint_signed_ticket, pairing_ticket_signing_bytes,
    system_now_ns, validate_config, validate_relay_url, worker_headers,
};
pub use server::WebServer;

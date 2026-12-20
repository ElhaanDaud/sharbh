#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Sandbox facade, SSRF guard, `PreviewProxy`, and feature-gated `srx-proxy` / `srx-jail`.

#[cfg(feature = "proxy")]
pub mod kdf;
mod preview;
mod provider;
#[cfg(feature = "proxy")]
pub mod proxy_server;
mod scrub;
mod ssrf;
mod types;

pub use preview::{LoopbackPreviewProxy, PREVIEW_COOKIE_NAME};
pub use provider::{LocalSandboxProvider, MIN_KDF_MEMORY_KIB, run_doctor_probes};
pub use scrub::StreamingSecretScrubber;
pub use srx_sandbox_sys::{HostSandboxProbe, probe_host_sandbox, scrub_child_env};
pub use ssrf::{
    DEFAULT_MAX_BODY_BYTES, DEFAULT_MAX_REDIRECTS, RedirectDecision, check_ip_allowed,
    check_redirect, match_pinned_allowlist, parse_and_check_host_ip, strip_anti_spoof_headers,
};
pub use types::*;

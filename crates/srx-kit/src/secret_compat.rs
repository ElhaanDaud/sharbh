//! Target-gated secret-matcher facade keeping `srx-kit` `wasm32`-clean without `cedar-policy`.

#[cfg(not(target_arch = "wasm32"))]
pub use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScrubStatus {
    Clean,
    SecretFound { rule: &'static str },
}

#[cfg(target_arch = "wasm32")]
pub trait SecretMatcher {
    fn scan(&self, bytes: &[u8]) -> ScrubStatus;
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Default, Clone, Copy)]
pub struct LinearSecretMatcher;

#[cfg(target_arch = "wasm32")]
impl LinearSecretMatcher {
    pub const fn new() -> Self {
        Self
    }
}

#[cfg(target_arch = "wasm32")]
impl SecretMatcher for LinearSecretMatcher {
    fn scan(&self, bytes: &[u8]) -> ScrubStatus {
        const PATTERNS: &[(&str, &[u8])] = &[
            ("aws-access-key", b"AKIA"),
            ("github-token", b"ghp_"),
            ("api-key", b"sk-"),
            ("private-key", b"-----BEGIN "),
        ];
        for &(rule, needle) in PATTERNS {
            if bytes.windows(needle.len()).any(|w| w == needle) {
                return ScrubStatus::SecretFound { rule };
            }
        }
        ScrubStatus::Clean
    }
}

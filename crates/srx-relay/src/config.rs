//! Relay configuration schema matching `cargo xtask package --target relay`.

use crate::RelayError;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Hard upper bound for unauthenticated TLS `ClientHello` reads (`CLB-05`).
pub const MAX_ALLOWED_CLIENT_HELLO_BYTES: usize = 4_096;
/// Hard upper bound for unauthenticated TLS handshake reads (`CLB-05`).
pub const MAX_ALLOWED_HANDSHAKE_TIMEOUT_MS: u64 = 2_000;

/// Configuration file schema for `srx-relay.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelayConfig {
    pub config_version: u32,
    pub listen_addr: String,
    pub max_client_hello_bytes: usize,
    pub handshake_timeout_ms: u64,
    pub max_streams_per_tenant: u32,
    pub max_bandwidth_mbps: u32,
    pub mailbox_ttl_days: u32,
}

impl Default for RelayConfig {
    fn default() -> Self {
        Self {
            config_version: 1,
            listen_addr: "127.0.0.1:8443".to_owned(),
            max_client_hello_bytes: MAX_ALLOWED_CLIENT_HELLO_BYTES,
            handshake_timeout_ms: MAX_ALLOWED_HANDSHAKE_TIMEOUT_MS,
            max_streams_per_tenant: 32,
            max_bandwidth_mbps: 50,
            mailbox_ttl_days: 14,
        }
    }
}

impl RelayConfig {
    /// Parses and validates a `srx-relay.toml` string.
    pub fn parse_toml(raw: &str) -> Result<Self, RelayError> {
        let cfg: Self = toml::from_str(raw).map_err(|e| RelayError::ConfigInvalid {
            detail: format!("invalid TOML: {e}"),
        })?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads and validates a `srx-relay.toml` file from disk.
    pub fn load_file(path: &Path) -> Result<Self, RelayError> {
        let raw = std::fs::read_to_string(path).map_err(|e| RelayError::Io(e.to_string()))?;
        Self::parse_toml(&raw)
    }

    /// Enforces version and hard security caps on relay configuration.
    pub fn validate(&self) -> Result<(), RelayError> {
        if self.config_version != 1 {
            return Err(RelayError::ConfigInvalid {
                detail: format!("unsupported config_version {}", self.config_version),
            });
        }
        if self.listen_addr.trim().is_empty() {
            return Err(RelayError::ConfigInvalid {
                detail: "listen_addr is empty".to_owned(),
            });
        }
        if self.max_client_hello_bytes == 0
            || self.max_client_hello_bytes > MAX_ALLOWED_CLIENT_HELLO_BYTES
        {
            return Err(RelayError::ConfigInvalid {
                detail: format!(
                    "max_client_hello_bytes must be between 1 and {MAX_ALLOWED_CLIENT_HELLO_BYTES}"
                ),
            });
        }
        if self.handshake_timeout_ms == 0
            || self.handshake_timeout_ms > MAX_ALLOWED_HANDSHAKE_TIMEOUT_MS
        {
            return Err(RelayError::ConfigInvalid {
                detail: format!(
                    "handshake_timeout_ms must be between 1 and {MAX_ALLOWED_HANDSHAKE_TIMEOUT_MS}"
                ),
            });
        }
        if self.max_streams_per_tenant == 0 {
            return Err(RelayError::ConfigInvalid {
                detail: "max_streams_per_tenant must be at least 1".to_owned(),
            });
        }
        Ok(())
    }
}

//! Relay configuration schema matching `cargo xtask package --target relay`.

use crate::RelayError;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Maximum bytes read from an unauthenticated TLS `ClientHello` (`CLB-05`).
pub const MAX_ALLOWED_CLIENT_HELLO_BYTES: usize = 4_096;
/// Maximum timeout in ms for an unauthenticated TLS handshake read (`CLB-05`).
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

    /// Loads and validates a `srx-relay.toml` file from disk (capped at `64 KiB`).
    pub fn load_file(path: &Path) -> Result<Self, RelayError> {
        use std::io::Read;
        const MAX_CONFIG_BYTES: u64 = 64 * 1024;
        let file = std::fs::File::open(path).map_err(|e| RelayError::Io(e.to_string()))?;
        let mut buf = Vec::new();
        file.take(MAX_CONFIG_BYTES + 1)
            .read_to_end(&mut buf)
            .map_err(|e| RelayError::Io(e.to_string()))?;
        if (buf.len() as u64) > MAX_CONFIG_BYTES {
            return Err(RelayError::ConfigInvalid {
                detail: format!("relay config exceeds {MAX_CONFIG_BYTES}-byte limit"),
            });
        }
        let raw = std::str::from_utf8(&buf).map_err(|_| RelayError::ConfigInvalid {
            detail: "relay config is not valid UTF-8".to_owned(),
        })?;
        Self::parse_toml(raw)
    }

    /// Enforces version and hard security caps on relay configuration.
    pub fn validate(&self) -> Result<(), RelayError> {
        if self.config_version != 1 {
            return Err(RelayError::ConfigInvalid {
                detail: format!("unsupported config_version {}", self.config_version),
            });
        }
        if self.listen_addr.trim().is_empty()
            || self.listen_addr.parse::<std::net::SocketAddr>().is_err()
        {
            return Err(RelayError::ConfigInvalid {
                detail: "listen_addr must be a valid socket address".to_owned(),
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
        if self.max_bandwidth_mbps == 0 {
            return Err(RelayError::ConfigInvalid {
                detail: "max_bandwidth_mbps must be at least 1".to_owned(),
            });
        }
        if self.mailbox_ttl_days == 0 {
            return Err(RelayError::ConfigInvalid {
                detail: "mailbox_ttl_days must be at least 1".to_owned(),
            });
        }
        Ok(())
    }
}

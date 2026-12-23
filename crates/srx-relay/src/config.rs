//! Relay configuration schema matching `cargo xtask package --target relay`.

use crate::RelayError;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Maximum bytes read from an unauthenticated TLS `ClientHello` (`CLB-05`).
pub const MAX_ALLOWED_CLIENT_HELLO_BYTES: usize = 4_096;
/// Maximum timeout in ms for an unauthenticated TLS handshake read (`CLB-05`).
pub const MAX_ALLOWED_HANDSHAKE_TIMEOUT_MS: u64 = 2_000;
/// Maximum concurrent streams permitted per tenant.
pub const MAX_STREAMS_PER_TENANT: u32 = 10_000;
/// Maximum tenant bandwidth limit in Mbps.
pub const MAX_BANDWIDTH_MBPS: u32 = 100_000;
/// Maximum offline blind-mailbox retention in days.
pub const MAX_MAILBOX_TTL_DAYS: u32 = 14;

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NONBLOCK: i32 = 0x0004;
#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0o4000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NONBLOCK: i32 = 0;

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
        const MAX_CONFIG_BYTES: usize = 64 * 1024;
        if raw.len() > MAX_CONFIG_BYTES {
            return Err(RelayError::ConfigInvalid {
                detail: format!("relay config exceeds {MAX_CONFIG_BYTES}-byte limit"),
            });
        }
        if raw.chars().any(crate::is_invisible_format) {
            return Err(RelayError::ConfigInvalid {
                detail: "relay config contains bidirectional or invisible format characters"
                    .to_owned(),
            });
        }
        let cfg: Self = toml::from_str(raw).map_err(|e| RelayError::ConfigInvalid {
            detail: format!("invalid TOML: {e}"),
        })?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads and validates a `srx-relay.toml` file from disk (non-symlink, capped at `64 KiB`).
    pub fn load_file(path: &Path) -> Result<Self, RelayError> {
        use std::io::Read;
        use std::path::Component;
        const MAX_CONFIG_BYTES: u64 = 64 * 1024;
        if path.as_os_str().is_empty()
            || path
                .to_string_lossy()
                .chars()
                .any(|c| c.is_control() || crate::is_invisible_format(c))
            || path.components().any(|c| matches!(c, Component::ParentDir))
        {
            return Err(RelayError::ConfigInvalid {
                detail:
                    "relay config path is empty, traverses parent, or contains control/bidi chars"
                        .to_owned(),
            });
        }
        let pre_meta =
            std::fs::symlink_metadata(path).map_err(|e| RelayError::Io(e.to_string()))?;
        if pre_meta.file_type().is_symlink() || !pre_meta.file_type().is_file() {
            return Err(RelayError::ConfigInvalid {
                detail: "relay config must be a regular non-symlink file".to_owned(),
            });
        }
        #[cfg(unix)]
        let file = {
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK)
                .open(path)
                .map_err(|e| RelayError::Io(e.to_string()))?
        };
        #[cfg(not(unix))]
        let file = std::fs::File::open(path).map_err(|e| RelayError::Io(e.to_string()))?;
        let meta = file.metadata().map_err(|e| RelayError::Io(e.to_string()))?;
        if !meta.file_type().is_file() {
            return Err(RelayError::ConfigInvalid {
                detail: "relay config must be a regular file".to_owned(),
            });
        }
        if meta.len() > MAX_CONFIG_BYTES {
            return Err(RelayError::ConfigInvalid {
                detail: format!("relay config exceeds {MAX_CONFIG_BYTES}-byte limit"),
            });
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.dev() != pre_meta.dev() || meta.ino() != pre_meta.ino() {
                return Err(RelayError::ConfigInvalid {
                    detail: "relay config changed during open".to_owned(),
                });
            }
        }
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
        if self.max_streams_per_tenant == 0 || self.max_streams_per_tenant > MAX_STREAMS_PER_TENANT
        {
            return Err(RelayError::ConfigInvalid {
                detail: format!(
                    "max_streams_per_tenant must be between 1 and {MAX_STREAMS_PER_TENANT}"
                ),
            });
        }
        if self.max_bandwidth_mbps == 0 || self.max_bandwidth_mbps > MAX_BANDWIDTH_MBPS {
            return Err(RelayError::ConfigInvalid {
                detail: format!("max_bandwidth_mbps must be between 1 and {MAX_BANDWIDTH_MBPS}"),
            });
        }
        if self.mailbox_ttl_days == 0 || self.mailbox_ttl_days > MAX_MAILBOX_TTL_DAYS {
            return Err(RelayError::ConfigInvalid {
                detail: format!("mailbox_ttl_days must be between 1 and {MAX_MAILBOX_TTL_DAYS}"),
            });
        }
        Ok(())
    }
}

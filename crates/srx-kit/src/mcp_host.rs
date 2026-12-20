//! `MCP Apps` (`ui://`) host with frame/rate caps and `.srxcap` telemetry ring (`VER-SURF-07, 33`).

use crate::SurfaceError;
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use std::collections::{BTreeMap, VecDeque};

/// Maximum single `MCP Apps` message payload (`64 KiB`, `INV-SURF-04`).
pub const MAX_WIDGET_FRAME_BYTES: usize = 64 * 1024;
/// Maximum `MCP Apps` message rate (`30 msg/s`, `INV-SURF-04`).
pub const MAX_WIDGET_MSGS_PER_SEC: u32 = 30;
/// Maximum `.srxcap` rotating ring size (`4 MiB`, `INV-GUI-11`).
pub const MAX_SRXCAP_RING_BYTES: usize = 4 * 1024 * 1024;
/// Maximum `.srxcap` directory retention cap (`50 MiB`, `INV-GUI-11`).
pub const MAX_SRXCAP_DIR_BYTES: usize = 50 * 1024 * 1024;

/// Validated `ui://` widget URI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAppUri(pub String);

/// Least-privilege widget capability set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpAppCapability {
    CallApprovedTool,
    ReadScopedResource,
    OpenExternalLinkPrompt,
    CopyTextWithPrompt,
}

/// Structured-text fallback node rendered cleanly in `srx-tui` and `v0.1.0` `srx-ui`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TuiFallbackNode {
    Heading(String),
    Text(String),
    StatusRow {
        icon_id: String,
        label: String,
        value: String,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    ActionButton {
        action_id: String,
        label: String,
        destructive: bool,
    },
}

/// Canonical `MCP Apps` manifest shared across Sharbh surfaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpAppManifest {
    pub uri: McpAppUri,
    pub title: String,
    pub mime_type: String,
    pub max_payload_bytes: usize,
    pub requested_caps: Vec<McpAppCapability>,
    pub tui_fallback: Vec<TuiFallbackNode>,
}

/// Capability-gated host trait for `MCP Apps` widgets.
pub trait McpAppHost: Send + Sync {
    fn mount(&mut self, manifest: McpAppManifest) -> Result<u64, SurfaceError>;
    fn handle_widget_message(
        &mut self,
        mount_id: u64,
        json_bytes: &[u8],
        window_sec: u64,
    ) -> Result<Vec<u8>, SurfaceError>;
    fn unmount(&mut self, mount_id: u64);
}

struct MountedWidget {
    manifest: McpAppManifest,
    window_sec: u64,
    msg_count: u32,
}

/// Default `MCP Apps` host enforcing `ui://`, `64 KiB` frames, and `30 msg/s` flood termination.
#[derive(Default)]
pub struct DefaultMcpAppHost {
    mounts: BTreeMap<u64, MountedWidget>,
    next_id: u64,
}

impl DefaultMcpAppHost {
    /// Creates an empty `MCP Apps` host.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the count of currently active widget mounts.
    pub fn active_count(&self) -> usize {
        self.mounts.len()
    }

    /// Returns the manifest of a mounted widget.
    pub fn manifest(&self, mount_id: u64) -> Option<&McpAppManifest> {
        self.mounts.get(&mount_id).map(|m| &m.manifest)
    }
}

impl McpAppHost for DefaultMcpAppHost {
    fn mount(&mut self, manifest: McpAppManifest) -> Result<u64, SurfaceError> {
        if !manifest.uri.0.starts_with("ui://") || manifest.uri.0.len() <= "ui://".len() {
            return Err(SurfaceError::InvalidWidgetUri {
                uri: manifest.uri.0,
            });
        }
        self.next_id = self.next_id.saturating_add(1);
        let id = self.next_id;
        self.mounts.insert(
            id,
            MountedWidget {
                manifest,
                window_sec: 0,
                msg_count: 0,
            },
        );
        Ok(id)
    }

    fn handle_widget_message(
        &mut self,
        mount_id: u64,
        json_bytes: &[u8],
        window_sec: u64,
    ) -> Result<Vec<u8>, SurfaceError> {
        if json_bytes.len() > MAX_WIDGET_FRAME_BYTES {
            return Err(SurfaceError::WidgetFrameTooLarge {
                bytes: json_bytes.len(),
                cap: MAX_WIDGET_FRAME_BYTES,
            });
        }
        let Some(entry) = self.mounts.get_mut(&mount_id) else {
            return Err(SurfaceError::Platform(format!("unknown mount {mount_id}")));
        };
        if entry.window_sec != window_sec {
            entry.window_sec = window_sec;
            entry.msg_count = 0;
        }
        entry.msg_count = entry.msg_count.saturating_add(1);
        if entry.msg_count > MAX_WIDGET_MSGS_PER_SEC {
            // Terminate flooding widget immediately (INV-SURF-04, VER-SURF-07).
            self.mounts.remove(&mount_id);
            return Err(SurfaceError::WidgetRateLimited { mount_id });
        }
        Ok(b"{\"ok\":true}".to_vec())
    }

    fn unmount(&mut self, mount_id: u64) {
        self.mounts.remove(&mount_id);
    }
}

/// Metadata-only UI telemetry event stored in `.srxcap`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiTelemetryEvent {
    pub timestamp_sec: u64,
    pub category: String,
    pub detail: String,
    pub pinned_startup: bool,
}

/// Zero-dependency metadata sink implemented by `.srxcap` (`srx-kit`).
pub trait UiTelemetrySink: Send + Sync {
    fn record(&mut self, event: UiTelemetryEvent);
}

/// Metadata-only `.srxcap` ring (`4 MiB` ring, `K-INV-12` scrub, `1/s` rate limit, `VER-SURF-33`).
pub struct SrxCapRing {
    startup_record: Option<UiTelemetryEvent>,
    ring: VecDeque<UiTelemetryEvent>,
    ring_bytes: usize,
    max_ring_bytes: usize,
    last_non_pinned_sec: Option<u64>,
    secrets: LinearSecretMatcher,
}

impl Default for SrxCapRing {
    fn default() -> Self {
        Self::new(MAX_SRXCAP_RING_BYTES)
    }
}

impl SrxCapRing {
    /// Creates a bounded `.srxcap` capture ring.
    pub fn new(max_ring_bytes: usize) -> Self {
        Self {
            startup_record: None,
            ring: VecDeque::new(),
            ring_bytes: 0,
            max_ring_bytes: max_ring_bytes.min(MAX_SRXCAP_RING_BYTES),
            last_non_pinned_sec: None,
            secrets: LinearSecretMatcher::new(),
        }
    }

    /// Exports metadata lines after failing closed on any secret canary (`INV-GUI-11`, `VER-SURF-33`).
    pub fn export_lines(&self) -> Result<Vec<String>, SurfaceError> {
        let mut out = Vec::new();
        if let Some(s) = &self.startup_record {
            let line = format!("[startup] {} {}", s.category, s.detail);
            if matches!(
                self.secrets.scan(line.as_bytes()),
                ScrubStatus::SecretFound { .. }
            ) {
                return Err(SurfaceError::SecretBlocked);
            }
            out.push(line);
        }
        for ev in &self.ring {
            let line = format!("[{}] {} {}", ev.timestamp_sec, ev.category, ev.detail);
            if matches!(
                self.secrets.scan(line.as_bytes()),
                ScrubStatus::SecretFound { .. }
            ) {
                return Err(SurfaceError::SecretBlocked);
            }
            out.push(line);
        }
        Ok(out)
    }

    /// Returns total buffered non-pinned ring bytes.
    pub fn ring_bytes(&self) -> usize {
        self.ring_bytes
    }
}

impl UiTelemetrySink for SrxCapRing {
    fn record(&mut self, mut event: UiTelemetryEvent) {
        let (clean_detail, _) = self.secrets.redact(&event.detail);
        event.detail = clean_detail;
        if event.pinned_startup && self.startup_record.is_none() {
            self.startup_record = Some(event);
            return;
        }
        if self.last_non_pinned_sec == Some(event.timestamp_sec) {
            return;
        }
        self.last_non_pinned_sec = Some(event.timestamp_sec);
        let cost = event.category.len() + event.detail.len() + 16;
        while self.ring_bytes.saturating_add(cost) > self.max_ring_bytes {
            let Some(old) = self.ring.pop_front() else {
                break;
            };
            self.ring_bytes = self
                .ring_bytes
                .saturating_sub(old.category.len() + old.detail.len() + 16);
        }
        self.ring_bytes = self.ring_bytes.saturating_add(cost);
        self.ring.push_back(event);
    }
}

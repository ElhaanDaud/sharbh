//! `MCP Apps` (`ui://`) host with frame/rate caps and `.srxcap` telemetry ring (`VER-SURF-07, 33`).

use crate::SurfaceError;
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use std::collections::{BTreeMap, VecDeque};

/// Maximum single `MCP Apps` message payload (`64 KiB`, `INV-SURF-04`).
pub const MAX_WIDGET_FRAME_BYTES: usize = 64 * 1024;
/// Maximum `MCP Apps` message rate (`30 msg/s`, `INV-SURF-04`).
pub const MAX_WIDGET_MSGS_PER_SEC: u32 = 30;
/// Maximum simultaneously mounted `MCP Apps` widgets.
pub const MAX_ACTIVE_WIDGET_MOUNTS: usize = 64;
/// Maximum widget title byte length.
pub const MAX_WIDGET_TITLE_BYTES: usize = 128;
/// Maximum widget MIME type byte length.
pub const MAX_WIDGET_MIME_BYTES: usize = 128;
/// Maximum TUI fallback nodes permitted in one widget manifest.
pub const MAX_WIDGET_FALLBACK_NODES: usize = 256;
/// Maximum requested capabilities permitted in one widget manifest.
pub const MAX_WIDGET_CAPABILITIES: usize = 16;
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
    window_sec: Option<u64>,
    msg_count: u32,
}

fn is_bidi_override(ch: char) -> bool {
    matches!(
        ch,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn validate_widget_uri(uri: &str) -> Result<(), SurfaceError> {
    let invalid = || SurfaceError::InvalidWidgetUri {
        uri: uri.to_owned(),
    };
    if uri.len() > 256 {
        return Err(invalid());
    }
    let Some(rest) = uri.strip_prefix("ui://") else {
        return Err(invalid());
    };
    if rest.is_empty() {
        return Err(invalid());
    }
    if uri
        .chars()
        .any(|c| c.is_control() || is_bidi_override(c) || c.is_whitespace())
        || uri.bytes().any(|b| matches!(b, b'\\' | b'?' | b'#'))
    {
        return Err(invalid());
    }
    let lower = uri.to_ascii_lowercase();
    if lower.contains("%2e")
        || lower.contains("%2f")
        || lower.contains("%5c")
        || lower.contains("%00")
    {
        return Err(invalid());
    }
    if rest
        .split('/')
        .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(invalid());
    }
    Ok(())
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
        validate_widget_uri(&manifest.uri.0)?;
        if manifest.title.trim().is_empty()
            || manifest.title.len() > MAX_WIDGET_TITLE_BYTES
            || manifest
                .title
                .chars()
                .any(|c| c.is_control() || is_bidi_override(c))
        {
            return Err(SurfaceError::Platform(
                "widget manifest title invalid".to_owned(),
            ));
        }
        if manifest.tui_fallback.len() > MAX_WIDGET_FALLBACK_NODES
            || manifest.requested_caps.len() > MAX_WIDGET_CAPABILITIES
        {
            return Err(SurfaceError::Platform(
                "widget manifest exceeds node or capability cap".to_owned(),
            ));
        }
        let mime = manifest.mime_type.as_str();
        if mime.trim().is_empty()
            || mime.len() > MAX_WIDGET_MIME_BYTES
            || mime
                .chars()
                .any(|c| c.is_control() || is_bidi_override(c) || c == '<' || c == '>')
        {
            return Err(SurfaceError::Platform(
                "widget manifest mime_type rejected".to_owned(),
            ));
        }
        let essence = mime
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if !matches!(
            essence.as_str(),
            "text/html"
                | "application/json"
                | "application/vnd.mcp-app+html"
                | "application/vnd.mcp-app+json"
                | "application/vnd.srx.fallback+json"
        ) {
            return Err(SurfaceError::Platform(
                "widget manifest mime_type rejected".to_owned(),
            ));
        }
        if self.mounts.len() >= MAX_ACTIVE_WIDGET_MOUNTS {
            return Err(SurfaceError::Platform(format!(
                "widget mount limit reached ({MAX_ACTIVE_WIDGET_MOUNTS})"
            )));
        }
        let id = loop {
            self.next_id = self.next_id.wrapping_add(1);
            if self.next_id != 0 && !self.mounts.contains_key(&self.next_id) {
                break self.next_id;
            }
        };
        self.mounts.insert(
            id,
            MountedWidget {
                manifest,
                window_sec: None,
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
        let effective_cap = if entry.manifest.max_payload_bytes == 0 {
            MAX_WIDGET_FRAME_BYTES
        } else {
            entry.manifest.max_payload_bytes.min(MAX_WIDGET_FRAME_BYTES)
        };
        if json_bytes.len() > effective_cap {
            return Err(SurfaceError::WidgetFrameTooLarge {
                bytes: json_bytes.len(),
                cap: effective_cap,
            });
        }
        match entry.window_sec {
            None => {
                entry.window_sec = Some(window_sec);
                entry.msg_count = 0;
            }
            Some(prev) if window_sec > prev => {
                entry.window_sec = Some(window_sec);
                entry.msg_count = 0;
            }
            Some(_) => {}
        }
        entry.msg_count = entry.msg_count.saturating_add(1);
        if entry.msg_count > MAX_WIDGET_MSGS_PER_SEC {
            // Terminate flooding widget immediately (INV-SURF-04, VER-SURF-07).
            self.mounts.remove(&mount_id);
            return Err(SurfaceError::WidgetRateLimited { mount_id });
        }
        serde_json::from_slice::<serde_json::Value>(json_bytes)
            .map_err(|e| SurfaceError::Platform(format!("invalid widget JSON payload: {e}")))?;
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

fn sanitize_single_line(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ch == '\r' || ch == '\n' {
            out.push(' ');
        } else if !ch.is_control() && !is_bidi_override(ch) {
            out.push(ch);
        }
    }
    out
}

impl UiTelemetrySink for SrxCapRing {
    fn record(&mut self, mut event: UiTelemetryEvent) {
        let stripped_category = crate::overlay::strip_unsafe_before_redact(&event.category);
        let (clean_category, _) = self.secrets.redact(&stripped_category);
        event.category = sanitize_single_line(&clean_category);
        let stripped_detail = crate::overlay::strip_unsafe_before_redact(&event.detail);
        let (clean_detail, _) = self.secrets.redact(&stripped_detail);
        event.detail = sanitize_single_line(&clean_detail);
        let cost = event
            .category
            .len()
            .saturating_add(event.detail.len())
            .saturating_add(16);
        if event.pinned_startup && self.startup_record.is_none() {
            if cost <= self.max_ring_bytes {
                self.startup_record = Some(event);
            }
            return;
        }
        if cost > self.max_ring_bytes {
            return;
        }
        if self
            .last_non_pinned_sec
            .is_some_and(|prev| event.timestamp_sec <= prev)
        {
            return;
        }
        self.last_non_pinned_sec = Some(event.timestamp_sec);
        while self.ring_bytes.saturating_add(cost) > self.max_ring_bytes {
            let Some(old) = self.ring.pop_front() else {
                break;
            };
            self.ring_bytes = self.ring_bytes.saturating_sub(
                old.category
                    .len()
                    .saturating_add(old.detail.len())
                    .saturating_add(16),
            );
        }
        self.ring_bytes = self.ring_bytes.saturating_add(cost);
        self.ring.push_back(event);
    }
}

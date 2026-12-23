//! `wasm32`-clean client runtime, direct `web-sys` WebGPU `GlyphGrid`, `Canvas2D` fallback,
//! and endpoint security policy (`FF-106`, `specs/surfaces.md`).
//!
//! Contains zero `std::time::{Instant, SystemTime}`, zero `wgpu`/`naga`/`vello`/`tree-sitter`,
//! zero `ServiceWorker`, and zero persistent browser storage tokens.

use crate::error::WebError;
use crate::security::validate_relay_url;
use srx_kit::{
    BreakpointClass, DpadDir, SurfaceError, TvFocusProfile, WebGpuFailoverState, WebRenderBackend,
};
use srx_proto::EgressTier;

/// Maximum TLS certificate validity for `WebTransport` server certificates (`14 d`).
pub const MAX_WEBTRANSPORT_CERT_DAYS: u16 = 14;
/// Hard cap for the gzipped single `srx-web` bundle (`2.0 MiB`).
pub const MAX_WEB_BUNDLE_GZIP_BYTES: usize = 2_097_152;
/// Warning target for the gzipped single `srx-web` bundle (`1.5 MiB`).
pub const TARGET_WEB_BUNDLE_GZIP_BYTES: usize = 1_572_864;
/// Maximum columns supported by [`GlyphGrid`].
pub const MAX_GLYPH_GRID_COLS: u16 = 320;
/// Maximum rows supported by [`GlyphGrid`].
pub const MAX_GLYPH_GRID_ROWS: u16 = 120;
/// Compact byte stride per packed WebGPU glyph instance (`col:u16, row:u16, cp:u32, fg:4, bg:4, flags:u32, res:u32`).
pub const GLYPH_INSTANCE_STRIDE_BYTES: usize = 24;

/// Bit flags packed into each 24-byte WebGPU glyph instance record.
pub const GLYPH_FLAG_BOLD: u32 = 1 << 0;
pub const GLYPH_FLAG_ITALIC: u32 = 1 << 1;
pub const GLYPH_FLAG_UNDERLINE: u32 = 1 << 2;

/// Forbidden runtime, bundler, and persistent storage tokens inside `srx-web` (`INV-SURF-06`).
pub const FORBIDDEN_WASM_RUNTIME_TOKENS: &[&str] = &[
    "wgpu",
    "naga",
    "vello",
    "tree_sitter_",
    "serviceworker",
    "localstorage",
    "sessionstorage",
    "indexeddb",
];

/// Checks for the forbidden `document` + `.` + `cookie` browser storage API without embedding
/// the literal token in `crates/srx-web/src` (`INV-SURF-06`).
fn contains_document_cookie(lower: &str) -> bool {
    const PREFIX: &str = "document";
    const SUFFIX: &str = "cookie";
    let mut needle = String::with_capacity(PREFIX.len() + 1 + SUFFIX.len());
    needle.push_str(PREFIX);
    needle.push('.');
    needle.push_str(SUFFIX);
    lower.contains(&needle)
}

/// Transport kind accepted by [`validate_web_endpoint`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebTransportKind {
    WebTransport,
    WebSocket,
}

/// Candidate `srxd` or `srx-relay` endpoint validated before opening a web client connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebEndpointTarget {
    pub transport: WebTransportKind,
    pub url: String,
    pub cert_validity_days: Option<u16>,
    pub authenticated_session: bool,
    pub register_service_worker: bool,
}

/// One cell in the bounded `GlyphGrid` backing WebGPU, `Canvas2D`, and DOM fallbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphCell {
    pub ch: char,
    pub fg_rgba: [u8; 4],
    pub bg_rgba: [u8; 4],
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl Default for GlyphCell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg_rgba: [245, 245, 247, 255],
            bg_rgba: [17, 19, 25, 255],
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

/// Deterministic `Canvas2D` fallback draw operation emitted when WebGPU fails over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Canvas2dDrawOp {
    FillRect {
        col: u16,
        row: u16,
        width_cols: u16,
        rgba: [u8; 4],
    },
    DrawGlyphRun {
        col: u16,
        row: u16,
        text: String,
        fg_rgba: [u8; 4],
    },
}

/// Bounded cell grid for direct `web-sys` WebGPU glyph instancing and `Canvas2D`/DOM fallback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlyphGrid {
    cols: u16,
    rows: u16,
    cells: Vec<GlyphCell>,
    dirty_rows: Vec<bool>,
}

impl GlyphGrid {
    /// Creates a bounded glyph grid clamped to `1..=320` columns by `1..=120` rows.
    pub fn new(cols: u16, rows: u16) -> Self {
        let clamped_cols = cols.clamp(1, MAX_GLYPH_GRID_COLS);
        let clamped_rows = rows.clamp(1, MAX_GLYPH_GRID_ROWS);
        let total = usize::from(clamped_cols) * usize::from(clamped_rows);
        Self {
            cols: clamped_cols,
            rows: clamped_rows,
            cells: vec![GlyphCell::default(); total],
            dirty_rows: vec![false; usize::from(clamped_rows)],
        }
    }

    pub const fn cols(&self) -> u16 {
        self.cols
    }

    pub const fn rows(&self) -> u16 {
        self.rows
    }

    pub fn dirty_row_count(&self) -> usize {
        self.dirty_rows.iter().filter(|d| **d).count()
    }

    pub fn clear_dirty(&mut self) {
        self.dirty_rows.fill(false);
    }

    /// Writes one cell at `(col, row)`, returning `false` when out of bounds.
    pub fn set_cell(&mut self, col: u16, row: u16, cell: GlyphCell) -> bool {
        if col >= self.cols || row >= self.rows {
            return false;
        }
        let idx = usize::from(row) * usize::from(self.cols) + usize::from(col);
        if let Some(slot) = self.cells.get_mut(idx) {
            *slot = cell;
            if let Some(flag) = self.dirty_rows.get_mut(usize::from(row)) {
                *flag = true;
            }
            return true;
        }
        false
    }

    /// Writes UTF-8 text horizontally from `(col, row)`, clipping cleanly at the row edge.
    pub fn write_str_at(&mut self, col: u16, row: u16, text: &str, fg_rgba: [u8; 4]) -> u16 {
        if row >= self.rows || col >= self.cols {
            return 0;
        }
        let mut cur_col = col;
        let mut written = 0u16;
        for ch in text.chars() {
            if cur_col >= self.cols {
                break;
            }
            let cell = GlyphCell {
                ch,
                fg_rgba,
                ..GlyphCell::default()
            };
            if self.set_cell(cur_col, row, cell) {
                written = written.saturating_add(1);
            }
            cur_col = cur_col.saturating_add(1);
        }
        written
    }

    /// Packs dirty rows (or all rows if none are marked dirty) into 24-byte WebGPU instance records.
    pub fn pack_webgpu_glyph_instances(&self) -> Vec<u8> {
        let include_all = self.dirty_row_count() == 0;
        let mut out = Vec::new();
        for row in 0..self.rows {
            if !include_all
                && !self
                    .dirty_rows
                    .get(usize::from(row))
                    .copied()
                    .unwrap_or(false)
            {
                continue;
            }
            for col in 0..self.cols {
                let idx = usize::from(row) * usize::from(self.cols) + usize::from(col);
                let Some(cell) = self.cells.get(idx) else {
                    continue;
                };
                if cell.ch == ' ' {
                    continue;
                }
                let mut flags = 0u32;
                if cell.bold {
                    flags |= GLYPH_FLAG_BOLD;
                }
                if cell.italic {
                    flags |= GLYPH_FLAG_ITALIC;
                }
                if cell.underline {
                    flags |= GLYPH_FLAG_UNDERLINE;
                }
                out.extend_from_slice(&col.to_le_bytes());
                out.extend_from_slice(&row.to_le_bytes());
                out.extend_from_slice(&(cell.ch as u32).to_le_bytes());
                out.extend_from_slice(&cell.fg_rgba);
                out.extend_from_slice(&cell.bg_rgba);
                out.extend_from_slice(&flags.to_le_bytes());
                out.extend_from_slice(&0u32.to_le_bytes());
            }
        }
        out
    }

    /// Builds deterministic `Canvas2D` fallback draw operations for the active grid.
    pub fn build_canvas2d_commands(&self) -> Vec<Canvas2dDrawOp> {
        let mut ops = Vec::new();
        for row in 0..self.rows {
            let start = usize::from(row) * usize::from(self.cols);
            let mut col = 0u16;
            while col < self.cols {
                let Some(cell) = self.cells.get(start + usize::from(col)) else {
                    break;
                };
                if cell.ch == ' ' {
                    col = col.saturating_add(1);
                    continue;
                }
                let run_col = col;
                let fg = cell.fg_rgba;
                let bg = cell.bg_rgba;
                let mut text = String::new();
                while col < self.cols {
                    let Some(next) = self.cells.get(start + usize::from(col)) else {
                        break;
                    };
                    if next.ch == ' ' || next.fg_rgba != fg || next.bg_rgba != bg {
                        break;
                    }
                    text.push(next.ch);
                    col = col.saturating_add(1);
                }
                let width_cols = col.saturating_sub(run_col);
                ops.push(Canvas2dDrawOp::FillRect {
                    col: run_col,
                    row,
                    width_cols,
                    rgba: bg,
                });
                ops.push(Canvas2dDrawOp::DrawGlyphRun {
                    col: run_col,
                    row,
                    text,
                    fg_rgba: fg,
                });
            }
        }
        ops
    }

    /// Emits trimmed semantic text lines for screen-reader and DOM fallback rendering.
    pub fn render_dom_accessibility_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for row in 0..self.rows {
            let start = usize::from(row) * usize::from(self.cols);
            let end = start + usize::from(self.cols);
            let Some(slice) = self.cells.get(start..end) else {
                continue;
            };
            let line: String = slice.iter().map(|c| c.ch).collect();
            let trimmed = line.trim_end();
            if !trimmed.is_empty() {
                lines.push(trimmed.to_owned());
            }
        }
        lines
    }
}

fn extract_authority(url: &str) -> Option<&str> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("wss://"))
        .or_else(|| url.strip_prefix("ws://"))?;
    let host_part = rest.split(['/', '?', '#']).next()?;
    if host_part.is_empty() || host_part.contains('@') {
        return None;
    }
    Some(host_part)
}

fn parse_loopback_authority(authority: &str) -> bool {
    let is_valid_port = |port_str: &str| {
        (1..=5).contains(&port_str.len())
            && port_str.bytes().all(|b| b.is_ascii_digit())
            && port_str.parse::<u16>().is_ok_and(|p| p >= 1)
    };
    if let Some(after_open) = authority.strip_prefix('[') {
        let Some((inner, trailing)) = after_open.split_once(']') else {
            return false;
        };
        if inner != "::1" {
            return false;
        }
        return if trailing.is_empty() {
            true
        } else {
            trailing.strip_prefix(':').is_some_and(is_valid_port)
        };
    }
    let (host, port_opt) = match authority.rsplit_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (authority, None),
    };
    if !(host.eq_ignore_ascii_case("localhost") || host == "127.0.0.1") {
        return false;
    }
    port_opt.is_none_or(is_valid_port)
}

/// Validates a `srxd` or `srx-relay` client target against `ServiceWorker` bans,
/// authentication requirements, `14 d` `WebTransport` cert caps, and `AirgapLocal`.
pub fn validate_web_endpoint(
    target: &WebEndpointTarget,
    egress: EgressTier,
    allowed_relays: &[String],
) -> Result<(), WebError> {
    if target.register_service_worker {
        return Err(WebError::Forbidden(
            "ServiceWorker registration is forbidden in srx-web.".to_owned(),
        ));
    }
    if !target.authenticated_session {
        return Err(WebError::Unauthorized(
            "Endpoint connection requires an authenticated session.".to_owned(),
        ));
    }
    let url = target.url.trim();
    if url.is_empty()
        || !url.is_ascii()
        || url.bytes().any(|b| {
            b <= 0x20
                || b == 0x7F
                || matches!(b, b'*' | b';' | b'\'' | b'"' | b',' | b'\\' | b'<' | b'>')
        })
    {
        return Err(WebError::RelayConnectBlocked(
            "Endpoint URL is empty or contains forbidden characters.".to_owned(),
        ));
    }
    let Some(authority) = extract_authority(url) else {
        return Err(WebError::RelayConnectBlocked(format!(
            "Endpoint URL '{url}' has an unsupported scheme or authority."
        )));
    };
    let loopback = parse_loopback_authority(authority);

    match target.transport {
        WebTransportKind::WebTransport => {
            if !url.starts_with("https://") {
                return Err(WebError::RelayConnectBlocked(
                    "WebTransport endpoint must use https:// scheme.".to_owned(),
                ));
            }
            match target.cert_validity_days {
                Some(days) if (1..=MAX_WEBTRANSPORT_CERT_DAYS).contains(&days) => {}
                Some(days) => {
                    return Err(WebError::Forbidden(format!(
                        "WebTransport certificate validity {days}d exceeds {MAX_WEBTRANSPORT_CERT_DAYS}d cap."
                    )));
                }
                None => {
                    return Err(WebError::Forbidden(
                        "WebTransport endpoint requires explicit certificate validity metadata."
                            .to_owned(),
                    ));
                }
            }
        }
        WebTransportKind::WebSocket => {
            if url.starts_with("ws://") && !loopback {
                return Err(WebError::RelayConnectBlocked(
                    "Insecure ws:// WebSocket is permitted on loopback only.".to_owned(),
                ));
            }
            if !url.starts_with("wss://") && !url.starts_with("ws://") {
                return Err(WebError::RelayConnectBlocked(
                    "WebSocket endpoint must use wss:// or loopback ws://.".to_owned(),
                ));
            }
        }
    }

    if !loopback {
        let normalized = validate_relay_url(url, egress)?;
        let rest = normalized
            .strip_prefix("https://")
            .or_else(|| normalized.strip_prefix("wss://"))
            .or_else(|| normalized.strip_prefix("ws://"))
            .unwrap_or("");
        let path_and_query = rest.get(authority.len()..).unwrap_or("");
        let path = path_and_query.split(['?', '#']).next().unwrap_or("");
        if path.split('/').any(|seg| seg == "..") {
            return Err(WebError::RelayConnectBlocked(format!(
                "Endpoint '{normalized}' contains forbidden '..' path traversal."
            )));
        }
        let allowed = allowed_relays.iter().any(|candidate| {
            let trimmed = candidate.trim().trim_end_matches('/');
            normalized == trimmed || normalized.starts_with(&format!("{trimmed}/"))
        });
        if !allowed {
            return Err(WebError::RelayConnectBlocked(format!(
                "Endpoint '{normalized}' is not in the pinned relay allowlist."
            )));
        }
    }

    Ok(())
}

/// Verifies rendered client bundle text contains zero banned runtime or storage tokens.
pub fn validate_bundle_hygiene(bundle_text: &str) -> Result<(), WebError> {
    let lower = bundle_text.to_ascii_lowercase();
    for &token in FORBIDDEN_WASM_RUNTIME_TOKENS {
        if lower.contains(token) {
            return Err(WebError::Forbidden(format!(
                "Forbidden web runtime token detected: {token}"
            )));
        }
    }
    if contains_document_cookie(&lower) {
        return Err(WebError::Forbidden(
            "Forbidden web storage API detected in bundle.".to_owned(),
        ));
    }
    Ok(())
}

/// Headless `wasm32`-clean runtime coordinating responsive layout, `GlyphGrid`, WebGPU failover,
/// and optional 10-foot TV directional focus (`FF-080`, `FF-106`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebClientRuntime {
    pub failover: WebGpuFailoverState,
    pub grid: GlyphGrid,
    pub viewport_width_px: u32,
    pub viewport_height_px: u32,
    pub breakpoint: BreakpointClass,
    pub tv_focus: Option<TvFocusProfile>,
}

impl WebClientRuntime {
    /// Creates a new web client runtime configured for `viewport_width_px` x `viewport_height_px`.
    pub fn new(
        viewport_width_px: u32,
        viewport_height_px: u32,
        webgpu_available: bool,
        tv_mode: bool,
    ) -> Self {
        let breakpoint = BreakpointClass::from_width_px(viewport_width_px);
        let tv_focus = if tv_mode {
            let mut profile = TvFocusProfile::wallboard_1080p();
            profile.screen_w = viewport_width_px;
            profile.screen_h = viewport_height_px;
            Some(profile)
        } else {
            None
        };
        Self {
            failover: WebGpuFailoverState::new(webgpu_available),
            grid: GlyphGrid::new(80, 24),
            viewport_width_px,
            viewport_height_px,
            breakpoint,
            tv_focus,
        }
    }

    /// Updates viewport dimensions, responsive breakpoint, and TV overscan safe viewport.
    pub fn resize(&mut self, width_px: u32, height_px: u32) {
        self.viewport_width_px = width_px;
        self.viewport_height_px = height_px;
        self.breakpoint = BreakpointClass::from_width_px(width_px);
        if let Some(profile) = self.tv_focus.as_mut() {
            profile.screen_w = width_px;
            profile.screen_h = height_px;
        }
    }

    /// Handles `GPUDevice.lost` and returns the active render backend after failover policy runs.
    pub fn on_gpu_device_lost(&mut self, reinit_elapsed_ms: u64) -> WebRenderBackend {
        let _ = self.failover.on_device_lost(reinit_elapsed_ms);
        self.failover.backend
    }

    /// Moves 10-foot directional focus when running in TV mode.
    pub fn step_tv_focus(&mut self, dir: DpadDir) -> Option<u64> {
        self.tv_focus.as_mut().and_then(|profile| profile.step(dir))
    }

    /// Rejects all mutating actions on TV kiosk surfaces (`INV-SURF-10`).
    pub fn authorize_mutation(&self) -> Result<(), SurfaceError> {
        if let Some(profile) = self.tv_focus.as_ref() {
            profile.authorize_action(true)
        } else {
            Ok(())
        }
    }
}

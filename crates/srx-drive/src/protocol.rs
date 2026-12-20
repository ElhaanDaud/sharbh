//! Isolated dev/CI drive protocol (`0x0E00..=0x0EFF`) and transport guards (`INV-GUI-10`).

use crate::pixeldiff::{
    ALL_THEME_IDS, PixelDiffConfig, RgbaImage, diff_images, render_swatch_sheet,
};
use serde::{Deserialize, Serialize};
use srx_icons::theme::{THEMES, ThemeId};
use srx_kit::{SurfaceError, WorkspaceMode};
use srx_ui::{DesktopShell, HeadlessDesktopBackend};
use std::time::Instant;
use thiserror::Error;

/// Inclusive lower bound for `srx-drive` opcodes.
pub const DRIVE_OPCODE_MIN: u16 = 0x0E00;
/// Inclusive upper bound for `srx-drive` opcodes.
pub const DRIVE_OPCODE_MAX: u16 = 0x0EFF;
/// Expected Unix socket permission bits (`0o600`).
pub const REQUIRED_UNIX_SOCKET_MODE: u32 = 0o600;
/// Maximum serialized `DriveRequest` size (`64 KiB`).
pub const MAX_DRIVE_REQUEST_BYTES: usize = 64 * 1024;
/// Maximum frame count accepted by `DriveRunner::run_bench`.
pub const MAX_DRIVE_FRAMES: u64 = 1_000_000;
/// Maximum morph cycle count accepted by `DriveRunner::run_morph_stability`.
pub const MAX_DRIVE_MORPH_CYCLES: usize = 10_000;

/// Errors returned by `srx-drive` protocol validation and execution.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DriveError {
    #[error("opcode {0:#06x} is outside the 0x0E00..=0x0EFF drive range")]
    InvalidOpcode(u16),
    #[error("forbidden drive transport endpoint: {0}")]
    ForbiddenTransport(String),
    #[error("insecure Unix socket mode {0:#o}; expected 0o600")]
    InsecureSocketMode(u32),
    #[error("synthetic Cedar ApprovalReceipt signing is forbidden (INV-GUI-10)")]
    SyntheticReceiptForbidden,
    #[error("image dimension mismatch: {lhs_w}x{lhs_h} vs {rhs_w}x{rhs_h}")]
    DimensionMismatch {
        lhs_w: u32,
        lhs_h: u32,
        rhs_w: u32,
        rhs_h: u32,
    },
    #[error("surface error: {0}")]
    Surface(String),
    #[error("codec error: {0}")]
    Codec(String),
}

impl From<SurfaceError> for DriveError {
    fn from(value: SurfaceError) -> Self {
        Self::Surface(value.to_string())
    }
}

/// Canonical `srx-drive` opcode space (`0x0E00..=0x0EFF`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u16)]
pub enum DriveOpcode {
    Ping = 0x0E00,
    RenderFrame = 0x0E01,
    MorphWorkspace = 0x0E02,
    DiffFrames = 0x0E03,
    SwatchAudit = 0x0E04,
    Benchmark = 0x0E05,
    /// Explicitly rejected by [`DriveTransportGuard`] (`INV-GUI-10`).
    SubmitSyntheticReceipt = 0x0E0F,
}

impl DriveOpcode {
    /// Returns the raw `u16` opcode value.
    pub const fn as_u16(self) -> u16 {
        self as u16
    }

    /// Parses a raw opcode, rejecting values outside `0x0E00..=0x0EFF`.
    pub const fn from_u16(raw: u16) -> Option<Self> {
        match raw {
            0x0E00 => Some(Self::Ping),
            0x0E01 => Some(Self::RenderFrame),
            0x0E02 => Some(Self::MorphWorkspace),
            0x0E03 => Some(Self::DiffFrames),
            0x0E04 => Some(Self::SwatchAudit),
            0x0E05 => Some(Self::Benchmark),
            0x0E0F => Some(Self::SubmitSyntheticReceipt),
            _ => None,
        }
    }
}

/// Serializable drive request envelope encoded with `postcard`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriveRequest {
    pub opcode: u16,
    pub payload: Vec<u8>,
}

impl DriveRequest {
    /// Encodes the request into `postcard` bytes after checking the payload size ceiling.
    pub fn encode(&self) -> Result<Vec<u8>, DriveError> {
        if self.payload.len() > MAX_DRIVE_REQUEST_BYTES {
            return Err(DriveError::Codec(format!(
                "drive payload exceeds {MAX_DRIVE_REQUEST_BYTES} B cap"
            )));
        }
        postcard::to_stdvec(self).map_err(|e| DriveError::Codec(e.to_string()))
    }

    /// Decodes a request from `postcard` bytes and verifies size, opcode, and security bounds.
    pub fn decode(bytes: &[u8]) -> Result<Self, DriveError> {
        if bytes.len() > MAX_DRIVE_REQUEST_BYTES {
            return Err(DriveError::Codec(format!(
                "drive frame exceeds {MAX_DRIVE_REQUEST_BYTES} B cap"
            )));
        }
        let req: Self =
            postcard::from_bytes(bytes).map_err(|e| DriveError::Codec(e.to_string()))?;
        let Some(opcode) = DriveOpcode::from_u16(req.opcode) else {
            return Err(DriveError::InvalidOpcode(req.opcode));
        };
        if opcode == DriveOpcode::SubmitSyntheticReceipt {
            return Err(DriveError::SyntheticReceiptForbidden);
        }
        if req.payload.len() > MAX_DRIVE_REQUEST_BYTES {
            return Err(DriveError::Codec(format!(
                "drive payload exceeds {MAX_DRIVE_REQUEST_BYTES} B cap"
            )));
        }
        Ok(req)
    }
}

/// Transport and security boundary validator for `srx-drive` (`INV-GUI-10`).
#[derive(Debug, Default, Clone, Copy)]
pub struct DriveTransportGuard;

impl DriveTransportGuard {
    /// Creates a new transport guard.
    pub const fn new() -> Self {
        Self
    }

    /// Blocks network transports and accepts only local absolute Unix domain socket paths.
    pub fn validate_endpoint(&self, endpoint: &str) -> Result<(), DriveError> {
        if endpoint.is_empty()
            || endpoint.bytes().any(|b| b < 0x20 || b == 0x7F)
            || endpoint.chars().any(char::is_whitespace)
        {
            return Err(DriveError::ForbiddenTransport(endpoint.to_owned()));
        }
        let path = endpoint.strip_prefix("unix://").unwrap_or(endpoint);
        if !path.starts_with('/')
            || path.starts_with("//")
            || path.ends_with('/')
            || path.len() < 2
            || path.len() > 104
            || path.split('/').any(|seg| seg == "..")
        {
            return Err(DriveError::ForbiddenTransport(endpoint.to_owned()));
        }
        Ok(())
    }

    /// Verifies that a Unix socket uses strict owner-only `0o600` permissions with no special bits.
    pub fn validate_unix_mode(&self, mode: u32) -> Result<(), DriveError> {
        let perms = mode & 0o7777;
        if perms != REQUIRED_UNIX_SOCKET_MODE {
            return Err(DriveError::InsecureSocketMode(perms));
        }
        Ok(())
    }

    /// Enforces `0x0E00..=0x0EFF` bounds and forbids synthetic `Cedar` `ApprovalReceipt` opcodes.
    pub fn authorize_opcode(&self, raw: u16) -> Result<DriveOpcode, DriveError> {
        if !(DRIVE_OPCODE_MIN..=DRIVE_OPCODE_MAX).contains(&raw) {
            return Err(DriveError::InvalidOpcode(raw));
        }
        let opcode = DriveOpcode::from_u16(raw).ok_or(DriveError::InvalidOpcode(raw))?;
        if opcode == DriveOpcode::SubmitSyntheticReceipt {
            return Err(DriveError::SyntheticReceiptForbidden);
        }
        Ok(opcode)
    }
}

/// Result of running repeated workspace morph cycles (`VER-SURF-26`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MorphStabilityReport {
    pub cycles: usize,
    pub mode_diff_ratio: f64,
    pub webviews: usize,
}

/// Result of rendering and comparing all 7 curated theme swatch sheets (`VER-SURF-66`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwatchAuditReport {
    pub theme_count: usize,
    pub distinct_sheets: usize,
    pub slugs: Vec<&'static str>,
}

/// Result of a headless frame benchmark run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BenchReport {
    pub frames: u64,
    pub elapsed_ms: u128,
    pub theme_slug: &'static str,
}

/// Headless driver orchestrating smoke, swatch, and benchmark runs without network sockets.
#[derive(Debug, Default, Clone, Copy)]
pub struct DriveRunner;

impl DriveRunner {
    /// Creates a new headless drive runner.
    pub const fn new() -> Self {
        Self
    }

    /// Executes `cycles` morph transitions and verifies `ThreadFirst` and `IdeFull` frames differ.
    pub fn run_morph_stability(
        &self,
        shell: &mut DesktopShell,
        cycles: usize,
    ) -> Result<MorphStabilityReport, DriveError> {
        if cycles == 0 || cycles > MAX_DRIVE_MORPH_CYCLES {
            return Err(DriveError::Surface(format!(
                "morph cycles must be between 1 and {MAX_DRIVE_MORPH_CYCLES}"
            )));
        }
        let before = RgbaImage::from_frame(shell.render_frame(0)?);
        let mut expected_mode = shell.layout.mode;
        for _ in 0..cycles {
            let next = shell.morph_workspace();
            if next == expected_mode {
                return Err(DriveError::Surface("morph did not toggle mode".to_owned()));
            }
            expected_mode = next;
        }
        // Toggle once more if cycles is even so we compare distinct modes.
        if shell.layout.mode == WorkspaceMode::ThreadFirst {
            let _ = shell.morph_workspace();
        }
        let after = RgbaImage::from_frame(shell.render_frame(0)?);
        let diff = diff_images(&before, &after, PixelDiffConfig::default())?;
        if diff.changed_pixels == 0 {
            return Err(DriveError::Surface(
                "morph produced identical frames for ThreadFirst and IdeFull".to_owned(),
            ));
        }
        Ok(MorphStabilityReport {
            cycles,
            mode_diff_ratio: diff.changed_ratio,
            webviews: shell.webview_count(),
        })
    }

    /// Renders swatch sheets for all 7 curated themes and confirms every theme is distinct.
    pub fn run_swatch_audit(&self) -> Result<SwatchAuditReport, DriveError> {
        let mut sheets = Vec::with_capacity(ALL_THEME_IDS.len());
        let mut slugs = Vec::with_capacity(ALL_THEME_IDS.len());
        for theme_id in ALL_THEME_IDS {
            let spec = THEMES[theme_id.index()][0];
            sheets.push(render_swatch_sheet(spec));
            slugs.push(theme_id.slug());
        }
        let mut distinct = 0usize;
        for (i, sheet) in sheets.iter().enumerate() {
            let duplicate = sheets[..i].iter().any(|prev| prev.pixels == sheet.pixels);
            if !duplicate {
                distinct += 1;
            }
        }
        Ok(SwatchAuditReport {
            theme_count: sheets.len(),
            distinct_sheets: distinct,
            slugs,
        })
    }

    /// Executes a deterministic headless render benchmark.
    pub fn run_bench(&self, frames: u64, theme_id: ThemeId) -> Result<BenchReport, DriveError> {
        if frames == 0 || frames > MAX_DRIVE_FRAMES {
            return Err(DriveError::Surface(format!(
                "bench frames must be between 1 and {MAX_DRIVE_FRAMES}"
            )));
        }
        let mut shell =
            DesktopShell::new(Box::new(HeadlessDesktopBackend::default()), false, theme_id);
        let start = Instant::now();
        for idx in 0..frames {
            let _frame = shell.render_frame(idx)?;
        }
        Ok(BenchReport {
            frames,
            elapsed_ms: start.elapsed().as_millis(),
            theme_slug: theme_id.slug(),
        })
    }
}

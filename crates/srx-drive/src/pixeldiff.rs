//! Deterministic RGBA8 pixel diffing and 7-theme swatch sheets (`VER-SURF-66`).

use crate::protocol::DriveError;
use srx_icons::theme::{ThemeId, ThemeSpec};
use srx_ui::RgbaFrame;

/// All 7 curated Sharbh polarity themes audited by `srx-drive` (`VER-SURF-66`).
pub const ALL_THEME_IDS: [ThemeId; 7] = [
    ThemeId::Dark,
    ThemeId::Light,
    ThemeId::HcDark,
    ThemeId::HcLight,
    ThemeId::Parchment,
    ThemeId::Twilight,
    ThemeId::Oled,
];

/// Width in pixels of each swatch column inside a rendered theme sheet.
pub const SWATCH_CELL_WIDTH: u32 = 16;
/// Height in pixels of a rendered theme swatch sheet.
pub const SWATCH_SHEET_HEIGHT: u32 = 16;

/// Owned RGBA8 image buffer used by `srx-drive`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    /// Converts a [`RgbaFrame`] into an [`RgbaImage`].
    pub fn from_frame(frame: RgbaFrame) -> Self {
        Self {
            width: frame.width,
            height: frame.height,
            pixels: frame.pixels,
        }
    }

    /// Returns the total pixel count (`width * height`).
    pub const fn pixel_count(&self) -> usize {
        (self.width as usize).saturating_mul(self.height as usize)
    }
}

/// Threshold settings for deterministic pixel comparison.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelDiffConfig {
    pub channel_tolerance: u8,
    pub max_changed_ratio: f64,
}

impl Default for PixelDiffConfig {
    fn default() -> Self {
        Self {
            channel_tolerance: 0,
            max_changed_ratio: 0.0,
        }
    }
}

/// Summary produced by [`diff_images`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelDiffReport {
    pub total_pixels: usize,
    pub changed_pixels: usize,
    pub changed_ratio: f64,
    pub max_channel_delta: u8,
    pub passed: bool,
}

/// Compares two RGBA8 images pixel-by-pixel with per-channel tolerance.
pub fn diff_images(
    lhs: &RgbaImage,
    rhs: &RgbaImage,
    cfg: PixelDiffConfig,
) -> Result<PixelDiffReport, DriveError> {
    if lhs.width != rhs.width || lhs.height != rhs.height || lhs.pixels.len() != rhs.pixels.len() {
        return Err(DriveError::DimensionMismatch {
            lhs_w: lhs.width,
            lhs_h: lhs.height,
            rhs_w: rhs.width,
            rhs_h: rhs.height,
        });
    }
    let expected_bytes = (lhs.width as usize)
        .checked_mul(lhs.height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| DriveError::Surface("RGBA image byte size overflow".to_owned()))?;
    if lhs.pixels.len() != expected_bytes || rhs.pixels.len() != expected_bytes {
        return Err(DriveError::Surface(format!(
            "RGBA pixel buffer length mismatch: expected {expected_bytes} bytes"
        )));
    }
    let total_pixels = lhs.pixel_count();
    let mut changed_pixels = 0usize;
    let mut max_channel_delta = 0u8;

    let (lhs_chunks, _) = lhs.pixels.as_chunks::<4>();
    let (rhs_chunks, _) = rhs.pixels.as_chunks::<4>();
    for (a, b) in lhs_chunks.iter().zip(rhs_chunks.iter()) {
        let mut pixel_delta = 0u8;
        for ch in 0..4 {
            let d = a[ch].abs_diff(b[ch]);
            if d > pixel_delta {
                pixel_delta = d;
            }
        }
        if pixel_delta > max_channel_delta {
            max_channel_delta = pixel_delta;
        }
        if pixel_delta > cfg.channel_tolerance {
            changed_pixels += 1;
        }
    }

    let changed_ratio = if total_pixels == 0 {
        0.0
    } else {
        (changed_pixels as f64) / (total_pixels as f64)
    };
    Ok(PixelDiffReport {
        total_pixels,
        changed_pixels,
        changed_ratio,
        max_channel_delta,
        passed: changed_ratio <= cfg.max_changed_ratio,
    })
}

/// Renders a deterministic 7-band RGBA8 swatch sheet for one [`ThemeSpec`].
pub fn render_swatch_sheet(spec: &ThemeSpec) -> RgbaImage {
    let swatches = [
        spec.chrome.bg_canvas,
        spec.chrome.bg_recessed,
        spec.chrome.bg_elevated,
        spec.chrome.accent_primary,
        spec.chrome.status_pass,
        spec.chrome.status_warn,
        spec.chrome.status_fail,
    ];
    let width = (swatches.len() as u32) * SWATCH_CELL_WIDTH;
    let height = SWATCH_SHEET_HEIGHT;
    let mut pixels = vec![0u8; (width as usize) * (height as usize) * 4];

    for y in 0..height {
        for x in 0..width {
            let band = ((x / SWATCH_CELL_WIDTH) as usize).min(swatches.len() - 1);
            let color = swatches[band];
            let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
            pixels[idx] = color.r;
            pixels[idx + 1] = color.g;
            pixels[idx + 2] = color.b;
            pixels[idx + 3] = color.a;
        }
    }

    RgbaImage {
        width,
        height,
        pixels,
    }
}

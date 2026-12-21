//! Deterministic RGBA8 pixel comparison and 22-theme swatch sheets (`VER-SURF-66`).

use crate::protocol::DriveError;
use srx_icons::theme::{THEME_COUNT, ThemeId, ThemeSpec};
use srx_ui::RgbaFrame;

/// All 22 curated Sharbh Trinity schema v2 themes audited by `srx-drive` (`VER-SURF-66`).
pub const ALL_THEME_IDS: [ThemeId; THEME_COUNT] = ThemeId::ALL;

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

/// Maximum image width or height in pixels for pixel comparison (`16,384 px`).
pub const MAX_DIFF_IMAGE_DIM: u32 = 16_384;
/// Maximum RGBA8 buffer size per image (`64 MiB`).
pub const MAX_DIFF_IMAGE_BYTES: usize = 64 * 1024 * 1024;

/// Summary that [`diff_images`] returns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelDiffReport {
    pub total_pixels: usize,
    pub changed_pixels: usize,
    pub changed_ratio: f64,
    pub max_channel_delta: u8,
    pub passed: bool,
}

/// Inclusive bounds box around all changed pixels that [`diff_images_visual`] returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffBoundingBox {
    pub min_x: u32,
    pub min_y: u32,
    pub max_x: u32,
    pub max_y: u32,
}

impl DiffBoundingBox {
    /// Returns the inclusive width in pixels of the bounds box.
    pub const fn width(self) -> u32 {
        if self.max_x < self.min_x {
            0
        } else {
            self.max_x.saturating_sub(self.min_x).saturating_add(1)
        }
    }

    /// Returns the inclusive height in pixels of the bounds box.
    pub const fn height(self) -> u32 {
        if self.max_y < self.min_y {
            0
        } else {
            self.max_y.saturating_sub(self.min_y).saturating_add(1)
        }
    }
}

/// Output of a visual pixel diff: report, optional bounds box, and opaque heatmap (`FF-053`).
#[derive(Debug, Clone, PartialEq)]
pub struct PixelDiffVisual {
    pub report: PixelDiffReport,
    pub bounding_box: Option<DiffBoundingBox>,
    pub heatmap: RgbaImage,
}

fn validate_diff_inputs(
    lhs: &RgbaImage,
    rhs: &RgbaImage,
    cfg: PixelDiffConfig,
) -> Result<(usize, usize), DriveError> {
    if !cfg.max_changed_ratio.is_finite() || !(0.0..=1.0).contains(&cfg.max_changed_ratio) {
        return Err(DriveError::Surface(format!(
            "invalid max_changed_ratio {}: must be finite within 0.0..=1.0",
            cfg.max_changed_ratio
        )));
    }
    if lhs.width != rhs.width || lhs.height != rhs.height {
        return Err(DriveError::DimensionMismatch {
            lhs_w: lhs.width,
            lhs_h: lhs.height,
            rhs_w: rhs.width,
            rhs_h: rhs.height,
        });
    }
    if lhs.width == 0 || lhs.height == 0 {
        return Err(DriveError::Surface(
            "RGBA image dimensions must be non-zero".to_owned(),
        ));
    }
    if lhs.width > MAX_DIFF_IMAGE_DIM || lhs.height > MAX_DIFF_IMAGE_DIM {
        return Err(DriveError::Surface(format!(
            "RGBA image dimension {}x{} exceeds {MAX_DIFF_IMAGE_DIM} px cap",
            lhs.width, lhs.height
        )));
    }
    let total_pixels = (lhs.width as usize)
        .checked_mul(lhs.height as usize)
        .ok_or_else(|| DriveError::Surface("RGBA pixel count overflow".to_owned()))?;
    let expected_bytes = total_pixels
        .checked_mul(4)
        .ok_or_else(|| DriveError::Surface("RGBA byte size overflow".to_owned()))?;
    if expected_bytes > MAX_DIFF_IMAGE_BYTES {
        return Err(DriveError::Surface(format!(
            "RGBA image buffer {expected_bytes} bytes exceeds {MAX_DIFF_IMAGE_BYTES} byte cap"
        )));
    }
    if lhs.pixels.len() != expected_bytes || rhs.pixels.len() != expected_bytes {
        return Err(DriveError::Surface(format!(
            "RGBA buffer has wrong length: expected {expected_bytes} bytes"
        )));
    }
    Ok((total_pixels, expected_bytes))
}

/// Compares two RGBA8 images pixel-by-pixel with per-channel tolerance.
pub fn diff_images(
    lhs: &RgbaImage,
    rhs: &RgbaImage,
    cfg: PixelDiffConfig,
) -> Result<PixelDiffReport, DriveError> {
    let (total_pixels, _expected_bytes) = validate_diff_inputs(lhs, rhs, cfg)?;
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

/// Compares two RGBA8 images. Emits inclusive bounds and an opaque magenta/grayscale heatmap.
pub fn diff_images_visual(
    lhs: &RgbaImage,
    rhs: &RgbaImage,
    cfg: PixelDiffConfig,
) -> Result<PixelDiffVisual, DriveError> {
    let (total_pixels, expected_bytes) = validate_diff_inputs(lhs, rhs, cfg)?;
    let mut heatmap_pixels = Vec::new();
    heatmap_pixels
        .try_reserve_exact(expected_bytes)
        .map_err(|e| DriveError::Surface(format!("heatmap allocation failed: {e}")))?;

    let width = lhs.width;
    let mut changed_pixels = 0usize;
    let mut max_channel_delta = 0u8;
    let mut bbox: Option<DiffBoundingBox> = None;

    let (lhs_chunks, _) = lhs.pixels.as_chunks::<4>();
    let (rhs_chunks, _) = rhs.pixels.as_chunks::<4>();
    for (idx, (a, b)) in lhs_chunks.iter().zip(rhs_chunks.iter()).enumerate() {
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
            let x = (idx % (width as usize)) as u32;
            let y = (idx / (width as usize)) as u32;
            bbox = Some(match bbox {
                None => DiffBoundingBox {
                    min_x: x,
                    min_y: y,
                    max_x: x,
                    max_y: y,
                },
                Some(cur) => DiffBoundingBox {
                    min_x: cur.min_x.min(x),
                    min_y: cur.min_y.min(y),
                    max_x: cur.max_x.max(x),
                    max_y: cur.max_y.max(y),
                },
            });
            heatmap_pixels.extend_from_slice(&[255, 0, 128, 255]);
        } else {
            let luma =
                ((u16::from(a[0]) * 77 + u16::from(a[1]) * 150 + u16::from(a[2]) * 29) >> 8) as u8;
            let dim = luma / 3;
            heatmap_pixels.extend_from_slice(&[dim, dim, dim, 255]);
        }
    }

    let changed_ratio = if total_pixels == 0 {
        0.0
    } else {
        (changed_pixels as f64) / (total_pixels as f64)
    };
    let report = PixelDiffReport {
        total_pixels,
        changed_pixels,
        changed_ratio,
        max_channel_delta,
        passed: changed_ratio <= cfg.max_changed_ratio,
    };
    Ok(PixelDiffVisual {
        report,
        bounding_box: bbox,
        heatmap: RgbaImage {
            width: lhs.width,
            height: lhs.height,
            pixels: heatmap_pixels,
        },
    })
}

/// Renders a deterministic 7-band RGBA8 swatch sheet for one [`ThemeSpec`].
pub fn render_swatch_sheet(spec: &ThemeSpec) -> RgbaImage {
    let chrome = spec.chrome();
    let swatches = [
        chrome.bg_canvas,
        chrome.bg_recessed,
        chrome.bg_elevated,
        chrome.accent_primary,
        chrome.status_pass,
        chrome.status_warn,
        chrome.status_fail,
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

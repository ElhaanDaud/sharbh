//! Safe repository icon auto-detection and header validation (`FF-009`).
//!
//! Rejects SVG DTDs, entity bombs, `<script>`/`<foreignObject>`, external fetches,
//! inline event handlers, path traversal, and rasters exceeding `4096x4096`.

use core::fmt;

/// Maximum accepted SVG icon byte length (`256 KiB`).
pub const MAX_REPO_ICON_SVG_BYTES: usize = 256 * 1024;
/// Maximum accepted raster icon byte length (`4 MiB`).
pub const MAX_REPO_ICON_RASTER_BYTES: usize = 4 * 1024 * 1024;
/// Maximum accepted raster width or height in pixels (`FF-009`).
pub const MAX_REPO_ICON_DIM: u32 = 4096;

/// Prioritized repository-relative candidate icon paths.
pub const REPO_ICON_CANDIDATES: &[&str] = &[
    "favicon.svg",
    "logo.svg",
    ".github/logo.svg",
    "assets/logo.svg",
    "assets/icon.svg",
    "favicon.png",
    "logo.png",
    "assets/logo.png",
    "icon.png",
    "favicon.ico",
    "logo.webp",
];

/// Supported repository icon container formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepoIconFormat {
    Svg,
    Png,
    Jpeg,
    Webp,
    Ico,
}

/// Validated repository icon metadata safe to display in workbench headers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedRepoIcon {
    pub path: String,
    pub format: RepoIconFormat,
    pub width: u32,
    pub height: u32,
    pub byte_len: usize,
}

/// Errors returned when rejecting an unsafe or malformed repository icon.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RepoIconError {
    UnsafePath { path: String },
    TooLarge { actual: usize, max: usize },
    UnsafeSvg { detail: &'static str },
    InvalidHeader,
    DimensionsOutOfBounds { width: u32, height: u32 },
}

impl fmt::Display for RepoIconError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsafePath { path } => write!(f, "unsafe icon path: {path}"),
            Self::TooLarge { actual, max } => {
                write!(f, "icon payload exceeds maximum size ({actual} > {max})")
            }
            Self::UnsafeSvg { detail } => {
                write!(
                    f,
                    "unsafe SVG directive or external reference detected: {detail}"
                )
            }
            Self::InvalidHeader => write!(f, "invalid or unsupported icon header"),
            Self::DimensionsOutOfBounds { width, height } => {
                write!(f, "raster icon dimensions out of bounds: {width}x{height}")
            }
        }
    }
}

impl std::error::Error for RepoIconError {}

fn is_safe_rel_path(path: &str) -> bool {
    if path.is_empty()
        || path.len() > 256
        || path.starts_with('/')
        || path.starts_with('\\')
        || path.contains('\0')
        || path.contains(':')
        || path.chars().any(char::is_control)
    {
        return false;
    }
    !path
        .split(['/', '\\'])
        .any(|seg| seg == ".." || seg == "." || seg.is_empty())
}

/// Validates a repository icon payload against size, dimension, and SVG security guards.
pub fn validate_repo_icon(path: &str, bytes: &[u8]) -> Result<ValidatedRepoIcon, RepoIconError> {
    if !is_safe_rel_path(path) {
        return Err(RepoIconError::UnsafePath {
            path: path.to_owned(),
        });
    }
    let lower_path = path.to_ascii_lowercase();
    if lower_path.ends_with(".svg") {
        return validate_svg(path, bytes);
    }
    if bytes.len() > MAX_REPO_ICON_RASTER_BYTES {
        return Err(RepoIconError::TooLarge {
            actual: bytes.len(),
            max: MAX_REPO_ICON_RASTER_BYTES,
        });
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return validate_png(path, bytes);
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        return validate_jpeg(path, bytes);
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return validate_webp(path, bytes);
    }
    if bytes.len() >= 6 && bytes[0..4] == [0x00, 0x00, 0x01, 0x00] {
        return validate_ico(path, bytes);
    }
    Err(RepoIconError::InvalidHeader)
}

/// Picks the highest-priority valid icon from `(path, bytes)` candidates.
pub fn select_repo_icon<'a>(candidates: &[(&'a str, &'a [u8])]) -> Option<ValidatedRepoIcon> {
    for preferred in REPO_ICON_CANDIDATES {
        if let Some((_, bytes)) = candidates.iter().find(|(p, _)| *p == *preferred)
            && let Ok(valid) = validate_repo_icon(preferred, bytes)
        {
            return Some(valid);
        }
    }
    for (path, bytes) in candidates {
        if let Ok(valid) = validate_repo_icon(path, bytes) {
            return Some(valid);
        }
    }
    None
}

fn validate_svg(path: &str, bytes: &[u8]) -> Result<ValidatedRepoIcon, RepoIconError> {
    if bytes.len() > MAX_REPO_ICON_SVG_BYTES {
        return Err(RepoIconError::TooLarge {
            actual: bytes.len(),
            max: MAX_REPO_ICON_SVG_BYTES,
        });
    }
    let text = std::str::from_utf8(bytes).map_err(|_| RepoIconError::InvalidHeader)?;
    let lower = text.to_ascii_lowercase();
    if !lower.contains("<svg") {
        return Err(RepoIconError::InvalidHeader);
    }
    const FORBIDDEN_MARKERS: &[(&str, &str)] = &[
        ("<!doctype", "SVG DOCTYPE / DTD rejected"),
        ("<!entity", "SVG ENTITY bomb rejected"),
        (
            "<?xml-stylesheet",
            "SVG xml-stylesheet processing instruction rejected",
        ),
        ("<script", "SVG script element rejected"),
        ("<foreignobject", "SVG foreignObject rejected"),
        ("<iframe", "SVG iframe element rejected"),
        ("<object", "SVG object element rejected"),
        ("<embed", "SVG embed element rejected"),
        ("<applet", "SVG applet element rejected"),
        ("<animate", "SVG SMIL animate element rejected"),
        ("<set", "SVG SMIL set element rejected"),
        ("javascript:", "SVG javascript URI rejected"),
        ("vbscript:", "SVG vbscript URI rejected"),
        ("data:", "SVG data URI rejected"),
        ("ftp://", "SVG ftp URI rejected"),
        ("http://", "SVG external HTTP reference rejected"),
        ("https://", "SVG external HTTPS reference rejected"),
        ("file://", "SVG local file URI rejected"),
        ("@import", "SVG CSS @import rejected"),
        ("&#", "SVG numeric character entity obfuscation rejected"),
    ];
    for (needle, detail) in FORBIDDEN_MARKERS {
        if lower.contains(needle) {
            // Standard XML namespace `xmlns="http://www.w3.org/2000/svg"` is allowed.
            if *needle == "http://" && only_contains_svg_xmlns(&lower) {
                continue;
            }
            return Err(RepoIconError::UnsafeSvg { detail });
        }
    }
    if has_protocol_relative_ref(&lower) {
        return Err(RepoIconError::UnsafeSvg {
            detail: "SVG protocol-relative URL rejected",
        });
    }
    if has_inline_event_handler(&lower) {
        return Err(RepoIconError::UnsafeSvg {
            detail: "SVG inline event handler rejected",
        });
    }
    Ok(ValidatedRepoIcon {
        path: path.to_owned(),
        format: RepoIconFormat::Svg,
        width: 0,
        height: 0,
        byte_len: bytes.len(),
    })
}

fn only_contains_svg_xmlns(lower: &str) -> bool {
    let scrubbed = lower
        .replace("xmlns=\"http://www.w3.org/2000/svg\"", "")
        .replace("xmlns='http://www.w3.org/2000/svg'", "")
        .replace("xmlns:xlink=\"http://www.w3.org/1999/xlink\"", "")
        .replace("xmlns:xlink='http://www.w3.org/1999/xlink'", "");
    !scrubbed.contains("http://")
}

fn has_protocol_relative_ref(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'=' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if matches!(bytes.get(j), Some(b'"' | b'\'')) {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
            }
            if bytes.get(j..j + 2) == Some(b"//") {
                return true;
            }
        }
        if bytes.get(i..i + 4) == Some(b"url(") {
            let mut j = i + 4;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if matches!(bytes.get(j), Some(b'"' | b'\'')) {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
            }
            if bytes.get(j..j + 2) == Some(b"//") {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn has_inline_event_handler(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    let mut i = 0usize;
    while i + 3 < bytes.len() {
        if (bytes[i].is_ascii_whitespace() || matches!(bytes[i], b'/' | b'"' | b'\''))
            && bytes[i + 1] == b'o'
            && bytes[i + 2] == b'n'
        {
            let mut j = i + 3;
            let start = j;
            while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                j += 1;
            }
            let after_ident = j;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if after_ident > start && bytes.get(j) == Some(&b'=') {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn check_dims(width: u32, height: u32) -> Result<(), RepoIconError> {
    if width == 0 || height == 0 || width > MAX_REPO_ICON_DIM || height > MAX_REPO_ICON_DIM {
        return Err(RepoIconError::DimensionsOutOfBounds { width, height });
    }
    Ok(())
}

fn validate_png(path: &str, bytes: &[u8]) -> Result<ValidatedRepoIcon, RepoIconError> {
    if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
        return Err(RepoIconError::InvalidHeader);
    }
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    check_dims(width, height)?;
    Ok(ValidatedRepoIcon {
        path: path.to_owned(),
        format: RepoIconFormat::Png,
        width,
        height,
        byte_len: bytes.len(),
    })
}

fn validate_jpeg(path: &str, bytes: &[u8]) -> Result<ValidatedRepoIcon, RepoIconError> {
    let mut i = 2usize;
    while i + 1 < bytes.len() {
        if bytes[i] != 0xFF {
            return Err(RepoIconError::InvalidHeader);
        }
        let marker = bytes[i + 1];
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if i + 3 >= bytes.len() {
            return Err(RepoIconError::InvalidHeader);
        }
        let seg_len = usize::from(u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]));
        if seg_len < 2 || i + 2 + seg_len > bytes.len() {
            return Err(RepoIconError::InvalidHeader);
        }
        if matches!(marker, 0xC0..=0xC2) {
            if seg_len < 7 {
                return Err(RepoIconError::InvalidHeader);
            }
            let height = u32::from(u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]));
            let width = u32::from(u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]));
            check_dims(width, height)?;
            return Ok(ValidatedRepoIcon {
                path: path.to_owned(),
                format: RepoIconFormat::Jpeg,
                width,
                height,
                byte_len: bytes.len(),
            });
        }
        i += 2 + seg_len;
    }
    Err(RepoIconError::InvalidHeader)
}

fn validate_webp(path: &str, bytes: &[u8]) -> Result<ValidatedRepoIcon, RepoIconError> {
    if bytes.len() < 30 {
        return Err(RepoIconError::InvalidHeader);
    }
    let chunk = &bytes[12..16];
    let (width, height) = if chunk == b"VP8X" {
        let w = 1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]);
        let h = 1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]);
        (w, h)
    } else if chunk == b"VP8L" && bytes.len() >= 25 {
        let b0 = u32::from(bytes[21]);
        let b1 = u32::from(bytes[22]);
        let b2 = u32::from(bytes[23]);
        let b3 = u32::from(bytes[24]);
        let w = 1 + (b0 | ((b1 & 0x3F) << 8));
        let h = 1 + ((b1 >> 6) | (b2 << 2) | ((b3 & 0x0F) << 10));
        (w, h)
    } else if chunk == b"VP8 " && bytes.len() >= 30 {
        let w = u32::from(u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF);
        let h = u32::from(u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF);
        (w, h)
    } else {
        return Err(RepoIconError::InvalidHeader);
    };
    check_dims(width, height)?;
    Ok(ValidatedRepoIcon {
        path: path.to_owned(),
        format: RepoIconFormat::Webp,
        width,
        height,
        byte_len: bytes.len(),
    })
}

fn validate_ico(path: &str, bytes: &[u8]) -> Result<ValidatedRepoIcon, RepoIconError> {
    let count = usize::from(u16::from_le_bytes([bytes[4], bytes[5]]));
    if count == 0 || count > 64 || bytes.len() < 6 + count * 16 {
        return Err(RepoIconError::InvalidHeader);
    }
    let mut max_w = 0u32;
    let mut max_h = 0u32;
    for idx in 0..count {
        let off = 6 + idx * 16;
        let w = if bytes[off] == 0 {
            256
        } else {
            u32::from(bytes[off])
        };
        let h = if bytes[off + 1] == 0 {
            256
        } else {
            u32::from(bytes[off + 1])
        };
        check_dims(w, h)?;
        max_w = max_w.max(w);
        max_h = max_h.max(h);
    }
    Ok(ValidatedRepoIcon {
        path: path.to_owned(),
        format: RepoIconFormat::Ico,
        width: max_w,
        height: max_h,
        byte_len: bytes.len(),
    })
}

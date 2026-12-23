//! Safe repository icon auto-detection and header validation (`FF-009`).
//!
//! Rejects SVG DTDs, entity bombs, `<script>`/`<foreignObject>`, external fetches,
//! inline event handlers, path traversal, and rasters exceeding `4096x4096`.

use core::fmt;

/// Maximum accepted SVG icon byte length (`256 KiB`).
pub const MAX_REPO_ICON_SVG_BYTES: usize = 256 * 1024;
/// Maximum accepted SVG element count.
pub const MAX_REPO_ICON_SVG_ELEMENTS: usize = 4_096;
/// Maximum accepted SVG element nesting depth.
pub const MAX_REPO_ICON_SVG_DEPTH: usize = 64;
/// Maximum accepted raster icon byte length (`4 MiB`).
pub const MAX_REPO_ICON_RASTER_BYTES: usize = 4 * 1024 * 1024;
/// Maximum accepted raster width or height in pixels (`FF-009`).
pub const MAX_REPO_ICON_DIM: u32 = 4096;
/// Maximum JPEG marker segments scanned before rejecting the header.
pub const MAX_JPEG_SEGMENTS: usize = 1_024;

/// Returns `true` when `c` is a Unicode bidirectional override, isolate, or mark control.
pub fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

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
        || path.trim() != path
        || path.starts_with('/')
        || path.starts_with('\\')
        || path.contains('\0')
        || path.contains(':')
        || path.chars().any(|c| c.is_control() || is_bidi_control(c))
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
    if lower_path.ends_with(".png") {
        if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err(RepoIconError::InvalidHeader);
        }
        return validate_png(path, bytes);
    }
    if lower_path.ends_with(".jpg") || lower_path.ends_with(".jpeg") {
        if !bytes.starts_with(&[0xFF, 0xD8]) {
            return Err(RepoIconError::InvalidHeader);
        }
        return validate_jpeg(path, bytes);
    }
    if lower_path.ends_with(".webp") {
        if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
            return Err(RepoIconError::InvalidHeader);
        }
        return validate_webp(path, bytes);
    }
    if lower_path.ends_with(".ico") {
        if bytes.len() < 6 || bytes[0..4] != [0x00, 0x00, 0x01, 0x00] {
            return Err(RepoIconError::InvalidHeader);
        }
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
    if text
        .chars()
        .any(|c| (c.is_control() && !matches!(c, '\t' | '\n' | '\r')) || is_bidi_control(c))
    {
        return Err(RepoIconError::UnsafeSvg {
            detail: "SVG control or bidi character rejected",
        });
    }
    let lower = text.to_ascii_lowercase();
    scan_svg_tokens(&lower)?;
    validate_svg_entities(&lower)?;
    validate_svg_css_urls(&lower)?;

    let scrubbed = scrub_allowed_svg_xmlns(&lower);
    let compact: String = lower
        .chars()
        .filter(|c| !matches!(c, ' ' | '\t' | '\n' | '\r'))
        .collect();
    let compact_scrubbed: String = scrubbed
        .chars()
        .filter(|c| !matches!(c, ' ' | '\t' | '\n' | '\r'))
        .collect();

    const FORBIDDEN_SCHEMES: &[(&str, &str)] = &[
        ("javascript:", "SVG javascript URI rejected"),
        ("vbscript:", "SVG vbscript URI rejected"),
        ("data:", "SVG data URI rejected"),
        ("blob:", "SVG blob URI rejected"),
        ("ftp://", "SVG ftp URI rejected"),
        ("https://", "SVG external HTTPS reference rejected"),
        ("file://", "SVG local file URI rejected"),
        ("ws://", "SVG WebSocket URI rejected"),
        ("wss://", "SVG secure WebSocket URI rejected"),
        ("smb://", "SVG SMB URI rejected"),
        ("@import", "SVG CSS @import rejected"),
    ];
    for (needle, detail) in FORBIDDEN_SCHEMES {
        if compact.contains(needle) {
            return Err(RepoIconError::UnsafeSvg { detail });
        }
    }
    if compact_scrubbed.contains("http://") {
        return Err(RepoIconError::UnsafeSvg {
            detail: "SVG external HTTP reference rejected",
        });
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

fn scan_svg_tokens(lower: &str) -> Result<(), RepoIconError> {
    const FORBIDDEN_TAGS: &[&str] = &[
        "script",
        "foreignobject",
        "iframe",
        "object",
        "embed",
        "applet",
        "animate",
        "animatemotion",
        "animatetransform",
        "set",
        "mpath",
        "handler",
        "listener",
        "meta",
        "link",
        "base",
        "html",
        "head",
        "body",
    ];
    let bytes = lower.as_bytes();
    let mut i = 0usize;
    let mut elements = 0usize;
    let mut depth = 0usize;
    let mut saw_svg = false;

    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if bytes.get(i..i + 4) == Some(b"<!--") {
            let rest = &lower[i + 4..];
            let Some(end) = rest.find("-->") else {
                return Err(RepoIconError::UnsafeSvg {
                    detail: "SVG unclosed comment rejected",
                });
            };
            i += 4 + end + 3;
            continue;
        }
        if bytes.get(i + 1) == Some(&b'!') {
            return Err(RepoIconError::UnsafeSvg {
                detail: "SVG declaration, DTD, entity, or CDATA rejected",
            });
        }
        if bytes.get(i + 1) == Some(&b'?') {
            let rest = &lower[i + 2..];
            let Some(end) = rest.find("?>") else {
                return Err(RepoIconError::UnsafeSvg {
                    detail: "SVG unclosed processing instruction rejected",
                });
            };
            let pi = &rest[..end];
            let is_xml_decl = pi.starts_with("xml")
                && pi.as_bytes().get(3).is_some_and(u8::is_ascii_whitespace)
                && !pi.contains("stylesheet")
                && !pi.contains("external");
            if !is_xml_decl {
                return Err(RepoIconError::UnsafeSvg {
                    detail: "SVG processing instruction rejected",
                });
            }
            i += 2 + end + 2;
            continue;
        }

        // Parse element tag respecting quoted attribute strings.
        let mut j = i + 1;
        let mut quote: Option<u8> = None;
        while j < bytes.len() {
            let b = bytes[j];
            if let Some(q) = quote {
                if b == q {
                    quote = None;
                }
            } else if b == b'"' || b == b'\'' {
                quote = Some(b);
            } else if b == b'>' {
                break;
            }
            j += 1;
        }
        if j >= bytes.len() {
            return Err(RepoIconError::InvalidHeader);
        }

        let inner = lower[i + 1..j].trim();
        let (is_closing, rest) = if let Some(stripped) = inner.strip_prefix('/') {
            (true, stripped.trim_start())
        } else {
            (false, inner)
        };
        let is_self_closing = !is_closing && inner.ends_with('/');
        let name_end = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>')
            .unwrap_or(rest.len());
        let raw_name = &rest[..name_end];
        if raw_name.is_empty() {
            return Err(RepoIconError::InvalidHeader);
        }
        let local_name = raw_name.rsplit(':').next().unwrap_or(raw_name);
        if FORBIDDEN_TAGS.contains(&local_name) {
            return Err(RepoIconError::UnsafeSvg {
                detail: "SVG forbidden element rejected",
            });
        }

        if is_closing {
            depth = depth.saturating_sub(1);
        } else {
            elements += 1;
            if elements > MAX_REPO_ICON_SVG_ELEMENTS {
                return Err(RepoIconError::UnsafeSvg {
                    detail: "SVG element count exceeds limit",
                });
            }
            if local_name == "svg" {
                saw_svg = true;
            }
            if !is_self_closing {
                depth += 1;
                if depth > MAX_REPO_ICON_SVG_DEPTH {
                    return Err(RepoIconError::UnsafeSvg {
                        detail: "SVG nesting depth exceeds limit",
                    });
                }
            }
        }
        i = j + 1;
    }

    if !saw_svg {
        return Err(RepoIconError::InvalidHeader);
    }
    Ok(())
}

fn validate_svg_entities(lower: &str) -> Result<(), RepoIconError> {
    let bytes = lower.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            let rest = &lower[i + 1..];
            let allowed = ["amp;", "lt;", "gt;", "quot;", "apos;"];
            if let Some(matched) = allowed.iter().find(|e| rest.starts_with(*e)) {
                i += 1 + matched.len();
                continue;
            }
            return Err(RepoIconError::UnsafeSvg {
                detail: "SVG numeric or non-standard entity reference rejected",
            });
        }
        i += 1;
    }
    Ok(())
}

fn validate_svg_css_urls(lower: &str) -> Result<(), RepoIconError> {
    let bytes = lower.as_bytes();
    let mut i = 0usize;
    while i + 4 <= bytes.len() {
        if &bytes[i..i + 4] == b"url(" {
            let preceded_by_ident = i
                .checked_sub(1)
                .and_then(|idx| bytes.get(idx))
                .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-');
            if !preceded_by_ident {
                let rest = &lower[i + 4..];
                let Some(close) = rest.find(')') else {
                    return Err(RepoIconError::UnsafeSvg {
                        detail: "SVG unclosed CSS url() rejected",
                    });
                };
                let mut target = rest[..close].trim();
                if let Some(inner) = target.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                    target = inner.trim();
                } else if let Some(inner) =
                    target.strip_prefix('\'').and_then(|s| s.strip_suffix('\''))
                {
                    target = inner.trim();
                }
                if !target.starts_with('#') || target.contains('\\') {
                    return Err(RepoIconError::UnsafeSvg {
                        detail: "SVG non-fragment CSS url() rejected",
                    });
                }
                i += 4 + close + 1;
                continue;
            }
        }
        i += 1;
    }
    Ok(())
}

fn scrub_allowed_svg_xmlns(lower: &str) -> String {
    lower
        .replace("xmlns=\"http://www.w3.org/2000/svg\"", "")
        .replace("xmlns='http://www.w3.org/2000/svg'", "")
        .replace("xmlns:xlink=\"http://www.w3.org/1999/xlink\"", "")
        .replace("xmlns:xlink='http://www.w3.org/1999/xlink'", "")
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
    if bytes.len() < 24 || bytes[8..12] != 13u32.to_be_bytes() || &bytes[12..16] != b"IHDR" {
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
    let mut segments = 0usize;
    while i < bytes.len() {
        if segments >= MAX_JPEG_SEGMENTS {
            return Err(RepoIconError::InvalidHeader);
        }
        segments += 1;
        if bytes[i] != 0xFF {
            return Err(RepoIconError::InvalidHeader);
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            return Err(RepoIconError::InvalidHeader);
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if marker == 0x01 || (0xD0..=0xD8).contains(&marker) {
            continue;
        }
        if i + 1 >= bytes.len() {
            return Err(RepoIconError::InvalidHeader);
        }
        let seg_len = usize::from(u16::from_be_bytes([bytes[i], bytes[i + 1]]));
        let Some(next_i) = i.checked_add(seg_len) else {
            return Err(RepoIconError::InvalidHeader);
        };
        if seg_len < 2 || next_i > bytes.len() {
            return Err(RepoIconError::InvalidHeader);
        }
        if matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        ) {
            if seg_len < 7 {
                return Err(RepoIconError::InvalidHeader);
            }
            let height = u32::from(u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]));
            let width = u32::from(u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]));
            check_dims(width, height)?;
            return Ok(ValidatedRepoIcon {
                path: path.to_owned(),
                format: RepoIconFormat::Jpeg,
                width,
                height,
                byte_len: bytes.len(),
            });
        }
        i = next_i;
    }
    Err(RepoIconError::InvalidHeader)
}

fn validate_webp(path: &str, bytes: &[u8]) -> Result<ValidatedRepoIcon, RepoIconError> {
    if bytes.len() < 30 {
        return Err(RepoIconError::InvalidHeader);
    }
    let riff_size = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    if riff_size < 4 || riff_size.checked_add(8).is_none_or(|t| t > bytes.len()) {
        return Err(RepoIconError::InvalidHeader);
    }
    let chunk = &bytes[12..16];
    let (width, height) = if chunk == b"VP8X" {
        let vp8x_size = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        if vp8x_size < 10 {
            return Err(RepoIconError::InvalidHeader);
        }
        let w = 1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]);
        let h = 1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]);
        (w, h)
    } else if chunk == b"VP8L" && bytes.len() >= 25 {
        if bytes[20] != 0x2F {
            return Err(RepoIconError::InvalidHeader);
        }
        let b0 = u32::from(bytes[21]);
        let b1 = u32::from(bytes[22]);
        let b2 = u32::from(bytes[23]);
        let b3 = u32::from(bytes[24]);
        let w = 1 + (b0 | ((b1 & 0x3F) << 8));
        let h = 1 + ((b1 >> 6) | (b2 << 2) | ((b3 & 0x0F) << 10));
        (w, h)
    } else if chunk == b"VP8 " && bytes.len() >= 30 {
        if bytes[23..26] != [0x9D, 0x01, 0x2A] {
            return Err(RepoIconError::InvalidHeader);
        }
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
    let dir_end = 6usize
        .checked_add(count.saturating_mul(16))
        .ok_or(RepoIconError::InvalidHeader)?;
    if count == 0 || count > 64 || bytes.len() < dir_end {
        return Err(RepoIconError::InvalidHeader);
    }
    let mut max_w = 0u32;
    let mut max_h = 0u32;
    for idx in 0..count {
        let off = 6 + idx * 16;
        let mut w = if bytes[off] == 0 {
            256
        } else {
            u32::from(bytes[off])
        };
        let mut h = if bytes[off + 1] == 0 {
            256
        } else {
            u32::from(bytes[off + 1])
        };
        let bytes_in_res = u32::from_le_bytes([
            bytes[off + 8],
            bytes[off + 9],
            bytes[off + 10],
            bytes[off + 11],
        ]) as usize;
        let image_offset = u32::from_le_bytes([
            bytes[off + 12],
            bytes[off + 13],
            bytes[off + 14],
            bytes[off + 15],
        ]) as usize;
        if bytes_in_res == 0 {
            if image_offset > bytes.len() {
                return Err(RepoIconError::InvalidHeader);
            }
        } else {
            let end = image_offset
                .checked_add(bytes_in_res)
                .ok_or(RepoIconError::InvalidHeader)?;
            if image_offset < dir_end || end > bytes.len() {
                return Err(RepoIconError::InvalidHeader);
            }
            let entry = &bytes[image_offset..end];
            if entry.starts_with(b"\x89PNG\r\n\x1a\n") {
                let png = validate_png(path, entry)?;
                w = png.width;
                h = png.height;
            }
        }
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

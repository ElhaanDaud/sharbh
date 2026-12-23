//! Symlink-safe clean-room USTAR `tar` extractor for `WASI 0.3` extension packages (`FF-116`, `FF-166`).
//!
//! Mitigates `CVE-2026-27976` by refusing symlinks, hardlinks, device nodes, FIFOs,
//! PAX/GNU header overrides, traversal paths, duplicate entries, and size bombs.

use crate::WasmError;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Component, Path};

/// Maximum archive entries extracted from one extension tarball.
pub const MAX_TAR_ENTRIES: usize = 256;
/// Maximum uncompressed size of a single archive entry (`16 MiB`).
pub const MAX_TAR_ENTRY_BYTES: usize = 16 * 1024 * 1024;
/// Maximum cumulative uncompressed bytes extracted (`32 MiB`).
pub const MAX_TAR_TOTAL_BYTES: usize = 32 * 1024 * 1024;
/// Maximum byte length of a normalized entry path inside an archive.
pub const MAX_TAR_PATH_BYTES: usize = 256;

const TAR_BLOCK: usize = 512;

/// Validated, in-memory extension archive extracted with strict symlink/traversal guards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedExtensionArchive {
    pub files: BTreeMap<String, Vec<u8>>,
    pub total_bytes: usize,
}

fn parse_octal(field: &[u8]) -> Result<usize, WasmError> {
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    let s = std::str::from_utf8(&field[..end])
        .map_err(|_| WasmError::InvalidModule("non-UTF8 tar octal field".to_owned()))?
        .trim_matches(|c: char| c.is_ascii_whitespace());
    if s.is_empty() {
        return Ok(0);
    }
    usize::from_str_radix(s, 8)
        .map_err(|_| WasmError::InvalidModule(format!("invalid tar octal value `{s}`")))
}

fn parse_cstr(field: &[u8]) -> Result<&str, WasmError> {
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    std::str::from_utf8(&field[..end])
        .map_err(|_| WasmError::InvalidModule("non-UTF8 tar header string".to_owned()))
}

fn verify_header_checksum(header: &[u8]) -> Result<(), WasmError> {
    let expected = parse_octal(&header[148..156])?;
    let mut sum = 0usize;
    for (i, &b) in header.iter().enumerate() {
        if (148..156).contains(&i) {
            sum += usize::from(b' ');
        } else {
            sum += usize::from(b);
        }
    }
    if sum != expected {
        return Err(WasmError::InvalidModule(format!(
            "tar checksum mismatch: expected {expected}, got {sum}"
        )));
    }
    Ok(())
}

fn validate_tar_path(raw: &str) -> Result<String, WasmError> {
    if raw.is_empty() || raw.len() > MAX_TAR_PATH_BYTES {
        return Err(WasmError::InvalidModule(
            "tar entry path empty or exceeds cap".to_owned(),
        ));
    }
    if raw.starts_with('/')
        || raw.starts_with('\\')
        || raw.contains('\\')
        || raw
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_override(c) || crate::is_invisible_format(c))
    {
        return Err(WasmError::InvalidModule(format!(
            "forbidden tar entry path `{raw}`"
        )));
    }
    // Reject Windows drive prefix (e.g. `C:foo`).
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(WasmError::InvalidModule(format!(
            "Windows drive prefix rejected in tar path `{raw}`"
        )));
    }
    let trimmed = raw.strip_prefix("./").unwrap_or(raw).trim_end_matches('/');
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let mut clean_parts = Vec::new();
    for seg in trimmed.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err(WasmError::InvalidModule(format!(
                "path traversal rejected in tar entry `{raw}`"
            )));
        }
        clean_parts.push(seg);
    }
    Ok(clean_parts.join("/"))
}

/// Extracts a raw USTAR `tar` byte slice in memory while rejecting symlinks, hardlinks,
/// PAX/GNU overrides, traversal paths, duplicate files, and size bombs (`CVE-2026-27976`).
pub fn extract_extension_tar_confined(
    tar_bytes: &[u8],
) -> Result<ExtractedExtensionArchive, WasmError> {
    let mut offset = 0usize;
    let mut files = BTreeMap::new();
    let mut total_bytes = 0usize;
    let mut entry_count = 0usize;

    while offset.saturating_add(TAR_BLOCK) <= tar_bytes.len() {
        let header = &tar_bytes[offset..offset + TAR_BLOCK];
        offset += TAR_BLOCK;
        if header.iter().all(|&b| b == 0) {
            break;
        }
        verify_header_checksum(header)?;
        entry_count = entry_count.saturating_add(1);
        if entry_count > MAX_TAR_ENTRIES {
            return Err(WasmError::InvalidModule(format!(
                "tar entry count exceeds {MAX_TAR_ENTRIES}"
            )));
        }

        let name = parse_cstr(&header[0..100])?;
        let prefix = parse_cstr(&header[345..500])?;
        let raw_path = if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix}/{name}")
        };
        let typeflag = header[156];
        let size = parse_octal(&header[124..136])?;

        // Refuse symlinks, hardlinks, devices, FIFOs, PAX headers, GNU longname/longlink/sparse.
        match typeflag {
            0 | b'0' | b'5' => {}
            b'1' => {
                return Err(WasmError::InvalidModule(format!(
                    "hardlink rejected in extension tar: `{raw_path}`"
                )));
            }
            b'2' => {
                return Err(WasmError::InvalidModule(format!(
                    "symlink rejected in extension tar (CVE-2026-27976): `{raw_path}`"
                )));
            }
            b'3' | b'4' | b'6' => {
                return Err(WasmError::InvalidModule(format!(
                    "special device/FIFO rejected in extension tar: `{raw_path}`"
                )));
            }
            b'x' | b'g' | b'L' | b'K' | b'S' => {
                return Err(WasmError::InvalidModule(format!(
                    "PAX/GNU extended header rejected (type `{}`)",
                    typeflag as char
                )));
            }
            other => {
                return Err(WasmError::InvalidModule(format!(
                    "unsupported tar entry type `{other}`"
                )));
            }
        }

        if size > MAX_TAR_ENTRY_BYTES {
            return Err(WasmError::InvalidModule(format!(
                "tar entry `{raw_path}` exceeds {MAX_TAR_ENTRY_BYTES} byte limit"
            )));
        }
        let padded = size.div_ceil(TAR_BLOCK).saturating_mul(TAR_BLOCK);
        if offset.saturating_add(padded) > tar_bytes.len() {
            return Err(WasmError::InvalidModule(
                "truncated tar entry payload".to_owned(),
            ));
        }
        let payload = &tar_bytes[offset..offset + size];
        offset += padded;

        let clean_path = validate_tar_path(&raw_path)?;
        if typeflag == b'5' || clean_path.is_empty() {
            continue;
        }
        total_bytes = total_bytes.saturating_add(size);
        if total_bytes > MAX_TAR_TOTAL_BYTES {
            return Err(WasmError::InvalidModule(format!(
                "tar total extracted size exceeds {MAX_TAR_TOTAL_BYTES} bytes"
            )));
        }
        if files.contains_key(&clean_path) {
            return Err(WasmError::InvalidModule(format!(
                "duplicate tar entry `{clean_path}`"
            )));
        }
        files.insert(clean_path, payload.to_vec());
    }

    Ok(ExtractedExtensionArchive { files, total_bytes })
}

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0x10000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0x20000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

/// Extracts and writes an extension tarball into `dest_dir`, verifying every path component
/// is symlink-free and confined inside `dest_dir`.
pub fn stage_extension_archive_to_dir(
    tar_bytes: &[u8],
    dest_dir: &Path,
) -> Result<ExtractedExtensionArchive, WasmError> {
    let archive = extract_extension_tar_confined(tar_bytes)?;
    fs::create_dir_all(dest_dir)
        .map_err(|e| WasmError::InvalidModule(format!("cannot create dest dir: {e}")))?;
    let canonical_root = fs::canonicalize(dest_dir)
        .map_err(|e| WasmError::InvalidModule(format!("cannot canonicalize dest dir: {e}")))?;

    for (rel_path, bytes) in &archive.files {
        let mut cursor = canonical_root.clone();
        let parts: Vec<&str> = rel_path.split('/').collect();
        for (idx, seg) in parts.iter().enumerate() {
            if !matches!(
                Path::new(seg).components().next(),
                Some(Component::Normal(_))
            ) {
                return Err(WasmError::InvalidModule(format!(
                    "non-normal path component `{seg}`"
                )));
            }
            cursor.push(seg);
            if idx + 1 < parts.len() {
                if let Ok(meta) = fs::symlink_metadata(&cursor) {
                    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                        return Err(WasmError::InvalidModule(format!(
                            "symlink or non-dir encountered at `{}`",
                            cursor.display()
                        )));
                    }
                } else {
                    fs::create_dir(&cursor).map_err(|e| {
                        WasmError::InvalidModule(format!(
                            "cannot create dir `{}`: {e}",
                            cursor.display()
                        ))
                    })?;
                }
            } else {
                if let Ok(meta) = fs::symlink_metadata(&cursor)
                    && meta.file_type().is_symlink()
                {
                    return Err(WasmError::InvalidModule(format!(
                        "symlink target rejected at `{}`",
                        cursor.display()
                    )));
                }
                let mut opts = OpenOptions::new();
                opts.write(true).create(true).truncate(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    opts.custom_flags(UNIX_O_NOFOLLOW);
                }
                let mut file = opts.open(&cursor).map_err(|e| {
                    WasmError::InvalidModule(format!("cannot open `{}`: {e}", cursor.display()))
                })?;
                file.write_all(bytes).map_err(|e| {
                    WasmError::InvalidModule(format!("cannot write `{}`: {e}", cursor.display()))
                })?;
            }
        }
    }
    Ok(archive)
}

/// Builds a deterministic USTAR `tar` archive from `(path, typeflag, payload)` tuples for tests.
pub fn build_test_tar(entries: &[(&str, u8, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    for &(path, typeflag, payload) in entries {
        let mut header = [0u8; TAR_BLOCK];
        let pbytes = path.as_bytes();
        let copy_len = pbytes.len().min(100);
        header[..copy_len].copy_from_slice(&pbytes[..copy_len]);
        header[100..108].copy_from_slice(b"0000644\0");
        header[108..116].copy_from_slice(b"0000000\0");
        header[116..124].copy_from_slice(b"0000000\0");
        let size_oct = format!("{:011o}\0", payload.len());
        header[124..136].copy_from_slice(size_oct.as_bytes());
        header[136..148].copy_from_slice(b"00000000000\0");
        header[148..156].copy_from_slice(b"        ");
        header[156] = typeflag;
        header[257..263].copy_from_slice(b"ustar\0");
        header[263..265].copy_from_slice(b"00");
        let checksum: usize = header.iter().map(|&b| usize::from(b)).sum();
        let chk_oct = format!("{checksum:06o}\0 ");
        header[148..156].copy_from_slice(chk_oct.as_bytes());
        out.extend_from_slice(&header);
        out.extend_from_slice(payload);
        let rem = payload.len() % TAR_BLOCK;
        if rem != 0 {
            out.resize(out.len() + (TAR_BLOCK - rem), 0);
        }
    }
    out.resize(out.len() + TAR_BLOCK * 2, 0);
    out
}

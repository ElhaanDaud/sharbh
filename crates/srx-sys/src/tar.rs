//! Deterministic pure-Rust USTAR tar writer rejecting symlinks and path traversal.

use crate::{ConfinedDir, NativeFs, OsFs, SysError, TarArchive};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

const MAX_USTAR_FILE_SIZE: u64 = 0o77_777_777_777;
/// Maximum directory recursion depth permitted when creating a USTAR archive.
pub const MAX_TAR_DEPTH: usize = 64;
/// Maximum regular file count permitted in a single USTAR archive.
pub const MAX_TAR_FILES: usize = 65_536;
/// Maximum byte size permitted for one regular file in a USTAR archive.
pub const MAX_TAR_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Maximum aggregate byte size permitted across all entries in a USTAR archive.
pub const MAX_TAR_TOTAL_BYTES: u64 = 256 * 1024 * 1024;

/// Writes byte-deterministic USTAR archives normalized for reproducible builds.
#[derive(Debug, Default, Clone, Copy)]
pub struct DeterministicTarArchive;

impl TarArchive for DeterministicTarArchive {
    fn write_deterministic(&self, root: &str, dst: &str) -> Result<(), SysError> {
        let confined = ConfinedDir::open(Path::new(root))?;
        let mut entries: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        let mut total_bytes = 0u64;
        collect_regular_files(
            &confined,
            confined.as_path(),
            0,
            &mut total_bytes,
            &mut entries,
        )?;

        let mut tar_bytes = Vec::new();
        for (rel, data) in entries {
            write_ustar_entry(&mut tar_bytes, &rel, &data)?;
        }
        // End-of-archive marker: two 512-byte zero blocks.
        tar_bytes.resize(tar_bytes.len() + 1024, 0);

        let dst_path = Path::new(dst);
        if let Some(parent) = dst_path.parent()
            && !parent.as_os_str().is_empty()
        {
            if let Ok(meta) = fs::symlink_metadata(parent)
                && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
            {
                return Err(SysError::PathTraversal(format!(
                    "tar parent directory is a symlink or non-directory: {}",
                    parent.display()
                )));
            }
            fs::create_dir_all(parent)
                .map_err(|e| SysError::Io(format!("create tar parent failed: {e}")))?;
        }
        match fs::symlink_metadata(dst_path) {
            Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
                return Err(SysError::PathTraversal(format!(
                    "tar destination must be a regular non-symlink file: {dst}"
                )));
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(SysError::Io(format!("stat tar `{dst}` failed: {e}")));
            }
        }
        let mut out = open_tar_dst(dst_path, dst)?;
        let out_meta = out
            .metadata()
            .map_err(|e| SysError::Io(format!("stat opened tar `{dst}` failed: {e}")))?;
        if !out_meta.file_type().is_file() {
            return Err(SysError::PathTraversal(format!(
                "tar destination must be a regular non-symlink file: {dst}"
            )));
        }
        out.write_all(&tar_bytes)
            .and_then(|()| out.sync_all())
            .map_err(|e| SysError::Io(format!("write tar `{dst}` failed: {e}")))?;
        Ok(())
    }
}

fn open_tar_dst(dst_path: &Path, dst: &str) -> Result<File, SysError> {
    #[cfg(unix)]
    {
        use rustix::fs::{Mode, OFlags, openat};
        match openat(
            rustix::fs::CWD,
            dst_path,
            OFlags::WRONLY | OFlags::CREATE | OFlags::TRUNC | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::from_bits_truncate(0o644),
        ) {
            Ok(fd) => Ok(File::from(fd)),
            Err(rustix::io::Errno::LOOP) => Err(SysError::PathTraversal(format!(
                "tar destination is a symlink: {dst}"
            ))),
            Err(e) => Err(SysError::Io(format!("create tar `{dst}` failed: {e}"))),
        }
    }
    #[cfg(not(unix))]
    {
        File::create(dst_path).map_err(|e| SysError::Io(format!("create tar `{dst}` failed: {e}")))
    }
}

fn collect_regular_files(
    confined: &ConfinedDir,
    dir: &Path,
    depth: usize,
    total_bytes: &mut u64,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), SysError> {
    if depth > MAX_TAR_DEPTH {
        return Err(SysError::Io(format!(
            "tar directory depth exceeds maximum of {MAX_TAR_DEPTH}"
        )));
    }
    let root = confined.as_path();
    let mut children = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| SysError::Io(format!("read_dir failed: {e}")))? {
        let entry = entry.map_err(|e| SysError::Io(format!("dir entry failed: {e}")))?;
        children.push(entry.path());
    }
    children.sort();

    for path in children {
        let meta = fs::symlink_metadata(&path)
            .map_err(|e| SysError::Io(format!("stat {}: {e}", path.display())))?;
        if meta.file_type().is_symlink() {
            return Err(SysError::PathTraversal(format!(
                "symlink rejected in tar: {}",
                path.display()
            )));
        }
        if meta.file_type().is_dir() {
            collect_regular_files(confined, &path, depth + 1, total_bytes, out)?;
        } else if meta.file_type().is_file() {
            if out.len() >= MAX_TAR_FILES {
                return Err(SysError::Io(format!(
                    "tar file count exceeds maximum of {MAX_TAR_FILES}"
                )));
            }
            let file_cap = MAX_TAR_FILE_BYTES.min(MAX_USTAR_FILE_SIZE);
            if meta.len() > file_cap {
                return Err(SysError::Io(format!(
                    "tar entry exceeds size limit ({file_cap} B): {}",
                    path.display()
                )));
            }
            let rel = path
                .strip_prefix(root)
                .map_err(|_| SysError::PathTraversal(path.display().to_string()))?;
            let rel_str = rel
                .to_str()
                .ok_or_else(|| SysError::PathTraversal(path.display().to_string()))?
                .replace('\\', "/");
            if rel_str.starts_with('/') || rel_str.contains("..") {
                return Err(SysError::PathTraversal(rel_str));
            }
            let bytes =
                NativeFs.read_capped_under(confined, &rel_str, file_cap.saturating_add(1))?;
            if bytes.len() as u64 > file_cap {
                return Err(SysError::Io(format!(
                    "tar entry exceeds size limit ({file_cap} B): {}",
                    path.display()
                )));
            }
            let next_total = total_bytes
                .checked_add(bytes.len() as u64)
                .ok_or_else(|| SysError::Io("tar aggregate size overflow".to_owned()))?;
            if next_total > MAX_TAR_TOTAL_BYTES {
                return Err(SysError::Io(format!(
                    "tar archive exceeds total size limit of {MAX_TAR_TOTAL_BYTES} bytes"
                )));
            }
            *total_bytes = next_total;
            out.insert(rel_str, bytes);
        } else {
            return Err(SysError::PathTraversal(format!(
                "special file rejected in tar: {}",
                path.display()
            )));
        }
    }
    Ok(())
}

fn split_ustar_path(path: &str) -> Result<(&str, &str), SysError> {
    if path.contains('\0') {
        return Err(SysError::PathTraversal(format!(
            "tar entry name contains NUL byte: {path}"
        )));
    }
    if path.len() <= 100 {
        return Ok(("", path));
    }
    let mut best: Option<(&str, &str)> = None;
    for (idx, ch) in path.char_indices() {
        if ch != '/' {
            continue;
        }
        let prefix = &path[..idx];
        let name = &path[idx + 1..];
        if !prefix.is_empty() && !name.is_empty() && prefix.len() <= 155 && name.len() <= 100 {
            best = Some((prefix, name));
        }
    }
    best.ok_or_else(|| {
        SysError::Io(format!(
            "tar entry name exceeds USTAR 255-byte prefix/name limit: {path}"
        ))
    })
}

fn write_ustar_entry(out: &mut Vec<u8>, path: &str, data: &[u8]) -> Result<(), SysError> {
    let (prefix, name) = split_ustar_path(path)?;
    let mut hdr = [0u8; 512];
    hdr[0..name.len()].copy_from_slice(name.as_bytes());
    write_octal(&mut hdr[100..108], 0o644)?;
    write_octal(&mut hdr[108..116], 0)?;
    write_octal(&mut hdr[116..124], 0)?;
    write_octal(&mut hdr[124..136], data.len() as u64)?;
    write_octal(&mut hdr[136..148], 0)?;
    hdr[148..156].fill(b' ');
    hdr[156] = b'0';
    hdr[257..263].copy_from_slice(b"ustar\0");
    hdr[263..265].copy_from_slice(b"00");
    if !prefix.is_empty() {
        hdr[345..345 + prefix.len()].copy_from_slice(prefix.as_bytes());
    }

    let chksum: u32 = hdr.iter().map(|b| u32::from(*b)).sum();
    let chksum_str = format!("{chksum:06o}\0 ");
    hdr[148..156].copy_from_slice(chksum_str.as_bytes());

    out.extend_from_slice(&hdr);
    out.extend_from_slice(data);
    let pad = (512 - (data.len() % 512)) % 512;
    out.resize(out.len() + pad, 0);
    Ok(())
}

fn write_octal(slot: &mut [u8], value: u64) -> Result<(), SysError> {
    let width = slot.len() - 1;
    let formatted = format!("{value:0width$o}");
    let bytes = formatted.as_bytes();
    if bytes.len() > width {
        return Err(SysError::Io(format!(
            "tar octal field overflow: {value} does not fit in {width} digits"
        )));
    }
    slot[..bytes.len()].copy_from_slice(bytes);
    slot[width] = 0;
    Ok(())
}

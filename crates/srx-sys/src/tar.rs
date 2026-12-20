//! Deterministic pure-Rust USTAR tar writer rejecting symlinks and path traversal.

use crate::{ConfinedDir, SysError, TarArchive};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

/// Writes byte-deterministic USTAR archives normalized for reproducible builds.
#[derive(Debug, Default, Clone, Copy)]
pub struct DeterministicTarArchive;

impl TarArchive for DeterministicTarArchive {
    fn write_deterministic(&self, root: &str, dst: &str) -> Result<(), SysError> {
        let confined = ConfinedDir::open(Path::new(root))?;
        let mut entries: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        collect_regular_files(confined.as_path(), confined.as_path(), &mut entries)?;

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
            fs::create_dir_all(parent)
                .map_err(|e| SysError::Io(format!("create tar parent failed: {e}")))?;
        }
        let mut out = File::create(dst_path)
            .map_err(|e| SysError::Io(format!("create tar `{dst}` failed: {e}")))?;
        out.write_all(&tar_bytes)
            .and_then(|()| out.sync_all())
            .map_err(|e| SysError::Io(format!("write tar `{dst}` failed: {e}")))?;
        Ok(())
    }
}

fn collect_regular_files(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), SysError> {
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
            collect_regular_files(root, &path, out)?;
        } else if meta.file_type().is_file() {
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
            let bytes = fs::read(&path)
                .map_err(|e| SysError::Io(format!("read {}: {e}", path.display())))?;
            out.insert(rel_str, bytes);
        }
    }
    Ok(())
}

fn write_ustar_entry(out: &mut Vec<u8>, name: &str, data: &[u8]) -> Result<(), SysError> {
    if name.len() > 100 {
        return Err(SysError::Io(format!(
            "tar entry name exceeds 100 bytes: {name}"
        )));
    }
    let mut hdr = [0u8; 512];
    hdr[0..name.len()].copy_from_slice(name.as_bytes());
    write_octal(&mut hdr[100..108], 0o644);
    write_octal(&mut hdr[108..116], 0);
    write_octal(&mut hdr[116..124], 0);
    write_octal(&mut hdr[124..136], data.len() as u64);
    write_octal(&mut hdr[136..148], 0);
    hdr[148..156].fill(b' ');
    hdr[156] = b'0';
    hdr[257..263].copy_from_slice(b"ustar\0");
    hdr[263..265].copy_from_slice(b"00");

    let chksum: u32 = hdr.iter().map(|b| u32::from(*b)).sum();
    let chksum_str = format!("{chksum:06o}\0 ");
    hdr[148..156].copy_from_slice(chksum_str.as_bytes());

    out.extend_from_slice(&hdr);
    out.extend_from_slice(data);
    let pad = (512 - (data.len() % 512)) % 512;
    out.resize(out.len() + pad, 0);
    Ok(())
}

fn write_octal(slot: &mut [u8], value: u64) {
    let width = slot.len() - 1;
    let formatted = format!("{value:0width$o}");
    let bytes = formatted.as_bytes();
    let copy_len = bytes.len().min(width);
    slot[..copy_len].copy_from_slice(&bytes[..copy_len]);
    slot[width] = 0;
}

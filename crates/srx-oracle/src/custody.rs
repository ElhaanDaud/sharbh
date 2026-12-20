//! Descriptor-pinned `O_RDONLY | O_NOFOLLOW` SHA-384 tree custody walker (`specs/pty.md` §3.6).

use crate::{CustodyEntry, OracleError};
use sha2::{Digest, Sha384};
use srx_proto::Sha384Digest;
use std::io::Read;
use std::path::Path;

const CHUNK_BYTES: usize = 64 * 1024;

/// Walks `root` rejecting symlinks, FIFOs, sockets, and devices, returning a sorted
/// deterministic SHA-384 aggregate digest and per-file [`CustodyEntry`] list.
pub fn walk_tree_custody(root: &Path) -> Result<(Sha384Digest, Vec<CustodyEntry>), OracleError> {
    let mut entries = Vec::new();
    imp::walk_root(root, &mut entries)?;
    entries.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));

    let mut agg = Sha384::new();
    for entry in &entries {
        agg.update(entry.rel_path.as_bytes());
        agg.update([0u8]);
        agg.update(entry.size.to_le_bytes());
        agg.update(entry.sha384.0);
        agg.update([0u8]);
    }
    let digest = agg.finalize();
    let mut out = [0u8; 48];
    out.copy_from_slice(&digest);
    Ok((Sha384Digest(out), entries))
}

fn stream_sha384(reader: &mut impl Read) -> Result<(u64, Sha384Digest), OracleError> {
    let mut hasher = Sha384::new();
    let mut buf = [0u8; CHUNK_BYTES];
    let mut total = 0u64;
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("custody read failed: {e}"),
            })?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total = total.saturating_add(n as u64);
    }
    let digest = hasher.finalize();
    let mut out = [0u8; 48];
    out.copy_from_slice(&digest);
    Ok((total, Sha384Digest(out)))
}

#[cfg(unix)]
mod imp {
    use super::*;
    use rustix::fs::{Dir, FileType, Mode, OFlags, fstat, openat};
    use std::fs::File;
    use std::os::fd::OwnedFd;

    pub(super) fn walk_root(root: &Path, out: &mut Vec<CustodyEntry>) -> Result<(), OracleError> {
        let root_fd = openat(
            rustix::fs::CWD,
            root,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| OracleError::CustodySymlinkRejected {
            rel_path: ".".to_owned(),
        })?;
        walk_dir_fd(&root_fd, "", out)
    }

    fn walk_dir_fd(
        dir_fd: &OwnedFd,
        prefix: &str,
        out: &mut Vec<CustodyEntry>,
    ) -> Result<(), OracleError> {
        let mut names = Vec::new();
        let dup_fd = rustix::io::fcntl_dupfd_cloexec(dir_fd, 0).map_err(|e| {
            OracleError::IsolationCheckFailed {
                reason: format!("dupfd failed: {e}"),
            }
        })?;
        let mut dir = Dir::read_from(&dup_fd).map_err(|e| OracleError::IsolationCheckFailed {
            reason: format!("opendir failed: {e}"),
        })?;
        while let Some(entry_res) = dir.read() {
            let entry = entry_res.map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("readdir failed: {e}"),
            })?;
            let raw = entry.file_name().to_bytes();
            if raw == b"." || raw == b".." {
                continue;
            }
            let name =
                std::str::from_utf8(raw).map_err(|_| OracleError::CustodySymlinkRejected {
                    rel_path: format!("{prefix}<non-utf8>"),
                })?;
            names.push(name.to_owned());
        }
        names.sort();

        for name in names {
            let rel_path = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            let fd = openat(
                dir_fd,
                name.as_str(),
                OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
                Mode::empty(),
            )
            .map_err(|_| OracleError::CustodySymlinkRejected {
                rel_path: rel_path.clone(),
            })?;
            let st = fstat(&fd).map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("fstat {rel_path}: {e}"),
            })?;
            match FileType::from_raw_mode(st.st_mode) {
                FileType::Directory => {
                    walk_dir_fd(&fd, &rel_path, out)?;
                }
                FileType::RegularFile => {
                    let mut file = File::from(fd);
                    let (size, sha384) = stream_sha384(&mut file)?;
                    let mtime_ns = (st.st_mtime as i64)
                        .saturating_mul(1_000_000_000)
                        .saturating_add(st.st_mtime_nsec as i64);
                    out.push(CustodyEntry {
                        rel_path,
                        dev: st.st_dev as u64,
                        ino: st.st_ino as u64,
                        size,
                        mtime_ns,
                        sha384,
                    });
                }
                _ => {
                    return Err(OracleError::CustodySymlinkRejected { rel_path });
                }
            }
        }
        Ok(())
    }
}

#[cfg(not(unix))]
mod imp {
    use super::*;
    use std::fs::{self, File};
    use std::time::UNIX_EPOCH;

    pub(super) fn walk_root(root: &Path, out: &mut Vec<CustodyEntry>) -> Result<(), OracleError> {
        let meta = fs::symlink_metadata(root).map_err(|_| OracleError::CustodySymlinkRejected {
            rel_path: ".".to_owned(),
        })?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(OracleError::CustodySymlinkRejected {
                rel_path: ".".to_owned(),
            });
        }
        walk_dir(root, "", out)
    }

    fn walk_dir(dir: &Path, prefix: &str, out: &mut Vec<CustodyEntry>) -> Result<(), OracleError> {
        let mut children = Vec::new();
        for res in fs::read_dir(dir).map_err(|e| OracleError::IsolationCheckFailed {
            reason: format!("read_dir failed: {e}"),
        })? {
            let entry = res.map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("dir entry failed: {e}"),
            })?;
            let name = entry
                .file_name()
                .to_str()
                .ok_or_else(|| OracleError::CustodySymlinkRejected {
                    rel_path: format!("{prefix}<non-utf8>"),
                })?
                .to_owned();
            children.push((name, entry.path()));
        }
        children.sort_by(|a, b| a.0.cmp(&b.0));

        for (name, path) in children {
            let rel_path = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            let meta =
                fs::symlink_metadata(&path).map_err(|_| OracleError::CustodySymlinkRejected {
                    rel_path: rel_path.clone(),
                })?;
            if meta.file_type().is_symlink() {
                return Err(OracleError::CustodySymlinkRejected { rel_path });
            }
            if meta.file_type().is_dir() {
                walk_dir(&path, &rel_path, out)?;
            } else if meta.file_type().is_file() {
                let mut file =
                    File::open(&path).map_err(|e| OracleError::IsolationCheckFailed {
                        reason: format!("open {rel_path}: {e}"),
                    })?;
                let (size, sha384) = stream_sha384(&mut file)?;
                let mtime_ns = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos() as i64)
                    .unwrap_or(0);
                out.push(CustodyEntry {
                    rel_path,
                    dev: 0,
                    ino: 0,
                    size,
                    mtime_ns,
                    sha384,
                });
            } else {
                return Err(OracleError::CustodySymlinkRejected { rel_path });
            }
        }
        Ok(())
    }
}

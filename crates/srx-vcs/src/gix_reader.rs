//! In-process read-only VCS backend backed by `gix` (`default-features = false`).

use crate::{AiBlameSpan, RefBackend, VcsError, VcsReader};
use srx_proto::{Oid, RepoHashAlgo};
use std::path::{Path, PathBuf};

/// Lock-free repository reader using `gix` without HTTP, TLS, or curl crates.
pub struct GixVcsReader {
    repo_root: PathBuf,
}

impl GixVcsReader {
    /// Opens a repository reader bound to `repo_root`.
    pub fn open(repo_root: &Path) -> Result<Self, VcsError> {
        let _repo = gix::open(repo_root).map_err(|e| VcsError::Io(e.to_string()))?;
        Ok(Self {
            repo_root: repo_root.to_path_buf(),
        })
    }

    fn open_repo(&self) -> Result<gix::Repository, VcsError> {
        gix::open(&self.repo_root).map_err(|e| VcsError::Io(e.to_string()))
    }
}

impl VcsReader for GixVcsReader {
    fn repo_algo(&self) -> Result<RepoHashAlgo, VcsError> {
        let repo = self.open_repo()?;
        match repo.object_hash() {
            gix::hash::Kind::Sha1 => Ok(RepoHashAlgo::Sha1),
            #[allow(unreachable_patterns)]
            _ => Ok(RepoHashAlgo::Sha256),
        }
    }

    fn ref_backend(&self) -> Result<RefBackend, VcsError> {
        // Use hardened `git rev-parse --show-ref-format` so we never touch raw `.git/refs`.
        let out = std::process::Command::new("git")
            .current_dir(&self.repo_root)
            .args([
                "-c",
                "core.fsmonitor=false",
                "rev-parse",
                "--show-ref-format",
            ])
            .output()
            .map_err(|e| VcsError::BinaryMissing {
                name: format!("git: {e}"),
            })?;
        if !out.status.success() {
            return Ok(RefBackend::Files);
        }
        let fmt = String::from_utf8_lossy(&out.stdout);
        if fmt.trim().eq_ignore_ascii_case("reftable") {
            Ok(RefBackend::Reftable)
        } else {
            Ok(RefBackend::Files)
        }
    }

    fn resolve_ref(&self, ref_name: &str) -> Result<Option<Oid>, VcsError> {
        let repo = self.open_repo()?;
        let id = if ref_name == "HEAD" {
            repo.head_id().ok().map(|h| h.detach())
        } else {
            repo.try_find_reference(ref_name)
                .map_err(|e| VcsError::Io(e.to_string()))?
                .and_then(|r| r.into_fully_peeled_id().ok().map(|id| id.detach()))
        };
        let Some(oid) = id else {
            return Ok(None);
        };
        let algo = match oid.kind() {
            gix::hash::Kind::Sha1 => RepoHashAlgo::Sha1,
            #[allow(unreachable_patterns)]
            _ => RepoHashAlgo::Sha256,
        };
        Oid::from_slice(algo, oid.as_bytes())
            .map(Some)
            .ok_or_else(|| VcsError::Io("invalid oid length from gix".to_owned()))
    }

    fn read_blob(&self, oid: &Oid, max_bytes: usize) -> Result<Vec<u8>, VcsError> {
        let repo = self.open_repo()?;
        let gix_id = gix::ObjectId::try_from(oid.as_bytes())
            .map_err(|e| VcsError::Io(format!("invalid object id: {e}")))?;
        let obj = repo
            .find_object(gix_id)
            .map_err(|e| VcsError::Io(e.to_string()))?;
        let blob = obj
            .try_into_blob()
            .map_err(|e| VcsError::Io(e.to_string()))?;
        if blob.data.len() > max_bytes {
            return Err(VcsError::Io(format!(
                "blob length {} exceeds cap {}",
                blob.data.len(),
                max_bytes
            )));
        }
        Ok(blob.data.to_vec())
    }

    fn diff_trees(&self, base: &Oid, head: &Oid) -> Result<Vec<u8>, VcsError> {
        let base_hex = oid_to_hex(base);
        let head_hex = oid_to_hex(head);
        let out = std::process::Command::new("git")
            .current_dir(&self.repo_root)
            .args([
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.hooksPath=/dev/null",
                "diff",
                "--no-ext-diff",
                "--no-textconv",
                &base_hex,
                &head_hex,
            ])
            .output()
            .map_err(|e| VcsError::BinaryMissing {
                name: format!("git: {e}"),
            })?;
        if !out.status.success() {
            return Err(VcsError::SubprocessFailed {
                exit_code: out.status.code().unwrap_or(-1),
                stderr_tail: String::from_utf8_lossy(&out.stderr).into_owned(),
            });
        }
        Ok(out.stdout)
    }

    fn blame_ai(&self, _path: &str, _commit: &Oid) -> Result<Vec<AiBlameSpan>, VcsError> {
        Ok(Vec::new())
    }
}

pub(crate) fn oid_to_hex(oid: &Oid) -> String {
    let mut out = String::with_capacity(oid.as_bytes().len() * 2);
    for b in oid.as_bytes() {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

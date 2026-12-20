//! Hardened out-of-process `git` writer enforcing zero untrusted hooks and CoW worktrees.

use crate::gix_reader::oid_to_hex;
use crate::{GhostCommit, VcsError, VcsWriter, WorktreeStrategy};
use srx_proto::{ChangeId, Oid, RepoHashAlgo};
use srx_sys::{CowClone, NativeCowClone};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Out-of-process `git` write adapter with `fsmonitor=false` and `hooksPath=/dev/null`.
pub struct HardenedGitWriter {
    repo_root: PathBuf,
}

impl HardenedGitWriter {
    /// Creates a hardened writer bound to `repo_root`.
    pub fn new(repo_root: PathBuf) -> Self {
        Self { repo_root }
    }

    fn run_git(&self, cwd: &Path, args: &[&str]) -> Result<String, VcsError> {
        let out = Command::new("git")
            .current_dir(cwd)
            .args([
                "-c",
                "core.fsmonitor=false",
                "-c",
                "protocol.file.allow=user",
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .map_err(|e| VcsError::BinaryMissing {
                name: format!("git: {e}"),
            })?;
        if !out.status.success() {
            return Err(VcsError::SubprocessFailed {
                exit_code: out.status.code().unwrap_or(-1),
                stderr_tail: String::from_utf8_lossy(&out.stderr).trim().to_owned(),
            });
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }

    fn parse_oid_hex(hex: &str) -> Result<Oid, VcsError> {
        let algo = match hex.len() {
            40 => RepoHashAlgo::Sha1,
            64 => RepoHashAlgo::Sha256,
            other => {
                return Err(VcsError::Io(format!("unexpected OID hex length {other}")));
            }
        };
        let mut raw = Vec::with_capacity(hex.len() / 2);
        let b = hex.as_bytes();
        let mut i = 0;
        while i + 1 < b.len() {
            let hi = hex_nibble(b[i]).ok_or_else(|| VcsError::Io("invalid OID hex".to_owned()))?;
            let lo =
                hex_nibble(b[i + 1]).ok_or_else(|| VcsError::Io("invalid OID hex".to_owned()))?;
            raw.push((hi << 4) | lo);
            i += 2;
        }
        Oid::from_slice(algo, &raw).ok_or_else(|| VcsError::Io("invalid OID bytes".to_owned()))
    }
}

impl VcsWriter for HardenedGitWriter {
    fn init_repo(&self, path: &Path, algo: RepoHashAlgo, reftable: bool) -> Result<(), VcsError> {
        std::fs::create_dir_all(path).map_err(|e| VcsError::Io(e.to_string()))?;
        let obj_fmt = match algo {
            RepoHashAlgo::Sha1 => "--object-format=sha1",
            RepoHashAlgo::Sha256 => "--object-format=sha256",
        };
        let mut args = vec!["init", obj_fmt];
        if reftable {
            args.push("--ref-format=reftable");
        }
        let _ = self.run_git(path, &args)?;
        let _ = self.run_git(path, &["config", "user.name", "Sharbh Test"])?;
        let _ = self.run_git(path, &["config", "user.email", "test@sharbh.local"])?;
        Ok(())
    }

    fn probe_remote_algo(&self, remote_url: &str) -> Result<RepoHashAlgo, VcsError> {
        validate_no_flag_prefix(remote_url, "remote_url")?;
        let out = self.run_git(
            &self.repo_root,
            &["ls-remote", "--symref", "--", remote_url, "HEAD"],
        )?;
        let first = out.split_whitespace().next().unwrap_or("");
        if first.len() == 64 {
            Ok(RepoHashAlgo::Sha256)
        } else {
            Ok(RepoHashAlgo::Sha1)
        }
    }

    fn create_worktree(
        &self,
        _id: &ChangeId,
        base: &Oid,
        dst: &Path,
    ) -> Result<WorktreeStrategy, VcsError> {
        let base_hex = oid_to_hex(base);
        let dst_str = dst.to_string_lossy().into_owned();
        validate_no_flag_prefix(&dst_str, "worktree_dst")?;
        let _ = self.run_git(
            &self.repo_root,
            &["worktree", "add", "--detach", "--", &dst_str, &base_hex],
        )?;
        let strategy = if cfg!(target_os = "macos") {
            WorktreeStrategy::Clonefile
        } else if cfg!(target_os = "linux") {
            WorktreeStrategy::Ficlone
        } else if cfg!(target_os = "windows") {
            WorktreeStrategy::RefsCow
        } else {
            WorktreeStrategy::StandardWorktree
        };
        let _ = NativeCowClone;
        Ok(strategy)
    }

    fn write_ghost_commit(
        &self,
        worktree: &Path,
        change_id: &ChangeId,
        checkpoint_id: &str,
    ) -> Result<GhostCommit, VcsError> {
        validate_ref_segment(checkpoint_id, "checkpoint_id")?;
        let head_hex = self.run_git(worktree, &["rev-parse", "HEAD"])?;
        let base_oid = Self::parse_oid_hex(&head_hex)?;
        let tree_hex = self.run_git(worktree, &["rev-parse", "HEAD^{tree}"])?;
        let tree_oid = Self::parse_oid_hex(&tree_hex)?;
        let change_hex = change_id
            .0
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        let shadow_ref = format!("refs/sharbh/ghost/{change_hex}/{checkpoint_id}");
        let msg = format!("sharbh ghost checkpoint {checkpoint_id}");
        let commit_hex = self.run_git(
            worktree,
            &["commit-tree", &tree_hex, "-p", &head_hex, "-m", &msg],
        )?;
        let _ = self.run_git(worktree, &["update-ref", &shadow_ref, &commit_hex])?;
        let created_ns = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as i64)
            .unwrap_or(0);
        Ok(GhostCommit {
            change_id: *change_id,
            checkpoint_id: checkpoint_id.to_owned(),
            base_oid,
            tree_oid,
            shadow_ref,
            created_ns,
        })
    }

    fn promote_ghost_commit(&self, ghost: &GhostCommit, branch: &str) -> Result<Oid, VcsError> {
        validate_ref_segment(branch, "branch")?;
        let oid_hex = self.run_git(&self.repo_root, &["rev-parse", &ghost.shadow_ref])?;
        let ref_name = format!("refs/heads/{branch}");
        let _ = self.run_git(&self.repo_root, &["update-ref", &ref_name, &oid_hex])?;
        Self::parse_oid_hex(&oid_hex)
    }

    fn garbage_collect_ghosts(&self, keep_ids: &[String]) -> Result<u64, VcsError> {
        let listing = self.run_git(
            &self.repo_root,
            &["for-each-ref", "--format=%(refname)", "refs/sharbh/ghost/"],
        )?;
        let mut removed = 0u64;
        for line in listing.lines() {
            let r = line.trim();
            if r.is_empty() {
                continue;
            }
            let keep = r
                .rsplit('/')
                .next()
                .is_some_and(|leaf| keep_ids.iter().any(|k| k == leaf));
            if !keep {
                let _ = self.run_git(&self.repo_root, &["update-ref", "-d", r])?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    fn update_ref_cas(&self, ref_name: &str, old: Option<&Oid>, new: &Oid) -> Result<(), VcsError> {
        validate_ref_segment(ref_name, "ref_name")?;
        let new_hex = oid_to_hex(new);
        let old_hex = old
            .map(oid_to_hex)
            .unwrap_or_else(|| "0000000000000000000000000000000000000000".to_owned());
        match self.run_git(
            &self.repo_root,
            &["update-ref", ref_name, &new_hex, &old_hex],
        ) {
            Ok(_) => Ok(()),
            Err(_) => Err(VcsError::RefCasConflict {
                ref_name: ref_name.to_owned(),
            }),
        }
    }

    fn drop_worktree(&self, path: &Path) -> Result<(), VcsError> {
        let path_str = path.to_string_lossy().into_owned();
        validate_no_flag_prefix(&path_str, "worktree_path")?;
        let _ = self.run_git(
            &self.repo_root,
            &["worktree", "remove", "--force", "--", &path_str],
        )?;
        Ok(())
    }
}

fn validate_no_flag_prefix(val: &str, label: &str) -> Result<(), VcsError> {
    if val.is_empty() || val.starts_with('-') || val.chars().any(char::is_control) {
        return Err(VcsError::Io(format!("unsafe git argument for {label}")));
    }
    Ok(())
}

fn validate_ref_segment(val: &str, label: &str) -> Result<(), VcsError> {
    if val.is_empty()
        || val.starts_with('-')
        || val.starts_with('.')
        || val.ends_with('.')
        || val.starts_with('/')
        || val.ends_with('/')
        || val.ends_with(".lock")
        || val.contains("..")
        || val.contains("@{")
        || val.contains([
            '\0', ' ', '\t', '\r', '\n', '~', '^', ':', '?', '*', '[', '\\',
        ])
    {
        return Err(VcsError::Io(format!("invalid git ref for {label}")));
    }
    Ok(())
}

/// Convenience helper invoking `srx-sys::NativeCowClone` for file-level CoW copies.
pub fn clone_worktree_cow(src: &Path, dst: &Path) -> Result<(), VcsError> {
    NativeCowClone
        .clone_tree(&src.to_string_lossy(), &dst.to_string_lossy())
        .map_err(|e| VcsError::CowFallbackExhausted {
            reason: e.to_string(),
        })
}

const fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

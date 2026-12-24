//! Fault-injectable Copy-on-Write worktree setup and `.staging/` cleanup (`FF-015`, `VCS-03, 08, 13`).

use crate::runner::{HardenedGitRunner, to_windows_long_path};
use crate::{VcsError, WorktreeStrategy};
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::process::Command;

const MAX_REMOVE_DEPTH: usize = 64;
#[cfg(any(target_os = "macos", target_os = "linux"))]
const MAX_CLONE_DEPTH: usize = 64;
#[cfg(any(target_os = "macos", target_os = "linux"))]
const MAX_CLONE_FILES: usize = 65_536;

/// Failure category that a [`CowStrategyBackend`] returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CowProbeError {
    CrossDevice,
    Unsupported,
    NoSpace,
    SymlinkBlocked,
    Io,
}

/// Structured error from a CoW clone attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CowFailure {
    pub kind: CowProbeError,
    pub detail: String,
}

/// Replaceable CoW cloner that supports deterministic `EXDEV`/`ENOTSUP` tests (`VCS-03`).
pub trait CowStrategyBackend: Send + Sync {
    fn clone_cow(&self, src: &Path, dst: &Path) -> Result<WorktreeStrategy, CowFailure>;
}

/// Default safe OS CoW backend (`cp -c -P` on macOS, `cp --reflink=always` on Linux).
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeCowStrategyBackend;

impl CowStrategyBackend for NativeCowStrategyBackend {
    fn clone_cow(&self, src: &Path, dst: &Path) -> Result<WorktreeStrategy, CowFailure> {
        #[cfg(target_os = "macos")]
        {
            check_root_not_symlink(src)?;
            let mut file_count = 0usize;
            clone_dir_recursive(src, dst, 0, &mut file_count, copy_macos_clonefile)?;
            Ok(WorktreeStrategy::Clonefile)
        }
        #[cfg(target_os = "linux")]
        {
            check_root_not_symlink(src)?;
            let mut file_count = 0usize;
            clone_dir_recursive(src, dst, 0, &mut file_count, copy_linux_reflink)?;
            Ok(WorktreeStrategy::Ficlone)
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        {
            let _ = (src, dst);
            Err(CowFailure {
                kind: CowProbeError::Unsupported,
                detail: "native CoW clone is unavailable on this filesystem".to_owned(),
            })
        }
    }
}

/// Options that control transactional CoW worktree setup.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorktreeProvisionOptions {
    pub staging_root: Option<PathBuf>,
    pub sparse_paths: Vec<String>,
    pub apply_worktreeinclude: bool,
}

/// Summary counters that [`StagingCleanup::sweep`] returns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StagingCleanupReport {
    pub dirs_removed: u64,
    pub files_removed: u64,
    pub readonly_cleared: u64,
    pub worktrees_pruned: bool,
}

/// Crash-recovery sweeper for orphaned `.staging/` worktree directories (`VCS-08`).
pub struct StagingCleanup;

impl StagingCleanup {
    /// Removes staged directories, `.lock` files, and symlinks without target traversal.
    pub fn sweep(
        staging_root: &Path,
        repo_root: Option<&Path>,
        runner: &HardenedGitRunner,
    ) -> Result<StagingCleanupReport, VcsError> {
        let mut report = StagingCleanupReport::default();
        match fs::symlink_metadata(staging_root) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    fs::remove_file(staging_root)
                        .map_err(|e| VcsError::Io(format!("remove staging symlink failed: {e}")))?;
                    report.files_removed = report.files_removed.saturating_add(1);
                } else if meta.is_dir() {
                    for entry in fs::read_dir(staging_root)
                        .map_err(|e| VcsError::Io(format!("read staging root failed: {e}")))?
                    {
                        let entry = entry.map_err(|e| {
                            VcsError::Io(format!("staging directory entry failed: {e}"))
                        })?;
                        let path = entry.path();
                        remove_tree_clear_ro(&path, &mut report)?;
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(VcsError::Io(format!(
                    "inspect metadata for staging root failed: {e}"
                )));
            }
        }
        if let Some(root) = repo_root {
            let (code, _, _) =
                runner.run_status(root, &["worktree", "prune", "--expire=now"], &[])?;
            report.worktrees_pruned = code == 0;
        }
        Ok(report)
    }
}

/// Removes a path tree recursively after it clears read-only attributes (`VCS-08`).
pub(crate) fn remove_tree_clear_ro(
    path: &Path,
    report: &mut StagingCleanupReport,
) -> Result<(), VcsError> {
    remove_tree_clear_ro_depth(path, 0, report)
}

fn remove_tree_clear_ro_depth(
    path: &Path,
    depth: usize,
    report: &mut StagingCleanupReport,
) -> Result<(), VcsError> {
    if depth > MAX_REMOVE_DEPTH {
        return Err(VcsError::Io(
            "staging cleanup directory depth limit exceeded".to_owned(),
        ));
    }
    let target = to_windows_long_path(path);
    let meta = match fs::symlink_metadata(&target) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => {
            return Err(VcsError::Io(format!(
                "inspect metadata for {} failed: {e}",
                target.display()
            )));
        }
    };
    if meta.file_type().is_symlink() {
        fs::remove_file(&target).map_err(|e| {
            VcsError::Io(format!("unlink symlink {} failed: {e}", target.display()))
        })?;
        report.files_removed = report.files_removed.saturating_add(1);
        return Ok(());
    }
    if meta.permissions().readonly() {
        clear_readonly(&target, &meta)?;
        report.readonly_cleared = report.readonly_cleared.saturating_add(1);
    }
    if meta.is_dir() {
        for entry in fs::read_dir(&target)
            .map_err(|e| VcsError::Io(format!("read directory {} failed: {e}", target.display())))?
        {
            let entry = entry.map_err(|e| VcsError::Io(format!("directory entry failed: {e}")))?;
            remove_tree_clear_ro_depth(&entry.path(), depth + 1, report)?;
        }
        fs::remove_dir(&target).map_err(|e| {
            VcsError::Io(format!("remove directory {} failed: {e}", target.display()))
        })?;
        report.dirs_removed = report.dirs_removed.saturating_add(1);
    } else {
        fs::remove_file(&target)
            .map_err(|e| VcsError::Io(format!("remove file {} failed: {e}", target.display())))?;
        report.files_removed = report.files_removed.saturating_add(1);
    }
    Ok(())
}

/// Removes all children of `dir` except `.git` so fallback checkout starts clean.
pub(crate) fn clear_dir_except_git(dir: &Path) -> Result<(), VcsError> {
    let meta = fs::symlink_metadata(dir).map_err(|e| {
        VcsError::Io(format!(
            "inspect metadata for {} failed: {e}",
            dir.display()
        ))
    })?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(VcsError::Io(format!(
            "directory {} must be a real non-symlink directory",
            dir.display()
        )));
    }
    let mut report = StagingCleanupReport::default();
    for entry in fs::read_dir(dir)
        .map_err(|e| VcsError::Io(format!("read directory {} failed: {e}", dir.display())))?
    {
        let entry = entry.map_err(|e| VcsError::Io(format!("directory entry failed: {e}")))?;
        if entry.file_name() == ".git" {
            continue;
        }
        remove_tree_clear_ro(&entry.path(), &mut report)?;
    }
    Ok(())
}

fn clear_readonly(path: &Path, meta: &fs::Metadata) -> Result<(), VcsError> {
    let cur = fs::symlink_metadata(path).map_err(|e| {
        VcsError::Io(format!(
            "inspect metadata for {} failed: {e}",
            path.display()
        ))
    })?;
    if cur.file_type().is_symlink() {
        return Ok(());
    }
    let mut perms = meta.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = perms.mode();
        let next = if meta.is_dir() {
            mode | 0o700
        } else {
            mode | 0o200
        };
        perms.set_mode(next);
    }
    #[cfg(not(unix))]
    {
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
    }
    fs::set_permissions(path, perms)
        .map_err(|e| VcsError::Io(format!("chmod {} failed: {e}", path.display())))
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn check_root_not_symlink(src: &Path) -> Result<(), CowFailure> {
    let meta = fs::symlink_metadata(src).map_err(|e| CowFailure {
        kind: classify_io_error(&e),
        detail: format!("inspect metadata for {} failed: {e}", src.display()),
    })?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(CowFailure {
            kind: CowProbeError::SymlinkBlocked,
            detail: format!("CoW source root is not a real directory: {}", src.display()),
        });
    }
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn clone_dir_recursive<F>(
    src: &Path,
    dst: &Path,
    depth: usize,
    file_count: &mut usize,
    copy_file: F,
) -> Result<(), CowFailure>
where
    F: Fn(&Path, &Path) -> Result<(), CowFailure> + Copy,
{
    if depth > MAX_CLONE_DEPTH {
        return Err(CowFailure {
            kind: CowProbeError::Io,
            detail: "directory recursion limit exceeded".to_owned(),
        });
    }
    if let Ok(dmeta) = fs::symlink_metadata(dst) {
        if dmeta.file_type().is_symlink() {
            return Err(CowFailure {
                kind: CowProbeError::SymlinkBlocked,
                detail: format!("CoW destination is a symlink: {}", dst.display()),
            });
        }
        if !dmeta.is_dir() {
            return Err(CowFailure {
                kind: CowProbeError::Io,
                detail: format!("CoW destination is not a directory: {}", dst.display()),
            });
        }
    }
    fs::create_dir_all(dst).map_err(|e| CowFailure {
        kind: classify_io_error(&e),
        detail: format!("create directory {} failed: {e}", dst.display()),
    })?;
    let entries = fs::read_dir(src).map_err(|e| CowFailure {
        kind: classify_io_error(&e),
        detail: format!("read directory {} failed: {e}", src.display()),
    })?;
    for entry in entries {
        let entry = entry.map_err(|e| CowFailure {
            kind: classify_io_error(&e),
            detail: format!("directory entry failed: {e}"),
        })?;
        let name = entry.file_name();
        if depth == 0 && name == ".git" {
            continue;
        }
        let src_path = entry.path();
        let meta = fs::symlink_metadata(&src_path).map_err(|e| CowFailure {
            kind: classify_io_error(&e),
            detail: format!("inspect metadata for {} failed: {e}", src_path.display()),
        })?;
        if meta.file_type().is_symlink() {
            return Err(CowFailure {
                kind: CowProbeError::SymlinkBlocked,
                detail: format!("symlink blocked during CoW clone: {}", src_path.display()),
            });
        }
        let dst_path = dst.join(&name);
        if meta.is_dir() {
            clone_dir_recursive(&src_path, &dst_path, depth + 1, file_count, copy_file)?;
        } else if meta.is_file() {
            *file_count = file_count.saturating_add(1);
            if *file_count > MAX_CLONE_FILES {
                return Err(CowFailure {
                    kind: CowProbeError::Io,
                    detail: "file count limit exceeded during CoW clone".to_owned(),
                });
            }
            if let Ok(dst_meta) = fs::symlink_metadata(&dst_path)
                && (dst_meta.file_type().is_symlink() || !dst_meta.is_file())
            {
                return Err(CowFailure {
                    kind: CowProbeError::SymlinkBlocked,
                    detail: format!(
                        "CoW destination file is symlink or non-file: {}",
                        dst_path.display()
                    ),
                });
            }
            copy_file(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn copy_macos_clonefile(src: &Path, dst: &Path) -> Result<(), CowFailure> {
    let out = Command::new("/bin/cp")
        .env_clear()
        .args(["-c", "-p", "-P", "--"])
        .arg(src)
        .arg(dst)
        .output()
        .map_err(|e| CowFailure {
            kind: classify_io_error(&e),
            detail: format!("spawn /bin/cp -c -p -P failed: {e}"),
        })?;
    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    Err(CowFailure {
        kind: classify_stderr(&stderr),
        detail: stderr.trim().to_owned(),
    })
}

#[cfg(target_os = "linux")]
fn copy_linux_reflink(src: &Path, dst: &Path) -> Result<(), CowFailure> {
    let cp_bin = if Path::new("/usr/bin/cp").is_file() {
        "/usr/bin/cp"
    } else {
        "/bin/cp"
    };
    let out = Command::new(cp_bin)
        .env_clear()
        .args(["--reflink=always", "--no-dereference", "--"])
        .arg(src)
        .arg(dst)
        .output()
        .map_err(|e| CowFailure {
            kind: classify_io_error(&e),
            detail: format!("spawn {cp_bin} --reflink=always failed: {e}"),
        })?;
    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    Err(CowFailure {
        kind: classify_stderr(&stderr),
        detail: stderr.trim().to_owned(),
    })
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn classify_io_error(err: &std::io::Error) -> CowProbeError {
    match err.raw_os_error() {
        Some(18) => CowProbeError::CrossDevice,
        Some(28) => CowProbeError::NoSpace,
        Some(45 | 95) => CowProbeError::Unsupported,
        _ => CowProbeError::Io,
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn classify_stderr(stderr: &str) -> CowProbeError {
    let lower = stderr.to_ascii_lowercase();
    if lower.contains("cross-device") || lower.contains("exdev") {
        CowProbeError::CrossDevice
    } else if lower.contains("no space left") || lower.contains("enospc") {
        CowProbeError::NoSpace
    } else if lower.contains("not supported")
        || lower.contains("enotsup")
        || lower.contains("invalid argument")
    {
        CowProbeError::Unsupported
    } else {
        CowProbeError::Io
    }
}

#[cfg(test)]
mod batch_ag_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("srx-vcs-cow-{tag}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
        dir
    }

    #[test]
    fn clear_dir_except_git_and_remove_tree_enforce_symlink_and_depth_guards() {
        let dir = temp_dir("guards");
        let victim = dir.join("victim");
        fs::create_dir_all(&victim).unwrap_or_else(|e| panic!("mkdir victim: {e}"));
        let keep = victim.join("keep.txt");
        fs::write(&keep, b"stay").unwrap_or_else(|e| panic!("write keep: {e}"));

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let link_dir = dir.join("link_dir");
            symlink(&victim, &link_dir).unwrap_or_else(|e| panic!("symlink dir: {e}"));
            assert!(clear_dir_except_git(&link_dir).is_err());
            assert!(keep.exists());

            let mut report = StagingCleanupReport::default();
            assert!(remove_tree_clear_ro(&link_dir, &mut report).is_ok());
            assert!(!link_dir.exists());
            assert!(keep.exists());
        }

        let mut deep = dir.join("deep");
        for i in 0..=(MAX_REMOVE_DEPTH + 1) {
            deep = deep.join(format!("d{i}"));
        }
        fs::create_dir_all(&deep).unwrap_or_else(|e| panic!("mkdir deep: {e}"));
        let mut report = StagingCleanupReport::default();
        assert!(remove_tree_clear_ro(&dir.join("deep"), &mut report).is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}

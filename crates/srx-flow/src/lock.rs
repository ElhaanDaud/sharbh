use std::fs::{self, File, OpenOptions};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const LOCK_FILE_NAME: &str = "refinery.lock";
pub const HOLDER_FILE_NAME: &str = "lock-holder.txt";
const MAX_HOLDER_BYTES: u64 = 4096;

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
pub(crate) const fn unix_o_nofollow() -> i32 {
    0x0100
}

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
pub(crate) const fn unix_o_nonblock() -> i32 {
    0x0004
}

#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )),
    any(target_arch = "aarch64", target_arch = "arm")
))]
pub(crate) const fn unix_o_nofollow() -> i32 {
    0o100000
}

#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )),
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
pub(crate) const fn unix_o_nofollow() -> i32 {
    0o400000
}

#[cfg(target_os = "linux")]
pub(crate) const fn unix_o_nonblock() -> i32 {
    0x0800
}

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
pub(crate) const fn unix_o_nonblock() -> i32 {
    0
}

pub(crate) fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("failed to stat {}: {e}", path.display()))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!(
            "path {} must be a regular non-symlink file",
            path.display()
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts
        .open(path)
        .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    let fmeta = file
        .metadata()
        .map_err(|e| format!("failed to stat {}: {e}", path.display()))?;
    if !fmeta.file_type().is_file() {
        return Err(format!("path {} must be a regular file", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (fmeta.dev(), fmeta.ino()) != (meta.dev(), meta.ino()) {
            return Err(format!(
                "path {} changed between stat and open",
                path.display()
            ));
        }
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    if (buf.len() as u64) > max_bytes {
        return Err(format!(
            "path {} exceeds {max_bytes} byte cap",
            path.display()
        ));
    }
    String::from_utf8(buf).map_err(|e| format!("invalid UTF-8 in {}: {e}", path.display()))
}

pub(crate) fn reject_if_symlink_or_nonfile(path: &Path) -> Result<(), String> {
    if let Ok(meta) = fs::symlink_metadata(path)
        && (meta.file_type().is_symlink() || !meta.file_type().is_file())
    {
        return Err(format!(
            "path {} must be a regular non-symlink file",
            path.display()
        ));
    }
    Ok(())
}

/// Exclusive advisory lock on a permanent non-unlinked file (`std::fs::File::lock`, Rust 1.89+).
pub struct FlowLock {
    _file: File,
    pub dir: PathBuf,
}

impl FlowLock {
    pub fn acquire(common_git_dir: &Path) -> Result<Self, String> {
        let dir = common_git_dir.join("srx-flow");
        if let Ok(meta) = fs::symlink_metadata(&dir)
            && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
        {
            return Err(format!(
                "lock directory {} must be a real non-symlink directory",
                dir.display()
            ));
        }
        fs::create_dir_all(&dir).map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
        let lock_path = dir.join(LOCK_FILE_NAME);
        let holder_path = dir.join(HOLDER_FILE_NAME);
        reject_if_symlink_or_nonfile(&lock_path)?;
        reject_if_symlink_or_nonfile(&holder_path)?;

        #[cfg(unix)]
        let file = {
            use std::os::unix::fs::OpenOptionsExt;
            OpenOptions::new()
                .create(true)
                .read(true)
                .write(true)
                .truncate(false)
                .mode(0o600)
                .custom_flags(unix_o_nofollow())
                .open(&lock_path)
                .map_err(|e| format!("failed to open {}: {e}", lock_path.display()))?
        };
        #[cfg(not(unix))]
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|e| format!("failed to open {}: {e}", lock_path.display()))?;
        let meta = file
            .metadata()
            .map_err(|e| format!("failed to stat {}: {e}", lock_path.display()))?;
        if !meta.file_type().is_file() {
            return Err(format!(
                "lock file {} must be a regular file",
                lock_path.display()
            ));
        }
        file.lock()
            .map_err(|e| format!("failed to lock {}: {e}", lock_path.display()))?;
        let ts = now_epoch_secs();
        let pid = std::process::id();
        let body = format!("pid={pid}\nacquired_epoch={ts}\n");
        let _ = write_holder_nofollow(&holder_path, body.as_bytes());
        Ok(Self { _file: file, dir })
    }

    pub fn try_read_holder(common_git_dir: &Path) -> Option<String> {
        let path = common_git_dir.join("srx-flow").join(HOLDER_FILE_NAME);
        let text = read_regular_utf8_capped(&path, MAX_HOLDER_BYTES).ok()?;
        let compact = text.lines().collect::<Vec<_>>().join(" ");
        if compact.is_empty() {
            None
        } else {
            Some(compact)
        }
    }
}

fn write_holder_nofollow(path: &Path, body: &[u8]) -> Result<(), String> {
    reject_if_symlink_or_nonfile(path)?;
    #[cfg(unix)]
    let mut f = {
        use std::os::unix::fs::OpenOptionsExt;
        OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .custom_flags(unix_o_nofollow() | unix_o_nonblock())
            .open(path)
            .map_err(|e| format!("failed to open {}: {e}", path.display()))?
    };
    #[cfg(not(unix))]
    let mut f = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    let meta = f
        .metadata()
        .map_err(|e| format!("failed to stat {}: {e}", path.display()))?;
    if !meta.file_type().is_file() {
        return Err(format!("path {} must be a regular file", path.display()));
    }
    f.write_all(body)
        .map_err(|e| format!("failed to write {}: {e}", path.display()))
}

impl Drop for FlowLock {
    fn drop(&mut self) {
        // Never unlink the lock file; removing it breaks inode-based mutual exclusion.
        let holder_path = self.dir.join(HOLDER_FILE_NAME);
        let body = format!("released_epoch={}\n", now_epoch_secs());
        let _ = write_holder_nofollow(&holder_path, body.as_bytes());
    }
}

pub fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

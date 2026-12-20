use std::fs::{self, File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const LOCK_FILE_NAME: &str = "refinery.lock";
pub const HOLDER_FILE_NAME: &str = "lock-holder.txt";

/// Exclusive advisory lock on a permanent non-unlinked file (`std::fs::File::lock`, Rust 1.89+).
pub struct FlowLock {
    _file: File,
    pub dir: PathBuf,
}

impl FlowLock {
    pub fn acquire(common_git_dir: &Path) -> Result<Self, String> {
        let dir = common_git_dir.join("srx-flow");
        fs::create_dir_all(&dir).map_err(|e| format!("failed to create {}: {e}", dir.display()))?;
        let lock_path = dir.join(LOCK_FILE_NAME);
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|e| format!("failed to open {}: {e}", lock_path.display()))?;
        file.lock()
            .map_err(|e| format!("failed to lock {}: {e}", lock_path.display()))?;
        let holder_path = dir.join(HOLDER_FILE_NAME);
        let ts = now_epoch_secs();
        let pid = std::process::id();
        let body = format!("pid={pid}\nacquired_epoch={ts}\n");
        let _ = fs::write(&holder_path, body);
        Ok(Self { _file: file, dir })
    }

    pub fn try_read_holder(common_git_dir: &Path) -> Option<String> {
        let path = common_git_dir.join("srx-flow").join(HOLDER_FILE_NAME);
        let text = fs::read_to_string(path).ok()?;
        let compact = text.lines().collect::<Vec<_>>().join(" ");
        if compact.is_empty() {
            None
        } else {
            Some(compact)
        }
    }
}

impl Drop for FlowLock {
    fn drop(&mut self) {
        // Never unlink the lock file; removing it breaks inode-based mutual exclusion.
        let holder_path = self.dir.join(HOLDER_FILE_NAME);
        if let Ok(mut f) = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&holder_path)
        {
            let _ = writeln!(f, "released_epoch={}", now_epoch_secs());
        }
    }
}

pub fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

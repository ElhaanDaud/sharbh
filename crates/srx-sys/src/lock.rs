//! Non-blocking cross-process advisory file locks.

use crate::{FileLock, SysError};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

#[cfg(unix)]
type HeldLock = std::os::fd::OwnedFd;
#[cfg(not(unix))]
type HeldLock = std::fs::File;

/// Advisory exclusive file lock table backed by `flock` on Unix and `File::try_lock` on non-Unix.
#[derive(Debug, Default)]
pub struct AdvisoryFileLock {
    held: Mutex<HashMap<PathBuf, HeldLock>>,
}

impl AdvisoryFileLock {
    /// Creates an empty lock registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Releases a previously acquired lock held at `path`.
    pub fn unlock(&self, path: &str) -> Result<(), SysError> {
        let mut guard = self
            .held
            .lock()
            .map_err(|_| SysError::Io("lock table poisoned".to_owned()))?;
        guard.remove(&PathBuf::from(path));
        Ok(())
    }
}

impl FileLock for AdvisoryFileLock {
    fn try_lock_exclusive(&self, path: &str) -> Result<bool, SysError> {
        let key = PathBuf::from(path);
        let mut guard = self
            .held
            .lock()
            .map_err(|_| SysError::Io("lock table poisoned".to_owned()))?;
        if guard.contains_key(&key) {
            return Ok(false);
        }

        #[cfg(unix)]
        {
            use rustix::fs::{FlockOperation, Mode, OFlags, flock, openat};
            if let Some(parent) = key.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)
                    .map_err(|e| SysError::Io(format!("create lock dir failed: {e}")))?;
            }
            let fd = openat(
                rustix::fs::CWD,
                key.as_path(),
                OFlags::RDWR | OFlags::CREATE | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::from_bits_truncate(0o600),
            )
            .map_err(|e| SysError::Io(format!("open lock `{path}` failed: {e}")))?;

            match flock(&fd, FlockOperation::NonBlockingLockExclusive) {
                Ok(()) => {
                    guard.insert(key, fd);
                    Ok(true)
                }
                Err(rustix::io::Errno::WOULDBLOCK) => Ok(false),
                Err(e) => Err(SysError::Io(format!("flock `{path}` failed: {e}"))),
            }
        }

        #[cfg(not(unix))]
        {
            use std::fs::OpenOptions;
            if let Some(parent) = key.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)
                    .map_err(|e| SysError::Io(format!("create lock dir failed: {e}")))?;
            }
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(&key)
                .map_err(|e| SysError::Io(format!("open lock `{path}` failed: {e}")))?;
            match file.try_lock() {
                Ok(()) => {
                    guard.insert(key, file);
                    Ok(true)
                }
                Err(std::fs::TryLockError::WouldBlock) => Ok(false),
                Err(std::fs::TryLockError::Error(e)) => {
                    Err(SysError::Io(format!("lock `{path}` failed: {e}")))
                }
            }
        }
    }
}

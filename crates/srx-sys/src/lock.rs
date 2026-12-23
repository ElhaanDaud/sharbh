//! Non-blocking cross-process advisory file locks.

use crate::{FileLock, SysError};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

#[cfg(unix)]
type HeldLock = std::os::fd::OwnedFd;
#[cfg(not(unix))]
type HeldLock = std::fs::File;

fn release_lock_handle(handle: &HeldLock) {
    #[cfg(unix)]
    {
        let _ = rustix::fs::flock(handle, rustix::fs::FlockOperation::Unlock);
    }
    #[cfg(not(unix))]
    {
        let _ = handle.unlock();
    }
}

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
        if let Some(handle) = guard.remove(&PathBuf::from(path)) {
            release_lock_handle(&handle);
        }
        Ok(())
    }
}

impl Drop for AdvisoryFileLock {
    fn drop(&mut self) {
        let map = match self.held.get_mut() {
            Ok(map) => map,
            Err(poisoned) => poisoned.into_inner(),
        };
        for (_, handle) in map.drain() {
            release_lock_handle(&handle);
        }
    }
}

impl FileLock for AdvisoryFileLock {
    fn try_lock_exclusive(&self, path: &str) -> Result<bool, SysError> {
        if path.is_empty()
            || path
                .chars()
                .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
        {
            return Err(SysError::PathTraversal(
                "lock path is empty or contains control/BiDi/invisible chars".to_owned(),
            ));
        }
        let key = PathBuf::from(path);
        let mut guard = self
            .held
            .lock()
            .map_err(|_| SysError::Io("lock table poisoned".to_owned()))?;
        if guard.contains_key(&key) {
            return Ok(false);
        }

        if let Some(parent) = key.parent()
            && !parent.as_os_str().is_empty()
            && let Ok(meta) = std::fs::symlink_metadata(parent)
            && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
        {
            return Err(SysError::PathTraversal(format!(
                "lock parent directory must be a real non-symlink directory: {}",
                parent.display()
            )));
        }
        if let Ok(meta) = std::fs::symlink_metadata(&key)
            && (meta.file_type().is_symlink() || !meta.file_type().is_file())
        {
            return Err(SysError::PathTraversal(format!(
                "lock path must be a regular non-symlink file: {path}"
            )));
        }

        #[cfg(unix)]
        {
            use rustix::fs::{FileType, FlockOperation, Mode, OFlags, flock, fstat, openat};
            if let Some(parent) = key.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)
                    .map_err(|e| SysError::Io(format!("create lock dir failed: {e}")))?;
            }
            let fd = openat(
                rustix::fs::CWD,
                key.as_path(),
                OFlags::RDWR
                    | OFlags::CREATE
                    | OFlags::NOFOLLOW
                    | OFlags::NONBLOCK
                    | OFlags::CLOEXEC,
                Mode::from_bits_truncate(0o600),
            )
            .map_err(|e| {
                if e == rustix::io::Errno::LOOP {
                    SysError::PathTraversal(format!(
                        "lock path must be a regular non-symlink file: {path}"
                    ))
                } else {
                    SysError::Io(format!("open lock `{path}` failed: {e}"))
                }
            })?;
            let st =
                fstat(&fd).map_err(|e| SysError::Io(format!("fstat lock `{path}` failed: {e}")))?;
            if FileType::from_raw_mode(st.st_mode) != FileType::RegularFile {
                return Err(SysError::PathTraversal(format!(
                    "lock path must be a regular non-symlink file: {path}"
                )));
            }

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
            let meta = file
                .metadata()
                .map_err(|e| SysError::Io(format!("stat lock `{path}` failed: {e}")))?;
            if !meta.file_type().is_file() {
                return Err(SysError::PathTraversal(format!(
                    "lock path must be a regular non-symlink file: {path}"
                )));
            }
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

#[cfg(all(test, unix))]
mod tests {
    use super::AdvisoryFileLock;
    use crate::FileLock;
    use std::path::PathBuf;

    fn clone_held_fd(lock: &AdvisoryFileLock, path: &PathBuf) -> std::os::fd::OwnedFd {
        let guard = lock
            .held
            .lock()
            .unwrap_or_else(|_| panic!("lock table poisoned"));
        let fd = guard
            .get(path)
            .unwrap_or_else(|| panic!("expected held fd for {}", path.display()));
        fd.try_clone()
            .unwrap_or_else(|e| panic!("try_clone failed: {e}"))
    }

    #[test]
    fn unlock_releases_flock_with_cloned_fd_alive() {
        let dir = std::env::temp_dir().join(format!("srx-sys-unlock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let lock_path = dir.join("plan.lock");
        let lock_str = lock_path.to_string_lossy().into_owned();

        let lock1 = AdvisoryFileLock::new();
        assert!(matches!(lock1.try_lock_exclusive(&lock_str), Ok(true)));
        let inherited_fd = clone_held_fd(&lock1, &lock_path);

        let lock2 = AdvisoryFileLock::new();
        assert!(matches!(lock2.try_lock_exclusive(&lock_str), Ok(false)));

        if let Err(e) = lock1.unlock(&lock_str) {
            panic!("unlock failed: {e}");
        }
        assert!(matches!(lock2.try_lock_exclusive(&lock_str), Ok(true)));

        drop(inherited_fd);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn drop_releases_flock_with_cloned_fd_alive() {
        let dir = std::env::temp_dir().join(format!("srx-sys-drop-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let lock_path = dir.join("plan.lock");
        let lock_str = lock_path.to_string_lossy().into_owned();

        let lock1 = AdvisoryFileLock::new();
        assert!(matches!(lock1.try_lock_exclusive(&lock_str), Ok(true)));
        let inherited_fd = clone_held_fd(&lock1, &lock_path);

        let lock2 = AdvisoryFileLock::new();
        assert!(matches!(lock2.try_lock_exclusive(&lock_str), Ok(false)));

        drop(lock1);
        assert!(matches!(lock2.try_lock_exclusive(&lock_str), Ok(true)));

        drop(inherited_fd);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

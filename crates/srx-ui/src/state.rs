//! Atomic on-disk `ui-state.v1.json` persistence with `.bak` rotation (`VER-SURF-29`).

use srx_kit::{MAX_UI_STATE_BYTES, SurfaceError, UiStateStore};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Result of loading `ui-state.v1.json` from disk.
#[derive(Debug, Clone, PartialEq)]
pub struct UiStateLoadOutcome {
    pub state: UiStateStore,
    pub rotated_corrupt: bool,
    pub backup_path: Option<PathBuf>,
}

fn backup_path_for(path: &Path) -> PathBuf {
    let mut os_name = path.file_name().unwrap_or_default().to_os_string();
    os_name.push(".bak");
    path.with_file_name(os_name)
}

fn temp_path_for(path: &Path) -> PathBuf {
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let mut os_name = path.file_name().unwrap_or_default().to_os_string();
    os_name.push(format!(".tmp.{}.{seq}", std::process::id()));
    path.with_file_name(os_name)
}

fn rotate_to_backup(
    path: &Path,
    expected_repo_hash: [u8; 32],
) -> Result<UiStateLoadOutcome, SurfaceError> {
    let bak = backup_path_for(path);
    fs::rename(path, &bak).map_err(|e| {
        SurfaceError::Platform(format!(
            "failed rotating ui-state '{}' to '{}': {e}",
            path.display(),
            bak.display()
        ))
    })?;
    Ok(UiStateLoadOutcome {
        state: UiStateStore {
            repo_root_hash: expected_repo_hash,
            ..UiStateStore::default()
        },
        rotated_corrupt: true,
        backup_path: Some(bak),
    })
}

/// Loads `ui-state.v1.json`, rejecting symlinks and rotating corrupt or oversized files to `.bak`.
pub fn load_or_rotate_ui_state_file(
    path: &Path,
    expected_repo_hash: [u8; 32],
) -> Result<UiStateLoadOutcome, SurfaceError> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            return Ok(UiStateLoadOutcome {
                state: UiStateStore {
                    repo_root_hash: expected_repo_hash,
                    ..UiStateStore::default()
                },
                rotated_corrupt: false,
                backup_path: None,
            });
        }
        Err(err) => {
            return Err(SurfaceError::Platform(format!(
                "failed stating ui-state '{}': {err}",
                path.display()
            )));
        }
    };
    if meta.file_type().is_symlink() {
        return Err(SurfaceError::Platform(
            "refusing symlink ui-state file".to_owned(),
        ));
    }
    if meta.len() > MAX_UI_STATE_BYTES as u64 {
        return rotate_to_backup(path, expected_repo_hash);
    }

    let bytes = fs::read(path).map_err(|e| {
        SurfaceError::Platform(format!("failed reading ui-state '{}': {e}", path.display()))
    })?;
    let Ok(state) = UiStateStore::decode_bounded(&bytes) else {
        return rotate_to_backup(path, expected_repo_hash);
    };
    if state.repo_root_hash != expected_repo_hash {
        return Ok(UiStateLoadOutcome {
            state: UiStateStore {
                repo_root_hash: expected_repo_hash,
                ..UiStateStore::default()
            },
            rotated_corrupt: false,
            backup_path: None,
        });
    }
    Ok(UiStateLoadOutcome {
        state,
        rotated_corrupt: false,
        backup_path: None,
    })
}

/// Atomically writes `ui-state.v1.json` with owner-only `0o600` permissions on Unix.
pub fn save_ui_state_file(path: &Path, state: &UiStateStore) -> Result<(), SurfaceError> {
    let bytes = state.encode_bounded()?;
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(SurfaceError::Platform(
                "refusing symlink ui-state target".to_owned(),
            ));
        }
        Ok(_) => {}
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => {
            return Err(SurfaceError::Platform(format!(
                "failed stating ui-state target '{}': {err}",
                path.display()
            )));
        }
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| {
            SurfaceError::Platform(format!(
                "failed creating ui-state directory '{}': {e}",
                parent.display()
            ))
        })?;
    }

    let tmp_path = temp_path_for(path);
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&tmp_path)
        .map_err(|e| {
            SurfaceError::Platform(format!(
                "failed opening temp ui-state '{}': {e}",
                tmp_path.display()
            ))
        })?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| {
                let _ = fs::remove_file(&tmp_path);
                SurfaceError::Platform(format!(
                    "failed setting mode 0600 on '{}': {e}",
                    tmp_path.display()
                ))
            })?;
    }

    if let Err(err) = file.write_all(&bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp_path);
        return Err(SurfaceError::Platform(format!(
            "failed writing temp ui-state '{}': {err}",
            tmp_path.display()
        )));
    }
    drop(file);

    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(SurfaceError::Platform(format!(
            "failed committing ui-state '{}': {err}",
            path.display()
        )));
    }
    Ok(())
}

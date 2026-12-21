//! Atomic on-disk `ui-state.v1.json` persistence with `.bak` rotation (`VER-SURF-29`).

use srx_kit::{MAX_UI_STATE_BYTES, SrxCapRing, SurfaceError, UiStateStore};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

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
    if let Ok(bak_meta) = fs::symlink_metadata(&bak)
        && bak_meta.file_type().is_symlink()
    {
        return Err(SurfaceError::Platform(
            "refusing symlink ui-state backup target".to_owned(),
        ));
    }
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
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(SurfaceError::Platform(
            "refusing symlink or non-regular ui-state file".to_owned(),
        ));
    }
    if meta.len() > MAX_UI_STATE_BYTES as u64 {
        return rotate_to_backup(path, expected_repo_hash);
    }

    let file = {
        let mut opts = OpenOptions::new();
        opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(UNIX_O_NOFOLLOW);
        }
        opts.open(path).map_err(|e| {
            SurfaceError::Platform(format!("failed opening ui-state '{}': {e}", path.display()))
        })?
    };
    let open_meta = file.metadata().map_err(|e| {
        SurfaceError::Platform(format!(
            "failed stating open ui-state '{}': {e}",
            path.display()
        ))
    })?;
    if !open_meta.file_type().is_file() {
        return Err(SurfaceError::Platform(
            "refusing non-regular ui-state file".to_owned(),
        ));
    }
    let mut bytes = Vec::with_capacity(open_meta.len().min(MAX_UI_STATE_BYTES as u64) as usize);
    file.take((MAX_UI_STATE_BYTES as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| {
            SurfaceError::Platform(format!("failed reading ui-state '{}': {e}", path.display()))
        })?;
    if bytes.len() > MAX_UI_STATE_BYTES {
        return rotate_to_backup(path, expected_repo_hash);
    }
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
    let mut file = {
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600).custom_flags(UNIX_O_NOFOLLOW);
        }
        opts.open(&tmp_path).map_err(|e| {
            SurfaceError::Platform(format!(
                "failed opening temp ui-state '{}': {e}",
                tmp_path.display()
            ))
        })?
    };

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

/// Summary returned after flushing a `.srxcap` ring to disk (`INV-GUI-11`, `VER-SURF-33`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrxCapWriteReport {
    pub path: PathBuf,
    pub bytes_written: usize,
    pub pruned_files: usize,
    pub total_dir_bytes: u64,
}

fn validate_srxcap_filename(filename: &str) -> Result<(), SurfaceError> {
    if filename.is_empty()
        || !filename.ends_with(".srxcap")
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains("..")
        || filename.bytes().any(|b| b < 0x20 || b == 0x7F)
    {
        return Err(SurfaceError::Platform(format!(
            "invalid .srxcap filename: {filename}"
        )));
    }
    Ok(())
}

/// Atomically flushes scrubbed `.srxcap` lines to `dir/filename` (`0o600`) and prunes oldest files past `max_dir_bytes`.
pub fn flush_srxcap_to_dir(
    dir: &Path,
    filename: &str,
    ring: &SrxCapRing,
    max_dir_bytes: usize,
) -> Result<SrxCapWriteReport, SurfaceError> {
    validate_srxcap_filename(filename)?;
    let lines = ring.export_lines()?;
    let mut payload = lines.join("\n");
    if !payload.is_empty() {
        payload.push('\n');
    }

    match fs::symlink_metadata(dir) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(SurfaceError::Platform(
                "refusing symlink .srxcap directory".to_owned(),
            ));
        }
        Ok(_) => {}
        Err(err) if err.kind() == ErrorKind::NotFound => {
            fs::create_dir_all(dir).map_err(|e| {
                SurfaceError::Platform(format!(
                    "failed creating .srxcap dir '{}': {e}",
                    dir.display()
                ))
            })?;
        }
        Err(err) => {
            return Err(SurfaceError::Platform(format!(
                "failed stating .srxcap dir '{}': {err}",
                dir.display()
            )));
        }
    }

    let target = dir.join(filename);
    match fs::symlink_metadata(&target) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(SurfaceError::Platform(
                "refusing symlink .srxcap target".to_owned(),
            ));
        }
        Ok(_) => {}
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => {
            return Err(SurfaceError::Platform(format!(
                "failed stating .srxcap target '{}': {err}",
                target.display()
            )));
        }
    }

    let tmp_path = temp_path_for(&target);
    let mut file = {
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600).custom_flags(UNIX_O_NOFOLLOW);
        }
        opts.open(&tmp_path).map_err(|e| {
            SurfaceError::Platform(format!(
                "failed opening temp .srxcap '{}': {e}",
                tmp_path.display()
            ))
        })?
    };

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

    if let Err(err) = file
        .write_all(payload.as_bytes())
        .and_then(|()| file.sync_all())
    {
        drop(file);
        let _ = fs::remove_file(&tmp_path);
        return Err(SurfaceError::Platform(format!(
            "failed writing temp .srxcap '{}': {err}",
            tmp_path.display()
        )));
    }
    drop(file);

    if let Err(err) = fs::rename(&tmp_path, &target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(SurfaceError::Platform(format!(
            "failed committing .srxcap '{}': {err}",
            target.display()
        )));
    }

    let mut entries: Vec<(SystemTime, String, PathBuf, u64)> = Vec::new();
    let mut total_dir_bytes = 0u64;
    let read_dir = fs::read_dir(dir).map_err(|e| {
        SurfaceError::Platform(format!(
            "failed reading .srxcap dir '{}': {e}",
            dir.display()
        ))
    })?;
    for entry in read_dir.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.file_type().is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_owned) else {
            continue;
        };
        if !name.ends_with(".srxcap") {
            continue;
        }
        let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        let len = meta.len();
        total_dir_bytes = total_dir_bytes.saturating_add(len);
        entries.push((modified, name, path, len));
    }

    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let mut pruned_files = 0usize;
    let cap = max_dir_bytes as u64;
    for (_, name, path, len) in entries {
        if total_dir_bytes <= cap {
            break;
        }
        if name == filename {
            continue;
        }
        if fs::remove_file(&path).is_ok() {
            total_dir_bytes = total_dir_bytes.saturating_sub(len);
            pruned_files = pruned_files.saturating_add(1);
        }
    }

    Ok(SrxCapWriteReport {
        path: target,
        bytes_written: payload.len(),
        pruned_files,
        total_dir_bytes,
    })
}

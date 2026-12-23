//! Shared non-`wasm32` single-writer delta hot-exit journal codec and storage (`FF-176`).
//!
//! Used by `srx-ui`, `srx-tui`, and `srx-web`'s native `WebServer`. Scans every dirty buffer
//! (file-backed and scratch) with [`LinearSecretMatcher`] before persisting, enforces per-buffer
//! and aggregate caps, writes atomically (`tmp -> fsync -> rename`), and quarantines corrupt
//! manifests with a FIFO cap.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// On-disk hot-exit schema version.
pub const HOT_EXIT_SCHEMA_VERSION: u32 = 1;

/// Per-buffer hot-exit delta cap on Desktop (`16 MiB`).
pub const HOT_EXIT_MAX_BUFFER_DESKTOP_BYTES: usize = 16 * 1024 * 1024;

/// Per-buffer hot-exit delta cap on SSH TUI and Web (`4 MiB`).
pub const HOT_EXIT_MAX_BUFFER_COMPACT_BYTES: usize = 4 * 1024 * 1024;

/// Aggregate hot-exit journal cap (`128 MiB`).
pub const HOT_EXIT_MAX_TOTAL_BYTES: usize = 128 * 1024 * 1024;

/// Maximum quarantined corrupt manifest files retained (`FIFO`).
pub const HOT_EXIT_MAX_QUARANTINE_FILES: usize = 16;

const MANIFEST_FILENAME: &str = "manifest.bin";

/// Single dirty-buffer delta entry stored inside [`HotExitManifest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HotExitDeltaEntry {
    pub doc_id: String,
    pub path: Option<String>,
    pub base_blake3_hex: String,
    pub delta_bytes: Vec<u8>,
    pub updated_unix_ms: u64,
}

/// Profile-scoped hot-exit manifest persisted as `postcard`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HotExitManifest {
    pub schema_version: u32,
    pub profile_hash: String,
    pub entries: Vec<HotExitDeltaEntry>,
}

/// Errors emitted by hot-exit secret scanning, sizing, coding, or persistence.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum HotExitError {
    #[error("secret detected in buffer {doc_id}; omitted from hot-exit journal")]
    SecretDetected { doc_id: String },
    #[error("buffer {doc_id} delta ({bytes} B) exceeds cap ({limit} B)")]
    BufferCapExceeded {
        doc_id: String,
        bytes: usize,
        limit: usize,
    },
    #[error("hot-exit journal ({bytes} B) exceeds total cap ({limit} B)")]
    TotalCapExceeded { bytes: usize, limit: usize },
    #[error("hot-exit schema mismatch: expected {expected}, found {actual}")]
    SchemaMismatch { expected: u32, actual: u32 },
    #[error("hot-exit codec error: {0}")]
    Codec(String),
    #[error("hot-exit I/O error: {0}")]
    Io(String),
}

/// Derives the `FF-013` 8-hex-character profile hash from `canonical_profile_path`.
pub fn profile_hash_8hex(canonical_profile_path: &str) -> String {
    let digest = Sha256::digest(canonical_profile_path.as_bytes());
    format!(
        "{:02x}{:02x}{:02x}{:02x}",
        digest[0], digest[1], digest[2], digest[3]
    )
}

/// Scans every entry for secrets, enforces byte caps, and encodes `manifest` with `postcard`.
pub fn encode_manifest_checked(
    manifest: &HotExitManifest,
    max_buf_bytes: usize,
) -> Result<Vec<u8>, HotExitError> {
    if manifest.schema_version != HOT_EXIT_SCHEMA_VERSION {
        return Err(HotExitError::SchemaMismatch {
            expected: HOT_EXIT_SCHEMA_VERSION,
            actual: manifest.schema_version,
        });
    }
    let matcher = LinearSecretMatcher::default();
    let mut total = 0usize;
    for entry in &manifest.entries {
        if entry.delta_bytes.len() > max_buf_bytes {
            return Err(HotExitError::BufferCapExceeded {
                doc_id: entry.doc_id.clone(),
                bytes: entry.delta_bytes.len(),
                limit: max_buf_bytes,
            });
        }
        if matches!(
            matcher.scan(&entry.delta_bytes),
            ScrubStatus::SecretFound { .. }
        ) {
            return Err(HotExitError::SecretDetected {
                doc_id: entry.doc_id.clone(),
            });
        }
        total = total.saturating_add(entry.delta_bytes.len());
        if total > HOT_EXIT_MAX_TOTAL_BYTES {
            return Err(HotExitError::TotalCapExceeded {
                bytes: total,
                limit: HOT_EXIT_MAX_TOTAL_BYTES,
            });
        }
    }
    postcard::to_allocvec(manifest).map_err(|e| HotExitError::Codec(e.to_string()))
}

/// Decodes and schema-checks a `postcard`-encoded [`HotExitManifest`].
pub fn decode_manifest(bytes: &[u8]) -> Result<HotExitManifest, HotExitError> {
    let manifest: HotExitManifest =
        postcard::from_bytes(bytes).map_err(|e| HotExitError::Codec(e.to_string()))?;
    if manifest.schema_version != HOT_EXIT_SCHEMA_VERSION {
        return Err(HotExitError::SchemaMismatch {
            expected: HOT_EXIT_SCHEMA_VERSION,
            actual: manifest.schema_version,
        });
    }
    Ok(manifest)
}

/// Writes `manifest` atomically into `dir/manifest.bin` (`0700` dir, `0600` file on Unix).
pub fn write_manifest_atomic(
    dir: &Path,
    manifest: &HotExitManifest,
    max_buf_bytes: usize,
) -> Result<PathBuf, HotExitError> {
    let encoded = encode_manifest_checked(manifest, max_buf_bytes)?;
    fs::create_dir_all(dir).map_err(|e| HotExitError::Io(e.to_string()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }

    let tmp_path = dir.join("manifest.bin.tmp");
    let final_path = dir.join(MANIFEST_FILENAME);
    let mut file = File::create(&tmp_path).map_err(|e| HotExitError::Io(e.to_string()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = file.set_permissions(fs::Permissions::from_mode(0o600));
    }
    file.write_all(&encoded)
        .map_err(|e| HotExitError::Io(e.to_string()))?;
    file.sync_all()
        .map_err(|e| HotExitError::Io(e.to_string()))?;
    drop(file);
    fs::rename(&tmp_path, &final_path).map_err(|e| HotExitError::Io(e.to_string()))?;
    Ok(final_path)
}

/// Reads `dir/manifest.bin` or moves corrupt bytes to `dir/corrupt/<now_unix_secs>/` (FIFO cap 16).
pub fn read_manifest_or_quarantine(
    dir: &Path,
    now_unix_secs: u64,
) -> Result<Option<HotExitManifest>, HotExitError> {
    let path = dir.join(MANIFEST_FILENAME);
    if !path.exists() {
        return Ok(None);
    }
    let bytes = fs::read(&path).map_err(|e| HotExitError::Io(e.to_string()))?;
    match decode_manifest(&bytes) {
        Ok(m) => Ok(Some(m)),
        Err(_) => {
            quarantine_file(dir, &path, now_unix_secs)?;
            Ok(None)
        }
    }
}

fn quarantine_file(dir: &Path, bad_file: &Path, now_unix_secs: u64) -> Result<(), HotExitError> {
    let quarantine_root = dir.join("corrupt");
    let bucket = quarantine_root.join(now_unix_secs.to_string());
    fs::create_dir_all(&bucket).map_err(|e| HotExitError::Io(e.to_string()))?;
    let dest = bucket.join(MANIFEST_FILENAME);
    fs::rename(bad_file, &dest).map_err(|e| HotExitError::Io(e.to_string()))?;

    // Prune oldest quarantine directories beyond HOT_EXIT_MAX_QUARANTINE_FILES.
    if let Ok(read_dir) = fs::read_dir(&quarantine_root) {
        let mut names: Vec<PathBuf> = read_dir.filter_map(Result::ok).map(|e| e.path()).collect();
        names.sort();
        while names.len() > HOT_EXIT_MAX_QUARANTINE_FILES {
            let oldest = names.remove(0);
            let _ = fs::remove_dir_all(oldest);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_hash_is_8_lowercase_hex_chars() {
        let h = profile_hash_8hex("/home/user/.config/srx/default");
        assert_eq!(h.len(), 8);
        assert!(
            h.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
    }

    #[test]
    fn secret_scan_rejects_file_backed_dirty_buffer() {
        let manifest = HotExitManifest {
            schema_version: HOT_EXIT_SCHEMA_VERSION,
            profile_hash: profile_hash_8hex("default"),
            entries: vec![HotExitDeltaEntry {
                doc_id: "doc-1".to_owned(),
                path: Some("src/main.rs".to_owned()),
                base_blake3_hex: "00".repeat(32),
                delta_bytes: b"AWS=AKIAIOSFODNN7EXAMPLE".to_vec(),
                updated_unix_ms: 1,
            }],
        };
        let err = encode_manifest_checked(&manifest, HOT_EXIT_MAX_BUFFER_DESKTOP_BYTES);
        assert!(matches!(err, Err(HotExitError::SecretDetected { .. })));
    }

    #[test]
    fn atomic_write_read_and_quarantine_work() {
        let dir = std::env::temp_dir().join(format!("srx-hotexit-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let manifest = HotExitManifest {
            schema_version: HOT_EXIT_SCHEMA_VERSION,
            profile_hash: profile_hash_8hex("prof"),
            entries: vec![HotExitDeltaEntry {
                doc_id: "doc-2".to_owned(),
                path: Some("notes.md".to_owned()),
                base_blake3_hex: "ab".repeat(32),
                delta_bytes: b"ordinary edit text".to_vec(),
                updated_unix_ms: 42,
            }],
        };
        let _ = write_manifest_atomic(&dir, &manifest, HOT_EXIT_MAX_BUFFER_DESKTOP_BYTES);
        let loaded = read_manifest_or_quarantine(&dir, 100);
        assert_eq!(loaded.ok().flatten(), Some(manifest));

        let _ = fs::write(dir.join(MANIFEST_FILENAME), b"corrupt-bytes");
        let after = read_manifest_or_quarantine(&dir, 200);
        assert_eq!(after.ok().flatten(), None);
        assert!(dir.join("corrupt/200/manifest.bin").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}

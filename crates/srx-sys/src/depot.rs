#![forbid(unsafe_code)]

//! Streaming `.srx-depot/` offline transfer bundle primitives (`ADR-0017`, `--features depot`).

use crate::{ConfinedDir, NativeFs, OsFs, SysError};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

/// Canonical manifest filename inside a `.srx-depot/` directory.
pub const DEPOT_MANIFEST_FILE: &str = "manifest.toml";
/// Canonical detached `G17.5` signature filename inside a `.srx-depot/` directory.
pub const DEPOT_SIG_FILE: &str = "manifest.sig";
/// Maximum permitted `manifest.toml` size (`256 KiB`).
pub const DEPOT_MAX_MANIFEST_BYTES: u64 = 256 * 1024;
/// Maximum permitted slice file size (`3.5 GiB`, FAT32-safe).
pub const DEPOT_MAX_SLICE_BYTES: u64 = 3_584 * 1024 * 1024;
/// Exact detached `G17.5` `id-MLDSA65-Ed25519-SHA512` signature length (`3,405` bytes).
pub const DEPOT_COMPSIG_BYTES: usize = 3_405;
/// Bounded streaming IO buffer size (`64 KiB`).
pub const DEPOT_STREAM_BUF_BYTES: usize = 64 * 1024;

/// Streaming `BLAKE3` + `SHA-256` digest summary for one immutable slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepotDigest {
    pub byte_len: u64,
    pub blake3_hex: String,
    pub sha256_hex: String,
}

/// One ordered immutable slice inside `.srx-depot/slices/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DepotSlice {
    pub name: String,
    pub byte_len: u64,
    pub blake3_hex: String,
    pub sha256_hex: String,
}

/// One payload entry listed inside `manifest.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DepotEntry {
    pub kind: String,
    pub path: String,
    pub license_spdx: String,
    pub slice_ref: String,
}

/// Parsed `.srx-depot/manifest.toml` (`format_version = 1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DepotManifest {
    pub format_version: u32,
    pub bundle_id: String,
    pub created_unix_ns: i64,
    pub export_ttl_ns: i64,
    pub export_scan_class: String,
    pub manifest_commitment_xof48: String,
    pub crl_epoch: u64,
    pub slices: Vec<DepotSlice>,
    pub entries: Vec<DepotEntry>,
}

impl DepotManifest {
    /// Validates format version, TTL bounds, scan class, commitment length, and slice limits.
    pub fn validate(&self, now_ns: i64) -> Result<u64, SysError> {
        if self.format_version != 1 {
            return Err(SysError::Io(format!(
                "unsupported depot format_version {}",
                self.format_version
            )));
        }
        if self.bundle_id.is_empty() || self.bundle_id.len() > 128 {
            return Err(SysError::Io("bundle_id must be 1..=128 bytes".to_owned()));
        }
        if self.export_ttl_ns <= 0 || self.created_unix_ns <= 0 || self.created_unix_ns > now_ns {
            return Err(SysError::Io("manifest timing bounds invalid".to_owned()));
        }
        let expires_ns = self
            .created_unix_ns
            .checked_add(self.export_ttl_ns)
            .ok_or_else(|| SysError::Io("manifest TTL overflow".to_owned()))?;
        if now_ns > expires_ns {
            return Err(SysError::Io("manifest expired".to_owned()));
        }
        if !matches!(
            self.export_scan_class.as_str(),
            "Clean" | "MatchedSecret" | "OpaqueUnscannable"
        ) {
            return Err(SysError::Io(format!(
                "invalid export_scan_class `{}`",
                self.export_scan_class
            )));
        }
        if self.manifest_commitment_xof48.len() != 96
            || !self
                .manifest_commitment_xof48
                .bytes()
                .all(|b| b.is_ascii_hexdigit())
        {
            return Err(SysError::Io(
                "manifest_commitment_xof48 must be 96 ASCII hex chars".to_owned(),
            ));
        }
        let mut total_bytes = 0u64;
        for slice in &self.slices {
            if slice.byte_len > DEPOT_MAX_SLICE_BYTES {
                return Err(SysError::Io(format!(
                    "slice `{}` exceeds {} bytes",
                    slice.name, DEPOT_MAX_SLICE_BYTES
                )));
            }
            if !is_safe_slice_name(&slice.name) {
                return Err(SysError::PathTraversal(format!(
                    "unsafe slice name `{}`",
                    slice.name
                )));
            }
            if slice.blake3_hex.len() != 64 || slice.sha256_hex.len() != 64 {
                return Err(SysError::Io(format!(
                    "slice `{}` digests must be 64 hex chars",
                    slice.name
                )));
            }
            total_bytes = total_bytes
                .checked_add(slice.byte_len)
                .ok_or_else(|| SysError::Io("depot total byte count overflow".to_owned()))?;
        }
        Ok(total_bytes)
    }
}

/// Detached `G17.5` signature verification seam implemented outside `srx-sys`.
pub trait DepotSigVerifier: Send + Sync {
    /// Returns `Ok(())` only if `sig_bytes` (`3,405` B) validly signs `manifest_bytes`.
    fn verify_manifest(&self, manifest_bytes: &[u8], sig_bytes: &[u8]) -> Result<(), SysError>;
}

/// Summary returned by [`import_depot_manifest_first`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepotImportReport {
    pub bundle_id: String,
    pub slices_imported: usize,
    pub total_bytes: u64,
    pub crl_epoch: u64,
}

/// Streams `reader` with a bounded `64 KiB` buffer and computes `(byte_len, blake3_hex, sha256_hex)`.
pub fn stream_digest_pair(mut reader: impl Read) -> Result<DepotDigest, SysError> {
    let mut blake = blake3::Hasher::new();
    let mut sha = Sha256::new();
    let mut buf = vec![0u8; DEPOT_STREAM_BUF_BYTES];
    let mut byte_len = 0u64;
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| SysError::Io(format!("stream read failed: {e}")))?;
        if n == 0 {
            break;
        }
        blake.update(&buf[..n]);
        sha.update(&buf[..n]);
        byte_len = byte_len
            .checked_add(n as u64)
            .ok_or_else(|| SysError::Io("stream byte count overflow".to_owned()))?;
    }
    Ok(DepotDigest {
        byte_len,
        blake3_hex: blake.finalize().to_hex().to_string(),
        sha256_hex: lower_hex(&sha.finalize()),
    })
}

/// Reads and parses `manifest.toml` under `src_root`, rejecting files larger than `256 KiB`.
pub fn parse_manifest_capped(src_root: &ConfinedDir) -> Result<(Vec<u8>, DepotManifest), SysError> {
    let fs = NativeFs;
    let raw = fs.read_capped_under(src_root, DEPOT_MANIFEST_FILE, DEPOT_MAX_MANIFEST_BYTES + 1)?;
    if raw.len() as u64 > DEPOT_MAX_MANIFEST_BYTES {
        return Err(SysError::Io(format!(
            "manifest exceeds {DEPOT_MAX_MANIFEST_BYTES} bytes"
        )));
    }
    let text =
        std::str::from_utf8(&raw).map_err(|e| SysError::Io(format!("manifest not UTF-8: {e}")))?;
    let manifest: DepotManifest =
        toml::from_str(text).map_err(|e| SysError::Io(format!("invalid manifest.toml: {e}")))?;
    Ok((raw, manifest))
}

/// Executes manifest-first single-pass `.srx-depot/` import into a `0700` quarantine directory.
/// Verifies `manifest.toml`, detached `manifest.sig`, `crl_epoch`, and `available_bytes`
/// before copying any slice bytes. Removes `quarantine_dir` contents on any failure.
pub fn import_depot_manifest_first(
    src_dir: &Path,
    quarantine_dir: &Path,
    sig_verifier: &dyn DepotSigVerifier,
    min_crl_epoch: u64,
    available_bytes: u64,
    now_ns: i64,
) -> Result<DepotImportReport, SysError> {
    let src_root = ConfinedDir::open(src_dir)?;
    let (manifest_raw, manifest) = parse_manifest_capped(&src_root)?;
    let total_bytes = manifest.validate(now_ns)?;

    // Verify detached G17.5 signature before copying any slice bytes.
    let fs = NativeFs;
    let sig_raw =
        fs.read_capped_under(&src_root, DEPOT_SIG_FILE, (DEPOT_COMPSIG_BYTES + 1) as u64)?;
    if sig_raw.len() != DEPOT_COMPSIG_BYTES {
        return Err(SysError::Io(format!(
            "manifest.sig must be exactly {DEPOT_COMPSIG_BYTES} bytes"
        )));
    }
    sig_verifier.verify_manifest(&manifest_raw, &sig_raw)?;

    if manifest.crl_epoch < min_crl_epoch {
        return Err(SysError::Io(format!(
            "revocation epoch {} is older than minimum {min_crl_epoch}",
            manifest.crl_epoch
        )));
    }
    if total_bytes > available_bytes {
        return Err(SysError::Io(format!(
            "insufficient quota: need {total_bytes} bytes, have {available_bytes}"
        )));
    }

    fs::create_dir_all(quarantine_dir)
        .map_err(|e| SysError::Io(format!("create quarantine dir failed: {e}")))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(quarantine_dir, fs::Permissions::from_mode(0o700))
            .map_err(|e| SysError::Io(format!("chmod 0700 quarantine dir failed: {e}")))?;
    }

    let copy_res = (|| -> Result<DepotImportReport, SysError> {
        let slices_dst = quarantine_dir.join("slices");
        fs::create_dir_all(&slices_dst)
            .map_err(|e| SysError::Io(format!("create slices dir failed: {e}")))?;

        let mut buf = vec![0u8; DEPOT_STREAM_BUF_BYTES];
        let mut copied_total = 0u64;
        for slice in &manifest.slices {
            let rel = format!("slices/{}", slice.name);
            let mut src_file = fs.open_read_nofollow_under(&src_root, &rel)?;
            let dst_path = slices_dst.join(&slice.name);
            let mut dst_file = File::create(&dst_path)
                .map_err(|e| SysError::Io(format!("create slice `{}` failed: {e}", slice.name)))?;

            let mut blake = blake3::Hasher::new();
            let mut sha = Sha256::new();
            let mut seen = 0u64;
            loop {
                let n = src_file.read(&mut buf).map_err(|e| {
                    SysError::Io(format!("read slice `{}` failed: {e}", slice.name))
                })?;
                if n == 0 {
                    break;
                }
                seen = seen
                    .checked_add(n as u64)
                    .ok_or_else(|| SysError::Io("slice length overflow".to_owned()))?;
                if seen > slice.byte_len || seen > DEPOT_MAX_SLICE_BYTES {
                    return Err(SysError::Io(format!(
                        "slice `{}` exceeded declared length",
                        slice.name
                    )));
                }
                blake.update(&buf[..n]);
                sha.update(&buf[..n]);
                dst_file.write_all(&buf[..n]).map_err(|e| {
                    SysError::Io(format!("write slice `{}` failed: {e}", slice.name))
                })?;
            }
            dst_file
                .sync_all()
                .map_err(|e| SysError::Io(format!("sync slice `{}` failed: {e}", slice.name)))?;

            if seen != slice.byte_len {
                return Err(SysError::Io(format!(
                    "slice `{}` truncated: expected {} bytes, got {seen}",
                    slice.name, slice.byte_len
                )));
            }
            let got_b3 = blake.finalize().to_hex().to_string();
            let got_sha = lower_hex(&sha.finalize());
            if got_b3 != slice.blake3_hex.to_ascii_lowercase()
                || got_sha != slice.sha256_hex.to_ascii_lowercase()
            {
                return Err(SysError::Io(format!(
                    "slice `{}` digest mismatch",
                    slice.name
                )));
            }
            copied_total = copied_total
                .checked_add(seen)
                .ok_or_else(|| SysError::Io("copied total overflow".to_owned()))?;
        }

        // Write verified manifest and signature into quarantine after all slices succeed.
        fs::write(quarantine_dir.join(DEPOT_MANIFEST_FILE), &manifest_raw)
            .map_err(|e| SysError::Io(format!("write quarantine manifest failed: {e}")))?;
        fs::write(quarantine_dir.join(DEPOT_SIG_FILE), &sig_raw)
            .map_err(|e| SysError::Io(format!("write quarantine sig failed: {e}")))?;

        Ok(DepotImportReport {
            bundle_id: manifest.bundle_id,
            slices_imported: manifest.slices.len(),
            total_bytes: copied_total,
            crl_epoch: manifest.crl_epoch,
        })
    })();

    if copy_res.is_err() {
        let _ = fs::remove_dir_all(quarantine_dir);
    }
    copy_res
}

fn is_safe_slice_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
}

fn lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

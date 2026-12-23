#![cfg(feature = "depot")]
#![forbid(unsafe_code)]

//! Streaming `.srx-depot/` offline bundle tests (`ADR-0017`).

use srx_sys::{
    ConfinedDir, DEPOT_COMPSIG_BYTES, DEPOT_MANIFEST_FILE, DEPOT_MAX_MANIFEST_BYTES,
    DEPOT_SIG_FILE, DepotSigVerifier, SysError, import_depot_manifest_first, stream_digest_pair,
};
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

struct AcceptSig;
impl DepotSigVerifier for AcceptSig {
    fn verify_manifest(&self, _manifest_bytes: &[u8], sig_bytes: &[u8]) -> Result<(), SysError> {
        if sig_bytes.len() == DEPOT_COMPSIG_BYTES {
            Ok(())
        } else {
            Err(SysError::Io("bad sig length".to_owned()))
        }
    }
}

struct RejectSig;
impl DepotSigVerifier for RejectSig {
    fn verify_manifest(&self, _manifest_bytes: &[u8], _sig_bytes: &[u8]) -> Result<(), SysError> {
        Err(SysError::Io("invalid G17.5 signature".to_owned()))
    }
}

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let p = std::env::temp_dir().join(format!("srx-depot-{tag}-{}-{nanos}", std::process::id()));
    let _ = fs::create_dir_all(&p);
    p
}

fn write_valid_depot(dir: &std::path::Path, slice_bytes: &[u8]) -> Result<(), SysError> {
    let slices_dir = dir.join("slices");
    fs::create_dir_all(&slices_dir).map_err(|e| SysError::Io(e.to_string()))?;
    fs::write(slices_dir.join("part-0001.bin"), slice_bytes)
        .map_err(|e| SysError::Io(e.to_string()))?;
    let digest = stream_digest_pair(Cursor::new(slice_bytes))?;
    let commitment = "ab".repeat(48);
    let manifest = format!(
        r#"format_version = 1
bundle_id = "bnd-test-001"
created_unix_ns = 1000
export_ttl_ns = 5000
export_scan_class = "Clean"
manifest_commitment_xof48 = "{commitment}"
crl_epoch = 3

[[slices]]
name = "part-0001.bin"
byte_len = {len}
blake3_hex = "{b3}"
sha256_hex = "{sha}"

[[entries]]
kind = "git"
path = "repo.bundle"
license_spdx = "Apache-2.0"
slice_ref = "part-0001.bin"
"#,
        len = digest.byte_len,
        b3 = digest.blake3_hex,
        sha = digest.sha256_hex,
    );
    fs::write(dir.join(DEPOT_MANIFEST_FILE), manifest).map_err(|e| SysError::Io(e.to_string()))?;
    fs::write(dir.join(DEPOT_SIG_FILE), vec![0x5Au8; DEPOT_COMPSIG_BYTES])
        .map_err(|e| SysError::Io(e.to_string()))?;
    Ok(())
}

#[test]
fn manifest_first_import_verifies_sig_before_copy_and_streams_slices() -> Result<(), SysError> {
    let base = temp_dir("happy");
    let src = base.join("src");
    let q_bad = base.join("q_bad");
    let q_ok = base.join("q_ok");
    let payload = vec![0x42u8; 192 * 1024]; // spans 3x 64 KiB stream chunks
    write_valid_depot(&src, &payload)?;

    // Invalid G17.5 sig must fail before creating quarantine dir or copying slices.
    assert!(import_depot_manifest_first(&src, &q_bad, &RejectSig, 1, 1_000_000, 2_000).is_err());
    assert!(!q_bad.exists());

    // Stale CRL epoch and insufficient quota must fail before copying.
    assert!(import_depot_manifest_first(&src, &q_bad, &AcceptSig, 99, 1_000_000, 2_000).is_err());
    assert!(!q_bad.exists());
    assert!(import_depot_manifest_first(&src, &q_bad, &AcceptSig, 1, 100, 2_000).is_err());
    assert!(!q_bad.exists());

    // Valid import succeeds with 0700 quarantine dir.
    let report = import_depot_manifest_first(&src, &q_ok, &AcceptSig, 3, 1_000_000, 2_000)?;
    assert_eq!(report.bundle_id, "bnd-test-001");
    assert_eq!(report.slices_imported, 1);
    assert_eq!(report.total_bytes, payload.len() as u64);
    assert!(q_ok.join("slices/part-0001.bin").is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&q_ok)
            .map_err(|e| SysError::Io(e.to_string()))?
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o700);
    }

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn rejects_oversized_manifest_and_cleans_up_on_digest_mismatch() -> Result<(), SysError> {
    let base = temp_dir("errors");
    let src_big = base.join("big");
    let _ = fs::create_dir_all(&src_big);
    let _ = fs::write(
        src_big.join(DEPOT_MANIFEST_FILE),
        vec![b'a'; (DEPOT_MAX_MANIFEST_BYTES + 1) as usize],
    );
    let q_big = base.join("q_big");
    assert!(import_depot_manifest_first(&src_big, &q_big, &AcceptSig, 0, u64::MAX, 2_000).is_err());
    assert!(!q_big.exists());

    // Tamper slice bytes after manifest creation; quarantine dir must be cleaned up.
    let src_bad = base.join("bad_slice");
    write_valid_depot(&src_bad, b"clean-bytes")?;
    let _ = fs::write(src_bad.join("slices/part-0001.bin"), b"tampr-bytes");
    let q_bad = base.join("q_bad");
    assert!(import_depot_manifest_first(&src_bad, &q_bad, &AcceptSig, 0, u64::MAX, 2_000).is_err());
    assert!(!q_bad.exists());

    // Symlink slice rejected by O_NOFOLLOW.
    #[cfg(unix)]
    {
        let src_sym = base.join("sym");
        write_valid_depot(&src_sym, b"clean-bytes")?;
        let outside = base.join("outside.bin");
        let _ = fs::write(&outside, b"clean-bytes");
        let _ = fs::remove_file(src_sym.join("slices/part-0001.bin"));
        let _ = std::os::unix::fs::symlink(&outside, src_sym.join("slices/part-0001.bin"));
        let q_sym = base.join("q_sym");
        assert!(
            import_depot_manifest_first(&src_sym, &q_sym, &AcceptSig, 0, u64::MAX, 2_000).is_err()
        );
        assert!(!q_sym.exists());
    }

    let _ = ConfinedDir::open(&base);
    let _ = fs::remove_dir_all(&base);
    Ok(())
}

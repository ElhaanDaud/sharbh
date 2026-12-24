#![cfg(feature = "depot")]
#![forbid(unsafe_code)]

//! Streaming `.srx-depot/` offline bundle tests (`ADR-0017`).

use srx_sys::{
    ConfinedDir, DEPOT_COMPSIG_BYTES, DEPOT_MANIFEST_FILE, DEPOT_MAX_MANIFEST_BYTES,
    DEPOT_MAX_REVOKED_KEYS, DEPOT_MAX_REVOKED_KEYS_BYTES, DEPOT_MAX_SLICES, DEPOT_SIG_FILE,
    DepotEntry, DepotInputSpec, DepotManifest, DepotSigSigner, DepotSigVerifier, DepotSlice,
    SyncFrontierWaterline, SysError, cleanup_stale_staging_dirs, copy_depot_dir, decode_base45,
    decode_frontier_optical_frames, encode_base45, encode_frontier_optical_frames,
    export_depot_local, export_depot_local_with_slice_cap, import_depot_manifest_first,
    parse_revoked_key_fingerprints, read_regular_file_capped, stream_digest_pair,
};
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

struct FixedSigner;
impl DepotSigSigner for FixedSigner {
    fn sign_manifest(&self, _manifest_bytes: &[u8]) -> Result<[u8; DEPOT_COMPSIG_BYTES], SysError> {
        Ok([0x5Au8; DEPOT_COMPSIG_BYTES])
    }
}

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

#[test]
fn export_copy_import_round_trip_and_staging_cleanup() -> Result<(), SysError> {
    let base = temp_dir("roundtrip");
    let input_file = base.join("artifact.txt");
    let payload = vec![0x61u8; 130 * 1024];
    fs::write(&input_file, &payload).map_err(|e| SysError::Io(e.to_string()))?;

    let stage_root = base.join("staging");
    let stage = stage_root.join("bnd-rt-001");
    let media = base.join("media");
    let quarantine = base.join("quarantine");

    let specs = [DepotInputSpec {
        source_path: &input_file,
        kind: "text",
        logical_path: "docs/artifact.txt",
        license_spdx: "Apache-2.0",
    }];
    let (manifest, sig) = export_depot_local(
        &specs,
        &stage,
        "bnd-rt-001",
        "Clean",
        5,
        1_000,
        5_000,
        Some("rcpt-001"),
        &FixedSigner,
    )?;
    assert_eq!(manifest.slices.len(), 1);
    assert_eq!(manifest.manifest_commitment_xof48.len(), 96);
    assert_eq!(sig.len(), DEPOT_COMPSIG_BYTES);

    // Copy to a file path must fail without deleting the file.
    let bad_dst = base.join("not-a-dir");
    fs::write(&bad_dst, b"keep-me").map_err(|e| SysError::Io(e.to_string()))?;
    assert!(copy_depot_dir(&stage, &bad_dst).is_err());
    assert!(bad_dst.is_file());

    // Copy to valid media directory and run manifest-first import.
    let copied = copy_depot_dir(&stage, &media)?;
    assert!(copied >= payload.len() as u64);
    let report = import_depot_manifest_first(&media, &quarantine, &AcceptSig, 5, 1_000_000, 2_000)?;
    assert_eq!(report.bundle_id, "bnd-rt-001");
    assert_eq!(report.total_bytes, payload.len() as u64);

    // Symlink input rejected by export_depot_local and staging cleaned up.
    #[cfg(unix)]
    {
        let sym_in = base.join("sym.txt");
        let _ = std::os::unix::fs::symlink(&input_file, &sym_in);
        let stage_sym = stage_root.join("bnd-sym");
        let sym_specs = [DepotInputSpec {
            source_path: &sym_in,
            kind: "text",
            logical_path: "docs/sym.txt",
            license_spdx: "Apache-2.0",
        }];
        assert!(
            export_depot_local(
                &sym_specs,
                &stage_sym,
                "bnd-sym",
                "Clean",
                5,
                1_000,
                5_000,
                None,
                &FixedSigner,
            )
            .is_err()
        );
        assert!(!stage_sym.exists());
    }

    // Stale staging cleanup removes unlocked dirs and keeps locked dirs.
    let locked = stage_root.join("locked");
    fs::create_dir_all(&locked).map_err(|e| SysError::Io(e.to_string()))?;
    fs::write(locked.join(".lock"), b"").map_err(|e| SysError::Io(e.to_string()))?;
    let removed = cleanup_stale_staging_dirs(&stage_root, 0)?;
    assert_eq!(removed, 1);
    assert!(!stage.exists());
    assert!(locked.is_dir());

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

fn valid_manifest() -> DepotManifest {
    DepotManifest {
        format_version: 1,
        bundle_id: "bnd-sec-001".to_owned(),
        created_unix_ns: 1_000,
        export_ttl_ns: 5_000,
        export_scan_class: "Clean".to_owned(),
        manifest_commitment_xof48: "ab".repeat(48),
        crl_epoch: 1,
        slices: vec![DepotSlice {
            name: "part-0001.bin".to_owned(),
            byte_len: 16,
            blake3_hex: "cd".repeat(32),
            sha256_hex: "ef".repeat(32),
        }],
        entries: vec![DepotEntry {
            kind: "git".to_owned(),
            path: "repo.bundle".to_owned(),
            license_spdx: "MIT".to_owned(),
            slice_ref: "part-0001.bin".to_owned(),
            extra_slices: Vec::new(),
        }],
    }
}

#[test]
fn manifest_validate_rejects_zero_hashes_duplicates_unsafe_names_and_bad_entries() {
    let base = valid_manifest();
    assert!(base.validate(2_000).is_ok());

    let mut zero_commit = base.clone();
    zero_commit.manifest_commitment_xof48 = "0".repeat(96);
    assert!(zero_commit.validate(2_000).is_err());

    let mut zero_b3 = base.clone();
    zero_b3.slices[0].blake3_hex = "0".repeat(64);
    assert!(zero_b3.validate(2_000).is_err());

    let mut zero_sha = base.clone();
    zero_sha.slices[0].sha256_hex = "0".repeat(64);
    assert!(zero_sha.validate(2_000).is_err());

    let mut empty_slices = base.clone();
    empty_slices.slices.clear();
    assert!(empty_slices.validate(2_000).is_err());

    let mut dup_case = base.clone();
    let mut second = dup_case.slices[0].clone();
    second.name = "PART-0001.BIN".to_owned();
    dup_case.slices.push(second);
    assert!(dup_case.validate(2_000).is_err());

    for bad_slice in [".hidden", "part.", "CON", "LPT1.bin"] {
        let mut m = base.clone();
        m.slices[0].name = bad_slice.to_owned();
        m.entries[0].slice_ref = bad_slice.to_owned();
        assert!(m.validate(2_000).is_err(), "expected {bad_slice} rejected");
    }

    for bad_path in ["../x", ".git/config", "a:b", "foo./bar", "/abs", "a\\b"] {
        let mut m = base.clone();
        m.entries[0].path = bad_path.to_owned();
        assert!(m.validate(2_000).is_err(), "expected {bad_path} rejected");
    }

    let mut unknown_ref = base.clone();
    unknown_ref.entries[0].slice_ref = "missing.bin".to_owned();
    assert!(unknown_ref.validate(2_000).is_err());

    let mut bad_bundle = base.clone();
    bad_bundle.bundle_id = "bnd\u{200B}001".to_owned();
    assert!(bad_bundle.validate(2_000).is_err());
}

#[test]
fn import_rejects_zero_sig_traversal_and_preserves_symlink_quarantine() -> Result<(), SysError> {
    let base = temp_dir("sec-import");
    let src = base.join("src");
    write_valid_depot(&src, b"depot-security-payload")?;

    // All-zero manifest.sig must be rejected even if verifier would accept length.
    let src_zero = base.join("src_zero");
    write_valid_depot(&src_zero, b"depot-security-payload")?;
    fs::write(
        src_zero.join(DEPOT_SIG_FILE),
        vec![0u8; DEPOT_COMPSIG_BYTES],
    )
    .map_err(|e| SysError::Io(e.to_string()))?;
    let q_zero = base.join("q_zero");
    assert!(
        import_depot_manifest_first(&src_zero, &q_zero, &AcceptSig, 0, u64::MAX, 2_000).is_err()
    );
    assert!(!q_zero.exists());

    // Parent traversal in quarantine_dir rejected.
    let q_trav = base.join("sub").join("..").join("q_trav");
    assert!(import_depot_manifest_first(&src, &q_trav, &AcceptSig, 0, u64::MAX, 2_000).is_err());

    // Symlink quarantine_dir rejected without deleting target contents.
    #[cfg(unix)]
    {
        let real_target = base.join("real_target");
        fs::create_dir_all(&real_target).map_err(|e| SysError::Io(e.to_string()))?;
        let sentinel = real_target.join("keep.txt");
        fs::write(&sentinel, b"do-not-delete").map_err(|e| SysError::Io(e.to_string()))?;
        let q_sym = base.join("q_sym");
        std::os::unix::fs::symlink(&real_target, &q_sym)
            .map_err(|e| SysError::Io(e.to_string()))?;
        assert!(import_depot_manifest_first(&src, &q_sym, &AcceptSig, 0, u64::MAX, 2_000).is_err());
        assert!(sentinel.is_file());
        assert_eq!(fs::read(&sentinel).ok(), Some(b"do-not-delete".to_vec()));

        // Valid import creates 0600 files inside 0700 quarantine directory.
        use std::os::unix::fs::PermissionsExt;
        let q_ok = base.join("q_ok");
        let _ = import_depot_manifest_first(&src, &q_ok, &AcceptSig, 0, u64::MAX, 2_000)?;
        for f in [
            q_ok.join("slices/part-0001.bin"),
            q_ok.join(DEPOT_MANIFEST_FILE),
            q_ok.join(DEPOT_SIG_FILE),
        ] {
            let mode = fs::metadata(&f)
                .map_err(|e| SysError::Io(e.to_string()))?
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
    }

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn export_copy_and_cleanup_reject_symlinks_without_clobbering_outside_files() -> Result<(), SysError>
{
    #[cfg(unix)]
    {
        let base = temp_dir("sec-symlink-ops");
        let input_file = base.join("in.txt");
        fs::write(&input_file, b"hello-depot").map_err(|e| SysError::Io(e.to_string()))?;
        let specs = [DepotInputSpec {
            source_path: &input_file,
            kind: "text",
            logical_path: "docs/in.txt",
            license_spdx: "Apache-2.0",
        }];

        // Dangling symlink stage_dir rejected.
        let dangling = base.join("dangling-stage");
        std::os::unix::fs::symlink(base.join("does-not-exist"), &dangling)
            .map_err(|e| SysError::Io(e.to_string()))?;
        assert!(
            export_depot_local(
                &specs,
                &dangling,
                "bnd-dan-001",
                "Clean",
                1,
                1_000,
                5_000,
                None,
                &FixedSigner,
            )
            .is_err()
        );

        let stage = base.join("good-stage");
        export_depot_local(
            &specs,
            &stage,
            "bnd-good-001",
            "Clean",
            1,
            1_000,
            5_000,
            None,
            &FixedSigner,
        )?;

        // Symlink dst_media/slices rejected.
        let outside_dir = base.join("outside-dir");
        fs::create_dir_all(&outside_dir).map_err(|e| SysError::Io(e.to_string()))?;
        let dst_sym_slices = base.join("dst-sym-slices");
        fs::create_dir_all(&dst_sym_slices).map_err(|e| SysError::Io(e.to_string()))?;
        std::os::unix::fs::symlink(&outside_dir, dst_sym_slices.join("slices"))
            .map_err(|e| SysError::Io(e.to_string()))?;
        assert!(copy_depot_dir(&stage, &dst_sym_slices).is_err());

        // Symlink target slice file rejected without overwriting outside file.
        let outside_file = base.join("keep-outside.bin");
        fs::write(&outside_file, b"preserve-me").map_err(|e| SysError::Io(e.to_string()))?;
        let dst_sym_file = base.join("dst-sym-file");
        fs::create_dir_all(dst_sym_file.join("slices")).map_err(|e| SysError::Io(e.to_string()))?;
        std::os::unix::fs::symlink(&outside_file, dst_sym_file.join("slices/part-0001.bin"))
            .map_err(|e| SysError::Io(e.to_string()))?;
        assert!(copy_depot_dir(&stage, &dst_sym_file).is_err());
        assert_eq!(fs::read(&outside_file).ok(), Some(b"preserve-me".to_vec()));

        // Symlink staging_root rejected by cleanup_stale_staging_dirs.
        let sym_root = base.join("sym-root");
        std::os::unix::fs::symlink(&outside_dir, &sym_root)
            .map_err(|e| SysError::Io(e.to_string()))?;
        assert!(cleanup_stale_staging_dirs(&sym_root, 0).is_err());

        let _ = fs::remove_dir_all(&base);
    }
    Ok(())
}

#[test]
fn base45_rfc9285_vectors_and_optical_sync_frontier_roundtrip() -> Result<(), SysError> {
    assert_eq!(encode_base45(b"AB"), "BB8");
    assert_eq!(decode_base45("BB8")?, b"AB");
    assert_eq!(encode_base45(b"Hello!!"), "%69 VD92EX0");
    assert_eq!(decode_base45("%69 VD92EX0")?, b"Hello!!");
    assert_eq!(encode_base45(b"base-45"), "UJCLQE7W581");
    assert_eq!(decode_base45("UJCLQE7W581")?, b"base-45");

    // Non-canonical triplet, invalid char, and oversize input rejected.
    assert!(decode_base45("ZZZ").is_err());
    assert!(decode_base45("a").is_err());
    assert!(decode_base45(&"0".repeat(4_299)).is_err());

    // Single-frame unsigned waterline roundtrip.
    let unsigned = SyncFrontierWaterline {
        version: 1,
        workspace_id: "sharbh-main".to_owned(),
        repo_head_oid_hex: "a".repeat(40),
        crdt_frontier_blake3_hex: "b".repeat(64),
        created_unix_secs: 1_735_000_000,
        signature_hex: None,
    };
    let single = encode_frontier_optical_frames(&unsigned)?;
    assert_eq!(single.len(), 1);
    assert!(single[0].starts_with("SRX-FRONTIER-V1:1/1:"));
    assert_eq!(decode_frontier_optical_frames(&single)?, unsigned);

    // Multi-frame signed waterline (3,405 B sig -> 6,810 hex chars -> 3 QR frames) out-of-order.
    let signed = SyncFrontierWaterline {
        signature_hex: Some("ab".repeat(DEPOT_COMPSIG_BYTES)),
        ..unsigned
    };
    let multi = encode_frontier_optical_frames(&signed)?;
    assert_eq!(multi.len(), 3);
    let reversed = vec![multi[2].clone(), multi[0].clone(), multi[1].clone()];
    assert_eq!(decode_frontier_optical_frames(&reversed)?, signed);

    // Incomplete and duplicate frame sets rejected.
    assert!(decode_frontier_optical_frames(&multi[..2]).is_err());
    let dup = vec![multi[0].clone(), multi[0].clone(), multi[2].clone()];
    assert!(decode_frontier_optical_frames(&dup).is_err());
    Ok(())
}

#[test]
fn manifest_revoked_list_export_bounds_and_capped_reader() -> Result<(), SysError> {
    let base = temp_dir("sec-bounds");

    // Duplicate/case-colliding entry paths rejected.
    let s1 = DepotSlice {
        name: "part-0001.bin".to_owned(),
        byte_len: 4,
        blake3_hex: "11".repeat(32),
        sha256_hex: "22".repeat(32),
    };
    let dup_entry_manifest = DepotManifest {
        format_version: 1,
        bundle_id: "bnd-dup-entry".to_owned(),
        created_unix_ns: 1_000,
        export_ttl_ns: 5_000,
        export_scan_class: "Clean".to_owned(),
        manifest_commitment_xof48: "aa".repeat(48),
        crl_epoch: 1,
        slices: vec![s1.clone()],
        entries: vec![
            DepotEntry {
                kind: "text".to_owned(),
                path: "docs/Note.txt".to_owned(),
                license_spdx: "Apache-2.0".to_owned(),
                slice_ref: "part-0001.bin".to_owned(),
                extra_slices: Vec::new(),
            },
            DepotEntry {
                kind: "text".to_owned(),
                path: "docs/note.txt".to_owned(),
                license_spdx: "Apache-2.0".to_owned(),
                slice_ref: "part-0001.bin".to_owned(),
                extra_slices: Vec::new(),
            },
        ],
    };
    assert!(dup_entry_manifest.validate(2_000).is_err());

    // Oversized extra_slices rejected.
    let oversized_extra_manifest = DepotManifest {
        entries: vec![DepotEntry {
            kind: "text".to_owned(),
            path: "docs/big.txt".to_owned(),
            license_spdx: "Apache-2.0".to_owned(),
            slice_ref: "part-0001.bin".to_owned(),
            extra_slices: (0..DEPOT_MAX_SLICES)
                .map(|i| format!("part-{i:04}.bin"))
                .collect(),
        }],
        ..dup_entry_manifest
    };
    assert!(oversized_extra_manifest.validate(2_000).is_err());

    // parse_revoked_key_fingerprints rejects BiDi/control chars, oversized bytes, and excess entries.
    assert!(parse_revoked_key_fingerprints("# comment\u{202E}bad\n").is_err());
    assert!(parse_revoked_key_fingerprints("aa\x08\n").is_err());
    let too_big_text = "a".repeat((DEPOT_MAX_REVOKED_KEYS_BYTES + 1) as usize);
    assert!(parse_revoked_key_fingerprints(&too_big_text).is_err());
    let mut too_many = String::new();
    for i in 1..=(DEPOT_MAX_REVOKED_KEYS + 1) {
        too_many.push_str(&format!("{i:064x}\n"));
    }
    assert!(parse_revoked_key_fingerprints(&too_many).is_err());

    // export_depot_local_with_slice_cap rejects empty inputs and unsafe bundle_id without creating stage_dir.
    let stage_empty = base.join("stage-empty");
    assert!(
        export_depot_local_with_slice_cap(
            &[],
            &stage_empty,
            "bnd-empty",
            "Clean",
            1,
            1_000,
            5_000,
            None,
            1_024,
            &FixedSigner,
        )
        .is_err()
    );
    assert!(!stage_empty.exists());

    let in_file = base.join("in.txt");
    fs::write(&in_file, b"ok").map_err(|e| SysError::Io(e.to_string()))?;
    let specs = [DepotInputSpec {
        source_path: &in_file,
        kind: "text",
        logical_path: "in.txt",
        license_spdx: "Apache-2.0",
    }];
    let stage_bad_id = base.join("stage-bad-id");
    assert!(
        export_depot_local_with_slice_cap(
            &specs,
            &stage_bad_id,
            "../escape",
            "Clean",
            1,
            1_000,
            5_000,
            None,
            1_024,
            &FixedSigner,
        )
        .is_err()
    );
    assert!(!stage_bad_id.exists());

    // cleanup_stale_staging_dirs rejects parent traversal.
    let trav_root = base.join("sub").join("..").join("root");
    assert!(cleanup_stale_staging_dirs(&trav_root, 0).is_err());

    // read_regular_file_capped enforces byte cap and rejects symlinks on Unix.
    let small = base.join("small.bin");
    fs::write(&small, b"12345").map_err(|e| SysError::Io(e.to_string()))?;
    assert_eq!(read_regular_file_capped(&small, 5, "small")?, b"12345");
    assert!(read_regular_file_capped(&small, 4, "small").is_err());
    #[cfg(unix)]
    {
        let sym = base.join("sym.bin");
        std::os::unix::fs::symlink(&small, &sym).map_err(|e| SysError::Io(e.to_string()))?;
        assert!(read_regular_file_capped(&sym, 16, "sym").is_err());
    }

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

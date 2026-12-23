#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EvidenceTier, Oid, ProtoVersion,
    RepoHashAlgo, Sha384Digest, Verdict, VerificationEnvelope, VerificationStatus, VerifyLane,
};
use srx_verify::{
    CacheKey, FailureAttribution, MAX_VERIFY_CACHE_ENTRIES, SqliteVerifyCache, VerifyError,
    VerifyReport,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use uuid::Uuid;

fn make_temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-vh-{label}-{}", Uuid::now_v7()));
    if let Err(e) = std::fs::create_dir_all(&dir) {
        panic!("create temp dir failed: {e}");
    }
    dir
}

fn path_str(path: &Path) -> &str {
    match path.to_str() {
        Some(s) => s,
        None => panic!("temp path must be valid UTF-8"),
    }
}

fn sample_cacheable_report(seed: u8, recorded_ns: i64) -> VerifyReport {
    let tree = Sha384Digest([seed; 48]);
    VerifyReport {
        envelope: VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: [seed; 16],
            change_id: ChangeId([seed; 16]),
            tree_oid: Oid {
                algo: RepoHashAlgo::Sha256,
                bytes: [seed; 32],
            },
            pre_tree_sha384: tree,
            post_tree_sha384: tree,
            bucket: Bucket::Deterministic,
            tier: EvidenceTier::BoundedProof,
            status: VerificationStatus::Verified,
            verdict: Verdict::Pass,
            verifier_id: "srx-verify".to_owned(),
            tool_version: "0.0.1".to_owned(),
            eval_utc: "2026-12-21T00:00:00Z".to_owned(),
            duration_ms: 1,
            evidence_digest: ContentDigest([seed; 32]),
            read_only_verified: true,
            summary: "ok".to_owned(),
        },
        lane: VerifyLane::Lane0,
        assurance_rank: AssuranceRank::ScopedExecutedClean,
        disposition: Disposition::ShipEligible,
        attribution: FailureAttribution::NotApplicable,
        cache_key: CacheKey {
            tree_sha384: tree,
            tool_id: "srx-verify-test".to_owned(),
            tool_version: "0.0.1".to_owned(),
            rule_pack_sha256: [0u8; 32],
            lane_config_sha256: [0u8; 32],
        },
        recorded_ns,
        replay_tokens: Vec::new(),
        findings: Vec::new(),
        metadata: BTreeMap::new(),
    }
}

#[test]
fn sqlite_verify_cache_open_read_only_sidecar_permissions_stats_and_clear() {
    let dir = make_temp_dir("cache");

    // open_read_only on missing file fails and does not create it.
    let missing = dir.join("missing.db");
    assert!(matches!(
        SqliteVerifyCache::open_read_only(&missing),
        Err(VerifyError::Io(_))
    ));
    assert!(!missing.exists());

    // open_read_only rejects an uninitialized SQLite DB missing verify_cache table.
    let uninit = dir.join("uninit.db");
    match rusqlite::Connection::open(&uninit) {
        Ok(conn) => {
            if let Err(e) = conn.execute_batch("CREATE TABLE other (id INTEGER);") {
                panic!("init junk table: {e}");
            }
        }
        Err(e) => panic!("open uninit db: {e}"),
    }
    assert!(matches!(
        SqliteVerifyCache::open_read_only(&uninit),
        Err(VerifyError::InvalidInput(_))
    ));

    // open enforces 0600 permissions, persists rows, reports stats, and clears.
    let db = dir.join("verify.db");
    let cache = match SqliteVerifyCache::open(&db) {
        Ok(c) => c,
        Err(e) => panic!("open verify cache: {e}"),
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = match std::fs::symlink_metadata(&db) {
            Ok(m) => m,
            Err(e) => panic!("stat verify db: {e}"),
        };
        assert_eq!(meta.permissions().mode() & 0o077, 0);
    }

    let r1 = sample_cacheable_report(1, 100);
    let r2 = sample_cacheable_report(2, 200);
    assert_eq!(cache.insert(&r1, 100), Ok(true));
    assert_eq!(cache.insert(&r2, 200), Ok(true));
    let _ = cache.get(&r1.cache_key, 350);

    let stats = match cache.stats() {
        Ok(s) => s,
        Err(e) => panic!("stats: {e}"),
    };
    assert_eq!(stats.entries, 2);
    assert_eq!(stats.capacity, MAX_VERIFY_CACHE_ENTRIES as u64);
    assert_eq!(stats.oldest_created_ns, Some(100));
    assert_eq!(stats.newest_hit_ns, Some(350));
    drop(cache);

    let ro = match SqliteVerifyCache::open_read_only(&db) {
        Ok(c) => c,
        Err(e) => panic!("open_read_only valid: {e}"),
    };
    let ro_stats = match ro.stats() {
        Ok(s) => s,
        Err(e) => panic!("ro stats: {e}"),
    };
    assert_eq!(ro_stats.entries, 2);
    drop(ro);

    // Reject symlink DB and symlink -wal sidecar.
    #[cfg(unix)]
    {
        let link_db = dir.join("link.db");
        if let Err(e) = std::os::unix::fs::symlink(&db, &link_db) {
            panic!("symlink db: {e}");
        }
        assert!(matches!(
            SqliteVerifyCache::open(&link_db),
            Err(VerifyError::SandboxViolation(_))
        ));
        assert!(matches!(
            SqliteVerifyCache::open_read_only(&link_db),
            Err(VerifyError::SandboxViolation(_))
        ));

        let wal_target = dir.join("wal-target");
        if let Err(e) = std::fs::write(&wal_target, b"x") {
            panic!("write wal target: {e}");
        }
        let wal_db = dir.join("wal-test.db");
        let wal_cache = match SqliteVerifyCache::open(&wal_db) {
            Ok(c) => c,
            Err(e) => panic!("open wal db: {e}"),
        };
        drop(wal_cache);
        let wal_link = dir.join("wal-test.db-wal");
        let _ = std::fs::remove_file(&wal_link);
        if let Err(e) = std::os::unix::fs::symlink(&wal_target, &wal_link) {
            panic!("symlink wal: {e}");
        }
        assert!(matches!(
            SqliteVerifyCache::open(&wal_db),
            Err(VerifyError::SandboxViolation(_))
        ));
        assert!(matches!(
            SqliteVerifyCache::open_read_only(&wal_db),
            Err(VerifyError::SandboxViolation(_))
        ));
    }

    let rw = match SqliteVerifyCache::open(&db) {
        Ok(c) => c,
        Err(e) => panic!("reopen db for clear: {e}"),
    };
    assert_eq!(rw.clear(), Ok(2));
    assert_eq!(rw.count(), Ok(0));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_rejects_duplicate_flags_invalid_utc_symlink_deferred_symlink_emit_and_path_cap() {
    let bin = env!("CARGO_BIN_EXE_srx-verify");
    let dir = make_temp_dir("flags");
    if let Err(e) = std::fs::write(dir.join("main.rs"), b"fn main() {}\n") {
        panic!("write main.rs: {e}");
    }

    // Duplicate single-value flags fail non-zero.
    for argv in [
        vec!["run", "--workspace", "a", "--workspace", "b"],
        vec!["sarif", "--file", "a", "--file", "b", "--root", "."],
        vec!["sbom", "--symbols", "a", "--symbols", "b"],
        vec!["cedar-proof", "--cvc5", "a", "--cvc5", "b"],
    ] {
        let out = match Command::new(bin).args(&argv).output() {
            Ok(o) => o,
            Err(e) => panic!("spawn {:?}: {e}", argv),
        };
        assert!(!out.status.success(), "expected failure for {:?}", argv);
    }

    // Invalid --eval-utc fails closed even with no Markdown files.
    let bad_utc = match Command::new(bin)
        .args([
            "run",
            "--workspace",
            path_str(&dir),
            "--path",
            "main.rs",
            "--eval-utc",
            "not-a-date",
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("bad utc spawn: {e}"),
    };
    assert!(!bad_utc.status.success());
    assert!(String::from_utf8_lossy(&bad_utc.stderr).contains("RFC 3339"));

    // 257 explicit --path arguments exceed MAX_CLI_FILES.
    let mut many_args = vec![
        "run".to_owned(),
        "--workspace".to_owned(),
        path_str(&dir).to_owned(),
    ];
    for idx in 0..257 {
        many_args.push("--path".to_owned());
        many_args.push(format!("f{idx}.txt"));
    }
    let cap_out = match Command::new(bin).args(&many_args).output() {
        Ok(o) => o,
        Err(e) => panic!("path cap spawn: {e}"),
    };
    assert!(!cap_out.status.success());
    assert!(String::from_utf8_lossy(&cap_out.stderr).contains("maximum"));

    #[cfg(unix)]
    {
        // Symlinked DEFERRED.md inside workspace fails closed.
        let ext_def = dir.join("outside.md");
        if let Err(e) = std::fs::write(&ext_def, b"| DEF-001 | x | | open |\n") {
            panic!("write outside.md: {e}");
        }
        let ws_def = make_temp_dir("wsdef");
        if let Err(e) = std::fs::write(ws_def.join("main.rs"), b"fn main() {}\n") {
            panic!("write wsdef main.rs: {e}");
        }
        if let Err(e) = std::os::unix::fs::symlink(&ext_def, ws_def.join("DEFERRED.md")) {
            panic!("symlink DEFERRED.md: {e}");
        }
        let sym_def_out = match Command::new(bin)
            .args(["run", "--workspace", path_str(&ws_def), "--path", "main.rs"])
            .output()
        {
            Ok(o) => o,
            Err(e) => panic!("sym deferred spawn: {e}"),
        };
        assert!(!sym_def_out.status.success());
        let _ = std::fs::remove_dir_all(&ws_def);

        // Symlinked --emit-smt2 target fails closed without modifying target.
        let target = dir.join("keep.smt2");
        if let Err(e) = std::fs::write(&target, b"ORIGINAL") {
            panic!("write target: {e}");
        }
        let link = dir.join("out.smt2");
        if let Err(e) = std::os::unix::fs::symlink(&target, &link) {
            panic!("symlink emit: {e}");
        }
        let sym_emit_out = match Command::new(bin)
            .args(["cedar-proof", "--emit-smt2", path_str(&link)])
            .output()
        {
            Ok(o) => o,
            Err(e) => panic!("sym emit spawn: {e}"),
        };
        assert!(!sym_emit_out.status.success());
        let kept = match std::fs::read(&target) {
            Ok(b) => b,
            Err(e) => panic!("read target: {e}"),
        };
        assert_eq!(kept, b"ORIGINAL");
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_cache_read_only_status_and_clear_lifecycle() {
    let bin = env!("CARGO_BIN_EXE_srx-verify");
    let dir = make_temp_dir("cache-cli");
    let missing = dir.join("missing.db");
    let db = dir.join("verify.db");
    if let Err(e) = std::fs::write(dir.join("notes.md"), b"# Title\n\nKeep sentences short.\n") {
        panic!("write notes.md: {e}");
    }

    // cache and cache --clear on missing DB fail and never create the file.
    let miss = match Command::new(bin)
        .args(["cache", "--db", path_str(&missing)])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("cache missing spawn: {e}"),
    };
    assert!(!miss.status.success());
    assert!(!missing.exists());

    let miss_clr = match Command::new(bin)
        .args(["cache", "--db", path_str(&missing), "--clear"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("cache missing clear spawn: {e}"),
    };
    assert!(!miss_clr.status.success());
    assert!(!missing.exists());

    // Populate cache via run.
    let run1 = match Command::new(bin)
        .args([
            "run",
            "--workspace",
            path_str(&dir),
            "--path",
            "notes.md",
            "--cache-db",
            path_str(&db),
            "--eval-utc",
            "2026-12-21T00:00:00Z",
            "--json",
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("run1 spawn: {e}"),
    };
    assert!(run1.status.success());

    let st1 = match Command::new(bin)
        .args(["cache", "--db", path_str(&db), "--json"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("cache stats1 spawn: {e}"),
    };
    assert!(st1.status.success());
    let j1: serde_json::Value = match serde_json::from_slice(&st1.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse cache stats1 json: {e}"),
    };
    assert_eq!(j1["entries"], 1);
    assert_eq!(j1["capacity"], MAX_VERIFY_CACHE_ENTRIES);

    let clr = match Command::new(bin)
        .args(["cache", "--db", path_str(&db), "--clear", "--json"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("cache clear spawn: {e}"),
    };
    assert!(clr.status.success());
    let jc: serde_json::Value = match serde_json::from_slice(&clr.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse cache clear json: {e}"),
    };
    assert_eq!(jc["cleared"], 1);
    assert_eq!(jc["entries"], 0);

    let st2 = match Command::new(bin)
        .args(["cache", "--db", path_str(&db), "--json"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("cache stats2 spawn: {e}"),
    };
    assert!(st2.status.success());
    let j2: serde_json::Value = match serde_json::from_slice(&st2.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse cache stats2 json: {e}"),
    };
    assert_eq!(j2["entries"], 0);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cedar_smt_pin_and_extra_args_hardening() {
    use srx_policy::CEDAR_BASELINE_POLICIES_SRC;
    use srx_verify::{
        Cvc5BinaryPin, Cvc5RunnerConfig, run_cvc5_formal_proof, verify_cvc5_binary_pin,
    };

    let zero_hex = "0".repeat(64);
    for bad in ["-evil", "/tmp/a\u{202E}b", "/tmp/a/../b"] {
        assert!(
            verify_cvc5_binary_pin(&Cvc5BinaryPin {
                binary_path: PathBuf::from(bad),
                expected_sha256_hex: zero_hex.clone(),
            })
            .is_err(),
            "expected pin reject for {bad:?}"
        );
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir = make_temp_dir("cvc5-mode");
        let bin = dir.join("cvc5");
        if let Err(e) = std::fs::write(&bin, b"#!/bin/sh\n") {
            panic!("write fake cvc5: {e}");
        }
        if let Err(e) = std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o775)) {
            panic!("chmod 0775: {e}");
        }
        assert!(
            verify_cvc5_binary_pin(&Cvc5BinaryPin {
                binary_path: bin,
                expected_sha256_hex: zero_hex,
            })
            .is_err()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    for bad_arg in ["--dump-proofs-file", "--out", "--output=/tmp/pwn", "-o", ""] {
        let cfg = Cvc5RunnerConfig {
            pin: None,
            timeout_ms: 1_000,
            extra_args: vec![bad_arg.to_owned()],
        };
        let res = run_cvc5_formal_proof(
            &cfg,
            CEDAR_BASELINE_POLICIES_SRC,
            ChangeId([1u8; 16]),
            Oid {
                algo: RepoHashAlgo::Sha256,
                bytes: [1u8; 32],
            },
            Sha384Digest([1u8; 48]),
            "2026-12-23T00:00:00Z",
            1,
        );
        assert!(res.is_err(), "expected extra_args reject for {bad_arg:?}");
    }
}

#[test]
fn dsse_rejects_separator_evasion_and_bidi_metadata() {
    use ed25519_dalek::SigningKey;
    use srx_verify::{TrustRoot, TrustRootSigner, export_offline_proof_bundle};

    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let trust = TrustRoot {
        version: 1,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: "k1".to_owned(),
            principal_nfc: "maintainer".to_owned(),
            public_key_bytes: sk.verifying_key().to_bytes().to_vec(),
        }],
        revoked_key_ids: std::collections::BTreeSet::new(),
        not_before_ns: 0,
        expires_ns: i64::MAX,
    };

    for bad_key in [
        "api-key",
        "private.key",
        "auth-token",
        "API KEY",
        "x\u{202E}y",
    ] {
        let mut report = sample_cacheable_report(9, 100);
        report
            .metadata
            .insert(bad_key.to_owned(), "harmless".to_owned());
        let res = export_offline_proof_bundle(
            &report,
            "srx",
            [9u8; 32],
            "nonce-1",
            trust.clone(),
            &[("k1", &sk)],
        );
        assert!(
            res.is_err(),
            "expected DSSE metadata reject for {bad_key:?}"
        );
    }

    let report = sample_cacheable_report(10, 100);
    assert!(
        export_offline_proof_bundle(
            &report,
            "srx\u{202E}exe",
            [10u8; 32],
            "nonce-2",
            trust,
            &[("k1", &sk)],
        )
        .is_err()
    );
}

#[test]
fn sbom_rejects_oversized_metadata_and_purl_injection() {
    use srx_verify::parse_cargo_metadata_components;
    use srx_verify::sbom::MAX_CARGO_METADATA_BYTES;

    let huge = vec![b' '; MAX_CARGO_METADATA_BYTES + 1];
    assert!(parse_cargo_metadata_components(&huge).is_err());

    for bad_name in ["foo@bar", "foo/bar", "foo#frag", "foo\u{202E}bar"] {
        let json = format!(
            "{{\"packages\":[{{\"name\":\"{bad_name}\",\"version\":\"0.1.0\",\"license\":\"MIT\"}}]}}"
        );
        assert!(
            parse_cargo_metadata_components(json.as_bytes()).is_err(),
            "expected PURL reject for {bad_name:?}"
        );
    }
}

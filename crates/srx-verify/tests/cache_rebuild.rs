//! Drop-and-rebuild safety tests for rebuildable caches `srx-verify.db` and `srx-advisory.db`
//! (`t-v10-schema-wire-freeze`).

use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EvidenceTier, Oid, ProtoVersion,
    RepoHashAlgo, Sha384Digest, VerificationEnvelope, VerificationStatus, VerifyLane,
};
use srx_verify::{
    AdvisoryCache, AdvisoryRecord, AdvisoryStore, CacheKey, FailureAttribution, SqliteVerifyCache,
    VerifyReport,
};
use std::collections::BTreeMap;
use std::fs;
use uuid::Uuid;

fn make_cacheable_report() -> VerifyReport {
    let status = VerificationStatus::Verified;
    let verdict = status.to_verdict();
    VerifyReport {
        envelope: VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: *Uuid::now_v7().as_bytes(),
            change_id: ChangeId([1u8; 16]),
            tree_oid: Oid {
                algo: RepoHashAlgo::Sha256,
                bytes: [2u8; 32],
            },
            pre_tree_sha384: Sha384Digest([3u8; 48]),
            post_tree_sha384: Sha384Digest([3u8; 48]),
            bucket: Bucket::Deterministic,
            tier: EvidenceTier::DynamicTest,
            status,
            verdict,
            verifier_id: "srx-verify".to_owned(),
            tool_version: "0.0.1".to_owned(),
            eval_utc: "2026-12-21T12:00:00Z".to_owned(),
            duration_ms: 5,
            evidence_digest: ContentDigest([4u8; 32]),
            read_only_verified: true,
            summary: "verified".to_owned(),
        },
        lane: VerifyLane::Lane0,
        assurance_rank: AssuranceRank::DeterministicProof,
        disposition: Disposition::ShipEligible,
        attribution: FailureAttribution::NotApplicable,
        cache_key: CacheKey {
            tree_sha384: Sha384Digest([3u8; 48]),
            tool_id: "srx-lint".to_owned(),
            tool_version: "0.0.1".to_owned(),
            rule_pack_sha256: [5u8; 32],
            lane_config_sha256: [6u8; 32],
        },
        recorded_ns: 1_000,
        replay_tokens: Vec::new(),
        findings: Vec::new(),
        metadata: BTreeMap::new(),
    }
}

fn remove_sqlite_files(base: &std::path::Path) {
    let _ = fs::remove_file(base);
    let mut wal = base.as_os_str().to_os_string();
    wal.push("-wal");
    let _ = fs::remove_file(wal);
    let mut shm = base.as_os_str().to_os_string();
    shm.push("-shm");
    let _ = fs::remove_file(shm);
}

#[test]
fn srx_verify_db_drop_and_rebuild_safe() {
    let dir = std::env::temp_dir().join(format!("srx-verify-rebuild-{}", Uuid::now_v7()));
    let _ = fs::create_dir_all(&dir);
    let db_path = dir.join("srx-verify.db");
    let report = make_cacheable_report();

    let cache =
        SqliteVerifyCache::open(&db_path).unwrap_or_else(|e| panic!("open verify cache: {e}"));
    assert_eq!(cache.insert(&report, 1_000), Ok(true));
    assert!(
        cache
            .get(&report.cache_key, 1_100)
            .is_ok_and(|opt| opt.is_some())
    );
    drop(cache);

    // Drop database and WAL/SHM sidecars, then rebuild cleanly from scratch.
    remove_sqlite_files(&db_path);
    let rebuilt =
        SqliteVerifyCache::open(&db_path).unwrap_or_else(|e| panic!("reopen verify cache: {e}"));
    assert_eq!(rebuilt.get(&report.cache_key, 1_200), Ok(None));
    assert_eq!(rebuilt.insert(&report, 1_300), Ok(true));
    assert!(
        rebuilt
            .get(&report.cache_key, 1_400)
            .is_ok_and(|opt| opt.is_some())
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn srx_advisory_db_drop_and_rebuild_deterministic() {
    let dir = std::env::temp_dir().join(format!("srx-advisory-rebuild-{}", Uuid::now_v7()));
    let _ = fs::create_dir_all(&dir);
    let db_path = dir.join("srx-advisory.db");
    let tree = Sha384Digest([7u8; 48]);
    let deps = vec![("foo".to_owned(), "1.2.3".to_owned())];
    let adv = AdvisoryRecord {
        advisory_id: "RUSTSEC-2026-0042".to_owned(),
        ecosystem: "crates.io".to_owned(),
        package_name: "foo".to_owned(),
        affected_version: "1.2.3".to_owned(),
        severity: "high".to_owned(),
        source_license: "CC0-1.0".to_owned(),
        summary: "fixture advisory for rebuild check".to_owned(),
    };

    AdvisoryStore::create_for_test(&db_path, [0x11; 32], 1_000, std::slice::from_ref(&adv))
        .unwrap_or_else(|e| panic!("create advisory db: {e}"));
    let ro1 = AdvisoryStore::open_read_only(&db_path)
        .unwrap_or_else(|e| panic!("open ro advisory db: {e}"));
    let mut cache1 = AdvisoryCache::new();
    let res1 = ro1
        .evaluate_packages(&mut cache1, tree, &deps, 1_100, 500)
        .unwrap_or_else(|e| panic!("eval 1: {e}"));
    assert_eq!(res1.status, VerificationStatus::Violated);
    drop(ro1);

    // Dropping the cache DB must cause read-only open to fail closed.
    remove_sqlite_files(&db_path);
    assert!(AdvisoryStore::open_read_only(&db_path).is_err());

    // Rebuilding produces identical verdict and digest behavior.
    AdvisoryStore::create_for_test(&db_path, [0x11; 32], 1_000, std::slice::from_ref(&adv))
        .unwrap_or_else(|e| panic!("recreate advisory db: {e}"));
    let ro2 = AdvisoryStore::open_read_only(&db_path)
        .unwrap_or_else(|e| panic!("reopen ro advisory db: {e}"));
    let mut cache2 = AdvisoryCache::new();
    let res2 = ro2
        .evaluate_packages(&mut cache2, tree, &deps, 1_100, 500)
        .unwrap_or_else(|e| panic!("eval 2: {e}"));
    assert_eq!(res2.status, res1.status);
    assert_eq!(res2.disposition, res1.disposition);
    assert_eq!(res2.matched_advisories, res1.matched_advisories);
    assert_eq!(ro2.metadata().ok(), Some(([0x11; 32], 1_000)));

    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn verify_and_advisory_dbs_reject_symlinks_and_set_0600() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let dir = std::env::temp_dir().join(format!("srx-verify-nofollow-{}", Uuid::now_v7()));
    let _ = fs::create_dir_all(&dir);

    let real_verify = dir.join("real-verify.db");
    let link_verify = dir.join("link-verify.db");
    let cache = SqliteVerifyCache::open(&real_verify)
        .unwrap_or_else(|e| panic!("open real verify db: {e}"));
    let mode = fs::metadata(&real_verify)
        .map(|m| m.permissions().mode() & 0o777)
        .unwrap_or(0);
    assert_eq!(mode, 0o600);
    drop(cache);

    symlink(&real_verify, &link_verify).unwrap_or_else(|e| panic!("symlink verify db: {e}"));
    assert!(SqliteVerifyCache::open(&link_verify).is_err());
    assert!(SqliteVerifyCache::open_read_only(&link_verify).is_err());

    let wal_target = dir.join("wal-target");
    let _ = fs::write(&wal_target, b"x");
    let verify_with_wal_link = dir.join("wal-link-verify.db");
    let verify_wal_link = dir.join("wal-link-verify.db-wal");
    let _ = fs::write(&verify_with_wal_link, b"");
    symlink(&wal_target, &verify_wal_link).unwrap_or_else(|e| panic!("symlink verify wal: {e}"));
    assert!(SqliteVerifyCache::open(&verify_with_wal_link).is_err());
    assert!(SqliteVerifyCache::open_read_only(&verify_with_wal_link).is_err());

    let real_adv = dir.join("real-advisory.db");
    let link_adv = dir.join("link-advisory.db");
    AdvisoryStore::create_for_test(&real_adv, [0x22; 32], 1_000, &[])
        .unwrap_or_else(|e| panic!("create real advisory db: {e}"));
    let adv_mode = fs::metadata(&real_adv)
        .map(|m| m.permissions().mode() & 0o777)
        .unwrap_or(0);
    assert_eq!(adv_mode, 0o600);

    symlink(&real_adv, &link_adv).unwrap_or_else(|e| panic!("symlink advisory db: {e}"));
    assert!(AdvisoryStore::create_for_test(&link_adv, [0x22; 32], 1_000, &[]).is_err());
    assert!(AdvisoryStore::open_read_only(&link_adv).is_err());

    let adv_with_wal_link = dir.join("wal-link-advisory.db");
    let adv_wal_link = dir.join("wal-link-advisory.db-wal");
    AdvisoryStore::create_for_test(&adv_with_wal_link, [0x33; 32], 1_000, &[])
        .unwrap_or_else(|e| panic!("create wal-link advisory db: {e}"));
    let _ = fs::remove_file(&adv_wal_link);
    symlink(&wal_target, &adv_wal_link).unwrap_or_else(|e| panic!("symlink advisory wal: {e}"));
    assert!(AdvisoryStore::create_for_test(&adv_with_wal_link, [0x33; 32], 1_000, &[]).is_err());
    assert!(AdvisoryStore::open_read_only(&adv_with_wal_link).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#![forbid(unsafe_code)]

use srx_collab::compute_bep52_merkle_root;
use srx_kernel::{AuditCategory, AuditLedger, BlobConfig, BreakerConfig};
use srx_policy::CedarPolicyEngine;
use srx_proto::{
    BLOB_POINTER_SCHEMA_VERSION, BlobArtifactKind, BlobAuditCounters, BlobDigestSet, BlobError,
    BlobExplainRequest, BlobExportRequest, BlobHints, BlobImportRequest, BlobPointerManifest,
    BlobStageState, BlobStatusRequest, BlobStopRequest, BlobSwarmSummary, BlobWorkerMode,
    EgressTier, MIN_BLOB_PIECE_LENGTH, StagedBlobFile, StagedBlobReport, WORKER_ID_BLOB_BT_BYTES,
    WORKER_ID_BLOB_IROH_BYTES,
};
use srx_sandbox_sys::{JailPlan, spawn_confined_process};
use srx_store::AuditStore;
use srxd::blob::{BlobRuntime, estimate_model_mib};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srxd-blob-test-{label}-{}-{nanos}",
        std::process::id()
    ));
    assert!(fs::create_dir_all(&dir).is_ok());
    dir
}

fn spawn_sleeper(worktree_root: &Path) -> srx_sandbox_sys::ChildProcessHandle {
    let plan = JailPlan {
        worktree_root: worktree_root.to_string_lossy().into_owned(),
        read_only_mounts: Vec::new(),
        writable_dirs: Vec::new(),
        command: vec!["/bin/sleep".to_owned(), "30".to_owned()],
        clean_env: BTreeMap::new(),
        deny_network: true,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: false,
        allow_unix_socket_dir: None,
        allow_metal: false,
        metal_cache_dir: None,
        restrict_socket_umask: false,
        stdio_piped: false,
        use_seatbelt_if_available: false,
    };
    match spawn_confined_process(&plan) {
        Ok(h) => h,
        Err(e) => panic!("spawn sleeper: {e}"),
    }
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

#[test]
fn promote_staged_blob_reaps_worker_verifies_cas_persists_audit_and_rejects_tamper() {
    let dir = unique_temp_dir("promote");
    let runtime = match BlobRuntime::open(dir.clone(), BlobConfig::default()) {
        Ok(r) => r,
        Err(e) => panic!("open runtime: {e}"),
    };
    let staging_dir = runtime.staging_root().join("slot-1");
    assert!(fs::create_dir_all(&staging_dir).is_ok());

    let payload = b"sharbh-phase4-verified-blob-bytes";
    let slot_path = staging_dir.join("0.part");
    assert!(fs::write(&slot_path, payload).is_ok());

    let b3 = blake3::hash(payload).to_hex().to_string();
    let merkle = hex_lower(&compute_bep52_merkle_root(
        payload,
        MIN_BLOB_PIECE_LENGTH as usize,
    ));
    let manifest = BlobPointerManifest {
        schema_version: BLOB_POINTER_SCHEMA_VERSION,
        name: "eval-blob".to_owned(),
        private: true,
        total_bytes: payload.len() as u64,
        piece_length: MIN_BLOB_PIECE_LENGTH,
        file_count: 1,
        artifact_kind: BlobArtifactKind::Dataset,
        digests: BlobDigestSet {
            btmh_sha256: merkle,
            iroh_blake3: b3.clone(),
            btih_sha1: None,
            file_sha256: None,
        },
        torrent_meta_blake3: None,
        hints: BlobHints::default(),
        sshsig: None,
    };
    let report = StagedBlobReport {
        transfer_id: [7u8; 16],
        manifest: manifest.clone(),
        staging_dir: staging_dir.to_string_lossy().into_owned(),
        files: vec![StagedBlobFile {
            file_idx: 0,
            rel_path: "eval/data.bin".to_owned(),
            byte_len: payload.len() as u64,
            staging_slot: slot_path.to_string_lossy().into_owned(),
        }],
        audit: BlobAuditCounters {
            dht_packets_sent: 0,
            pex_peers_exchanged: 0,
            lsd_packets_sent: 0,
            ssrf_tracker_blocks: 1,
            byzantine_pieces_dropped: 0,
            egress_enforcement: "seatbelt".to_owned(),
            tracker_hosts_sanitized: vec![
                "https://tracker.example/announce?token=secret-value".to_owned(),
            ],
        },
    };

    let audit = match AuditStore::open_in_memory(BreakerConfig::default()) {
        Ok(a) => a,
        Err(e) => panic!("open audit: {e}"),
    };
    let mut worker = spawn_sleeper(&dir);
    let promoted = match runtime.promote_staged_blob(Some(&mut worker), &report, &audit, 1_000) {
        Ok(p) => p,
        Err(e) => panic!("promote_staged_blob failed: {e:?}"),
    };
    // Worker must have been reaped before promotion returned.
    assert!(matches!(worker.try_wait(), Ok(Some(_))));
    assert_eq!(promoted.len(), 1);
    assert_eq!(promoted[0], runtime.blobs_dir().join("blake3").join(&b3));
    assert!(!slot_path.exists());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&promoted[0])
            .map(|m| m.permissions().mode() & 0o777)
            .unwrap_or(0);
        assert_eq!(mode, 0o400);
    }

    let events = match audit.recent_events(10, Some(AuditCategory::BlobTransfer)) {
        Ok(e) => e,
        Err(e) => panic!("recent_events: {e}"),
    };
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].category, AuditCategory::BlobTransfer);
    assert!(!events[0].payload_jcs.contains("secret-value"));
    assert_eq!(audit.verify_chain(1, None), Ok(1));

    // Tampered staging file must be rejected with PointerEquivocation and unlinked.
    let bad_slot = staging_dir.join("bad.part");
    assert!(fs::write(&bad_slot, b"tampered-bytes-of-different-hash!!").is_ok());
    let mut bad_report = report;
    bad_report.files[0].staging_slot = bad_slot.to_string_lossy().into_owned();
    bad_report.files[0].byte_len = b"tampered-bytes-of-different-hash!!".len() as u64;
    let res = runtime.promote_staged_blob(None, &bad_report, &audit, 2_000);
    assert!(matches!(res, Err(BlobError::PointerEquivocation)));
    assert!(!bad_slot.exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn preflight_fetch_checks_enabled_quotas_and_model_fit() {
    let dir = unique_temp_dir("preflight");
    let disabled_cfg = BlobConfig {
        enabled: false,
        ..BlobConfig::default()
    };
    let disabled = match BlobRuntime::open(dir.clone(), disabled_cfg) {
        Ok(r) => r,
        Err(e) => panic!("open disabled runtime: {e}"),
    };
    assert!(matches!(
        disabled.preflight_fetch(1024, false, None, None),
        Err(BlobError::PolicyDenied(_))
    ));

    let runtime = match BlobRuntime::open(dir.clone(), BlobConfig::default()) {
        Ok(r) => r,
        Err(e) => panic!("open runtime: {e}"),
    };
    assert!(runtime.preflight_fetch(1024, false, None, None).is_ok());

    let over_16_gib = 17u64 * 1_073_741_824;
    assert!(matches!(
        runtime.preflight_fetch(over_16_gib, true, Some(16), Some(64 * 1_073_741_824)),
        Err(BlobError::QuotaExceeded { .. })
    ));

    // Fits in 16 GiB weight quota but exceeds 4 GiB host RAM using estimate_model_mib.
    let four_gib_gguf = 4u64 * 1_073_741_824;
    assert!(estimate_model_mib(four_gib_gguf, 8_192) > 4 * 1024);
    assert!(matches!(
        runtime.preflight_fetch(four_gib_gguf, true, Some(16), Some(4 * 1_073_741_824)),
        Err(BlobError::QuotaExceeded { .. })
    ));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn egress_tightening_terminates_active_workers_and_clears_fetches() {
    let dir = unique_temp_dir("egress");
    let runtime = match BlobRuntime::open(dir.clone(), BlobConfig::default()) {
        Ok(r) => r,
        Err(e) => panic!("open runtime: {e}"),
    };
    let probe = spawn_sleeper(&dir);
    let pid = probe.pid;
    assert!(runtime.register_worker(probe).is_ok());

    let summary = BlobSwarmSummary {
        name: "public-ds".to_owned(),
        root_digest: "aa".repeat(32),
        mode: BlobWorkerMode::BtPublic,
        state: BlobStageState::Staging,
        bytes_done: 100,
        total_bytes: 200,
        peers: 2,
    };
    assert_eq!(runtime.begin_fetch_dedup(summary.clone()), Ok(true));
    assert_eq!(runtime.begin_fetch_dedup(summary), Ok(false));

    // Relaxing or unchanged tier must not kill active workers.
    assert_eq!(
        runtime.on_egress_tier_tightened(EgressTier::LanVpnMesh, EgressTier::InternetRelay),
        0
    );
    // Tightening kills registered worker and clears active fetches.
    assert_eq!(
        runtime.on_egress_tier_tightened(EgressTier::InternetRelay, EgressTier::AirgapLocal),
        1
    );
    assert!(
        runtime
            .status(&BlobStatusRequest::default())
            .active
            .is_empty()
    );

    // Confirm OS process exited promptly.
    #[cfg(unix)]
    {
        let alive = std::process::Command::new("/bin/kill")
            .args(["-0", &pid.to_string()])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        assert!(!alive, "worker pid {pid} should be terminated");
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn crash_quarantine_is_independent_per_worker_id() {
    let dir = unique_temp_dir("quarantine");
    let runtime = match BlobRuntime::open(dir.clone(), BlobConfig::default()) {
        Ok(r) => r,
        Err(e) => panic!("open runtime: {e}"),
    };
    let base_ns = 100 * 1_000_000_000i64;
    for i in 0..4 {
        assert_eq!(
            runtime.record_worker_crash(WORKER_ID_BLOB_BT_BYTES, base_ns + i * 1_000),
            Ok(false)
        );
    }
    assert_eq!(
        runtime.record_worker_crash(WORKER_ID_BLOB_BT_BYTES, base_ns + 5_000),
        Ok(true)
    );
    assert!(runtime.is_quarantined(WORKER_ID_BLOB_BT_BYTES, base_ns + 10_000));
    assert!(!runtime.is_quarantined(WORKER_ID_BLOB_IROH_BYTES, base_ns + 10_000));
    // After 60 seconds, quarantine window expires.
    assert!(!runtime.is_quarantined(WORKER_ID_BLOB_BT_BYTES, base_ns + 70 * 1_000_000_000));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn gc_dedup_stop_import_export_and_explain_round_trip() {
    let dir = unique_temp_dir("roundtrip");
    let orphan_dir = dir.join("blobs").join(".staging").join("stale-run");
    assert!(fs::create_dir_all(&orphan_dir).is_ok());
    assert!(fs::write(orphan_dir.join("0.part"), b"stale").is_ok());

    let runtime = match BlobRuntime::open(dir.clone(), BlobConfig::default()) {
        Ok(r) => r,
        Err(e) => panic!("open runtime: {e}"),
    };
    // BlobRuntime::open already cleaned up stale-run.
    assert!(!orphan_dir.exists());

    let summary = BlobSwarmSummary {
        name: "ds".to_owned(),
        root_digest: "bb".repeat(32),
        mode: BlobWorkerMode::IrohPrivate,
        state: BlobStageState::Staging,
        bytes_done: 10,
        total_bytes: 20,
        peers: 1,
    };
    assert_eq!(runtime.begin_fetch_dedup(summary.clone()), Ok(true));
    assert_eq!(
        runtime.status(&BlobStatusRequest::default()).active.len(),
        1
    );
    runtime.stop(&BlobStopRequest {
        id: "ds".to_owned(),
    });
    assert!(
        runtime
            .status(&BlobStatusRequest::default())
            .active
            .is_empty()
    );
    assert_eq!(runtime.begin_fetch_dedup(summary), Ok(true));
    runtime.finish_fetch(&"bb".repeat(32));
    assert!(
        runtime
            .status(&BlobStatusRequest::default())
            .active
            .is_empty()
    );

    // Import -> deterministic BEP 52 .torrent export round-trip.
    let src = dir.join("weights.bin");
    assert!(fs::write(&src, b"deterministic-bep52-payload").is_ok());
    let manifest = match runtime.import_local_artifact(&BlobImportRequest {
        source_path: src.to_string_lossy().into_owned(),
        name: "weights.bin".to_owned(),
        private: true,
        artifact_kind: BlobArtifactKind::Dataset,
        sign_sshsig: false,
    }) {
        Ok(m) => m,
        Err(e) => panic!("import_local_artifact: {e}"),
    };
    let out1 = dir.join("out1.torrent");
    let out2 = dir.join("out2.torrent");
    let exp1 = runtime.export_torrent(&BlobExportRequest {
        name: manifest.digests.btmh_sha256.clone(),
        out_path: out1.to_string_lossy().into_owned(),
    });
    let exp2 = runtime.export_torrent(&BlobExportRequest {
        name: manifest.digests.btmh_sha256.clone(),
        out_path: out2.to_string_lossy().into_owned(),
    });
    assert!(exp1.is_ok() && exp2.is_ok());
    assert_eq!(fs::read(&out1).ok(), fs::read(&out2).ok());

    // Explain enforces AirgapLocal forbid and strips tr= hints.
    let policy = match CedarPolicyEngine::new([0u8; 32]) {
        Ok(p) => p,
        Err(e) => panic!("baseline policy: {e}"),
    };
    let explained = match runtime.explain_target(
        &BlobExplainRequest {
            target: "magnet:?xt=urn:btmh:1220deadbeef&tr=https://trk.example/ann?tok=leak"
                .to_owned(),
        },
        EgressTier::AirgapLocal,
        &policy,
        1_000,
    ) {
        Ok(r) => r,
        Err(e) => panic!("explain_target: {e}"),
    };
    assert!(!explained.allowed);
    assert_eq!(explained.stripped_hints, 1);
    assert!(!explained.target.contains("leak"));

    let _ = fs::remove_dir_all(&dir);
}

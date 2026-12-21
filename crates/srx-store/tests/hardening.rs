#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Security and operational hardening integration tests for `srx-store`.

use srx_kernel::{
    AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, BreakerKind, BreakerLedger,
    CampaignId, ChangeId, IdempotencyKey, MicroUsd, OutboxRelay, OutboxSeq, Sha256Digest,
    SwarmComputeReceiptInput, TaskId,
};
use srx_store::{
    AuditStore, FileEditIntentRecord, KernelStore, MAX_AUDIT_EXT_JCS_BYTES,
    MAX_AUDIT_PAYLOAD_BYTES, SqliteOutboxRelay,
};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-store-harden-{label}-{}", Uuid::now_v7()));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir temp failed: {e}"));
    dir
}

fn sample_entry(event_id: Uuid, actor: &str, payload_jcs: &str, seq: u64) -> AuditOutboxEntry {
    AuditOutboxEntry {
        outbox_seq: OutboxSeq(seq),
        event_id,
        category: AuditCategory::PolicyDecision,
        actor: actor.to_owned(),
        payload_jcs: payload_jcs.to_owned(),
        created_ns: 1_000 + seq as i64,
    }
}

#[test]
fn db_open_enforces_unix_0600_rejects_control_paths_and_symlink_sidecars() {
    let dir = temp_dir("open");
    let kernel_path = dir.join("srx-kernel.db");
    let audit_path = dir.join("srx-audit.db");

    assert!(KernelStore::open(Path::new("/tmp/bad\nkernel.db")).is_err());
    assert!(AuditStore::open(Path::new("/tmp/bad\raudit.db"), BreakerConfig::default()).is_err());

    let k = KernelStore::open(&kernel_path).unwrap_or_else(|e| panic!("open kernel: {e}"));
    let a = AuditStore::open(&audit_path, BreakerConfig::default())
        .unwrap_or_else(|e| panic!("open audit: {e}"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for p in [&kernel_path, &audit_path] {
            let mode = fs::symlink_metadata(p)
                .unwrap_or_else(|e| panic!("stat db: {e}"))
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600, "expected 0600 for {}", p.display());
        }
    }
    drop(k);
    drop(a);

    #[cfg(unix)]
    {
        let victim = dir.join("victim.txt");
        fs::write(&victim, b"untouched").unwrap_or_else(|e| panic!("write victim: {e}"));

        let k_wal_db = dir.join("k-wal-test.db");
        std::os::unix::fs::symlink(&victim, format!("{}-wal", k_wal_db.display()))
            .unwrap_or_else(|e| panic!("symlink wal: {e}"));
        assert!(KernelStore::open(&k_wal_db).is_err());

        let a_shm_db = dir.join("a-shm-test.db");
        std::os::unix::fs::symlink(&victim, format!("{}-shm", a_shm_db.display()))
            .unwrap_or_else(|e| panic!("symlink shm: {e}"));
        assert!(AuditStore::open(&a_shm_db, BreakerConfig::default()).is_err());

        // Read-only open must also reject symlinked -wal sidecar.
        let ro_db = dir.join("ro-sidecar.db");
        let _ = AuditStore::open(&ro_db, BreakerConfig::default())
            .unwrap_or_else(|e| panic!("init ro db: {e}"));
        let ro_wal = PathBuf::from(format!("{}-wal", ro_db.display()));
        let _ = fs::remove_file(&ro_wal);
        std::os::unix::fs::symlink(&victim, &ro_wal)
            .unwrap_or_else(|e| panic!("symlink ro wal: {e}"));
        assert!(AuditStore::open_read_only(&ro_db).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn audit_store_enforces_payload_ext_actor_and_u64_receipt_bounds() {
    let audit = AuditStore::open_in_memory(BreakerConfig::default())
        .unwrap_or_else(|e| panic!("open audit mem: {e}"));

    // Invalid actor (empty / control char).
    assert!(
        audit
            .append_idempotent(&sample_entry(Uuid::now_v7(), "  ", "{}", 1))
            .is_err()
    );
    assert!(
        audit
            .append_idempotent(&sample_entry(Uuid::now_v7(), "bad\nactor", "{}", 1))
            .is_err()
    );

    // Oversized payload_jcs and ext_jcs.
    let huge_payload = format!(r#"{{"p":"{}"}}"#, "x".repeat(MAX_AUDIT_PAYLOAD_BYTES));
    assert!(
        audit
            .append_idempotent(&sample_entry(Uuid::now_v7(), "sarvex", &huge_payload, 1))
            .is_err()
    );
    let huge_ext = format!(r#"{{"e":"{}"}}"#, "x".repeat(MAX_AUDIT_EXT_JCS_BYTES));
    assert!(
        audit
            .append_event_with_ext(&sample_entry(Uuid::now_v7(), "sarvex", "{}", 1), &huge_ext)
            .is_err()
    );

    // u64::MAX in compute receipt must fail instead of wrapping negative.
    let input = SwarmComputeReceiptInput {
        receipt_id: Uuid::now_v7(),
        idempotency_key: IdempotencyKey([0x11; 16]),
        leg_id: "primary".to_owned(),
        request_digest: Sha256Digest([0x22; 32]),
        change_id: ChangeId([0x33; 16]),
        class: "cpu".to_owned(),
        target_id: "local".to_owned(),
        target_kind: "host".to_owned(),
        platform_os: "macos".to_owned(),
        platform_arch: "aarch64".to_owned(),
        input_digest: Sha256Digest([0x44; 32]),
        output_digest: None,
        exit_code: Some(0),
        availability_hold: false,
        duration_ms: u64::MAX,
        llm_ms: 0,
        remote_compute_ms: 0,
        queue_ms: 0,
        human_wait_ms: 0,
        local_tool_ms: 0,
        cost_micro_usd: MicroUsd(1),
        ext_jcs: "{}".to_owned(),
        created_ns: 100,
    };
    assert!(audit.record_compute_receipt(&input).is_err());

    let bad_cost = SwarmComputeReceiptInput {
        duration_ms: 10,
        cost_micro_usd: MicroUsd(u64::MAX),
        ..input
    };
    assert!(audit.record_compute_receipt(&bad_cost).is_err());

    // verify_chain rejects from_seq > i64::MAX.
    assert!(audit.verify_chain((i64::MAX as u64) + 1, None).is_err());

    // operator_reset rejects empty/control scope_id, actor, and reason.
    assert!(
        audit
            .operator_reset("", BreakerKind::AttemptCap, "sarvex", "ok", 10)
            .is_err()
    );
    assert!(
        audit
            .operator_reset("scope-1", BreakerKind::AttemptCap, "bad\n", "ok", 10)
            .is_err()
    );
    assert!(
        audit
            .operator_reset("scope-1", BreakerKind::AttemptCap, "sarvex", "   ", 10)
            .is_err()
    );
}

#[test]
fn breaker_spend_and_reset_stay_atomic_and_chain_verifies() {
    let audit = AuditStore::open_in_memory(BreakerConfig::default())
        .unwrap_or_else(|e| panic!("open audit mem: {e}"));
    let camp = CampaignId(Uuid::now_v7());
    let task = TaskId(Uuid::now_v7());

    let states = audit
        .record_spend(camp, task, MicroUsd(500), 10)
        .unwrap_or_else(|e| panic!("record_spend: {e}"));
    assert_eq!(states.len(), 2);
    assert_eq!(states[0].kind, BreakerKind::TaskUsdCap);
    assert_eq!(states[1].kind, BreakerKind::CampaignUsdCap);

    let reset = audit
        .operator_reset(
            &task.0.to_string(),
            BreakerKind::TaskUsdCap,
            "sarvex",
            "clear",
            20,
        )
        .unwrap_or_else(|e| panic!("operator_reset: {e}"));
    assert_eq!(reset.kind, BreakerKind::TaskUsdCap);

    let _ = audit
        .append_idempotent(&sample_entry(Uuid::now_v7(), "sarvex", r#"{"ok":true}"#, 1))
        .unwrap_or_else(|e| panic!("append event: {e}"));
    assert_eq!(
        audit
            .verify_chain(1, None)
            .unwrap_or_else(|e| panic!("verify_chain: {e}")),
        1
    );
}

#[test]
fn outbox_relay_uses_bounded_drain_and_o1_pending_count() {
    let kernel = KernelStore::open_in_memory().unwrap_or_else(|e| panic!("open kernel: {e}"));
    let audit = AuditStore::open_in_memory(BreakerConfig::default())
        .unwrap_or_else(|e| panic!("open audit: {e}"));
    let relay = SqliteOutboxRelay::new(&kernel, &audit);

    for i in 1..=3u64 {
        let _ = kernel
            .enqueue_audit_outbox(&sample_entry(Uuid::now_v7(), "sarvex", r#"{"n":1}"#, i))
            .unwrap_or_else(|e| panic!("enqueue {i}: {e}"));
    }
    assert_eq!(
        relay
            .pending_count()
            .unwrap_or_else(|e| panic!("pending_count: {e}")),
        3
    );
    assert_eq!(
        relay
            .drain_batch(0, 500)
            .unwrap_or_else(|e| panic!("drain 0: {e}")),
        0
    );
    assert_eq!(
        kernel
            .unmirrored_outbox_entries(0)
            .unwrap_or_else(|e| panic!("entries 0: {e}"))
            .len(),
        0
    );
    assert_eq!(
        relay
            .drain_batch(usize::MAX, 500)
            .unwrap_or_else(|e| panic!("drain all: {e}")),
        3
    );
    assert_eq!(
        relay
            .pending_count()
            .unwrap_or_else(|e| panic!("pending after drain: {e}")),
        0
    );
}

#[test]
fn file_edit_intents_rejects_backslash_paths() {
    let kernel = KernelStore::open_in_memory().unwrap_or_else(|e| panic!("open kernel: {e}"));
    for bad in ["src\\main.rs", "foo\\..\\bar"] {
        assert!(
            kernel
                .upsert_file_edit_intent(&FileEditIntentRecord {
                    intent_id: Uuid::now_v7(),
                    worktree_id: [0x11; 16],
                    rel_path: bad.to_owned(),
                    holder_session_id: [0x22; 16],
                    intent_kind: "Edit".to_owned(),
                    expires_ns: 9_999,
                    created_ns: 100,
                })
                .is_err(),
            "expected backslash path rejected: {bad}"
        );
    }
}

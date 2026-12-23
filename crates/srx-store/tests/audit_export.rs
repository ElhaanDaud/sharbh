//! Integration tests for 7-table hash-chain verification and `AuditStore::export_verified`.

use rusqlite::Connection;
use srx_kernel::{
    AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, BreakerLedger, CampaignId,
    ChangeId, Generation, IdempotencyKey, MicroUsd, OutboxSeq, Sha256Digest, Sha384Digest,
    SwarmComputeReceiptInput, SwarmVerifyReceiptInput, TaskId,
};
use srx_store::{AuditExportQuery, AuditStore, AuditTable};
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn temp_dir(label: &str) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("srx-audit-export-{label}-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn seed_all_seven_tables(store: &AuditStore, change_a: ChangeId, change_b: ChangeId) -> TestResult {
    let campaign = CampaignId(Uuid::now_v7());
    let task = TaskId(Uuid::now_v7());

    // 1. audit_events
    let e1 = AuditOutboxEntry {
        outbox_seq: OutboxSeq(1),
        event_id: Uuid::now_v7(),
        category: AuditCategory::PolicyDecision,
        actor: "srxd".to_owned(),
        payload_jcs: format!(
            r#"{{"change_id":"{}","verdict":"allow"}}"#,
            hex_lower(&change_a.0)
        ),
        created_ns: 1_000,
    };
    store.append_idempotent(&e1)?;
    let e2 = AuditOutboxEntry {
        outbox_seq: OutboxSeq(2),
        event_id: Uuid::now_v7(),
        category: AuditCategory::ConfigDrift,
        actor: "srxd".to_owned(),
        payload_jcs: r#"{"drift":false}"#.to_owned(),
        created_ns: 2_000,
    };
    store.append_event_with_ext(&e2, r#"{"layer":"org_mdm"}"#)?;

    // 2. breaker_events
    store.record_attempt(task, Generation(1), 3_000)?;
    store.record_spend(campaign, task, MicroUsd(42_000), 4_000)?;

    // 3. oracle_receipts
    store.record_oracle_receipt(
        Uuid::now_v7(),
        campaign,
        "smoke-v1",
        r#"{"passed":true,"score":100}"#,
        r#"{"runner":"local"}"#,
        5_000,
    )?;

    // 4. attestations
    store.record_attestation(
        Uuid::now_v7(),
        Sha256Digest([0xAB; 32]),
        r#"{"payload":"e30=","payloadType":"application/vnd.in-toto+json","signatures":[]}"#,
        "{}",
        6_000,
    )?;

    // 5. tombstones
    store.record_tombstone(
        Uuid::now_v7(),
        "audit_events",
        e1.event_id,
        "retention cleanup",
        "operator",
        "{}",
        7_000,
    )?;

    // 6. compute_receipts (two changes)
    store.record_compute_receipt(&SwarmComputeReceiptInput {
        receipt_id: Uuid::now_v7(),
        idempotency_key: IdempotencyKey([0x11; 16]),
        leg_id: "primary".to_owned(),
        request_digest: Sha256Digest([0x22; 32]),
        change_id: change_a,
        class: "llm".to_owned(),
        target_id: "local-gguf".to_owned(),
        target_kind: "engine".to_owned(),
        platform_os: "macos".to_owned(),
        platform_arch: "aarch64".to_owned(),
        input_digest: Sha256Digest([0x33; 32]),
        output_digest: Some(Sha256Digest([0x44; 32])),
        exit_code: Some(0),
        availability_hold: false,
        duration_ms: 120,
        llm_ms: 100,
        remote_compute_ms: 0,
        queue_ms: 5,
        human_wait_ms: 0,
        local_tool_ms: 15,
        cost_micro_usd: MicroUsd(0),
        ext_jcs: r#"{"profile":"local_only"}"#.to_owned(),
        created_ns: 8_000,
    })?;
    store.record_compute_receipt(&SwarmComputeReceiptInput {
        receipt_id: Uuid::now_v7(),
        idempotency_key: IdempotencyKey([0x55; 16]),
        leg_id: "primary".to_owned(),
        request_digest: Sha256Digest([0x66; 32]),
        change_id: change_b,
        class: "build".to_owned(),
        target_id: "local-host".to_owned(),
        target_kind: "sandbox".to_owned(),
        platform_os: "linux".to_owned(),
        platform_arch: "x86_64".to_owned(),
        input_digest: Sha256Digest([0x77; 32]),
        output_digest: None,
        exit_code: None,
        availability_hold: true,
        duration_ms: 50,
        llm_ms: 0,
        remote_compute_ms: 0,
        queue_ms: 2,
        human_wait_ms: 0,
        local_tool_ms: 48,
        cost_micro_usd: MicroUsd(500),
        ext_jcs: "{}".to_owned(),
        created_ns: 9_000,
    })?;

    // 7. verify_receipts
    store.record_verify_receipt(&SwarmVerifyReceiptInput {
        envelope_id: Uuid::now_v7(),
        change_id: change_a,
        lane: "lane0".to_owned(),
        bucket: "deterministic".to_owned(),
        evidence_tier: 2,
        assurance_rank: 3,
        disposition: 0,
        status_tag: "pass".to_owned(),
        verdict: "ok".to_owned(),
        attribution: "self".to_owned(),
        read_only_ok: true,
        pre_tree_sha384: Sha384Digest([0x88; 48]),
        post_tree_sha384: Sha384Digest([0x99; 48]),
        ext_jcs: "{}".to_owned(),
        created_ns: 10_000,
    })?;
    Ok(())
}

#[test]
fn verify_all_chains_and_export_filters_across_seven_tables() -> TestResult {
    let store = AuditStore::open_in_memory(BreakerConfig::default())?;
    let change_a = ChangeId([0xAA; 16]);
    let change_b = ChangeId([0xBB; 16]);
    seed_all_seven_tables(&store, change_a, change_b)?;

    let summaries = store.verify_all_chains()?;
    assert_eq!(summaries.len(), 7);
    for s in &summaries {
        assert!(s.row_count >= 1, "expected rows in {}", s.table.as_str());
        assert_eq!(s.head_seq, s.row_count);
        assert_eq!(s.head_hash_hex.len(), 64);
        assert_ne!(s.head_hash_hex, "0".repeat(64));
    }

    // Full export returns all 11 rows (2 + 3 + 1 + 1 + 1 + 2 + 1).
    let full = store.export_verified(&AuditExportQuery::default())?;
    assert_eq!(full.schema_version, 1);
    assert!(!full.truncated);
    assert_eq!(full.tables.len(), 7);
    assert_eq!(full.rows.len(), 11);

    // Table selection and sequence windowing.
    let subset = store.export_verified(&AuditExportQuery {
        tables: vec![AuditTable::BreakerEvents],
        since_seq: 2,
        until_seq: Some(3),
        change_id_hex: None,
        max_rows: 10,
    })?;
    assert_eq!(subset.tables.len(), 1);
    assert_eq!(subset.rows.len(), 2);
    assert_eq!(subset.rows[0].seq, 2);
    assert_eq!(subset.rows[1].seq, 3);

    // Truncation flag when max_rows caps output.
    let capped = store.export_verified(&AuditExportQuery {
        max_rows: 4,
        ..AuditExportQuery::default()
    })?;
    assert!(capped.truncated);
    assert_eq!(capped.rows.len(), 4);

    // ChangeId correlation filters audit_events, compute_receipts, and verify_receipts.
    let by_change = store.export_verified(&AuditExportQuery {
        change_id_hex: Some(hex_lower(&change_a.0)),
        ..AuditExportQuery::default()
    })?;
    assert!(!by_change.truncated);
    assert_eq!(by_change.rows.len(), 3);
    assert_eq!(by_change.rows[0].table, AuditTable::AuditEvents);
    assert_eq!(by_change.rows[1].table, AuditTable::ComputeReceipts);
    assert_eq!(by_change.rows[2].table, AuditTable::VerifyReceipts);

    // Invalid change_id_hex rejected.
    let Err(err) = store.export_verified(&AuditExportQuery {
        change_id_hex: Some("NOT_HEX".to_owned()),
        ..AuditExportQuery::default()
    }) else {
        return Err("expected invalid change_id_hex error".into());
    };
    assert!(err.to_string().contains("32 lowercase hex"));
    Ok(())
}

#[test]
fn tampered_non_audit_table_fails_closed_before_export() -> TestResult {
    let dir = temp_dir("tamper")?;
    let db_path = dir.join("srx-audit.db");
    let change_a = ChangeId([0xCA; 16]);
    let change_b = ChangeId([0xCB; 16]);
    {
        let store = AuditStore::open(&db_path, BreakerConfig::default())?;
        seed_all_seven_tables(&store, change_a, change_b)?;
        assert!(store.verify_all_chains().is_ok());
    }

    // Tamper directly with compute_receipts row 1 after dropping its ABORT trigger.
    {
        let conn = Connection::open(&db_path)?;
        conn.execute_batch("DROP TRIGGER trg_compute_receipt_no_update;")?;
        conn.execute(
            "UPDATE compute_receipts SET cost_micro_usd = 999999 WHERE seq = 1",
            [],
        )?;
    }

    let ro = AuditStore::open_read_only(&db_path)?;
    let Err(err_all) = ro.verify_all_chains() else {
        return Err("tampered compute_receipts must fail verify_all_chains".into());
    };
    assert!(
        err_all.to_string().contains("compute_receipts")
            && err_all.to_string().contains("mismatch"),
        "unexpected error: {err_all}"
    );

    // Even when filtering to seq >= 2, full chain check must reject before emitting rows.
    let Err(err_export) = ro.export_verified(&AuditExportQuery {
        tables: vec![AuditTable::ComputeReceipts],
        since_seq: 2,
        ..AuditExportQuery::default()
    }) else {
        return Err("tampered table must fail export_verified".into());
    };
    assert!(
        err_export.to_string().contains("compute_receipts")
            && err_export.to_string().contains("mismatch"),
        "unexpected error: {err_export}"
    );

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn rejects_nil_ids_zero_digests_nonpositive_ts_oversized_tables_and_nonfinite_breaker() -> TestResult
{
    let dir = temp_dir("hardening")?;
    let db_path = dir.join("srx-audit.db");
    let store = AuditStore::open(&db_path, BreakerConfig::default())?;
    let campaign = CampaignId(Uuid::now_v7());
    let valid_id = Uuid::now_v7();

    assert!(
        store
            .record_oracle_receipt(Uuid::nil(), campaign, "s", "{}", "{}", 1_000)
            .is_err()
    );
    assert!(
        store
            .record_oracle_receipt(valid_id, CampaignId(Uuid::nil()), "s", "{}", "{}", 1_000)
            .is_err()
    );
    assert!(
        store
            .record_oracle_receipt(valid_id, campaign, "s", "{}", "{}", 0)
            .is_err()
    );
    assert!(
        store
            .record_attestation(Uuid::nil(), Sha256Digest([1u8; 32]), "{}", "{}", 1_000)
            .is_err()
    );
    assert!(
        store
            .record_attestation(valid_id, Sha256Digest([0u8; 32]), "{}", "{}", 1_000)
            .is_err()
    );
    assert!(
        store
            .record_attestation(valid_id, Sha256Digest([1u8; 32]), "{}", "{}", -5)
            .is_err()
    );
    assert!(
        store
            .record_tombstone(
                Uuid::nil(),
                "audit_events",
                valid_id,
                "reason",
                "op",
                "{}",
                1_000,
            )
            .is_err()
    );
    assert!(
        store
            .record_tombstone(
                valid_id,
                "audit_events",
                Uuid::nil(),
                "reason",
                "op",
                "{}",
                1_000,
            )
            .is_err()
    );
    assert!(
        store
            .record_tombstone(valid_id, "audit_events", valid_id, "reason", "op", "{}", 0,)
            .is_err()
    );

    assert!(
        store
            .export_verified(&AuditExportQuery {
                tables: vec![AuditTable::AuditEvents; 65],
                ..AuditExportQuery::default()
            })
            .is_err()
    );

    // Seed breaker_events row and inject Infinity after dropping trigger.
    let task = TaskId(Uuid::now_v7());
    store.record_attempt(task, Generation(1), 2_000)?;
    drop(store);
    {
        let conn = Connection::open(&db_path)?;
        conn.execute_batch("DROP TRIGGER trg_breaker_no_update;")?;
        conn.execute(
            "UPDATE breaker_events SET current_value = 9e999 WHERE seq = 1",
            [],
        )?;
    }
    let ro = AuditStore::open_read_only(&db_path)?;
    let Err(err) = ro.export_verified(&AuditExportQuery {
        tables: vec![AuditTable::BreakerEvents],
        ..AuditExportQuery::default()
    }) else {
        return Err("non-finite breaker float must fail export_verified".into());
    };
    assert!(
        err.to_string().contains("non-finite"),
        "unexpected error: {err}"
    );

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

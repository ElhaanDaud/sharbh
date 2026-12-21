#![forbid(unsafe_code)]

use rusqlite::{Connection, params};
use srx_kernel::{
    AuditLedger, BreakerConfig, LeaseState, PressureLevel, ResourceLeaseBroker, ResourcePriority,
    ResourceRequest, WorkerId,
};
use srx_store::{
    AuditStore, ComputeReceiptRow, KERNEL_SCHEMA_VERSION, KERNEL_V1_DDL, KERNEL_V1_USER_VERSION,
    KernelStore, RouteDecisionEvent,
};
use uuid::Uuid;

#[test]
fn v1_to_v2_single_heavy_gpu_index() {
    let db_path = std::env::temp_dir().join(format!("srx-lease-mig-{}.db", Uuid::now_v7()));
    let w_old = Uuid::now_v7();
    let w_new = Uuid::now_v7();
    let w_rev = Uuid::now_v7();
    let g_old = Uuid::now_v7();
    let g_new = Uuid::now_v7();
    let g_rev = Uuid::now_v7();
    let g_exp = Uuid::now_v7();

    {
        let conn = Connection::open(&db_path).unwrap_or_else(|e| panic!("open v1: {e}"));
        conn.execute_batch(&format!(
            "{KERNEL_V1_DDL}\nPRAGMA user_version = {KERNEL_V1_USER_VERSION};"
        ))
        .unwrap_or_else(|e| panic!("seed v1: {e}"));
        for (gid, hid, gpu, exp, soft) in [
            (g_old, w_old, 2_000_000_000i64, 500i64, None),
            (g_new, w_new, 3_000_000_000i64, 900i64, None),
            (g_rev, w_rev, 2_500_000_000i64, 800i64, Some(150i64)),
            (g_exp, Uuid::now_v7(), 4_000_000_000i64, 50i64, None),
        ] {
            conn.execute(
                "INSERT INTO resource_grants (
                    grant_id, holder_id, effective_priority, cpu_rss_bytes, gpu_vram_bytes,
                    codec_slots, parent_grant_id, expires_ns, soft_unload_sent_ns
                 ) VALUES (?1, ?2, 2, 0, ?3, 0, NULL, ?4, ?5)",
                params![
                    gid.as_bytes().as_slice(),
                    hid.as_bytes().as_slice(),
                    gpu,
                    exp,
                    soft
                ],
            )
            .unwrap_or_else(|e| panic!("insert v1 grant: {e}"));
        }
    }

    let store = KernelStore::open_at(&db_path, 200).unwrap_or_else(|e| panic!("open_at v2: {e}"));
    assert_eq!(store.user_version(), Ok(KERNEL_SCHEMA_VERSION));

    // Fail-closed budget = 0 rejects even small requests.
    let small_req = ResourceRequest {
        holder_id: WorkerId(Uuid::now_v7()),
        task_id: None,
        priority: ResourcePriority::Foreground,
        cpu_rss_bytes: 0,
        gpu_vram_bytes: 0,
        codec_slots: 0,
        ttl_ns: 500,
        parent_grant_id: None,
        enqueued_ns: 200,
        pid: Some(1234),
        single_gpu_cap: true,
    };
    assert_eq!(store.request_slot(&small_req, 200), Ok(None));

    store.set_host_budget_bytes(16 * 1024 * 1024 * 1024);

    // Only newest heavy GPU grant (g_new) survives as Active; others are Released.
    let active = store
        .list_active_grants(200)
        .unwrap_or_else(|e| panic!("list active: {e}"));
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].grant_id, g_new);
    assert_eq!(active[0].state, LeaseState::Active);

    // Second heavy GPU grant conflicts on UNIQUE index and returns Ok(None).
    let heavy_req = ResourceRequest {
        holder_id: WorkerId(Uuid::now_v7()),
        task_id: None,
        priority: ResourcePriority::Batch,
        cpu_rss_bytes: 0,
        gpu_vram_bytes: 1_000_000_000,
        codec_slots: 0,
        ttl_ns: 500,
        parent_grant_id: None,
        enqueued_ns: 210,
        pid: None,
        single_gpu_cap: true,
    };
    assert_eq!(store.request_slot(&heavy_req, 210), Ok(None));

    // CPU-only srx-onnx (<= 120 MiB) co-resides cleanly.
    let cpu_req = ResourceRequest {
        holder_id: WorkerId(Uuid::now_v7()),
        task_id: None,
        priority: ResourcePriority::Batch,
        cpu_rss_bytes: 120 * 1024 * 1024,
        gpu_vram_bytes: 0,
        codec_slots: 0,
        ttl_ns: 500,
        parent_grant_id: None,
        enqueued_ns: 220,
        pid: None,
        single_gpu_cap: false,
    };
    let cpu_grant = store
        .request_slot(&cpu_req, 220)
        .unwrap_or_else(|e| panic!("cpu grant: {e}"))
        .unwrap_or_else(|| panic!("expected Some cpu grant"));

    // Elevated marks Batch (cpu_grant) as Revoking; heavy GPU remains blocked by UNIQUE.
    let revoked = store
        .update_pressure(PressureLevel::Elevated, 230)
        .unwrap_or_else(|e| panic!("elevated: {e}"));
    assert_eq!(revoked, vec![cpu_grant.holder_id]);

    // Release g_new, insert a Revoking heavy GPU row, verify Active heavy GPU still blocked.
    store
        .release_slot(g_new, 240)
        .unwrap_or_else(|e| panic!("release g_new: {e}"));
    let revoking_gpu = store
        .request_slot(&heavy_req, 240)
        .unwrap_or_else(|e| panic!("heavy after release: {e}"))
        .unwrap_or_else(|| panic!("expected heavy grant"));
    let _ = store.update_pressure(PressureLevel::Elevated, 245);
    assert_eq!(store.request_slot(&heavy_req, 250), Ok(None));
    assert_eq!(store.release_holder_grants(revoking_gpu.holder_id), Ok(1));

    // Verify account sync/reset + audit helpers + verify_chain.
    let acct = [0x11u8; 16];
    store
        .sync_llm_account(
            acct,
            "openai",
            "acct-1",
            "static_key",
            "quarantined",
            Some("402"),
            3,
            5000,
            Some(999),
            2,
            300,
        )
        .unwrap_or_else(|e| panic!("sync account: {e}"));
    assert_eq!(store.reset_llm_account(acct, 310), Ok(true));

    let audit = AuditStore::open_in_memory(BreakerConfig::default())
        .unwrap_or_else(|e| panic!("audit open: {e}"));
    let _ = audit
        .append_route_decision(
            "srx-llm",
            &RouteDecisionEvent {
                trace_id: [1u8; 16],
                span_id: [2u8; 8],
                intent: "quick".into(),
                egress_tier: "airgap_local".into(),
                engine_kind: "llama_server".into(),
                model_sha256: None,
                reason: "ok".into(),
            },
            320,
        )
        .unwrap_or_else(|e| panic!("route audit: {e}"));
    let _ = audit
        .append_worker_crash(
            "srxd",
            WorkerId(Uuid::now_v7()),
            "exit 1",
            "{\"trace_id\":\"01\"}",
            330,
        )
        .unwrap_or_else(|e| panic!("crash audit: {e}"));
    let row = ComputeReceiptRow {
        receipt_id: [3u8; 16],
        idempotency_key: [4u8; 16],
        request_digest: [5u8; 32],
        change_id: [6u8; 16],
        target_id: "llama-server".into(),
        input_digest: [7u8; 32],
        duration_ms: 120,
        llm_ms: 115,
        cost_micro_usd: 0,
        ext_jcs: "{\"ttft_ms\":40,\"slot_id\":0}".into(),
        created_ns: 340,
    };
    let s1 = audit
        .append_compute_receipt(&row)
        .unwrap_or_else(|e| panic!("receipt 1: {e}"));
    let s2 = audit
        .append_compute_receipt(&row)
        .unwrap_or_else(|e| panic!("receipt dup: {e}"));
    assert_eq!(s1, s2);
    assert_eq!(audit.verify_chain(1, None), Ok(2));

    let _ = std::fs::remove_file(&db_path);
}

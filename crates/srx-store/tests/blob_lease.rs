#![forbid(unsafe_code)]

use srx_kernel::{
    AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, OutboxSeq, PressureLevel,
    ResourceLeaseBroker, ResourcePriority, ResourceRequest, WorkerId,
};
use srx_store::{AuditStore, KERNEL_SCHEMA_VERSION, KernelStore};
use uuid::Uuid;

#[test]
fn background_io_never_promotes_and_evicts_before_foreground() {
    let store = KernelStore::open_in_memory().unwrap_or_else(|e| panic!("open store: {e}"));
    assert_eq!(store.user_version(), Ok(KERNEL_SCHEMA_VERSION));
    store.set_host_budget_bytes(16 * 1024 * 1024 * 1024);

    let bg_worker = WorkerId(Uuid::now_v7());
    let batch_worker = WorkerId(Uuid::now_v7());
    let fg_worker = WorkerId(Uuid::now_v7());

    let mk_req = |holder_id, priority| ResourceRequest {
        holder_id,
        task_id: None,
        priority,
        cpu_rss_bytes: 96 * 1024 * 1024,
        gpu_vram_bytes: 0,
        codec_slots: 0,
        ttl_ns: 600_000_000_000,
        parent_grant_id: None,
        enqueued_ns: 1_000,
        pid: None,
        single_gpu_cap: false,
    };

    let bg_grant = store
        .request_slot(&mk_req(bg_worker, ResourcePriority::BackgroundIo), 1_000)
        .unwrap_or_else(|e| panic!("bg grant: {e}"))
        .unwrap_or_else(|| panic!("expected bg grant"));
    let _batch_grant = store
        .request_slot(&mk_req(batch_worker, ResourcePriority::Batch), 1_000)
        .unwrap_or_else(|e| panic!("batch grant: {e}"))
        .unwrap_or_else(|| panic!("expected batch grant"));
    let _fg_grant = store
        .request_slot(&mk_req(fg_worker, ResourcePriority::Foreground), 1_000)
        .unwrap_or_else(|e| panic!("fg grant: {e}"))
        .unwrap_or_else(|| panic!("expected fg grant"));

    // After 45 seconds, Batch promotes to Foreground while BackgroundIo stays BackgroundIo.
    let later = 1_000 + 45_000_000_000;
    let promoted = store
        .promote_aged_batch(later)
        .unwrap_or_else(|e| panic!("promote_aged_batch: {e}"));
    assert_eq!(promoted, 1);

    let active = store
        .list_active_grants(later)
        .unwrap_or_else(|e| panic!("list active: {e}"));
    let bg_after = active
        .iter()
        .find(|g| g.grant_id == bg_grant.grant_id)
        .unwrap_or_else(|| panic!("bg grant missing"));
    assert_eq!(bg_after.effective_priority, ResourcePriority::BackgroundIo);

    // First Critical revokes ONLY BackgroundIo, sparing Foreground local LLM grants.
    let revoked_first = store
        .update_pressure(PressureLevel::Critical, later + 1)
        .unwrap_or_else(|e| panic!("critical 1: {e}"));
    assert_eq!(revoked_first, vec![bg_worker]);

    // Second Critical (with no active BackgroundIo left) revokes Foreground + promoted Batch.
    let revoked_second = store
        .update_pressure(PressureLevel::Critical, later + 2)
        .unwrap_or_else(|e| panic!("critical 2: {e}"));
    assert_eq!(revoked_second.len(), 2);
    assert!(revoked_second.contains(&batch_worker));
    assert!(revoked_second.contains(&fg_worker));
}

#[test]
fn audit_store_round_trips_blob_transfer_category() {
    let audit = AuditStore::open_in_memory(BreakerConfig::default())
        .unwrap_or_else(|e| panic!("open audit: {e}"));
    let entry = AuditOutboxEntry {
        outbox_seq: OutboxSeq(1),
        event_id: Uuid::now_v7(),
        category: AuditCategory::BlobTransfer,
        actor: "srx-blob".to_owned(),
        payload_jcs: "{\"dht_packets_sent\":0}".to_owned(),
        created_ns: 1_000,
    };
    let appended = audit
        .append_idempotent(&entry)
        .unwrap_or_else(|e| panic!("append_idempotent: {e}"));
    assert_eq!(appended.seq, 1);
    let events = audit
        .recent_events(10, Some(AuditCategory::BlobTransfer))
        .unwrap_or_else(|e| panic!("recent_events: {e}"));
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].category, AuditCategory::BlobTransfer);
    assert_eq!(audit.verify_chain(1, None), Ok(1));
}

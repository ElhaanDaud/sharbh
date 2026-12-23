#![forbid(unsafe_code)]

use srx_kernel::{
    LeaseState, PressureLevel, ResourceLeaseBroker, ResourcePriority, ResourceRequest,
    UiLeaseClass, WORKER_ID_UI_EFFECTS, WorkerId, ui_effects_request,
};
use srx_store::KernelStore;
use uuid::Uuid;

#[test]
fn ui_effects_is_exempt_from_30s_aging_promotion() {
    let store = KernelStore::open_in_memory().unwrap_or_else(|e| panic!("open store: {e}"));
    store.set_host_budget_bytes(32 * 1024 * 1024 * 1024);

    let regular_batch = WorkerId(Uuid::now_v7());
    let now_ns = 1_000_i64;
    let fx_grant = store
        .request_slot(
            &ui_effects_request(
                64 * 1024 * 1024,
                256 * 1024 * 1024,
                600_000_000_000,
                now_ns,
                None,
            ),
            now_ns,
        )
        .unwrap_or_else(|e| panic!("fx grant: {e}"))
        .unwrap_or_else(|| panic!("expected fx grant"));
    let reg_grant = store
        .request_slot(
            &ResourceRequest {
                holder_id: regular_batch,
                task_id: None,
                priority: ResourcePriority::Batch,
                cpu_rss_bytes: 64 * 1024 * 1024,
                gpu_vram_bytes: 0,
                codec_slots: 0,
                ttl_ns: 600_000_000_000,
                parent_grant_id: None,
                enqueued_ns: now_ns,
                pid: None,
                single_gpu_cap: false,
            },
            now_ns,
        )
        .unwrap_or_else(|e| panic!("reg grant: {e}"))
        .unwrap_or_else(|| panic!("expected reg grant"));

    let later = now_ns + 60_000_000_000;
    let promoted = store
        .promote_aged_batch(later)
        .unwrap_or_else(|e| panic!("promote_aged_batch: {e}"));
    assert_eq!(promoted, 1);

    let active = store
        .list_active_grants(later)
        .unwrap_or_else(|e| panic!("list active: {e}"));
    let fx_after = active
        .iter()
        .find(|g| g.grant_id == fx_grant.grant_id)
        .unwrap_or_else(|| panic!("fx grant missing"));
    let reg_after = active
        .iter()
        .find(|g| g.grant_id == reg_grant.grant_id)
        .unwrap_or_else(|| panic!("reg grant missing"));
    assert_eq!(fx_after.effective_priority, ResourcePriority::Batch);
    assert_eq!(reg_after.effective_priority, ResourcePriority::Foreground);
}

#[test]
fn ui_effects_forces_single_gpu_cap_zero_beside_heavy_llm() {
    let store = KernelStore::open_in_memory().unwrap_or_else(|e| panic!("open store: {e}"));
    store.set_host_budget_bytes(32 * 1024 * 1024 * 1024);

    let llm_worker = WorkerId(Uuid::now_v7());
    let now_ns = 1_000_i64;
    let llm_grant = store
        .request_slot(
            &ResourceRequest {
                holder_id: llm_worker,
                task_id: None,
                priority: ResourcePriority::Foreground,
                cpu_rss_bytes: 0,
                gpu_vram_bytes: 2 * 1024 * 1024 * 1024,
                codec_slots: 0,
                ttl_ns: 600_000_000_000,
                parent_grant_id: None,
                enqueued_ns: now_ns,
                pid: None,
                single_gpu_cap: true,
            },
            now_ns,
        )
        .unwrap_or_else(|e| panic!("llm grant: {e}"))
        .unwrap_or_else(|| panic!("expected llm grant"));

    // Even if caller mistakenly passes single_gpu_cap = true, KernelStore forces 0 for UiEffects.
    let mut fx_req = ui_effects_request(0, 1024 * 1024 * 1024, 600_000_000_000, now_ns, None);
    fx_req.single_gpu_cap = true;
    let fx_grant = store
        .request_slot(&fx_req, now_ns)
        .unwrap_or_else(|e| panic!("fx grant: {e}"))
        .unwrap_or_else(|| panic!("expected fx grant alongside llm"));

    assert_eq!(llm_grant.effective_priority, ResourcePriority::Foreground);
    assert_eq!(fx_grant.holder_id, WORKER_ID_UI_EFFECTS);
    assert_eq!(fx_grant.effective_priority, ResourcePriority::Batch);
}

#[test]
fn elevated_pressure_revokes_ui_effects_and_keeps_ui_core_active() {
    let store = KernelStore::open_in_memory().unwrap_or_else(|e| panic!("open store: {e}"));
    store.set_host_budget_bytes(32 * 1024 * 1024 * 1024);

    let ui_core = WorkerId(Uuid::now_v7());
    let now_ns = 1_000_i64;
    let core_grant = store
        .request_slot(
            &ResourceRequest {
                holder_id: ui_core,
                task_id: None,
                priority: UiLeaseClass::UiCore.priority(),
                cpu_rss_bytes: 128 * 1024 * 1024,
                gpu_vram_bytes: 0,
                codec_slots: 0,
                ttl_ns: 600_000_000_000,
                parent_grant_id: None,
                enqueued_ns: now_ns,
                pid: None,
                single_gpu_cap: false,
            },
            now_ns,
        )
        .unwrap_or_else(|e| panic!("core grant: {e}"))
        .unwrap_or_else(|| panic!("expected core grant"));
    let fx_grant = store
        .request_slot(
            &ui_effects_request(
                64 * 1024 * 1024,
                128 * 1024 * 1024,
                600_000_000_000,
                now_ns,
                None,
            ),
            now_ns,
        )
        .unwrap_or_else(|e| panic!("fx grant: {e}"))
        .unwrap_or_else(|| panic!("expected fx grant"));

    let revoked = store
        .update_pressure(PressureLevel::Elevated, now_ns + 1_000)
        .unwrap_or_else(|e| panic!("update_pressure: {e}"));
    assert!(revoked.contains(&WORKER_ID_UI_EFFECTS));
    assert!(!revoked.contains(&ui_core));

    let active = store
        .list_active_grants(now_ns + 1_000)
        .unwrap_or_else(|e| panic!("list active: {e}"));
    let core_after = active
        .iter()
        .find(|g| g.grant_id == core_grant.grant_id)
        .unwrap_or_else(|| panic!("core grant missing"));
    let fx_after = active
        .iter()
        .find(|g| g.grant_id == fx_grant.grant_id)
        .unwrap_or_else(|| panic!("fx grant missing"));
    assert_eq!(core_after.state, LeaseState::Active);
    assert_eq!(fx_after.state, LeaseState::Revoking);
}

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! End-to-end `DaemonRuntime::handle_rpc` tests for `CMD_PROXIMITY_*` (`0x0A09..=0x0A0D`).

use srx_kernel::{AuditCategory, BreakerConfig};
use srx_proto::{ProtoVersion, ProximityPosture, RpcEnvelope, SocketPlane, rpc_kind};
use srx_store::AuditStore;
use srxd::{
    DaemonConfig, DaemonError, DaemonRuntime, PROXIMITY_HARD_PAYLOAD_BYTES,
    PROXIMITY_SOFT_PAYLOAD_BYTES, ProximityDisableReq, ProximityEnableReq, ProximityEnqueueReq,
    ProximityPairReq, ProximityPairResp, ProximityStatusDto, ProximityWorkerSyncReq,
    ProximityWorkerSyncResp,
};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "srxd-proximity-rpc-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn rpc_env(kind: u16, body: Vec<u8>) -> RpcEnvelope {
    RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind,
        body_bytes: body,
        ext_bytes: Vec::new(),
    }
}

#[test]
fn proximity_rpc_enforces_airgap_plane_gates_payload_caps_and_audit()
-> Result<(), Box<dyn std::error::Error>> {
    // 1. Default AirgapLocal runtime denies CMD_PROXIMITY_ENABLE and starts disabled.
    let ag_state = temp_dir("ag-state")?;
    let ag_work = temp_dir("ag-work")?;
    let ag_rt = DaemonRuntime::open(DaemonConfig::zero_config(ag_state.clone(), ag_work.clone()))?;

    let (status_bytes, shutdown) = ag_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(rpc_kind::CMD_PROXIMITY_STATUS, Vec::new()),
    )?;
    assert!(!shutdown);
    let status: ProximityStatusDto = serde_json::from_slice(&status_bytes)?;
    assert!(!status.active);
    assert_eq!(status.posture, ProximityPosture::Disabled);
    assert!(status.badge.is_none());

    let ag_enable = ag_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_ENABLE,
            serde_json::to_vec(&ProximityEnableReq { ttl_secs: Some(60) })?,
        ),
    );
    assert!(matches!(ag_enable, Err(DaemonError::BadRequest(_))));

    // SocketPlane::Worker is denied on all five opcodes.
    for op in [
        rpc_kind::CMD_PROXIMITY_ENABLE,
        rpc_kind::CMD_PROXIMITY_DISABLE,
        rpc_kind::CMD_PROXIMITY_STATUS,
        rpc_kind::CMD_PROXIMITY_ENQUEUE,
        rpc_kind::CMD_PROXIMITY_PAIR,
    ] {
        assert!(matches!(
            ag_rt.handle_rpc(SocketPlane::Worker, &rpc_env(op, Vec::new())),
            Err(DaemonError::UnauthorizedPlane(got)) if got == op
        ));
    }

    drop(ag_rt);
    let _ = fs::remove_dir_all(&ag_state);
    let _ = fs::remove_dir_all(&ag_work);

    // 2. LanVpnMesh runtime permits enable, foreground manual pairing, size-gated enqueue, disable.
    let lan_state = temp_dir("lan-state")?;
    let lan_work = temp_dir("lan-work")?;
    let mut lan_cfg = DaemonConfig::zero_config(lan_state.clone(), lan_work.clone());
    lan_cfg.cli_overrides_jcs = Some(r#"{"egress":"LanVpnMesh"}"#.to_owned());
    let lan_rt = DaemonRuntime::open(lan_cfg)?;

    let (enabled_bytes, _) = lan_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_ENABLE,
            serde_json::to_vec(&ProximityEnableReq {
                ttl_secs: Some(300),
            })?,
        ),
    )?;
    let enabled: ProximityStatusDto = serde_json::from_slice(&enabled_bytes)?;
    assert!(enabled.active);
    assert_eq!(enabled.posture, ProximityPosture::PairedTeamDtn);
    assert_eq!(enabled.badge.as_deref(), Some("BLE:ACTIVE"));

    // Pairing rejects non-manual and invalid fingerprint.
    let auto_pair = lan_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_PAIR,
            serde_json::to_vec(&ProximityPairReq {
                peer_short_fingerprint: "ab12cd34".to_owned(),
                foreground_manual: false,
            })?,
        ),
    );
    assert!(matches!(auto_pair, Err(DaemonError::BadRequest(_))));

    let bad_fp = lan_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_PAIR,
            serde_json::to_vec(&ProximityPairReq {
                peer_short_fingerprint: "bad fp!".to_owned(),
                foreground_manual: true,
            })?,
        ),
    );
    assert!(matches!(bad_fp, Err(DaemonError::BadRequest(_))));

    let (pair_bytes, _) = lan_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_PAIR,
            serde_json::to_vec(&ProximityPairReq {
                peer_short_fingerprint: "ab12cd34".to_owned(),
                foreground_manual: true,
            })?,
        ),
    )?;
    let pair: ProximityPairResp = serde_json::from_slice(&pair_bytes)?;
    assert!(pair.paired);
    assert!(pair.foreground_manual_only);
    assert_eq!(pair.peer_short_fingerprint, "ab12cd34");

    // Enqueue: 16 KiB ok; 128 KiB requires confirm_large; 300 KiB returns bundle export hint.
    let (enq_small_bytes, _) = lan_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_ENQUEUE,
            serde_json::to_vec(&ProximityEnqueueReq {
                byte_len: 16 * 1024,
                confirm_large: false,
                change_id: None,
            })?,
        ),
    )?;
    let enq_small: ProximityStatusDto = serde_json::from_slice(&enq_small_bytes)?;
    assert_eq!(enq_small.queued_payloads, 1);
    assert_eq!(enq_small.queued_bytes, 16 * 1024);

    let unconfirmed_large = lan_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_ENQUEUE,
            serde_json::to_vec(&ProximityEnqueueReq {
                byte_len: PROXIMITY_SOFT_PAYLOAD_BYTES + 1,
                confirm_large: false,
                change_id: None,
            })?,
        ),
    );
    assert!(matches!(unconfirmed_large, Err(DaemonError::BadRequest(_))));

    let (enq_large_bytes, _) = lan_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_ENQUEUE,
            serde_json::to_vec(&ProximityEnqueueReq {
                byte_len: 128 * 1024,
                confirm_large: true,
                change_id: None,
            })?,
        ),
    )?;
    let enq_large: ProximityStatusDto = serde_json::from_slice(&enq_large_bytes)?;
    assert_eq!(enq_large.queued_payloads, 2);
    assert_eq!(enq_large.queued_bytes, 144 * 1024);

    let oversize = lan_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_ENQUEUE,
            serde_json::to_vec(&ProximityEnqueueReq {
                byte_len: PROXIMITY_HARD_PAYLOAD_BYTES + 4096,
                confirm_large: true,
                change_id: Some("chg-42".to_owned()),
            })?,
        ),
    );
    match oversize {
        Err(DaemonError::BadRequest(msg)) => {
            assert!(
                msg.contains("srx bundle export --change chg-42"),
                "unexpected oversize error: {msg}"
            );
        }
        other => return Err(format!("expected oversize BadRequest, got {other:?}").into()),
    }

    // CMD_PROXIMITY_WORKER_SYNC is restricted strictly to SocketPlane::Worker.
    let active_sid = enabled
        .session_id
        .clone()
        .ok_or_else(|| "expected active session_id".to_owned())?;
    let worker_req = ProximityWorkerSyncReq {
        session_id: active_sid,
        frames_sent: 4,
        frames_received: 3,
        bytes_synced: 2_500,
        leaves_verified: 3,
        peer_errors: 0,
    };
    let worker_body = serde_json::to_vec(&worker_req)?;
    assert!(matches!(
        lan_rt.handle_rpc(
            SocketPlane::Client,
            &rpc_env(rpc_kind::CMD_PROXIMITY_WORKER_SYNC, worker_body.clone()),
        ),
        Err(DaemonError::UnauthorizedPlane(op)) if op == rpc_kind::CMD_PROXIMITY_WORKER_SYNC
    ));
    assert!(matches!(
        lan_rt.handle_rpc(
            SocketPlane::Admin,
            &rpc_env(rpc_kind::CMD_PROXIMITY_WORKER_SYNC, worker_body.clone()),
        ),
        Err(DaemonError::UnauthorizedPlane(op)) if op == rpc_kind::CMD_PROXIMITY_WORKER_SYNC
    ));

    let (sync_ok_bytes, _) = lan_rt.handle_rpc(
        SocketPlane::Worker,
        &rpc_env(rpc_kind::CMD_PROXIMITY_WORKER_SYNC, worker_body.clone()),
    )?;
    let sync_ok: ProximityWorkerSyncResp = serde_json::from_slice(&sync_ok_bytes)?;
    assert!(sync_ok.accepted);
    assert!(!sync_ok.should_stop);
    assert!(sync_ok.remaining_ttl_secs > 0);

    let (sync_mismatch_bytes, _) = lan_rt.handle_rpc(
        SocketPlane::Worker,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_WORKER_SYNC,
            serde_json::to_vec(&ProximityWorkerSyncReq {
                session_id: "wrong-session-id".to_owned(),
                ..worker_req
            })?,
        ),
    )?;
    let sync_mismatch: ProximityWorkerSyncResp = serde_json::from_slice(&sync_mismatch_bytes)?;
    assert!(!sync_mismatch.accepted);
    assert!(sync_mismatch.should_stop);

    // Disable clears active session and badge.
    let (disabled_bytes, _) = lan_rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(
            rpc_kind::CMD_PROXIMITY_DISABLE,
            serde_json::to_vec(&ProximityDisableReq {
                reason: Some("test_done".to_owned()),
            })?,
        ),
    )?;
    let disabled: ProximityStatusDto = serde_json::from_slice(&disabled_bytes)?;
    assert!(!disabled.active);
    assert_eq!(disabled.posture, ProximityPosture::Disabled);
    assert!(disabled.badge.is_none());

    // After disable, worker sync reports should_stop = true.
    let (sync_after_bytes, _) = lan_rt.handle_rpc(
        SocketPlane::Worker,
        &rpc_env(rpc_kind::CMD_PROXIMITY_WORKER_SYNC, worker_body),
    )?;
    let sync_after: ProximityWorkerSyncResp = serde_json::from_slice(&sync_after_bytes)?;
    assert!(!sync_after.accepted);
    assert!(sync_after.should_stop);

    drop(lan_rt);

    // Audit DB stays frozen v1 (7 tables, 14 triggers) and contains ProximityDtn rollup events.
    let audit = AuditStore::open(&lan_state.join("srx-audit.db"), BreakerConfig::default())?;
    assert_eq!(audit.table_count()?, 7);
    assert_eq!(audit.trigger_count()?, 14);
    let events = audit.recent_events(20, Some(AuditCategory::ProximityDtn))?;
    assert!(
        events.len() >= 4,
        "expected >= 4 ProximityDtn events, got {}",
        events.len()
    );

    let _ = fs::remove_dir_all(&lan_state);
    let _ = fs::remove_dir_all(&lan_work);
    Ok(())
}

#[test]
fn proximity_supervisor_builds_network_denied_jail_and_supervises_child_lifecycle()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::EgressTier;
    use srxd::{ProximitySupervisor, build_proximity_jail_plan};
    use std::time::Instant;

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = PathBuf::from(format!(
        "/tmp/srxd-psup-{}-{}",
        std::process::id(),
        nanos % 1_000_000
    ));
    fs::create_dir_all(&dir)?;
    let sock = dir.join("worker.sock");
    let fake_bin = dir.join("srx-proximity");

    let plan = build_proximity_jail_plan(&fake_bin, &dir, &sock, "sess-jail-1", 600, "mock");
    assert!(plan.deny_network);
    assert!(plan.clean_env.is_empty());
    assert!(plan.allow_loopback_port.is_none());
    assert!(!plan.allow_loopback_bind);
    assert!(!plan.allow_network_bind);
    assert!(!plan.allow_network_inbound);
    assert!(!plan.allow_udp);
    assert!(!plan.allow_metal);
    assert_eq!(
        plan.allow_unix_socket_dir.as_deref(),
        Some(dir.to_string_lossy().as_ref())
    );
    assert!(plan.command.iter().any(|a| a == "--worker-sock"));
    assert!(plan.command.iter().any(|a| a == "sess-jail-1"));

    if let Some(bin_raw) = std::env::var_os("SRX_PROXIMITY_BIN") {
        let bin_path = PathBuf::from(bin_raw);
        let mut sup = ProximitySupervisor::new();
        let now_mono = Instant::now();
        let now_wall = i64::try_from(nanos)?;
        let status = sup.enable(EgressTier::LanVpnMesh, 60, now_mono, now_wall, None)?;
        assert!(status.active);
        let pid = sup.spawn_supervised_worker(&bin_path, &dir, &sock, "mock")?;
        assert!(pid > 0);
        assert_eq!(sup.active_worker_pid(), Some(pid));

        let stopped = sup.on_egress_tier_change(EgressTier::AirgapLocal, now_wall + 1_000, None);
        assert!(stopped);
        assert_eq!(sup.active_worker_pid(), None);
    }

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn proximity_supervisor_hardening_ttl_paths_queue_caps_sync_and_audit()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::EgressTier;
    use srxd::ProximitySupervisor;
    use std::time::Instant;

    let dir = temp_dir("sup-hard")?;
    let audit = AuditStore::open(&dir.join("srx-audit.db"), BreakerConfig::default())?;
    let mut sup = ProximitySupervisor::new();
    let start = Instant::now();
    let wall0 = 1_000_000_000_000i64;

    // Non-positive wall-clock timestamp rejected on enable.
    assert!(
        sup.enable(EgressTier::LanVpnMesh, 60, start, 0, Some(&audit))
            .is_err()
    );
    assert!(
        sup.enable(EgressTier::LanVpnMesh, 60, start, -10, Some(&audit))
            .is_err()
    );

    let st = sup.enable(EgressTier::LanVpnMesh, 60, start, wall0, Some(&audit))?;
    assert!(st.active);
    let sid = st
        .session_id
        .ok_or_else(|| "missing session_id".to_owned())?;

    // status and poll_ttl fail closed when wall clock is non-positive.
    assert!(!sup.status(start, 0).active);
    assert!(!sup.status(start, -1).active);

    // spawn_supervised_worker rejects bad adapter, traversal paths, and symlink state_dir.
    let sock = dir.join("worker.sock");
    let fake_bin = dir.join("srx-proximity");
    assert!(
        sup.spawn_supervised_worker(&fake_bin, &dir, &sock, "--self-test")
            .is_err()
    );
    let trav_dir = dir.join("sub").join("..");
    assert!(
        sup.spawn_supervised_worker(&fake_bin, &trav_dir, &sock, "mock")
            .is_err()
    );
    let trav_sock = dir.join("sub").join("..").join("worker.sock");
    assert!(
        sup.spawn_supervised_worker(&fake_bin, &dir, &trav_sock, "mock")
            .is_err()
    );
    #[cfg(unix)]
    {
        let sym_dir = dir.join("sym-state");
        std::os::unix::fs::symlink(&dir, &sym_dir)?;
        assert!(
            sup.spawn_supervised_worker(&fake_bin, &sym_dir, &sock, "mock")
                .is_err()
        );
    }

    // record_worker_sync rejects malformed session_id and non-positive wall timestamp.
    let bad_sync = sup.record_worker_sync(
        EgressTier::LanVpnMesh,
        &ProximityWorkerSyncReq {
            session_id: "bad;id".to_owned(),
            frames_sent: 1,
            frames_received: 1,
            bytes_synced: 10,
            leaves_verified: 1,
            peer_errors: 0,
        },
        start,
        wall0,
        Some(&audit),
    );
    assert!(!bad_sync.accepted && bad_sync.should_stop);

    let zero_wall_sync = sup.record_worker_sync(
        EgressTier::LanVpnMesh,
        &ProximityWorkerSyncReq {
            session_id: sid,
            frames_sent: 1,
            frames_received: 1,
            bytes_synced: 10,
            leaves_verified: 1,
            peer_errors: 0,
        },
        start,
        0,
        Some(&audit),
    );
    assert!(!zero_wall_sync.accepted && zero_wall_sync.should_stop);

    // Enqueue enforces cumulative byte cap (64 x 256 KiB = 16 MiB ok, 65th fails).
    let mut sup2 = ProximitySupervisor::new();
    let _ = sup2.enable(EgressTier::LanVpnMesh, 60, start, wall0, Some(&audit))?;
    for _ in 0..64 {
        let _ = sup2.enqueue(
            EgressTier::LanVpnMesh,
            &ProximityEnqueueReq {
                byte_len: PROXIMITY_HARD_PAYLOAD_BYTES,
                confirm_large: true,
                change_id: None,
            },
            start,
            wall0,
            None,
        )?;
    }
    assert!(
        sup2.enqueue(
            EgressTier::LanVpnMesh,
            &ProximityEnqueueReq {
                byte_len: 1,
                confirm_large: false,
                change_id: None,
            },
            start,
            wall0,
            None,
        )
        .is_err()
    );

    // Disable sanitizes reason before writing JCS audit event.
    let _ = sup2.disable(wall0 + 5, "bad\u{202E}\nreason;rm", Some(&audit));
    let events = audit.recent_events(20, Some(AuditCategory::ProximityDtn))?;
    assert!(!events.is_empty());
    for ev in &events {
        assert!(!ev.payload_jcs.contains('\u{202E}'));
        assert!(!ev.payload_jcs.contains(';'));
        assert!(!ev.payload_jcs.contains('\n'));
    }
    assert!(
        events
            .iter()
            .any(|ev| ev.payload_jcs.contains("\"event\":\"badreasonrm\"")),
        "expected sanitized disable event in audit log"
    );

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

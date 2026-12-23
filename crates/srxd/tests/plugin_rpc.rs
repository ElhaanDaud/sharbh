#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srxd` plugin RPC (`0x0F01..=0x0F08`), `--safe-mode`,
//! `Cedar` approval invariants (`TvKiosk`/Agent blocked), and CRL cancel tokens.

use srx_proto::{
    PluginActionReq, PluginActionResp, PluginApproveReq, PluginExplainResp, PluginInstallReq,
    PluginLifecycleState, PluginListResp, PluginRevocationTargetKind, PluginRevokeReq,
    ProtoVersion, RpcEnvelope, SocketPlane, SurfaceKind, TrustRank, rpc_kind,
};
use srxd::{DaemonConfig, DaemonRuntime};
use std::path::PathBuf;
use uuid::Uuid;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srxd-plugin-{tag}-{}", Uuid::now_v7()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn make_env<T: serde::Serialize>(kind: u16, body: &T) -> Result<RpcEnvelope, serde_json::Error> {
    Ok(RpcEnvelope {
        proto_version: ProtoVersion { major: 1, minor: 0 },
        kind,
        ext_bytes: Vec::new(),
        body_bytes: serde_json::to_vec(body)?,
    })
}

#[test]
fn plugin_rpc_lifecycle_safe_mode_cedar_and_cancel_token() -> Result<(), Box<dyn std::error::Error>>
{
    let state_dir = temp_dir("state");
    let workspace = temp_dir("ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    let digest = format!("blake3:{}", "ab".repeat(32));

    // Worker plane is rejected on mutating plugin RPCs.
    let install_req = PluginInstallReq {
        plugin_id: "acme/lint".to_owned(),
        bundle_cas_digest: digest.clone(),
        manifest_jcs_sha256: format!("sha256:{}", "cd".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-lint".to_owned(),
        tap_id: None,
        activate: true,
    };
    let install_env = make_env(rpc_kind::PLUGIN_INSTALL, &install_req)?;
    assert!(rt.handle_rpc(SocketPlane::Worker, &install_env).is_err());

    // Client installs and activates plugin.
    let (resp_bytes, _) = rt.handle_rpc(SocketPlane::Client, &install_env)?;
    let resp: PluginActionResp = serde_json::from_slice(&resp_bytes)?;
    assert_eq!(resp.state, PluginLifecycleState::Active);
    assert!(!rt.is_plugin_cancelled("acme/lint"));

    // List reports active plugin with UnboundLocal CRL state.
    let list_env = RpcEnvelope {
        proto_version: ProtoVersion { major: 1, minor: 0 },
        kind: rpc_kind::PLUGIN_LIST,
        ext_bytes: Vec::new(),
        body_bytes: Vec::new(),
    };
    let (list_bytes, _) = rt.handle_rpc(SocketPlane::Client, &list_env)?;
    let list: PluginListResp = serde_json::from_slice(&list_bytes)?;
    assert!(!list.safe_mode);
    assert_eq!(list.plugins.len(), 1);
    assert_eq!(list.plugins[0].plugin_id, "acme/lint");

    // Approve denies Agent and Peer(TvKiosk), permits Human on Cli.
    let agent_approve = PluginApproveReq {
        repo_root_hash_hex: "11".repeat(32),
        plugin_id: "acme/lint".to_owned(),
        bundle_cas_digest: digest.clone(),
        capability_set_sha256: format!("sha256:{}", "22".repeat(32)),
        signer_key_pin: None,
        approval_surface: SurfaceKind::Cli,
        approved_by: "agent-1".to_owned(),
        principal_kind: "Agent".to_owned(),
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_APPROVE, &agent_approve)?
        )
        .is_err()
    );
    let tv_approve = PluginApproveReq {
        principal_kind: "Peer".to_owned(),
        approved_by: "kiosk-1".to_owned(),
        approval_surface: SurfaceKind::TvKiosk,
        ..agent_approve.clone()
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_APPROVE, &tv_approve)?
        )
        .is_err()
    );
    let human_approve = PluginApproveReq {
        principal_kind: "User".to_owned(),
        approved_by: "sarvex".to_owned(),
        approval_surface: SurfaceKind::Cli,
        ..agent_approve
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_APPROVE, &human_approve)?
        )
        .is_ok()
    );

    // Explain returns Cedar decision and policy IDs.
    let (exp_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(
            rpc_kind::PLUGIN_EXPLAIN,
            &PluginActionReq {
                plugin_id: "acme/lint".to_owned(),
            },
        )?,
    )?;
    let explain: PluginExplainResp = serde_json::from_slice(&exp_bytes)?;
    assert_eq!(explain.plugin.plugin_id, "acme/lint");

    // Disable -> Enable -> Revoke (cancel token fires!) -> Remove.
    let act = PluginActionReq {
        plugin_id: "acme/lint".to_owned(),
    };
    let (dis_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_DISABLE, &act)?,
    )?;
    assert_eq!(
        serde_json::from_slice::<PluginActionResp>(&dis_bytes)?.state,
        PluginLifecycleState::Disabled
    );
    let (en_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_ENABLE, &act)?,
    )?;
    assert_eq!(
        serde_json::from_slice::<PluginActionResp>(&en_bytes)?.state,
        PluginLifecycleState::Active
    );
    assert!(!rt.is_plugin_cancelled("acme/lint"));

    let (rev_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(
            rpc_kind::PLUGIN_REVOKE,
            &PluginRevokeReq {
                target_kind: PluginRevocationTargetKind::PluginId,
                target_value: "acme/lint".to_owned(),
                epoch: 1,
                reason: "emergency-test".to_owned(),
                tap_id: "local".to_owned(),
                expires_ns: None,
            },
        )?,
    )?;
    let rev: PluginActionResp = serde_json::from_slice(&rev_bytes)?;
    assert_eq!(rev.state, PluginLifecycleState::Revoked);
    assert_eq!(rev.revoked_count, 1);
    assert!(rt.is_plugin_cancelled("acme/lint"));

    let (rm_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_REMOVE, &act)?,
    )?;
    assert_eq!(
        serde_json::from_slice::<PluginActionResp>(&rm_bytes)?.state,
        PluginLifecycleState::Purged
    );

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);

    // Safe mode refuses plugin activation and enable.
    let safe_state = temp_dir("safe-state");
    let safe_ws = temp_dir("safe-ws");
    let mut cfg = DaemonConfig::zero_config(safe_state.clone(), safe_ws.clone());
    cfg.safe_mode = true;
    let safe_rt = DaemonRuntime::open(cfg)?;
    assert!(safe_rt.status()?.safe_mode);
    assert!(
        safe_rt
            .handle_rpc(SocketPlane::Client, &install_env)
            .is_err()
    );
    let dormant_install = PluginInstallReq {
        activate: false,
        ..install_req
    };
    assert!(
        safe_rt
            .handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_INSTALL, &dormant_install)?
            )
            .is_ok()
    );
    assert!(
        safe_rt
            .handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_ENABLE, &act)?
            )
            .is_err()
    );

    drop(safe_rt);
    let _ = std::fs::remove_dir_all(&safe_state);
    let _ = std::fs::remove_dir_all(&safe_ws);
    Ok(())
}

#[test]
fn plugin_rpc_rejects_malformed_ids_scopes_digests_and_bidi()
-> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("bad-input-state");
    let workspace = temp_dir("bad-input-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    let valid_digest = format!("blake3:{}", "ab".repeat(32));
    let base_install = PluginInstallReq {
        plugin_id: "acme/lint".to_owned(),
        bundle_cas_digest: valid_digest,
        manifest_jcs_sha256: format!("sha256:{}", "cd".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-lint".to_owned(),
        tap_id: None,
        activate: false,
    };

    for bad_id in [
        "../evil",
        "Acme/lint",
        "acme/a..b",
        "acme/bad\u{202E}id",
        "noslash",
    ] {
        let mut req = base_install.clone();
        req.plugin_id = bad_id.to_owned();
        assert!(
            rt.handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_INSTALL, &req)?
            )
            .is_err(),
            "expected bad plugin_id {bad_id:?} to fail"
        );
    }

    let mut bad_digest = base_install.clone();
    bad_digest.bundle_cas_digest = "md5:deadbeef".to_owned();
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_INSTALL, &bad_digest)?
        )
        .is_err()
    );

    let mut bad_scope = base_install;
    bad_scope.scope = "UntrustedRoot".to_owned();
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_INSTALL, &bad_scope)?
        )
        .is_err()
    );

    let bad_revoke = PluginRevokeReq {
        target_kind: PluginRevocationTargetKind::PluginId,
        target_value: "acme/lint".to_owned(),
        epoch: 1,
        reason: "spoof\u{202E}reason".to_owned(),
        tap_id: "local".to_owned(),
        expires_ns: None,
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_REVOKE, &bad_revoke)?
        )
        .is_err()
    );

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn plugin_rpc_ui_slot_patch_list_and_five_fault_quarantine_eviction()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        PluginFaultPushReq, PluginFaultPushResp, PluginUiSlotListResp, PluginUiSlotPatchReq,
        UiSlotNode, UiSlotTree,
    };

    let state_dir = temp_dir("slot-fault-state");
    let workspace = temp_dir("slot-fault-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    let digest = format!("blake3:{}", "ef".repeat(32));

    let install_req = PluginInstallReq {
        plugin_id: "acme/slot-demo".to_owned(),
        bundle_cas_digest: digest.clone(),
        manifest_jcs_sha256: format!("sha256:{}", "cd".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-slot-demo".to_owned(),
        tap_id: None,
        activate: true,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_INSTALL, &install_req)?,
    )?;

    let slot = UiSlotTree {
        schema_version: 1,
        plugin_id: "acme/slot-demo".to_owned(),
        slot_id: "status".to_owned(),
        title: "Slot Demo".to_owned(),
        nodes: vec![UiSlotNode::Text("Healthy".to_owned())],
    };

    // Mismatched plugin_id and BiDi title must fail closed.
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(
                rpc_kind::PLUGIN_UI_SLOT_PATCH,
                &PluginUiSlotPatchReq {
                    plugin_id: "acme/other".to_owned(),
                    slot: slot.clone(),
                },
            )?
        )
        .is_err()
    );
    let mut bidi_slot = slot.clone();
    bidi_slot.title = "bad\u{202E}title".to_owned();
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(
                rpc_kind::PLUGIN_UI_SLOT_PATCH,
                &PluginUiSlotPatchReq {
                    plugin_id: "acme/slot-demo".to_owned(),
                    slot: bidi_slot,
                },
            )?
        )
        .is_err()
    );

    // Valid slot publishes and is visible via PLUGIN_UI_SLOT_LIST (0x0F0B).
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(
            rpc_kind::PLUGIN_UI_SLOT_PATCH,
            &PluginUiSlotPatchReq {
                plugin_id: "acme/slot-demo".to_owned(),
                slot,
            },
        )?,
    )?;
    let (list_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &RpcEnvelope {
            proto_version: ProtoVersion { major: 1, minor: 0 },
            kind: rpc_kind::PLUGIN_UI_SLOT_LIST,
            ext_bytes: Vec::new(),
            body_bytes: Vec::new(),
        },
    )?;
    let listed: PluginUiSlotListResp = serde_json::from_slice(&list_bytes)?;
    assert!(!listed.safe_mode);
    assert_eq!(listed.slots.len(), 1);
    assert_eq!(listed.slots[0].plugin_id, "acme/slot-demo");

    // 5 faults via PLUGIN_STATE_PUSH (0x0F09) quarantine, cancel, and evict UI slots.
    let fault = PluginFaultPushReq {
        plugin_id: "acme/slot-demo".to_owned(),
        bundle_cas_digest: digest,
        reason: "oom".to_owned(),
    };
    for idx in 1..=4 {
        let (b, _) = rt.handle_rpc(
            SocketPlane::Worker,
            &make_env(rpc_kind::PLUGIN_STATE_PUSH, &fault)?,
        )?;
        let resp: PluginFaultPushResp = serde_json::from_slice(&b)?;
        assert_eq!(resp.crash_count, idx);
        assert!(!resp.quarantined);
    }
    let (b5, _) = rt.handle_rpc(
        SocketPlane::Worker,
        &make_env(rpc_kind::PLUGIN_STATE_PUSH, &fault)?,
    )?;
    let r5: PluginFaultPushResp = serde_json::from_slice(&b5)?;
    assert_eq!(r5.crash_count, 5);
    assert!(r5.quarantined);
    assert_eq!(r5.state, PluginLifecycleState::Quarantined);
    assert!(rt.is_plugin_cancelled("acme/slot-demo"));

    let (after_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &RpcEnvelope {
            proto_version: ProtoVersion { major: 1, minor: 0 },
            kind: rpc_kind::PLUGIN_UI_SLOT_LIST,
            ext_bytes: Vec::new(),
            body_bytes: Vec::new(),
        },
    )?;
    let after: PluginUiSlotListResp = serde_json::from_slice(&after_bytes)?;
    assert!(
        after.slots.is_empty(),
        "quarantined plugin slots must be evicted"
    );

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

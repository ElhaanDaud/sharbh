use srx_policy::{PolicyContext, PolicyRequest, PolicyVerdict};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, ClientHello, EgressTier, HandshakeAuth, RpcEnvelope,
    SandboxTier, SessionId, SocketPlane, SurfaceKind, TrustRank,
};
use srxd::{
    CMD_CONFIG_SHOW, CMD_DOCTOR, CMD_HOOK_STATUS, CMD_PING, CMD_POLICY_EVAL, CMD_SHUTDOWN,
    DAEMON_PROTO_VERSION, DaemonConfig, DaemonRuntime, HookStatusUpdate,
};
use std::time::Instant;

fn temp_dir(label: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "srxd-test-{label}-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ))
}

#[test]
fn daemon_cold_start_and_zero_config_rpc_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("state");
    let workspace = temp_dir("ws");
    std::fs::create_dir_all(&workspace)?;

    let t0 = Instant::now();
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    let cold_ms = t0.elapsed().as_millis();
    #[cfg(windows)]
    const MAX_COLD_START_MS: u128 = 2_000;
    #[cfg(not(windows))]
    const MAX_COLD_START_MS: u128 = 500;
    assert!(
        cold_ms < MAX_COLD_START_MS,
        "cold start took {cold_ms} ms (budget {MAX_COLD_START_MS} ms)"
    );

    let hello = ClientHello {
        min_ver: DAEMON_PROTO_VERSION,
        max_ver: DAEMON_PROTO_VERSION,
        plane: SocketPlane::Client,
        client_nonce: [1u8; 32],
        client_caps: 1,
        auth: HandshakeAuth::OsPeerCredOnly,
    };
    let (_sh, _ready) = DaemonRuntime::handshake(&hello)?;

    let ping_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: CMD_PING,
        body_bytes: Vec::new(),
        ext_bytes: Vec::new(),
    };
    let (ping_bytes, stop) = rt.handle_rpc(SocketPlane::Client, &ping_env)?;
    assert!(!stop);
    let ping_json: serde_json::Value = serde_json::from_slice(&ping_bytes)?;
    assert_eq!(ping_json["autonomy_mode"], 1);

    let doc_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: CMD_DOCTOR,
        body_bytes: Vec::new(),
        ext_bytes: Vec::new(),
    };
    let (doc_bytes, _) = rt.handle_rpc(SocketPlane::Client, &doc_env)?;
    let doc_json: serde_json::Value = serde_json::from_slice(&doc_bytes)?;
    assert_eq!(doc_json["cedar_schema_valid"], true);

    let cfg_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: CMD_CONFIG_SHOW,
        body_bytes: Vec::new(),
        ext_bytes: Vec::new(),
    };
    let (cfg_bytes, _) = rt.handle_rpc(SocketPlane::Client, &cfg_env)?;
    let cfg_json: serde_json::Value = serde_json::from_slice(&cfg_bytes)?;
    assert_eq!(cfg_json["egress"], 0);

    let policy_req = PolicyRequest {
        principal_type: "Agent".to_owned(),
        principal_id: "a1".to_owned(),
        action: "ForcePush".to_owned(),
        resource_type: "Repo".to_owned(),
        resource_id: "r1".to_owned(),
        context: PolicyContext {
            session_id: SessionId([1u8; 16]),
            agent_mode: AgentMode::Build,
            autonomy_mode: AutonomyMode::PairXp,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier: EgressTier::AirgapLocal,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            target_is_pinned_llm_provider: false,
            source_trust_rank: TrustRank::ToolOutput,
            action_risk: ActionRisk::DestructiveOrPrivilege,
            human_approved: false,
            hardware_biometric_verified: false,
            voice_confirmed: false,
            has_verified_tier3_override: false,
            pinned_allowlist_match: false,
            room_shared: false,
            scrubbed_clean: true,
            surface_kind: SurfaceKind::Cli,
            peer_role: "Operator".to_owned(),
            peer_verified: true,
            peer_revoked: false,
            target_url_scheme: None,
            target_url_host: None,
            target_url_path: None,
            expected_source_digest: None,
            declassification: None,
        },
    };
    let eval_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: CMD_POLICY_EVAL,
        body_bytes: serde_json::to_vec(&policy_req)?,
        ext_bytes: Vec::new(),
    };
    let (eval_bytes, _) = rt.handle_rpc(SocketPlane::Client, &eval_env)?;
    let eval_dec: srx_policy::PolicyDecision = serde_json::from_slice(&eval_bytes)?;
    assert!(matches!(eval_dec.verdict, PolicyVerdict::Forbid { .. }));
    assert!(rt.verify_audit_chain()? >= 1);

    let hook_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: CMD_HOOK_STATUS,
        body_bytes: serde_json::to_vec(&HookStatusUpdate {
            session_id: SessionId([2u8; 16]),
            state: "running".to_owned(),
            recorded_ns: 123,
        })?,
        ext_bytes: Vec::new(),
    };
    let _ = rt.handle_rpc(SocketPlane::Client, &hook_env)?;

    let shutdown_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: CMD_SHUTDOWN,
        body_bytes: Vec::new(),
        ext_bytes: Vec::new(),
    };
    assert!(rt.handle_rpc(SocketPlane::Client, &shutdown_env).is_err());
    let (_, should_stop) = rt.handle_rpc(SocketPlane::Admin, &shutdown_env)?;
    assert!(should_stop);

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn handshake_nonce_version_range_symlink_state_dir_and_hook_validation()
-> Result<(), Box<dyn std::error::Error>> {
    let hello = ClientHello {
        min_ver: DAEMON_PROTO_VERSION,
        max_ver: DAEMON_PROTO_VERSION,
        plane: SocketPlane::Client,
        client_nonce: [1u8; 32],
        client_caps: 1,
        auth: HandshakeAuth::OsPeerCredOnly,
    };
    let (sh1, _) = DaemonRuntime::handshake(&hello)?;
    let (sh2, _) = DaemonRuntime::handshake(&hello)?;
    assert_ne!(sh1.daemon_nonce, [0u8; 32]);
    assert_ne!(sh1.daemon_nonce, sh2.daemon_nonce);

    let mut caps_probe = hello.clone();
    caps_probe.client_caps = srx_proto::CapFlags::EXT_TLV_V1.bits()
        | srx_proto::CapFlags::MORPH_FIDELITY_V1.bits()
        | (1u64 << 63)
        | (1u64 << 24);
    let (sh_caps, _) = DaemonRuntime::handshake(&caps_probe)?;
    assert_eq!(
        sh_caps.session_caps,
        srx_proto::CapFlags::EXT_TLV_V1.bits() | srx_proto::CapFlags::MORPH_FIDELITY_V1.bits()
    );

    let mut inverted = hello.clone();
    inverted.min_ver = srx_proto::ProtoVersion { major: 1, minor: 2 };
    inverted.max_ver = srx_proto::ProtoVersion { major: 1, minor: 0 };
    assert!(DaemonRuntime::handshake(&inverted).is_err());

    let mut too_high = hello;
    too_high.min_ver = srx_proto::ProtoVersion { major: 1, minor: 5 };
    too_high.max_ver = srx_proto::ProtoVersion { major: 1, minor: 5 };
    assert!(DaemonRuntime::handshake(&too_high).is_err());

    let state_dir = temp_dir("hook-state");
    let workspace = temp_dir("hook-ws");
    std::fs::create_dir_all(&workspace)?;
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    let bad_hook = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: CMD_HOOK_STATUS,
        body_bytes: serde_json::to_vec(&HookStatusUpdate {
            session_id: SessionId([9u8; 16]),
            state: "running\nforged".to_owned(),
            recorded_ns: 1,
        })?,
        ext_bytes: Vec::new(),
    };
    assert!(rt.handle_rpc(SocketPlane::Client, &bad_hook).is_err());
    drop(rt);

    #[cfg(unix)]
    {
        let link_dir = temp_dir("state-link");
        let _ = std::fs::remove_file(&link_dir);
        std::os::unix::fs::symlink(&state_dir, &link_dir)?;
        assert!(
            DaemonRuntime::open(DaemonConfig::zero_config(
                link_dir.clone(),
                workspace.clone(),
            ))
            .is_err()
        );
        let _ = std::fs::remove_file(&link_dir);
    }

    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

struct StubMdmLoader(String);

impl srx_kernel::MdmPolicyLoader for StubMdmLoader {
    fn load_org_policy(&self) -> Result<Option<String>, srx_kernel::KernelError> {
        Ok(Some(self.0.clone()))
    }
}

#[test]
fn daemon_status_surfaces_policy_mdm_and_advisory_digests() -> Result<(), Box<dyn std::error::Error>>
{
    let state_dir = temp_dir("digests-state");
    let workspace = temp_dir("digests-ws");
    std::fs::create_dir_all(&workspace)?;

    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    let initial = rt.status()?;
    assert_eq!(initial.policy_bundle_version, env!("CARGO_PKG_VERSION"));
    assert_eq!(initial.policy_bundle_sha256.len(), 64);
    assert_eq!(initial.org_mdm_sha256, None);
    assert_eq!(initial.advisory_db_sha256, None);

    // Placing a regular srx-advisory.db updates DaemonStatus live without restart.
    let adv_path = state_dir.join("srx-advisory.db");
    let adv_bytes = b"srx-advisory-fixture-v1";
    std::fs::write(&adv_path, adv_bytes)?;
    let with_adv = rt.status()?;
    assert_eq!(
        with_adv.advisory_db_sha256,
        Some(srx_policy::sha256_hex_lower(adv_bytes))
    );

    // Replacing srx-advisory.db with a symlink fails closed.
    #[cfg(unix)]
    {
        let target = workspace.join("real-adv.db");
        std::fs::write(&target, b"real")?;
        std::fs::remove_file(&adv_path)?;
        std::os::unix::fs::symlink(&target, &adv_path)?;
        assert!(rt.status().is_err());
        std::fs::remove_file(&adv_path)?;
    }
    drop(rt);

    // Explicit OrgMdm tightens axes and reports exact org_mdm_sha256.
    let mdm_json = r#"{"autonomy":"Manual","sandbox":"Tier1MicroVm","egress":"AirgapLocal"}"#;
    let mdm_state = temp_dir("mdm-state");
    let mdm_rt = DaemonRuntime::open_with_mdm(
        DaemonConfig::zero_config(mdm_state.clone(), workspace.clone()),
        &StubMdmLoader(mdm_json.to_owned()),
    )?;
    let mdm_status = mdm_rt.status()?;
    assert_eq!(mdm_status.autonomy_mode, AutonomyMode::Manual);
    assert_eq!(mdm_status.sandbox_tier, SandboxTier::Tier1MicroVm);
    assert_eq!(mdm_status.egress_tier, EgressTier::AirgapLocal);
    assert_eq!(
        mdm_status.org_mdm_sha256,
        Some(srx_policy::sha256_hex_lower(mdm_json.as_bytes()))
    );
    drop(mdm_rt);

    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&mdm_state);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn daemon_audit_export_and_diag_bundle_enforce_plane_redaction_and_allowlist()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_kernel::{AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, OutboxSeq};
    use srx_store::AuditStore;
    use srxd::{AuditExportReq, AuditExportResp, CMD_AUDIT_EXPORT, CMD_DIAG_BUNDLE, DiagBundleDto};

    const CANARY_OPENAI: &str = "sk-live-canary-999999999999999999999999";
    const CANARY_PATH: &str = "/Users/alice/secret-repo/payroll.rs";
    const CANARY_PROMPT: &str = "CONFIDENTIAL_PROMPT_CANARY_42";

    let state_dir = temp_dir("ipc-audit-state");
    let workspace = temp_dir("ipc-audit-ws");
    std::fs::create_dir_all(&state_dir)?;
    std::fs::create_dir_all(&workspace)?;

    {
        let store = AuditStore::open(&state_dir.join("srx-audit.db"), BreakerConfig::default())?;
        store.append_idempotent(&AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: uuid::Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: "agent".to_owned(),
            payload_jcs: format!(
                r#"{{"note":"{CANARY_PROMPT}","path":"{CANARY_PATH}","token":"{CANARY_OPENAI}"}}"#
            ),
            created_ns: 1_000,
        })?;
    }

    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;

    let export_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: CMD_AUDIT_EXPORT,
        body_bytes: serde_json::to_vec(&AuditExportReq {
            tables: Vec::new(),
            since_seq: 1,
            until_seq: None,
            change_id_hex: None,
            max_rows: 100,
        })?,
        ext_bytes: Vec::new(),
    };
    let diag_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: CMD_DIAG_BUNDLE,
        body_bytes: Vec::new(),
        ext_bytes: Vec::new(),
    };

    // Worker plane must be rejected for both RPCs.
    assert!(matches!(
        rt.handle_rpc(SocketPlane::Worker, &export_env),
        Err(srxd::DaemonError::UnauthorizedPlane(CMD_AUDIT_EXPORT))
    ));
    assert!(matches!(
        rt.handle_rpc(SocketPlane::Worker, &diag_env),
        Err(srxd::DaemonError::UnauthorizedPlane(CMD_DIAG_BUNDLE))
    ));

    // Client plane export succeeds, verifies all 7 chains, and scrubs secrets.
    let (export_bytes, stop) = rt.handle_rpc(SocketPlane::Client, &export_env)?;
    assert!(!stop);
    let export_text = String::from_utf8_lossy(&export_bytes);
    assert!(!export_text.contains(CANARY_OPENAI));
    let resp: AuditExportResp = serde_json::from_slice(&export_bytes)?;
    assert_eq!(resp.tables.len(), 7);
    assert_eq!(resp.rows.len(), 1);

    // Client plane diag bundle enforces strict allowlist (zero secret/path/prompt leaks).
    let (diag_bytes, stop) = rt.handle_rpc(SocketPlane::Client, &diag_env)?;
    assert!(!stop);
    let diag_text = String::from_utf8_lossy(&diag_bytes);
    for canary in [CANARY_OPENAI, CANARY_PATH, CANARY_PROMPT] {
        assert!(!diag_text.contains(canary), "diag bundle leaked {canary}");
    }
    let diag: DiagBundleDto = serde_json::from_slice(&diag_bytes)?;
    assert_eq!(diag.schema_version, 1);
    assert!(diag.audit_db_present);
    assert!(diag.audit_chain_ok);
    assert_eq!(diag.policy_bundle_sha256.len(), 64);

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn ui_pressure_publish_assigns_monotonic_seq_and_caches_last()
-> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("ui-press-state");
    let workspace = temp_dir("ui-press-ws");
    std::fs::create_dir_all(&workspace)?;
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;

    let (empty_last, mut rx) = rt.subscribe_ui_pressure();
    assert!(empty_last.is_none());

    rt.publish_ui_pressure(srx_proto::UiPressurePush {
        seq: 0,
        pressure: srx_proto::PressureLevel::Elevated,
        psi_some_avg10_bps: 750,
        available_bytes: 2 * 1024 * 1024 * 1024,
        llm_active: true,
    });
    let ev1 = rx.try_recv()?;
    assert_eq!(ev1.seq, 1);
    assert!(ev1.llm_active);
    assert_eq!(ev1.psi_some_avg10_bps, 750);

    rt.publish_ui_pressure(srx_proto::UiPressurePush {
        seq: 0,
        pressure: srx_proto::PressureLevel::Nominal,
        psi_some_avg10_bps: 10,
        available_bytes: 10 * 1024 * 1024 * 1024,
        llm_active: false,
    });
    let ev2 = rx.try_recv()?;
    assert_eq!(ev2.seq, 2);
    let (cached, _rx2) = rt.subscribe_ui_pressure();
    assert_eq!(cached, Some(ev2));

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

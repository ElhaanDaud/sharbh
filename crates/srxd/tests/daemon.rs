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
    assert!(cold_ms < 500, "cold start took {cold_ms} ms");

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

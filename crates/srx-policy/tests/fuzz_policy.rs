//! Deterministic seed-corpus and property-based fuzzing for `srx-policy` (`t-v10-fuzz-miri-suite`).

use proptest::prelude::*;
use srx_policy::*;

fn arb_autonomy() -> impl Strategy<Value = AutonomyMode> {
    prop_oneof![
        Just(AutonomyMode::Manual),
        Just(AutonomyMode::PairXp),
        Just(AutonomyMode::SupervisedWave),
        Just(AutonomyMode::DarkFactory),
    ]
}

fn arb_sandbox() -> impl Strategy<Value = SandboxTier> {
    prop_oneof![
        Just(SandboxTier::Tier1MicroVm),
        Just(SandboxTier::Tier2OsSandbox),
        Just(SandboxTier::Tier3WorktreeOnly),
    ]
}

fn arb_egress() -> impl Strategy<Value = EgressTier> {
    prop_oneof![
        Just(EgressTier::AirgapLocal),
        Just(EgressTier::LanVpnMesh),
        Just(EgressTier::InternetRelay),
    ]
}

fn arb_agent() -> impl Strategy<Value = AgentMode> {
    prop_oneof![Just(AgentMode::Plan), Just(AgentMode::Build)]
}

fn arb_trust() -> impl Strategy<Value = TrustRank> {
    prop_oneof![
        Just(TrustRank::UntrustedExternal),
        Just(TrustRank::RepoUnverified),
        Just(TrustRank::ToolOutput),
        Just(TrustRank::VerifiedArtifact),
        Just(TrustRank::OperatorSigned),
    ]
}

fn arb_risk() -> impl Strategy<Value = ActionRisk> {
    prop_oneof![
        Just(ActionRisk::ReadOnly),
        Just(ActionRisk::LocalReversible),
        Just(ActionRisk::LocalStateWrite),
        Just(ActionRisk::NetworkRead),
        Just(ActionRisk::ExternalMutation),
        Just(ActionRisk::DestructiveOrPrivilege),
    ]
}

fn arb_surface() -> impl Strategy<Value = SurfaceKind> {
    prop_oneof![
        Just(SurfaceKind::Cli),
        Just(SurfaceKind::Tui),
        Just(SurfaceKind::DesktopGui),
        Just(SurfaceKind::Mobile),
    ]
}

fn make_engine() -> CedarPolicyEngine {
    match CedarPolicyEngine::new([0x42u8; 32]) {
        Ok(e) => e,
        Err(err) => panic!("engine init failed: {err}"),
    }
}

fn base_ctx() -> PolicyContext {
    PolicyContext {
        session_id: SessionId([1u8; 16]),
        autonomy_mode: AutonomyMode::PairXp,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: false,
        action_consumes_tainted_input: false,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::OperatorSigned,
        action_risk: ActionRisk::LocalStateWrite,
        human_approved: false,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: true,
        room_shared: false,
        scrubbed_clean: false,
        surface_kind: SurfaceKind::DesktopGui,
        peer_role: "Operator".into(),
        peer_verified: true,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

#[test]
fn corpus_policy_eval_fail_closed_invariants() {
    let engine = make_engine();
    let now_ns = 1_700_000_000_000_000_000i64;

    // 1. Revoked peer never permits (`inv-7-revoked-peer`).
    let mut ctx = base_ctx();
    ctx.peer_revoked = true;
    let req = PolicyRequest {
        principal_type: "Peer".into(),
        principal_id: "peer-alice".into(),
        action: "ReadFile".into(),
        resource_type: "File".into(),
        resource_id: "src/main.rs".into(),
        context: ctx,
    };
    let decision = match engine.evaluate(&req, now_ns) {
        Ok(d) => d,
        Err(e) => panic!("evaluate failed: {e}"),
    };
    assert!(!matches!(decision.verdict, PolicyVerdict::Permit));

    // 2. Protected repository control files are recognized.
    for path in [
        ".srx/config.toml",
        "Cargo.toml",
        "deny.toml",
        ".github/workflows/ci.yml",
    ] {
        assert!(is_protected_path(path), "expected protected path: {path}");
    }

    // 3. Tainted external mutation without declassification never permits.
    let mut tainted_ctx = base_ctx();
    tainted_ctx.tainted_by_untrusted_read = true;
    tainted_ctx.action_consumes_tainted_input = true;
    tainted_ctx.source_trust_rank = TrustRank::UntrustedExternal;
    tainted_ctx.action_risk = ActionRisk::ExternalMutation;
    tainted_ctx.egress_tier = EgressTier::InternetRelay;
    let tainted_req = PolicyRequest {
        principal_type: "Agent".into(),
        principal_id: "alice".into(),
        action: "NetworkRequest".into(),
        resource_type: "File".into(),
        resource_id: "https://example.invalid/hook".into(),
        context: tainted_ctx,
    };
    if let Ok(d) = engine.evaluate(&tainted_req, now_ns) {
        assert!(!matches!(d.verdict, PolicyVerdict::Permit));
    }

    // 4. DarkFactory + Tier3 without verified override never permits.
    let mut df_ctx = base_ctx();
    df_ctx.autonomy_mode = AutonomyMode::DarkFactory;
    df_ctx.sandbox_tier = SandboxTier::Tier3WorktreeOnly;
    df_ctx.has_verified_tier3_override = false;
    let df_req = PolicyRequest {
        principal_type: "Agent".into(),
        principal_id: "alice".into(),
        action: "WriteFile".into(),
        resource_type: "File".into(),
        resource_id: "src/lib.rs".into(),
        context: df_ctx,
    };
    if let Ok(d) = engine.evaluate(&df_req, now_ns) {
        assert!(!matches!(d.verdict, PolicyVerdict::Permit));
    }
}

proptest! {
    #[test]
    fn fuzz_cedar_policy_eval_never_panics_and_revoked_peer_never_permits(
        autonomy in arb_autonomy(),
        sandbox in arb_sandbox(),
        egress in arb_egress(),
        agent in arb_agent(),
        trust in arb_trust(),
        risk in arb_risk(),
        surface in arb_surface(),
        flags in any::<u8>(),
        resource_id in "[a-zA-Z0-9._/-]{0,128}",
    ) {
        let engine = make_engine();
        let peer_revoked = (flags & 0x04) != 0;
        let is_peer = (flags & 0x20) != 0;
        let req = PolicyRequest {
            principal_type: if is_peer { "Peer".into() } else { "Agent".into() },
            principal_id: "fuzz-principal".into(),
            action: if (flags & 0x01) != 0 { "WriteFile".into() } else { "ReadFile".into() },
            resource_type: "File".into(),
            resource_id,
            context: PolicyContext {
                session_id: SessionId([1u8; 16]),
                autonomy_mode: autonomy,
                sandbox_tier: sandbox,
                egress_tier: egress,
                agent_mode: agent,
                tainted_by_untrusted_read: (flags & 0x02) != 0,
                action_consumes_tainted_input: (flags & 0x08) != 0,
                target_is_pinned_llm_provider: (flags & 0x10) != 0,
                source_trust_rank: trust,
                action_risk: risk,
                human_approved: (flags & 0x20) != 0,
                hardware_biometric_verified: (flags & 0x40) != 0,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: (flags & 0x80) != 0,
                room_shared: false,
                scrubbed_clean: false,
                surface_kind: surface,
                peer_role: "Operator".into(),
                peer_verified: true,
                peer_revoked,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: None,
                declassification: None,
            },
        };
        if let Ok(decision) = engine.evaluate(&req, 1_700_000_000_000_000_000)
            && is_peer
            && peer_revoked
        {
            prop_assert!(!matches!(decision.verdict, PolicyVerdict::Permit));
        }
    }

    #[test]
    fn fuzz_inspect_cedar_policies_never_panics(src in ".*") {
        if src.len() <= 2_048 {
            let _ = inspect_cedar_policies(&src);
        }
    }

    #[test]
    fn fuzz_is_protected_path_never_panics(path in ".*") {
        let _ = is_protected_path(&path);
    }

    #[test]
    fn fuzz_secret_matcher_idempotent_and_never_panics(
        prefix in prop_oneof![
            Just("ghp_"),
            Just("sk-ant-"),
            Just("AKIA"),
            Just("-----BEGIN "),
            Just("xoxb-"),
        ],
        body in "[a-zA-Z0-9_-]{4,64}",
        tail in "[a-zA-Z0-9 .,;:_-]{0,64}",
    ) {
        let matcher = LinearSecretMatcher::new();
        let input = format!("note {prefix}{body} {tail}");
        let (first, count1) = matcher.redact(&input);
        prop_assert!(count1 >= 1);
        let (second, count2) = matcher.redact(&first);
        prop_assert_eq!(count2, 0);
        prop_assert_eq!(&second, &first);
        prop_assert_eq!(matcher.scan(first.as_bytes()), ScrubStatus::Clean);
    }
}

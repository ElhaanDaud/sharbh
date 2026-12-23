//! Integration tests for `ADR-0018` (`inv-13d`, `inv-14a`, and `inv-3`/`4`/`8`/`9` proximity wiring).

use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CEDAR_BASELINE_POLICIES_SRC, CedarPolicyEngine,
    EgressTier, PolicyContext, PolicyError, PolicyRequest, PolicyVerdict, ProximityPosture,
    SandboxTier, SessionId, SurfaceKind, TrustRank, inspect_cedar_policies,
};

fn base_ctx(egress_tier: EgressTier) -> PolicyContext {
    PolicyContext {
        session_id: SessionId([9u8; 16]),
        autonomy_mode: AutonomyMode::PairXp,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: false,
        action_consumes_tainted_input: false,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::VerifiedArtifact,
        action_risk: ActionRisk::ExternalMutation,
        human_approved: false,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: false,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::Cli,
        peer_role: "member".to_owned(),
        peer_verified: true,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

fn req(principal_type: &str, ctx: PolicyContext) -> PolicyRequest {
    PolicyRequest {
        principal_type: principal_type.to_owned(),
        principal_id: "actor-prox-1".to_owned(),
        action: "ProximitySync".to_owned(),
        resource_type: "Repo".to_owned(),
        resource_id: "room-ble-1".to_owned(),
        context: ctx,
    }
}

#[test]
fn baseline_policies_include_inv_14a() -> Result<(), PolicyError> {
    let metas = inspect_cedar_policies(CEDAR_BASELINE_POLICIES_SRC)?;
    assert!(
        metas
            .iter()
            .any(|m| m.id == "inv-14a-proximity-requires-session-optin" && m.is_forbid),
        "missing forbid rule inv-14a-proximity-requires-session-optin"
    );
    Ok(())
}

#[test]
fn inv_14a_and_inv_13d_enforce_session_optin_and_airgap_exclusion() -> Result<(), PolicyError> {
    let engine = CedarPolicyEngine::new([0x21u8; 32])?;
    let now_ns = 1_000_000_000_000i64;

    // AirgapLocal forbids ProximitySync even when PairedTeamDtn is set.
    let airgap = engine.evaluate_with_proximity_attrs(
        &req("User", base_ctx(EgressTier::AirgapLocal)),
        ProximityPosture::PairedTeamDtn,
        now_ns,
    )?;
    assert!(matches!(airgap.verdict, PolicyVerdict::Forbid { .. }));

    // Disabled and reserved CarrierRelay are forbidden across non-airgap tiers.
    for tier in [EgressTier::LanVpnMesh, EgressTier::InternetRelay] {
        for posture in [ProximityPosture::Disabled, ProximityPosture::CarrierRelay] {
            let denied = engine.evaluate_with_proximity_attrs(
                &req("User", base_ctx(tier)),
                posture,
                now_ns,
            )?;
            assert!(matches!(denied.verdict, PolicyVerdict::Forbid { .. }));
        }

        let allowed = engine.evaluate_with_proximity_attrs(
            &req("User", base_ctx(tier)),
            ProximityPosture::PairedTeamDtn,
            now_ns,
        )?;
        assert_eq!(allowed.verdict, PolicyVerdict::Permit);
    }
    Ok(())
}

#[test]
fn proximity_sync_wired_into_inv_3_inv_4_inv_8_and_inv_9() -> Result<(), PolicyError> {
    let engine = CedarPolicyEngine::new([0x21u8; 32])?;
    let now_ns = 1_000_000_000_000i64;

    // inv-3: tainted input without receipt is forbidden.
    let mut ctx_tainted = base_ctx(EgressTier::LanVpnMesh);
    ctx_tainted.action_consumes_tainted_input = true;
    let r3 = engine.evaluate_with_proximity_attrs(
        &req("User", ctx_tainted),
        ProximityPosture::PairedTeamDtn,
        now_ns,
    )?;
    assert!(matches!(r3.verdict, PolicyVerdict::Forbid { .. }));

    // inv-4: voice-only confirmation is forbidden.
    let mut ctx_voice = base_ctx(EgressTier::LanVpnMesh);
    ctx_voice.voice_confirmed = true;
    let r4 = engine.evaluate_with_proximity_attrs(
        &req("User", ctx_voice),
        ProximityPosture::PairedTeamDtn,
        now_ns,
    )?;
    assert!(matches!(r4.verdict, PolicyVerdict::Forbid { .. }));

    // inv-8: Peer without biometric verification is forbidden (wormhole impact containment).
    let r8_deny = engine.evaluate_with_proximity_attrs(
        &req("Peer", base_ctx(EgressTier::LanVpnMesh)),
        ProximityPosture::PairedTeamDtn,
        now_ns,
    )?;
    assert!(matches!(r8_deny.verdict, PolicyVerdict::Forbid { .. }));

    let mut ctx_bio = base_ctx(EgressTier::LanVpnMesh);
    ctx_bio.hardware_biometric_verified = true;
    let r8_ok = engine.evaluate_with_proximity_attrs(
        &req("Peer", ctx_bio),
        ProximityPosture::PairedTeamDtn,
        now_ns,
    )?;
    assert_eq!(r8_ok.verdict, PolicyVerdict::Permit);

    // inv-9: Agent in Plan and Explore modes is forbidden.
    for mode in [AgentMode::Plan, AgentMode::Explore] {
        let mut ctx_mode = base_ctx(EgressTier::LanVpnMesh);
        ctx_mode.agent_mode = mode;
        let r9 = engine.evaluate_with_proximity_attrs(
            &req("Agent", ctx_mode),
            ProximityPosture::PairedTeamDtn,
            now_ns,
        )?;
        assert!(matches!(r9.verdict, PolicyVerdict::Forbid { .. }));
    }
    Ok(())
}

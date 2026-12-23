use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CEDAR_BASELINE_POLICIES_SRC, CedarPolicyEngine,
    EgressTier, PluginEntityAttrs, PolicyContext, PolicyError, PolicyRequest, PolicyVerdict,
    SandboxTier, SessionId, SurfaceKind, TrustRank, inspect_cedar_policies, is_blob_pointer_path,
};
use std::collections::BTreeSet;

fn base_ctx(egress_tier: EgressTier) -> PolicyContext {
    PolicyContext {
        session_id: SessionId([1u8; 16]),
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

fn req(
    principal_type: &str,
    action: &str,
    resource_type: &str,
    resource_id: &str,
    ctx: PolicyContext,
) -> PolicyRequest {
    PolicyRequest {
        principal_type: principal_type.to_owned(),
        principal_id: "actor-1".to_owned(),
        action: action.to_owned(),
        resource_type: resource_type.to_owned(),
        resource_id: resource_id.to_owned(),
        context: ctx,
    }
}

#[test]
fn baseline_policies_include_blob_invariants() -> Result<(), PolicyError> {
    let metas = inspect_cedar_policies(CEDAR_BASELINE_POLICIES_SRC)?;
    for id in [
        "inv-12a-blob-airgap-forbid",
        "inv-12b-blob-nonhuman-trust",
        "inv-12c-blob-public-gate",
        "inv-12d-blob-protected-pointer",
    ] {
        assert!(
            metas.iter().any(|m| m.id == id && m.is_forbid),
            "missing forbid rule {id}"
        );
    }
    Ok(())
}

#[test]
fn blob_pointer_path_helper_matches_only_blob_dirs() {
    assert!(is_blob_pointer_path(".srx/blobs/eval.toml"));
    assert!(is_blob_pointer_path("./.SRX/BLOBS/eval.toml"));
    assert!(is_blob_pointer_path("sub/.srx/blobs/a.toml"));
    assert!(is_blob_pointer_path(".srx/blobs/../evil.toml"));
    assert!(is_blob_pointer_path(".srx\\blobs\\eval.toml"));
    assert!(!is_blob_pointer_path("src/main.rs"));
    assert!(!is_blob_pointer_path(".srx/config.toml"));
    assert!(!is_blob_pointer_path("src/../other.rs"));
}

#[test]
fn airgap_local_forbids_all_principals() -> Result<(), PolicyError> {
    let engine = CedarPolicyEngine::new([7u8; 32])?;
    for principal in ["User", "Peer", "Agent", "Worker", "Plugin"] {
        for action in ["FetchBlob", "SeedBlob"] {
            let mut ctx = base_ctx(EgressTier::AirgapLocal);
            ctx.human_approved = true;
            ctx.pinned_allowlist_match = true;
            ctx.hardware_biometric_verified = true;
            let plugin = (principal == "Plugin").then(|| PluginEntityAttrs {
                plugin_id: "actor-1".to_owned(),
                cas_digest: "blake3:00".to_owned(),
                signed: true,
                revoked: false,
                quarantined: false,
                trust_origin: "UserGlobal".to_owned(),
                repo_id: String::new(),
                granted_caps: BTreeSet::from([action.to_owned()]),
            });
            let decision = if principal == "Plugin" {
                engine.evaluate_with_plugin_attrs(
                    &req(principal, action, "Repo", "eval-corpus", ctx),
                    plugin.as_ref(),
                    srx_policy::PluginCrlState::Fresh,
                    1,
                )?
            } else {
                engine.evaluate_with_blob_attrs(
                    &req(principal, action, "Repo", "eval-corpus", ctx),
                    false,
                    1,
                )?
            };
            assert!(
                matches!(decision.verdict, PolicyVerdict::Forbid { .. }),
                "{principal} {action} must be forbidden under AirgapLocal"
            );
            assert!(
                decision
                    .determining_policy_ids
                    .iter()
                    .any(|id| id == "inv-12a-blob-airgap-forbid")
            );
        }
    }
    Ok(())
}

#[test]
fn nonhuman_trust_and_seed_restrictions() -> Result<(), PolicyError> {
    let engine = CedarPolicyEngine::new([7u8; 32])?;
    for principal in ["Agent", "Worker"] {
        // FetchBlob without allowlist or approval -> Forbid.
        let d = engine.evaluate_with_blob_attrs(
            &req(
                principal,
                "FetchBlob",
                "Repo",
                "eval",
                base_ctx(EgressTier::LanVpnMesh),
            ),
            false,
            1,
        )?;
        assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));

        // FetchBlob with pinnedAllowlistMatch -> RequireApproval advice (inv-5) when not humanApproved.
        let mut ctx = base_ctx(EgressTier::LanVpnMesh);
        ctx.pinned_allowlist_match = true;
        let d = engine.evaluate_with_blob_attrs(
            &req(principal, "FetchBlob", "Repo", "eval", ctx),
            false,
            1,
        )?;
        assert!(matches!(d.verdict, PolicyVerdict::RequireApproval { .. }));

        // SeedBlob unconditionally forbidden even with humanApproved + pinnedAllowlistMatch.
        let mut ctx = base_ctx(EgressTier::LanVpnMesh);
        ctx.pinned_allowlist_match = true;
        ctx.human_approved = true;
        let d = engine.evaluate_with_blob_attrs(
            &req(principal, "SeedBlob", "Repo", "eval", ctx),
            false,
            1,
        )?;
        assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));
    }
    Ok(())
}

#[test]
fn public_blob_gate_and_peer_seed_biometric_exemption() -> Result<(), PolicyError> {
    let engine = CedarPolicyEngine::new([7u8; 32])?;

    // Public blob under LanVpnMesh forbidden even for human-approved User.
    let mut ctx = base_ctx(EgressTier::LanVpnMesh);
    ctx.human_approved = true;
    let d =
        engine.evaluate_with_blob_attrs(&req("User", "FetchBlob", "Repo", "pub", ctx), true, 1)?;
    assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));

    // Public blob under InternetRelay forbidden without approval or allowlist.
    let d = engine.evaluate_with_blob_attrs(
        &req(
            "User",
            "FetchBlob",
            "Repo",
            "pub",
            base_ctx(EgressTier::InternetRelay),
        ),
        true,
        1,
    )?;
    assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));

    // Public blob under InternetRelay permitted for User with humanApproved.
    let mut ctx = base_ctx(EgressTier::InternetRelay);
    ctx.human_approved = true;
    let d =
        engine.evaluate_with_blob_attrs(&req("User", "FetchBlob", "Repo", "pub", ctx), true, 1)?;
    assert_eq!(d.verdict, PolicyVerdict::Permit);

    // Verified Peer calling SeedBlob on private blob under LanVpnMesh without biometric is exempt from inv-8.
    let ctx = base_ctx(EgressTier::LanVpnMesh);
    let d =
        engine.evaluate_with_blob_attrs(&req("Peer", "SeedBlob", "Repo", "eval", ctx), false, 1)?;
    assert_eq!(d.verdict, PolicyVerdict::Permit);
    Ok(())
}

#[test]
fn protected_blob_pointer_and_baseline_wirings() -> Result<(), PolicyError> {
    let engine = CedarPolicyEngine::new([7u8; 32])?;

    // Untainted Agent writing .srx/blobs/eval.toml is forbidden by inv-12d.
    let d = engine.evaluate_with_blob_attrs(
        &req(
            "Agent",
            "WriteFile",
            "File",
            ".srx/blobs/eval.toml",
            base_ctx(EgressTier::LanVpnMesh),
        ),
        false,
        1,
    )?;
    assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));
    assert!(
        d.determining_policy_ids
            .iter()
            .any(|id| id == "inv-12d-blob-protected-pointer")
    );

    // Human-approved write is permitted.
    let mut ctx = base_ctx(EgressTier::LanVpnMesh);
    ctx.human_approved = true;
    let d = engine.evaluate_with_blob_attrs(
        &req("Agent", "WriteFile", "File", ".srx/blobs/eval.toml", ctx),
        false,
        1,
    )?;
    assert_eq!(d.verdict, PolicyVerdict::Permit);

    // Tainted FetchBlob (inv-3).
    let mut ctx = base_ctx(EgressTier::LanVpnMesh);
    ctx.action_consumes_tainted_input = true;
    ctx.pinned_allowlist_match = true;
    let d = engine.evaluate_with_blob_attrs(
        &req("User", "FetchBlob", "Repo", "eval", ctx),
        false,
        1,
    )?;
    assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));

    // Voice-only FetchBlob (inv-4).
    let mut ctx = base_ctx(EgressTier::LanVpnMesh);
    ctx.voice_confirmed = true;
    ctx.pinned_allowlist_match = true;
    let d = engine.evaluate_with_blob_attrs(
        &req("User", "FetchBlob", "Repo", "eval", ctx),
        false,
        1,
    )?;
    assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));

    // Plan/Explore Agent FetchBlob (inv-9).
    let mut ctx = base_ctx(EgressTier::LanVpnMesh);
    ctx.agent_mode = AgentMode::Plan;
    ctx.pinned_allowlist_match = true;
    ctx.human_approved = true;
    let d = engine.evaluate_with_blob_attrs(
        &req("Agent", "FetchBlob", "Repo", "eval", ctx),
        false,
        1,
    )?;
    assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));
    Ok(())
}

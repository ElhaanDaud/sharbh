use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CEDAR_BASELINE_POLICIES_SRC, CedarPolicyEngine,
    EgressTier, PluginCrlState, PluginEntityAttrs, PolicyContext, PolicyEngine, PolicyError,
    PolicyRequest, PolicyVerdict, SandboxTier, SessionId, SurfaceKind, TrustRank,
    inspect_cedar_policies, is_protected_path,
};
use std::collections::BTreeSet;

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
        source_trust_rank: TrustRank::VerifiedArtifact,
        action_risk: ActionRisk::LocalStateWrite,
        human_approved: false,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: true,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::Cli,
        peer_role: "operator".to_owned(),
        peer_verified: false,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

fn plugin_attrs(revoked: bool, quarantined: bool) -> PluginEntityAttrs {
    PluginEntityAttrs {
        plugin_id: "acme/linter".to_owned(),
        cas_digest: "blake3:deadbeef".to_owned(),
        signed: true,
        revoked,
        quarantined,
        trust_origin: "UserGlobal".to_owned(),
        repo_id: String::new(),
        granted_caps: BTreeSet::from(["ReadFile".to_owned()]),
    }
}

#[test]
fn baseline_policies_validate_with_plugin_invariants() -> Result<(), PolicyError> {
    let metas = inspect_cedar_policies(CEDAR_BASELINE_POLICIES_SRC)?;
    for id in [
        "inv-11a-plugin-revoked-or-quarantined-forbid",
        "inv-11b-plugin-approve-human-only",
        "inv-11c-plugin-voice-approve-forbid",
        "inv-11d-plugin-stale-crl-privileged-forbid",
    ] {
        assert!(
            metas.iter().any(|m| m.id == id && m.is_forbid),
            "missing {id}"
        );
    }
    Ok(())
}

#[test]
fn revoked_and_quarantined_plugins_are_denied_as_principal_and_resource() -> Result<(), PolicyError>
{
    let engine = CedarPolicyEngine::new([9u8; 32])?;
    for (revoked, quarantined) in [(true, false), (false, true)] {
        let attrs = plugin_attrs(revoked, quarantined);
        let req_principal = PolicyRequest {
            principal_type: "Plugin".to_owned(),
            principal_id: "acme/linter".to_owned(),
            action: "ReadFile".to_owned(),
            resource_type: "File".to_owned(),
            resource_id: "src/lib.rs".to_owned(),
            context: base_ctx(),
        };
        let d1 = engine.evaluate_with_plugin_attrs(
            &req_principal,
            Some(&attrs),
            PluginCrlState::Fresh,
            100,
        )?;
        assert!(matches!(
            d1.verdict,
            PolicyVerdict::Forbid { ref rule_id } if rule_id == "inv-11a-plugin-revoked-or-quarantined-forbid"
        ));

        let req_resource = PolicyRequest {
            principal_type: "User".to_owned(),
            principal_id: "operator".to_owned(),
            action: "InvokeTool".to_owned(),
            resource_type: "Plugin".to_owned(),
            resource_id: "acme/linter".to_owned(),
            context: base_ctx(),
        };
        let d2 = engine.evaluate_with_plugin_attrs(
            &req_resource,
            Some(&attrs),
            PluginCrlState::Fresh,
            100,
        )?;
        assert!(matches!(
            d2.verdict,
            PolicyVerdict::Forbid { ref rule_id } if rule_id == "inv-11a-plugin-revoked-or-quarantined-forbid"
        ));
    }
    Ok(())
}

#[test]
fn approve_repo_plugin_denies_non_human_tvkiosk_and_voice_only() -> Result<(), PolicyError> {
    let engine = CedarPolicyEngine::new([9u8; 32])?;
    for principal_type in ["Agent", "Worker", "Plugin"] {
        let req = PolicyRequest {
            principal_type: principal_type.to_owned(),
            principal_id: "actor-1".to_owned(),
            action: "ApproveRepoPlugin".to_owned(),
            resource_type: "Plugin".to_owned(),
            resource_id: "acme/linter".to_owned(),
            context: base_ctx(),
        };
        let d = engine.evaluate(&req, 100)?;
        assert!(matches!(
            d.verdict,
            PolicyVerdict::Forbid { ref rule_id } if rule_id == "inv-11b-plugin-approve-human-only"
        ));
    }

    let mut tv_ctx = base_ctx();
    tv_ctx.surface_kind = SurfaceKind::TvKiosk;
    let tv_req = PolicyRequest {
        principal_type: "Peer".to_owned(),
        principal_id: "tv-1".to_owned(),
        action: "ApproveRepoPlugin".to_owned(),
        resource_type: "Plugin".to_owned(),
        resource_id: "acme/linter".to_owned(),
        context: tv_ctx,
    };
    let tv_d = engine.evaluate(&tv_req, 100)?;
    assert!(matches!(
        tv_d.verdict,
        PolicyVerdict::Forbid { ref rule_id } if rule_id == "inv-11b-plugin-approve-human-only"
    ));

    let mut voice_ctx = base_ctx();
    voice_ctx.voice_confirmed = true;
    let voice_req = PolicyRequest {
        principal_type: "User".to_owned(),
        principal_id: "operator".to_owned(),
        action: "ApproveRepoPlugin".to_owned(),
        resource_type: "Plugin".to_owned(),
        resource_id: "acme/linter".to_owned(),
        context: voice_ctx,
    };
    let voice_d = engine.evaluate(&voice_req, 100)?;
    assert!(matches!(
        voice_d.verdict,
        PolicyVerdict::Forbid { ref rule_id } if rule_id == "inv-11c-plugin-voice-approve-forbid"
    ));
    Ok(())
}

#[test]
fn stale_crl_tightens_privileged_plugin_while_unbound_local_remains_usable()
-> Result<(), PolicyError> {
    let engine = CedarPolicyEngine::new([9u8; 32])?;
    let attrs = plugin_attrs(false, false);
    let mut ctx = base_ctx();
    ctx.action_risk = ActionRisk::LocalStateWrite; // >= 2
    let req = PolicyRequest {
        principal_type: "Plugin".to_owned(),
        principal_id: "acme/linter".to_owned(),
        action: "WriteFile".to_owned(),
        resource_type: "File".to_owned(),
        resource_id: "src/lib.rs".to_owned(),
        context: ctx,
    };

    let stale =
        engine.evaluate_with_plugin_attrs(&req, Some(&attrs), PluginCrlState::Stale, 100)?;
    assert!(matches!(
        stale.verdict,
        PolicyVerdict::Forbid { ref rule_id } if rule_id == "inv-11d-plugin-stale-crl-privileged-forbid"
    ));

    let unbound =
        engine.evaluate_with_plugin_attrs(&req, Some(&attrs), PluginCrlState::UnboundLocal, 100)?;
    assert_eq!(unbound.verdict, PolicyVerdict::Permit);
    Ok(())
}

#[test]
fn protected_path_guards_root_plugin_toml_only() {
    assert!(is_protected_path("plugin.toml"));
    assert!(is_protected_path("./plugin.toml"));
    assert!(is_protected_path("PLUGIN.TOML"));
    assert!(is_protected_path(".srx/plugins.toml"));
    assert!(is_protected_path(".srx/plugins.lock"));
    assert!(!is_protected_path("packages/demo/plugin.toml"));
}

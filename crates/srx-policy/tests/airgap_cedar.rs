//! Integration tests for `ADR-0017` (`inv-13a`–`inv-13d`) and bundle action wiring.

use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use srx_policy::{
    ActionRisk, AgentMode, AirgapEvalAttrs, AutonomyMode, CEDAR_BASELINE_POLICIES_SRC,
    CedarPolicyEngine, ContentDigest, DeclassificationReceipt, EgressTier, ExportScanClass,
    PolicyContext, PolicyEngine, PolicyError, PolicyRequest, PolicyVerdict, ProximityPosture,
    SandboxTier, SessionId, SurfaceKind, TrustRank, inspect_cedar_policies,
};

fn base_ctx(egress_tier: EgressTier) -> PolicyContext {
    PolicyContext {
        session_id: SessionId([7u8; 16]),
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

fn signed_receipt(
    sk: &SigningKey,
    digest: ContentDigest,
    scope: &str,
    risk: ActionRisk,
    now_ns: i64,
) -> DeclassificationReceipt {
    let mut receipt = DeclassificationReceipt {
        receipt_id: [3u8; 16],
        source_digest: digest,
        destination_scope: scope.to_owned(),
        action_risk: risk,
        approved_by: "user-override".to_owned(),
        expires_ns: now_ns + 60_000_000_000,
        signature: [0u8; 64],
    };
    let mut hasher = Sha256::new();
    hasher.update(b"srx.declass.v1");
    hasher.update(receipt.receipt_id);
    hasher.update(receipt.source_digest.0);
    hasher.update((receipt.destination_scope.len() as u64).to_le_bytes());
    hasher.update(receipt.destination_scope.as_bytes());
    hasher.update([receipt.action_risk as u8]);
    hasher.update((receipt.approved_by.len() as u64).to_le_bytes());
    hasher.update(receipt.approved_by.as_bytes());
    hasher.update(receipt.expires_ns.to_le_bytes());
    let msg = hasher.finalize();
    receipt.signature = sk.sign(&msg).to_bytes();
    receipt
}

fn make_engine() -> Result<(CedarPolicyEngine, SigningKey), PolicyError> {
    let sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let engine = CedarPolicyEngine::new(sk.verifying_key().to_bytes())?;
    Ok((engine, sk))
}

#[test]
fn baseline_policies_include_airgap_invariants() -> Result<(), PolicyError> {
    let metas = inspect_cedar_policies(CEDAR_BASELINE_POLICIES_SRC)?;
    for id in [
        "inv-13a-bundle-export-scrub-and-receipt",
        "inv-13b-bundle-export-opaque-block",
        "inv-13c-bundle-promote-quarantine",
        "inv-13d-airgap-excludes-proximity",
    ] {
        assert!(
            metas.iter().any(|m| m.id == id && m.is_forbid),
            "missing forbid rule {id}"
        );
    }
    Ok(())
}

#[test]
fn inv_13a_blocks_matched_secret_and_unreceipted_tainted_across_all_tiers()
-> Result<(), PolicyError> {
    let (engine, sk) = make_engine()?;
    let now_ns = 1_000_000_000_000i64;
    let digest = ContentDigest([0xAAu8; 32]);

    for tier in [
        EgressTier::AirgapLocal,
        EgressTier::LanVpnMesh,
        EgressTier::InternetRelay,
    ] {
        // Clean untainted export is permitted.
        let clean = engine.evaluate_with_airgap_attrs(
            &req("User", "BundleExport", "Repo", "depot-1", base_ctx(tier)),
            AirgapEvalAttrs::default(),
            now_ns,
        )?;
        assert_eq!(clean.verdict, PolicyVerdict::Permit);

        // MatchedSecret is always forbidden even with humanApproved.
        let mut ctx_secret = base_ctx(tier);
        ctx_secret.human_approved = true;
        let secret = engine.evaluate_with_airgap_attrs(
            &req("User", "BundleExport", "Repo", "depot-1", ctx_secret),
            AirgapEvalAttrs {
                export_scan_class: ExportScanClass::MatchedSecret,
                lane_a_pinned_match: false,
                org_mdm_override: true,
                ..AirgapEvalAttrs::default()
            },
            now_ns,
        )?;
        assert!(matches!(secret.verdict, PolicyVerdict::Forbid { .. }));

        // Tainted export without receipt is forbidden.
        let mut ctx_tainted = base_ctx(tier);
        ctx_tainted.action_consumes_tainted_input = true;
        let tainted = engine.evaluate_with_airgap_attrs(
            &req("User", "BundleExport", "Repo", "depot-1", ctx_tainted),
            AirgapEvalAttrs::default(),
            now_ns,
        )?;
        assert!(matches!(tainted.verdict, PolicyVerdict::Forbid { .. }));

        // Tainted export with signed receipt is permitted.
        let mut ctx_ok = base_ctx(tier);
        ctx_ok.action_consumes_tainted_input = true;
        ctx_ok.expected_source_digest = Some(digest);
        ctx_ok.declassification = Some(signed_receipt(
            &sk,
            digest,
            "depot-1",
            ActionRisk::ExternalMutation,
            now_ns,
        ));
        let ok = engine.evaluate_with_airgap_attrs(
            &req("User", "BundleExport", "Repo", "depot-1", ctx_ok),
            AirgapEvalAttrs::default(),
            now_ns,
        )?;
        assert_eq!(ok.verdict, PolicyVerdict::Permit);
    }
    Ok(())
}

#[test]
fn inv_13b_blocks_opaque_export_without_org_mdm_and_receipt() -> Result<(), PolicyError> {
    let (engine, sk) = make_engine()?;
    let now_ns = 1_000_000_000_000i64;
    let digest = ContentDigest([0xBBu8; 32]);

    let opaque_attrs = AirgapEvalAttrs {
        export_scan_class: ExportScanClass::OpaqueUnscannable,
        lane_a_pinned_match: false,
        org_mdm_override: true,
        ..AirgapEvalAttrs::default()
    };

    // OrgMdm alone without receipt is denied.
    let no_receipt = engine.evaluate_with_airgap_attrs(
        &req(
            "User",
            "BundleExport",
            "Repo",
            "depot-bin",
            base_ctx(EgressTier::InternetRelay),
        ),
        opaque_attrs,
        now_ns,
    )?;
    assert!(matches!(no_receipt.verdict, PolicyVerdict::Forbid { .. }));

    // Receipt alone without OrgMdm is denied.
    let mut ctx_receipt = base_ctx(EgressTier::AirgapLocal);
    ctx_receipt.expected_source_digest = Some(digest);
    ctx_receipt.declassification = Some(signed_receipt(
        &sk,
        digest,
        "depot-bin",
        ActionRisk::ExternalMutation,
        now_ns,
    ));
    let no_mdm = engine.evaluate_with_airgap_attrs(
        &req(
            "User",
            "BundleExport",
            "Repo",
            "depot-bin",
            ctx_receipt.clone(),
        ),
        AirgapEvalAttrs {
            export_scan_class: ExportScanClass::OpaqueUnscannable,
            lane_a_pinned_match: false,
            org_mdm_override: false,
            ..AirgapEvalAttrs::default()
        },
        now_ns,
    )?;
    assert!(matches!(no_mdm.verdict, PolicyVerdict::Forbid { .. }));

    // Both OrgMdm and valid receipt permit export.
    let both = engine.evaluate_with_airgap_attrs(
        &req("User", "BundleExport", "Repo", "depot-bin", ctx_receipt),
        opaque_attrs,
        now_ns,
    )?;
    assert_eq!(both.verdict, PolicyVerdict::Permit);
    Ok(())
}

#[test]
fn inv_13c_restricts_non_human_bundle_promote_to_lane_a() -> Result<(), PolicyError> {
    let (engine, _) = make_engine()?;
    let now_ns = 1_000_000_000_000i64;

    for principal in ["Agent", "Worker", "Plugin"] {
        let denied = engine.evaluate_with_airgap_attrs(
            &req(
                principal,
                "BundlePromote",
                "Repo",
                "import-1",
                base_ctx(EgressTier::AirgapLocal),
            ),
            AirgapEvalAttrs::default(),
            now_ns,
        )?;
        assert!(matches!(denied.verdict, PolicyVerdict::Forbid { .. }));

        let allowed = engine.evaluate_with_airgap_attrs(
            &req(
                principal,
                "BundlePromote",
                "Repo",
                "import-1",
                base_ctx(EgressTier::AirgapLocal),
            ),
            AirgapEvalAttrs {
                export_scan_class: ExportScanClass::Clean,
                lane_a_pinned_match: true,
                org_mdm_override: false,
                ..AirgapEvalAttrs::default()
            },
            now_ns,
        )?;
        assert_eq!(allowed.verdict, PolicyVerdict::Permit);
    }

    let human = engine.evaluate_with_airgap_attrs(
        &req(
            "User",
            "BundlePromote",
            "Repo",
            "import-1",
            base_ctx(EgressTier::AirgapLocal),
        ),
        AirgapEvalAttrs::default(),
        now_ns,
    )?;
    assert_eq!(human.verdict, PolicyVerdict::Permit);
    Ok(())
}

#[test]
fn inv_13d_forbids_proximity_sync_only_under_airgap_local() -> Result<(), PolicyError> {
    let (engine, _) = make_engine()?;
    let now_ns = 1_000_000_000_000i64;

    let blocked = engine.evaluate_with_proximity_attrs(
        &req(
            "User",
            "ProximitySync",
            "Repo",
            "room-1",
            base_ctx(EgressTier::AirgapLocal),
        ),
        ProximityPosture::PairedTeamDtn,
        now_ns,
    )?;
    assert!(matches!(blocked.verdict, PolicyVerdict::Forbid { .. }));

    for tier in [EgressTier::LanVpnMesh, EgressTier::InternetRelay] {
        let allowed = engine.evaluate_with_proximity_attrs(
            &req("User", "ProximitySync", "Repo", "room-1", base_ctx(tier)),
            ProximityPosture::PairedTeamDtn,
            now_ns,
        )?;
        assert_eq!(allowed.verdict, PolicyVerdict::Permit);
    }
    Ok(())
}

#[test]
fn bundle_actions_wired_into_inv_4_inv_8_and_inv_9() -> Result<(), PolicyError> {
    let (engine, _) = make_engine()?;
    let now_ns = 1_000_000_000_000i64;

    for action in ["BundleExport", "BundleImport", "BundlePromote"] {
        // inv-4: voice-only confirmation forbidden.
        let mut ctx_voice = base_ctx(EgressTier::LanVpnMesh);
        ctx_voice.voice_confirmed = true;
        let voice_res = engine.evaluate(&req("User", action, "Repo", "r1", ctx_voice), now_ns)?;
        assert!(matches!(voice_res.verdict, PolicyVerdict::Forbid { .. }));

        // inv-8: Peer without biometric verification forbidden.
        let peer_res = engine.evaluate(
            &req(
                "Peer",
                action,
                "Repo",
                "r1",
                base_ctx(EgressTier::LanVpnMesh),
            ),
            now_ns,
        )?;
        assert!(matches!(peer_res.verdict, PolicyVerdict::Forbid { .. }));

        // inv-9: Agent in Plan mode forbidden.
        let mut ctx_plan = base_ctx(EgressTier::LanVpnMesh);
        ctx_plan.agent_mode = AgentMode::Plan;
        let plan_res = engine.evaluate(&req("Agent", action, "Repo", "r1", ctx_plan), now_ns)?;
        assert!(matches!(plan_res.verdict, PolicyVerdict::Forbid { .. }));
    }
    Ok(())
}

#![forbid(unsafe_code)]

use ed25519_dalek::{Signer, SigningKey};
use srx_policy::*;

fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[0x42u8; 32])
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

fn engine() -> CedarPolicyEngine {
    let key = signing_key().verifying_key().to_bytes();
    match CedarPolicyEngine::new(key) {
        Ok(e) => e,
        Err(err) => panic!("engine init failed: {err}"),
    }
}

fn make_receipt(scope: &str, digest: ContentDigest, expires_ns: i64) -> DeclassificationReceipt {
    let sk = signing_key();
    let mut receipt = DeclassificationReceipt {
        receipt_id: [9u8; 16],
        source_digest: digest,
        destination_scope: scope.into(),
        action_risk: ActionRisk::ExternalMutation,
        approved_by: "sarvex".into(),
        expires_ns,
        signature: [0u8; 64],
    };
    let msg = {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(b"srx.declass.v1");
        h.update(receipt.receipt_id);
        h.update(receipt.source_digest.0);
        h.update((receipt.destination_scope.len() as u64).to_le_bytes());
        h.update(receipt.destination_scope.as_bytes());
        h.update([receipt.action_risk as u8]);
        h.update((receipt.approved_by.len() as u64).to_le_bytes());
        h.update(receipt.approved_by.as_bytes());
        h.update(receipt.expires_ns.to_le_bytes());
        let d = h.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&d);
        out
    };
    receipt.signature = sk.sign(&msg).to_bytes();
    receipt
}

#[test]
fn inv_5a_denies_all_non_human_airgap() {
    let eng = engine();
    let digest = ContentDigest([0x55; 32]);

    for principal in ["Agent", "Worker", "Plugin"] {
        for action in [
            "EgressHttp",
            "CallA2a",
            "CallMcp",
            "InjectSecret",
            "InstallPlugin",
        ] {
            let mut ctx = base_ctx();
            ctx.egress_tier = EgressTier::AirgapLocal;
            ctx.expected_source_digest = Some(digest);
            ctx.declassification = Some(make_receipt("api.example.com", digest, 100));
            let req = PolicyRequest {
                principal_type: principal.into(),
                principal_id: "p1".into(),
                action: action.into(),
                resource_type: "Endpoint".into(),
                resource_id: "api.example.com".into(),
                context: ctx,
            };
            let verdict = eng.evaluate(&req, 10).map(|d| d.verdict);
            assert!(
                matches!(verdict, Ok(PolicyVerdict::Forbid { .. })),
                "expected Forbid for {principal}/{action} in AirgapLocal with receipt, got {verdict:?}"
            );
        }
    }

    for principal in ["Worker", "Plugin"] {
        for action in ["EgressHttp", "CallA2a", "InjectSecret", "InstallPlugin"] {
            let mut ctx = base_ctx();
            ctx.egress_tier = EgressTier::InternetRelay;
            ctx.tainted_by_untrusted_read = false;
            ctx.action_consumes_tainted_input = false;
            ctx.pinned_allowlist_match = true;
            ctx.human_approved = false;
            let req = PolicyRequest {
                principal_type: principal.into(),
                principal_id: "p1".into(),
                action: action.into(),
                resource_type: "Endpoint".into(),
                resource_id: "api.example.com".into(),
                context: ctx,
            };
            let verdict = eng.evaluate(&req, 10).map(|d| d.verdict);
            assert!(
                matches!(verdict, Ok(PolicyVerdict::RequireApproval { .. })),
                "expected RequireApproval for {principal}/{action} in InternetRelay, got {verdict:?}"
            );
        }
    }
}

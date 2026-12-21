#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CedarPolicyEngine, EgressTier, LinearSecretMatcher,
    PolicyContext, PolicyEngine, PolicyRequest, PolicyVerdict, SandboxTier, SecretMatcher,
    SessionId, SurfaceKind, TrustRank, inspect_cedar_policies, is_protected_path,
};

const MAX_INPUT_BYTES: usize = 4_096;

fn pick_autonomy(b: u8) -> AutonomyMode {
    match b % 4 {
        0 => AutonomyMode::Manual,
        1 => AutonomyMode::PairXp,
        2 => AutonomyMode::SupervisedWave,
        _ => AutonomyMode::DarkFactory,
    }
}

fn pick_sandbox(b: u8) -> SandboxTier {
    match b % 3 {
        0 => SandboxTier::Tier1MicroVm,
        1 => SandboxTier::Tier2OsSandbox,
        _ => SandboxTier::Tier3WorktreeOnly,
    }
}

fn pick_egress(b: u8) -> EgressTier {
    match b % 3 {
        0 => EgressTier::AirgapLocal,
        1 => EgressTier::LanVpnMesh,
        _ => EgressTier::InternetRelay,
    }
}

fn pick_agent(b: u8) -> AgentMode {
    match b % 2 {
        0 => AgentMode::Plan,
        _ => AgentMode::Build,
    }
}

fn pick_trust(b: u8) -> TrustRank {
    match b % 5 {
        0 => TrustRank::UntrustedExternal,
        1 => TrustRank::RepoUnverified,
        2 => TrustRank::ToolOutput,
        3 => TrustRank::VerifiedArtifact,
        _ => TrustRank::OperatorSigned,
    }
}

fn pick_risk(b: u8) -> ActionRisk {
    match b % 6 {
        0 => ActionRisk::ReadOnly,
        1 => ActionRisk::LocalReversible,
        2 => ActionRisk::LocalStateWrite,
        3 => ActionRisk::NetworkRead,
        4 => ActionRisk::ExternalMutation,
        _ => ActionRisk::DestructiveOrPrivilege,
    }
}

fn pick_surface(b: u8) -> SurfaceKind {
    match b % 4 {
        0 => SurfaceKind::Cli,
        1 => SurfaceKind::Tui,
        2 => SurfaceKind::DesktopGui,
        _ => SurfaceKind::Mobile,
    }
}

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES || data.len() < 12 {
        return;
    }
    let Ok(engine) = CedarPolicyEngine::new([0x42u8; 32]) else {
        return;
    };
    let flags = data[7];
    let peer_revoked = (flags & 0x04) != 0;
    let is_peer = (flags & 0x20) != 0;
    let resource_id = String::from_utf8_lossy(&data[12..]).into_owned();
    let req = PolicyRequest {
        principal_type: if is_peer {
            "Peer".to_owned()
        } else {
            "Agent".to_owned()
        },
        principal_id: "fuzz-principal".to_owned(),
        action: if (flags & 0x40) != 0 {
            "WriteFile".to_owned()
        } else {
            "ReadFile".to_owned()
        },
        resource_type: "File".to_owned(),
        resource_id: resource_id.clone(),
        context: PolicyContext {
            session_id: SessionId([1u8; 16]),
            autonomy_mode: pick_autonomy(data[0]),
            sandbox_tier: pick_sandbox(data[1]),
            egress_tier: pick_egress(data[2]),
            agent_mode: pick_agent(data[3]),
            tainted_by_untrusted_read: (flags & 0x01) != 0,
            action_consumes_tainted_input: (flags & 0x02) != 0,
            target_is_pinned_llm_provider: (flags & 0x08) != 0,
            source_trust_rank: pick_trust(data[4]),
            action_risk: pick_risk(data[5]),
            human_approved: (flags & 0x10) != 0,
            hardware_biometric_verified: (flags & 0x20) != 0,
            voice_confirmed: false,
            has_verified_tier3_override: false,
            pinned_allowlist_match: (flags & 0x80) != 0,
            room_shared: false,
            scrubbed_clean: false,
            surface_kind: pick_surface(data[6]),
            peer_role: "Operator".to_owned(),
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
        assert!(!matches!(decision.verdict, PolicyVerdict::Permit));
    }
    let _ = inspect_cedar_policies(&resource_id);
    let _ = is_protected_path(&resource_id);
    let matcher = LinearSecretMatcher::new();
    let _ = matcher.scan(data);
    let _ = matcher.redact(&resource_id);
});

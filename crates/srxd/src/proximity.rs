#![forbid(unsafe_code)]

//! `srxd` supervisor state machine for orthogonal BLE 5 proximity sessions (`ADR-0018`).
//!
//! Keeps `srxd` free of `proximity-ble`, `bao-tree`, `zbus`, `CoreBluetooth`, and `libdbus-sys`.

use serde::{Deserialize, Serialize};
use srx_kernel::{AuditCategory, AuditOutboxEntry, OutboxSeq};
use srx_policy::{CedarPolicyEngine, PolicyContext, PolicyRequest, PolicyVerdict};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, ProximityPosture, SandboxTier, SessionId,
    SurfaceKind, TrustRank,
};
use srx_sandbox_sys::{ChildProcessHandle, terminate_process_group};
use srx_store::AuditStore;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use uuid::Uuid;

/// Required plain-English pre-session disclosure (`ADR-0018`).
pub const PROXIMITY_DISCLOSURE: &str = "OS 0x2A00 Device Name may expose host name during foreground BLE session. Stopping srx-proximity stops Sharbh listeners only, not OS Bluetooth controller power.";
/// Maximum permitted foreground session TTL (`24 h`).
pub const PROXIMITY_MAX_TTL_SECS: u64 = 86_400;

/// Resolves `srx-proximity` from validated `SRX_PROXIMITY_BIN` override or `srx_sys::resolve_helper_bin`.
pub fn resolve_proximity_worker_bin() -> Result<PathBuf, String> {
    if let Some(raw) = std::env::var_os("SRX_PROXIMITY_BIN").filter(|v| !v.is_empty()) {
        let candidate = PathBuf::from(raw);
        if srx_sys::is_safe_helper_file(&candidate) {
            return Ok(candidate);
        }
        return Err(format!(
            "SRX_PROXIMITY_BIN '{}' is missing, a symlink, or not a safe executable",
            candidate.display()
        ));
    }
    srx_sys::resolve_helper_bin("srx-proximity").ok_or_else(|| {
        "srx-proximity worker binary not found; build with `cargo build -p srx-collab --features proximity-ble --bin srx-proximity`"
            .to_owned()
    })
}

/// Privacy-safe status DTO emitted by `srxd` (zero MAC addresses, tokens, or payloads).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProximityStatusDto {
    pub active: bool,
    pub posture: ProximityPosture,
    pub session_id: Option<String>,
    pub remaining_ttl_secs: u64,
    pub queued_payloads: usize,
    pub queued_bytes: u64,
    pub badge: Option<String>,
    pub disclosure: String,
}

struct ActiveProximitySession {
    session_id: String,
    started_mono: Instant,
    started_wall_ns: i64,
    ttl_secs: u64,
    queued_payloads: usize,
    queued_bytes: u64,
    worker: Option<ChildProcessHandle>,
}

/// Resident supervisor managing at most one foreground `srx-proximity` session (`0 MiB` when disabled).
#[derive(Default)]
pub struct ProximitySupervisor {
    active: Option<ActiveProximitySession>,
}

impl ProximitySupervisor {
    /// Creates a disabled proximity supervisor with zero spawned worker processes.
    pub fn new() -> Self {
        Self { active: None }
    }

    /// Enables a foreground `PairedTeamDtn` session after enforcing Cedar `inv-13d` and `inv-14a`.
    pub fn enable(
        &mut self,
        egress_tier: EgressTier,
        ttl_secs: u64,
        now_mono: Instant,
        now_wall_ns: i64,
        audit: Option<&AuditStore>,
    ) -> Result<ProximityStatusDto, String> {
        if ttl_secs == 0 || ttl_secs > PROXIMITY_MAX_TTL_SECS {
            return Err(format!(
                "proximity TTL {ttl_secs}s out of bounds (1..={PROXIMITY_MAX_TTL_SECS})"
            ));
        }

        let policy = CedarPolicyEngine::new([0u8; 32]).map_err(|e| e.to_string())?;
        let ctx = PolicyContext {
            session_id: SessionId([0u8; 16]),
            autonomy_mode: AutonomyMode::PairXp,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier,
            agent_mode: AgentMode::Build,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            target_is_pinned_llm_provider: false,
            source_trust_rank: TrustRank::VerifiedArtifact,
            action_risk: ActionRisk::ExternalMutation,
            human_approved: true,
            hardware_biometric_verified: false,
            voice_confirmed: false,
            has_verified_tier3_override: false,
            pinned_allowlist_match: false,
            room_shared: false,
            scrubbed_clean: true,
            surface_kind: SurfaceKind::Cli,
            peer_role: "operator".to_owned(),
            peer_verified: true,
            peer_revoked: false,
            target_url_scheme: None,
            target_url_host: None,
            target_url_path: None,
            expected_source_digest: None,
            declassification: None,
        };
        let decision = policy
            .evaluate_with_proximity_attrs(
                &PolicyRequest {
                    principal_type: "User".to_owned(),
                    principal_id: "operator".to_owned(),
                    action: "ProximitySync".to_owned(),
                    resource_type: "Repo".to_owned(),
                    resource_id: "proximity-session".to_owned(),
                    context: ctx,
                },
                ProximityPosture::PairedTeamDtn,
                now_wall_ns,
            )
            .map_err(|e| e.to_string())?;
        if !matches!(decision.verdict, PolicyVerdict::Permit) {
            return Err(format!(
                "proximity session denied by policy: {:?}",
                decision.verdict
            ));
        }

        if self.active.is_some() {
            let _ = self.disable(now_wall_ns, "replaced", audit);
        }

        let session_id = Uuid::now_v7().to_string();
        self.active = Some(ActiveProximitySession {
            session_id: session_id.clone(),
            started_mono: now_mono,
            started_wall_ns: now_wall_ns,
            ttl_secs,
            queued_payloads: 0,
            queued_bytes: 0,
            worker: None,
        });

        emit_rollup_audit(
            audit,
            "session_enabled",
            &session_id,
            ttl_secs,
            0,
            now_wall_ns,
        );
        Ok(self.status(now_mono, now_wall_ns))
    }

    /// Stops any active worker process and resets the supervisor to `Disabled`.
    pub fn disable(
        &mut self,
        now_wall_ns: i64,
        reason: &str,
        audit: Option<&AuditStore>,
    ) -> ProximityStatusDto {
        if let Some(mut sess) = self.active.take() {
            if let Some(ref mut handle) = sess.worker {
                let _ = terminate_process_group(handle, Duration::from_millis(250));
            }
            emit_rollup_audit(
                audit,
                reason,
                &sess.session_id,
                sess.ttl_secs,
                sess.queued_bytes,
                now_wall_ns,
            );
        }
        ProximityStatusDto {
            active: false,
            posture: ProximityPosture::Disabled,
            session_id: None,
            remaining_ttl_secs: 0,
            queued_payloads: 0,
            queued_bytes: 0,
            badge: None,
            disclosure: PROXIMITY_DISCLOSURE.to_owned(),
        }
    }

    /// Immediately stops an active session when policy transitions to `AirgapLocal`.
    pub fn on_egress_tier_change(
        &mut self,
        new_tier: EgressTier,
        now_wall_ns: i64,
        audit: Option<&AuditStore>,
    ) -> bool {
        if new_tier == EgressTier::AirgapLocal && self.active.is_some() {
            let _ = self.disable(now_wall_ns, "airgap_local_enforced", audit);
            return true;
        }
        false
    }

    /// Stops the active session when either monotonic or wall-clock elapsed time exceeds TTL.
    pub fn poll_ttl(
        &mut self,
        now_mono: Instant,
        now_wall_ns: i64,
        audit: Option<&AuditStore>,
    ) -> bool {
        let expired = self
            .active
            .as_ref()
            .is_some_and(|sess| remaining_ttl_secs(sess, now_mono, now_wall_ns) == 0);
        if expired {
            let _ = self.disable(now_wall_ns, "ttl_expired", audit);
            return true;
        }
        false
    }

    /// Returns the privacy-safe status snapshot without emitting MAC addresses or payloads.
    pub fn status(&self, now_mono: Instant, now_wall_ns: i64) -> ProximityStatusDto {
        match self.active.as_ref() {
            Some(sess) => {
                let rem = remaining_ttl_secs(sess, now_mono, now_wall_ns);
                ProximityStatusDto {
                    active: rem > 0,
                    posture: if rem > 0 {
                        ProximityPosture::PairedTeamDtn
                    } else {
                        ProximityPosture::Disabled
                    },
                    session_id: Some(sess.session_id.clone()),
                    remaining_ttl_secs: rem,
                    queued_payloads: sess.queued_payloads,
                    queued_bytes: sess.queued_bytes,
                    badge: (rem > 0).then(|| "BLE:ACTIVE".to_owned()),
                    disclosure: PROXIMITY_DISCLOSURE.to_owned(),
                }
            }
            None => ProximityStatusDto {
                active: false,
                posture: ProximityPosture::Disabled,
                session_id: None,
                remaining_ttl_secs: 0,
                queued_payloads: 0,
                queued_bytes: 0,
                badge: None,
                disclosure: PROXIMITY_DISCLOSURE.to_owned(),
            },
        }
    }
}

fn remaining_ttl_secs(sess: &ActiveProximitySession, now_mono: Instant, now_wall_ns: i64) -> u64 {
    let mono_elapsed = now_mono
        .checked_duration_since(sess.started_mono)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let wall_elapsed =
        now_wall_ns.saturating_sub(sess.started_wall_ns).max(0) as u64 / 1_000_000_000;
    let elapsed = mono_elapsed.max(wall_elapsed);
    sess.ttl_secs.saturating_sub(elapsed)
}

fn emit_rollup_audit(
    audit: Option<&AuditStore>,
    event: &str,
    session_id: &str,
    ttl_secs: u64,
    bytes_synced: u64,
    now_wall_ns: i64,
) {
    let Some(store) = audit else {
        return;
    };
    let payload = serde_json::json!({
        "event": event,
        "session_id": session_id,
        "ttl_secs": ttl_secs,
        "bytes_synced": bytes_synced,
    })
    .to_string();
    let entry = AuditOutboxEntry {
        outbox_seq: OutboxSeq(0),
        event_id: Uuid::now_v7(),
        category: AuditCategory::ProximityDtn,
        actor: "srxd".to_owned(),
        payload_jcs: payload,
        created_ns: now_wall_ns,
    };
    let _ = store.append_event_with_ext(&entry, "{}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kernel::BreakerConfig;

    #[test]
    fn supervisor_enforces_airgap_ttl_wakeup_and_audit_rollup()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!(
            "srxd-prox-unit-{}-{}",
            std::process::id(),
            Uuid::now_v7()
        ));
        std::fs::create_dir_all(&dir)?;
        let audit = AuditStore::open(&dir.join("srx-audit.db"), BreakerConfig::default())?;

        let mut sup = ProximitySupervisor::new();
        let start = Instant::now();
        let wall0 = 1_000_000_000_000i64;

        // AirgapLocal fails closed via inv-13d.
        assert!(
            sup.enable(EgressTier::AirgapLocal, 60, start, wall0, Some(&audit))
                .is_err()
        );
        assert!(
            sup.enable(EgressTier::LanVpnMesh, 86_401, start, wall0, Some(&audit))
                .is_err()
        );

        let active = sup.enable(EgressTier::LanVpnMesh, 60, start, wall0, Some(&audit))?;
        assert!(active.active);
        assert_eq!(active.badge.as_deref(), Some("BLE:ACTIVE"));
        assert!(active.disclosure.contains("0x2A00"));

        // Switching to AirgapLocal stops active session immediately.
        assert!(sup.on_egress_tier_change(EgressTier::AirgapLocal, wall0 + 1_000, Some(&audit)));
        assert!(!sup.status(start, wall0 + 1_000).active);

        // Wall-clock jump past TTL stops session (host suspend/wake guard).
        let _ = sup.enable(EgressTier::InternetRelay, 60, start, wall0, Some(&audit))?;
        assert!(sup.poll_ttl(
            start + Duration::from_secs(2),
            wall0 + 61_000_000_000,
            Some(&audit)
        ));
        assert!(
            !sup.status(start + Duration::from_secs(2), wall0 + 61_000_000_000)
                .active
        );

        let rows = audit.recent_events(20, Some(AuditCategory::ProximityDtn))?;
        assert!(rows.len() >= 4);

        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }
}

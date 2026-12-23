#![forbid(unsafe_code)]

//! Control-plane supervisor for the compute and inference mesh (`design/mesh.md`).
//!
//! Keeps `iroh` and `rustls` completely out of `srxd`. Handles fail-closed `AirgapLocal`
//! exclusion, decoupled `SIGKILL` + bounded OS reap outside SQLite locks, `60 s` monotonic
//! plus wall-clock donor cooldown, atomic rename-before-`BLAKE3` staged blob verification, and
//! safe-Rust donor host health checks.

use serde::{Deserialize, Serialize};
use srx_kernel::{
    AuditCategory, AuditLedger, AuditOutboxEntry, KernelError, LeaseOrigin, OutboxSeq,
    ResourceGrant, ResourceLeaseBroker, ResourceRequest, SlotDecision, to_jcs,
};
use srx_proto::{DonorProfile, EgressTier, MeshHopTrailer, MeshPeerTrustUpdateReq};
use srx_remote::{FederatedDispatchRouter, MeshRetryTracker, PeerRateLimiter};
use srx_store::{AuditStore, KernelStore};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};

use crate::sup::{MESH_DONOR_COOLDOWN_SECS, WORKER_ID_MESH_NET};

/// Maximum donor pause duration accepted by `CMD_MESH_PAUSE` (`24 h`).
pub const MAX_MESH_PAUSE_SECS: u64 = 86_400;

/// Safe-Rust snapshot of donor host battery, thermal, and memory pressure headroom.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DonorHostHealth {
    pub total_ram_mib: Option<u64>,
    pub on_battery: Option<bool>,
    pub memory_pressure_elevated: bool,
}

/// Evaluates donor host health using safe Rust only (`#![forbid(unsafe_code)]`).
pub fn probe_donor_health() -> DonorHostHealth {
    let total_ram_mib = srx_sys::memory::total_memory_bytes()
        .ok()
        .map(|b| b / (1024 * 1024));
    #[cfg(target_os = "linux")]
    let (on_battery, memory_pressure_elevated) = {
        let on_batt = fs::read_to_string("/sys/class/power_supply/AC/online")
            .ok()
            .map(|s| s.trim() == "0");
        let psi_high = fs::read_to_string("/proc/pressure/memory")
            .ok()
            .is_some_and(|s| s.contains("some avg10=") && !s.contains("avg10=0.00"));
        (on_batt, psi_high)
    };
    #[cfg(target_os = "macos")]
    let (on_battery, memory_pressure_elevated) = {
        let on_batt = std::process::Command::new("pmset")
            .args(["-g", "batt"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).contains("Battery Power"));
        (on_batt, false)
    };
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let (on_battery, memory_pressure_elevated) = (None, false);

    DonorHostHealth {
        total_ram_mib,
        on_battery,
        memory_pressure_elevated,
    }
}

fn validate_clean_abs_or_rel_path(path: &Path, label: &str) -> Result<(), String> {
    let text = path.to_string_lossy();
    if path.as_os_str().is_empty()
        || path.components().any(|c| matches!(c, Component::ParentDir))
        || text.chars().any(char::is_control)
    {
        return Err(format!("invalid {label} path"));
    }
    Ok(())
}

/// Atomically renames `staged_path` out of `srx-mesh`'s writable directory BEFORE computing
/// and verifying its `BLAKE3` digest (`design/mesh.md`, `ADR-0016` persistent-mesh amendment).
pub fn verify_staged_blob_atomic(
    staged_path: &Path,
    verified_dir: &Path,
    expected_blake3_hex: &str,
) -> Result<PathBuf, String> {
    validate_clean_abs_or_rel_path(staged_path, "staged_path")?;
    validate_clean_abs_or_rel_path(verified_dir, "verified_dir")?;
    if expected_blake3_hex.len() != 64
        || !expected_blake3_hex
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err("expected_blake3_hex must be 64 lowercase hex chars".to_owned());
    }

    let staged_meta = fs::symlink_metadata(staged_path)
        .map_err(|e| format!("stat staged blob {}: {e}", staged_path.display()))?;
    if staged_meta.file_type().is_symlink() || !staged_meta.file_type().is_file() {
        return Err("staged blob must be a non-symlink regular file".to_owned());
    }

    if let Ok(meta) = fs::symlink_metadata(verified_dir)
        && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
    {
        return Err("verified_dir must be a non-symlink directory".to_owned());
    }
    fs::create_dir_all(verified_dir)
        .map_err(|e| format!("create verified_dir {}: {e}", verified_dir.display()))?;

    let dest = verified_dir.join(format!("{expected_blake3_hex}.blob"));
    fs::rename(staged_path, &dest)
        .map_err(|e| format!("atomic rename out of staging dir failed: {e}"))?;

    let data = match fs::read(&dest) {
        Ok(b) => b,
        Err(e) => {
            let _ = fs::remove_file(&dest);
            return Err(format!("read renamed blob {}: {e}", dest.display()));
        }
    };
    let actual_hex = blake3::hash(&data).to_hex();
    if actual_hex.as_str() != expected_blake3_hex {
        let _ = fs::remove_file(&dest);
        return Err(format!(
            "BLAKE3 digest mismatch after atomic rename: expected {expected_blake3_hex}, got {actual_hex}"
        ));
    }
    Ok(dest)
}

fn record_mesh_audit(
    audit: Option<&AuditStore>,
    event_kind: &str,
    peer_short_id: Option<&str>,
    hold_reason: Option<&str>,
    now_ns: i64,
) {
    let Some(store) = audit else {
        return;
    };
    let payload = serde_json::json!({
        "event_kind": event_kind,
        "peer_short_id": peer_short_id,
        "lease_origin": "local",
        "transport_path": "iroh_mesh",
        "hold_reason": hold_reason,
        "bytes_transferred": 0,
        "duration_ms": 0,
    });
    let Ok(payload_jcs) = to_jcs(&payload) else {
        return;
    };
    let next_seq = store
        .head_hash()
        .map(|(seq, _)| seq.saturating_add(1))
        .unwrap_or(1);
    let _ = store.append_idempotent(&AuditOutboxEntry {
        outbox_seq: OutboxSeq(next_seq),
        event_id: uuid::Uuid::now_v7(),
        category: AuditCategory::MeshEvent,
        actor: WORKER_ID_MESH_NET.0.to_string(),
        payload_jcs,
        created_ns: now_ns,
    });
}

/// Resident daemon supervisor tracking compute-mesh enablement, pauses, cooldowns, and hops.
pub struct MeshSupervisor {
    pub enabled: bool,
    pub donor_profile: DonorProfile,
    pub paused_until_mono: Option<Instant>,
    pub paused_until_ns: Option<i64>,
    pub cooldown_until_mono: Option<Instant>,
    pub cooldown_until_ns: Option<i64>,
    pub relay_utc_day: String,
    pub relay_bytes_today: u64,
    pub router: FederatedDispatchRouter,
    pub rate_limiter: PeerRateLimiter,
    pub retry_tracker: MeshRetryTracker,
    active_worker: Option<Child>,
    peer_trust: BTreeMap<[u8; 16], MeshPeerTrustUpdateReq>,
    job_hops: BTreeMap<String, Vec<MeshHopTrailer>>,
}

impl Default for MeshSupervisor {
    fn default() -> Self {
        Self::new()
    }
}

impl MeshSupervisor {
    /// Creates a default-off, `0 MiB`-RSS `MeshSupervisor`.
    pub fn new() -> Self {
        Self {
            enabled: false,
            donor_profile: DonorProfile::Off,
            paused_until_mono: None,
            paused_until_ns: None,
            cooldown_until_mono: None,
            cooldown_until_ns: None,
            relay_utc_day: "1970-01-01".to_owned(),
            relay_bytes_today: 0,
            router: FederatedDispatchRouter::new(),
            rate_limiter: PeerRateLimiter::default(),
            retry_tracker: MeshRetryTracker::default(),
            active_worker: None,
            peer_trust: BTreeMap::new(),
            job_hops: BTreeMap::new(),
        }
    }

    /// Stops any spawned `srx-mesh` worker process cleanly.
    pub fn stop_worker(&mut self) {
        if let Some(mut child) = self.active_worker.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// Enables compute-mesh mode unless blocked by [`EgressTier::AirgapLocal`].
    pub fn enable(
        &mut self,
        egress: EgressTier,
        now_ns: i64,
        audit: Option<&AuditStore>,
    ) -> Result<serde_json::Value, String> {
        if egress == EgressTier::AirgapLocal {
            self.enabled = false;
            self.stop_worker();
            record_mesh_audit(
                audit,
                "enable_denied_airgap",
                None,
                Some("PolicyDenied"),
                now_ns,
            );
            return Err("compute mesh blocked under AirgapLocal (Cedar inv-15a)".to_owned());
        }
        self.enabled = true;
        if self.donor_profile == DonorProfile::Off {
            self.donor_profile = DonorProfile::Opportunistic;
        }
        record_mesh_audit(audit, "enabled", None, None, now_ns);
        Ok(serde_json::json!({
            "enabled": true,
            "donor_profile": self.donor_profile,
        }))
    }

    /// Disables compute-mesh mode and stops any active `srx-mesh` child process.
    pub fn disable(&mut self, now_ns: i64, audit: Option<&AuditStore>) -> serde_json::Value {
        self.enabled = false;
        self.donor_profile = DonorProfile::Off;
        self.stop_worker();
        record_mesh_audit(audit, "disabled", None, None, now_ns);
        serde_json::json!({
            "enabled": false,
            "iroh_rss_mib": 0,
        })
    }

    /// Fails closed immediately whenever `EgressTier` switches to `AirgapLocal`.
    pub fn on_egress_change(
        &mut self,
        egress: EgressTier,
        now_ns: i64,
        audit: Option<&AuditStore>,
    ) {
        if egress == EgressTier::AirgapLocal && (self.enabled || self.active_worker.is_some()) {
            self.enabled = false;
            self.donor_profile = DonorProfile::Off;
            self.stop_worker();
            record_mesh_audit(audit, "airgap_stopped", None, Some("PolicyDenied"), now_ns);
        }
    }

    /// Pauses donor participation for `duration_secs` (`1..=86_400`).
    pub fn pause(
        &mut self,
        duration_secs: u64,
        now_mono: Instant,
        now_ns: i64,
        audit: Option<&AuditStore>,
    ) -> Result<serde_json::Value, String> {
        if duration_secs == 0 || duration_secs > MAX_MESH_PAUSE_SECS {
            return Err(format!(
                "pause duration must be 1..={MAX_MESH_PAUSE_SECS} s"
            ));
        }
        let until_mono = now_mono + Duration::from_secs(duration_secs);
        let until_ns = now_ns.saturating_add(
            i64::try_from(duration_secs)
                .unwrap_or(0)
                .saturating_mul(1_000_000_000),
        );
        self.paused_until_mono = Some(until_mono);
        self.paused_until_ns = Some(until_ns);
        record_mesh_audit(audit, "paused", None, None, now_ns);
        Ok(serde_json::json!({
            "paused_until_ns": until_ns,
            "duration_secs": duration_secs,
        }))
    }

    /// Starts the `60 s` monotonic + wall-clock donor cooldown after evicting a guest lease.
    pub fn start_cooldown(&mut self, now_mono: Instant, now_ns: i64) {
        self.cooldown_until_mono = Some(now_mono + Duration::from_secs(MESH_DONOR_COOLDOWN_SECS));
        self.cooldown_until_ns =
            Some(now_ns.saturating_add((MESH_DONOR_COOLDOWN_SECS as i64) * 1_000_000_000));
    }

    /// Returns whether the donor is currently in post-eviction cooldown.
    pub fn is_in_cooldown(&self, now_mono: Instant, now_ns: i64) -> bool {
        let mono_active = self
            .cooldown_until_mono
            .is_some_and(|until| now_mono < until);
        let wall_active = self.cooldown_until_ns.is_some_and(|until| now_ns < until);
        mono_active || wall_active
    }

    /// Updates trust tier and capability flags for a paired peer.
    pub fn update_peer_trust(
        &mut self,
        req: MeshPeerTrustUpdateReq,
        now_ns: i64,
        audit: Option<&AuditStore>,
    ) {
        let short_id = format!(
            "{:02x}{:02x}{:02x}{:02x}",
            req.device_id[0], req.device_id[1], req.device_id[2], req.device_id[3]
        );
        self.peer_trust.insert(req.device_id, req);
        record_mesh_audit(audit, "peer_trust_updated", Some(&short_id), None, now_ns);
    }

    /// Returns the number of configured mesh peer trust entries.
    pub fn paired_peer_count(&self) -> usize {
        self.peer_trust.len()
    }

    /// Records one `MeshHopTrailer` for `srx mesh explain <job_id>`.
    pub fn record_job_hop(&mut self, job_id: &str, trailer: MeshHopTrailer) {
        self.job_hops
            .entry(job_id.to_owned())
            .or_default()
            .push(trailer);
    }

    /// Returns a JSON explanation view for `job_id`.
    pub fn explain_job(&self, job_id: &str) -> serde_json::Value {
        let hops = self.job_hops.get(job_id).cloned().unwrap_or_default();
        let hold_reason = hops.last().and_then(|h| h.abort_reason);
        serde_json::json!({
            "job_id": job_id,
            "trace_id": job_id,
            "hops": hops,
            "hold_reason": hold_reason,
        })
    }

    /// Returns a JSON status snapshot matching `srx::mesh::MeshStatusView`.
    pub fn status_json(
        &self,
        now_mono: Instant,
        _now_ns: i64,
        active_leases: usize,
        paired_peers: usize,
    ) -> serde_json::Value {
        let paused_until_ns = match self.paused_until_mono {
            Some(until) if now_mono < until => self.paused_until_ns,
            _ => None,
        };
        serde_json::json!({
            "enabled": self.enabled,
            "donor_profile": self.donor_profile,
            "paused_until_ns": paused_until_ns,
            "relay_utc_day": self.relay_utc_day,
            "relay_bytes_today": self.relay_bytes_today,
            "active_leases": active_leases,
            "paired_peers": paired_peers,
        })
    }

    /// Decoupled preemption admission: never holds the SQLite lock during `SIGKILL`/reap.
    pub fn preempt_and_admit_local<F>(
        &mut self,
        store: &KernelStore,
        req: &ResourceRequest,
        now_mono: Instant,
        now_ns: i64,
        mut reap_victim: F,
    ) -> Result<SlotDecision, KernelError>
    where
        F: FnMut(&ResourceGrant) -> bool,
    {
        match store.request_slot_or_preempt(req, LeaseOrigin::Local, now_ns)? {
            SlotDecision::PreemptRequired { victims } => {
                for victim in &victims {
                    let _reaped = reap_victim(victim);
                    let _ = store.release_slot(victim.grant_id, now_ns);
                }
                self.start_cooldown(now_mono, now_ns);
                store.request_slot_or_preempt(req, LeaseOrigin::Local, now_ns)
            }
            other => Ok(other),
        }
    }
}

impl Drop for MeshSupervisor {
    fn drop(&mut self) {
        self.stop_worker();
    }
}

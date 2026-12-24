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
    ResourceGrant, ResourceLeaseBroker, ResourcePriority, ResourceRequest, SlotDecision, WorkerId,
    to_jcs,
};
use srx_proto::{
    CapacityProbeReq, DonorProfile, EgressTier, HoldReason, MeshHopTrailer, MeshPeerTrustUpdateReq,
    PressureLevel, TryReserveReq, TryReserveResp,
};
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
    heartbeats: BTreeMap<[u8; 16], i64>,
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
            heartbeats: BTreeMap::new(),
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

    /// Hydrates persisted `mesh_peer_trust` rows at daemon startup without emitting audit noise.
    pub fn hydrate_peer_trust(&mut self, rows: Vec<MeshPeerTrustUpdateReq>) {
        for req in rows {
            self.peer_trust.insert(req.device_id, req);
        }
    }

    /// Returns whether an `srx-mesh` worker child process is currently tracked.
    pub fn has_active_worker(&self) -> bool {
        self.active_worker.is_some()
    }

    /// Spawns `srx-mesh` if `bin_path` exists and `egress != AirgapLocal`.
    ///
    /// Returns `Ok(false)` when the optional binary is absent so non-mesh builds stay at `0 MiB` RSS.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_worker_if_present(
        &mut self,
        bin_path: &Path,
        store_dir: &Path,
        data_dir: &Path,
        staging_dir: &Path,
        worker_sock: &Path,
        egress: EgressTier,
        allowed_peers_hex: &[String],
        enable_tensor: bool,
    ) -> Result<bool, String> {
        if egress == EgressTier::AirgapLocal {
            self.stop_worker();
            return Err("compute mesh blocked under AirgapLocal (Cedar inv-15a)".to_owned());
        }
        validate_clean_abs_or_rel_path(bin_path, "bin_path")?;
        validate_clean_abs_or_rel_path(store_dir, "store_dir")?;
        validate_clean_abs_or_rel_path(data_dir, "data_dir")?;
        validate_clean_abs_or_rel_path(staging_dir, "staging_dir")?;
        validate_clean_abs_or_rel_path(worker_sock, "worker_sock")?;
        if !bin_path.is_file() {
            return Ok(false);
        }
        self.stop_worker();
        let egress_str = match egress {
            EgressTier::AirgapLocal => "airgap-local",
            EgressTier::LanVpnMesh => "lan-vpn-mesh",
            EgressTier::InternetRelay => "internet-relay",
        };
        let mut cmd = std::process::Command::new(bin_path);
        cmd.env_clear();
        for key in ["PATH", "HOME", "TMPDIR"] {
            if let Some(val) = std::env::var_os(key) {
                cmd.env(key, val);
            }
        }
        cmd.args(["--store-dir"])
            .arg(store_dir)
            .args(["--data-dir"])
            .arg(data_dir)
            .args(["--staging-dir"])
            .arg(staging_dir)
            .args(["--worker-sock"])
            .arg(worker_sock)
            .args(["--egress", egress_str]);
        for hex in allowed_peers_hex {
            cmd.args(["--allow-peer", hex]);
        }
        if enable_tensor {
            cmd.arg("--enable-tensor");
        }
        cmd.stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        let child = cmd
            .spawn()
            .map_err(|e| format!("spawn srx-mesh worker {}: {e}", bin_path.display()))?;
        self.active_worker = Some(child);
        Ok(true)
    }

    /// Returns the number of configured mesh peer trust entries.
    pub fn paired_peer_count(&self) -> usize {
        self.peer_trust.len()
    }

    fn hex_16(bytes: &[u8; 16]) -> String {
        let mut s = String::with_capacity(32);
        for b in bytes {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }

    fn short_hex(bytes: &[u8; 16]) -> String {
        format!(
            "{:02x}{:02x}{:02x}{:02x}",
            bytes[0], bytes[1], bytes[2], bytes[3]
        )
    }

    fn cooldown_remaining_ms(&self, now_mono: Instant, now_ns: i64) -> u32 {
        let mono_ms = self
            .cooldown_until_mono
            .and_then(|u| u.checked_duration_since(now_mono))
            .map(|d| u32::try_from(d.as_millis()).unwrap_or(u32::MAX))
            .unwrap_or(0);
        let wall_ms = self
            .cooldown_until_ns
            .map(|u| u.saturating_sub(now_ns) / 1_000_000)
            .filter(|ms| *ms > 0)
            .map(|ms| u32::try_from(ms).unwrap_or(u32::MAX))
            .unwrap_or(0);
        mono_ms.max(wall_ms)
    }

    fn is_paused(&self, now_mono: Instant) -> bool {
        self.paused_until_mono.is_some_and(|u| now_mono < u)
    }

    /// Returns JSON peer list for `CMD_MESH_LIST_PEERS` (`0x0B0D`).
    pub fn list_peers_json(&self) -> serde_json::Value {
        let peers: Vec<serde_json::Value> = self
            .peer_trust
            .values()
            .map(|p| {
                serde_json::json!({
                    "peer_short_id": Self::short_hex(&p.device_id),
                    "device_id": Self::hex_16(&p.device_id),
                    "trust_tier": p.trust_tier,
                    "allow_compute": p.allow_compute,
                    "allow_infer": p.allow_infer,
                    "max_cache_mib": p.max_cache_mib,
                    "online": self.enabled,
                    "active_device": if self.enabled { Some("mesh") } else { None },
                })
            })
            .collect();
        serde_json::json!({ "peers": peers })
    }

    /// Selects up to `16` peers for `CMD_MESH_PROBE_PEERS` (`0x0B07`).
    pub fn probe_peers(
        &mut self,
        req: CapacityProbeReq,
        now_ms: u64,
    ) -> Result<serde_json::Value, String> {
        if !self.enabled {
            return Err("compute mesh is disabled".to_owned());
        }
        self.rate_limiter
            .check_probe("local-probe", now_ms)
            .map_err(|e| format!("probe rate limit exceeded: {e}"))?;
        let peer_ids: Vec<String> = self.peer_trust.keys().map(Self::short_hex).collect();
        let selected_peers = self.router.select_mesh_probe_peers(&peer_ids);
        Ok(serde_json::json!({
            "probe_id": Self::hex_16(&req.probe_id),
            "selected_peers": selected_peers,
            "donor_health": probe_donor_health(),
        }))
    }

    /// Reserves a guest donor lease for `CMD_MESH_TRY_RESERVE` (`0x0B08`).
    pub fn try_reserve(
        &mut self,
        store: &KernelStore,
        req: TryReserveReq,
        now_mono: Instant,
        now_ns: i64,
        audit: Option<&AuditStore>,
    ) -> Result<TryReserveResp, String> {
        let short_id = Self::short_hex(&req.peer_device_id);
        if !self.enabled {
            record_mesh_audit(
                audit,
                "reserve_denied_disabled",
                Some(&short_id),
                Some("PolicyDenied"),
                now_ns,
            );
            return Ok(TryReserveResp {
                lease_id: req.lease_id,
                granted: false,
                hold_reason: Some(HoldReason::PolicyDenied),
                cooldown_remaining_ms: 0,
            });
        }
        if self.is_paused(now_mono) || self.is_in_cooldown(now_mono, now_ns) {
            let rem = self.cooldown_remaining_ms(now_mono, now_ns);
            record_mesh_audit(
                audit,
                "reserve_denied_cooldown",
                Some(&short_id),
                Some("DonorCooldown"),
                now_ns,
            );
            return Ok(TryReserveResp {
                lease_id: req.lease_id,
                granted: false,
                hold_reason: Some(HoldReason::DonorCooldown),
                cooldown_remaining_ms: rem,
            });
        }
        let ttl_ns = i64::from(req.ttl_ms).saturating_mul(1_000_000);
        let res_req = ResourceRequest {
            holder_id: WorkerId(uuid::Uuid::from_bytes(req.lease_id)),
            task_id: None,
            priority: ResourcePriority::BackgroundIo,
            cpu_rss_bytes: req.cpu_rss_bytes,
            gpu_vram_bytes: req.gpu_vram_bytes,
            codec_slots: 0,
            ttl_ns,
            parent_grant_id: None,
            enqueued_ns: now_ns,
            pid: None,
            single_gpu_cap: req.gpu_vram_bytes > 0,
        };
        match store
            .request_slot_or_preempt(&res_req, req.origin, now_ns)
            .map_err(|e| format!("try_reserve broker error: {e}"))?
        {
            SlotDecision::Granted(_) => {
                self.heartbeats.insert(req.lease_id, now_ns);
                record_mesh_audit(audit, "lease_reserved", Some(&short_id), None, now_ns);
                Ok(TryReserveResp {
                    lease_id: req.lease_id,
                    granted: true,
                    hold_reason: None,
                    cooldown_remaining_ms: 0,
                })
            }
            SlotDecision::Denied | SlotDecision::PreemptRequired { .. } => {
                record_mesh_audit(
                    audit,
                    "reserve_pool_saturated",
                    Some(&short_id),
                    Some("PoolSaturated"),
                    now_ns,
                );
                Ok(TryReserveResp {
                    lease_id: req.lease_id,
                    granted: false,
                    hold_reason: Some(HoldReason::PoolSaturated),
                    cooldown_remaining_ms: 0,
                })
            }
        }
    }

    /// Cancels an active guest lease for `CMD_MESH_CANCEL_LEASE` (`0x0B09`).
    pub fn cancel_lease(
        &mut self,
        store: &KernelStore,
        lease_id: [u8; 16],
        now_ns: i64,
        audit: Option<&AuditStore>,
    ) -> Result<serde_json::Value, String> {
        self.heartbeats.remove(&lease_id);
        store
            .release_slot(uuid::Uuid::from_bytes(lease_id), now_ns)
            .map_err(|e| format!("cancel_lease failed: {e}"))?;
        let short_id = Self::short_hex(&lease_id);
        record_mesh_audit(audit, "lease_cancelled", Some(&short_id), None, now_ns);
        Ok(serde_json::json!({ "cancelled": true }))
    }

    /// Records a liveness heartbeat for `CMD_MESH_HEARTBEAT` (`0x0B0F`).
    pub fn record_heartbeat(&mut self, lease_id: [u8; 16], now_ns: i64) -> serde_json::Value {
        self.heartbeats.insert(lease_id, now_ns);
        serde_json::json!({ "acked": true, "ttl_ms": 15_000 })
    }

    /// Evicts all active guest leases, clears heartbeats, and starts the `60 s` cooldown.
    pub fn evict_guest_leases(
        &mut self,
        store: &KernelStore,
        now_mono: Instant,
        now_ns: i64,
        audit: Option<&AuditStore>,
    ) -> Result<serde_json::Value, String> {
        let released_leases = store
            .release_active_guest_grants(now_ns)
            .map_err(|e| format!("evict_guest_leases failed: {e}"))?;
        self.heartbeats.clear();
        self.start_cooldown(now_mono, now_ns);
        record_mesh_audit(audit, "evicted", None, Some("DonorPreempted"), now_ns);
        Ok(serde_json::json!({
            "evicted": true,
            "released_leases": released_leases,
            "cooldown_secs": MESH_DONOR_COOLDOWN_SECS,
        }))
    }

    fn gate_dispatch(
        &mut self,
        egress: EgressTier,
        id: &str,
        kind: (&str, &str),
        now_mono: Instant,
        now_ns: i64,
        audit: Option<&AuditStore>,
    ) -> Result<serde_json::Value, String> {
        let (transport_path, event_kind) = kind;
        if egress == EgressTier::AirgapLocal {
            self.on_egress_change(egress, now_ns, audit);
            return Err("compute mesh blocked under AirgapLocal (Cedar inv-15a)".to_owned());
        }
        if !self.enabled {
            return Err("compute mesh is disabled".to_owned());
        }
        if self.is_paused(now_mono) || self.is_in_cooldown(now_mono, now_ns) {
            return Err("donor is paused or in post-eviction cooldown".to_owned());
        }
        let peer_short_id = self
            .peer_trust
            .keys()
            .next()
            .map(Self::short_hex)
            .unwrap_or_else(|| "local".to_owned());
        self.record_job_hop(
            id,
            MeshHopTrailer {
                peer_short_id: peer_short_id.clone(),
                transport_path: transport_path.to_owned(),
                active_device: "pending".to_owned(),
                grammar_mode: "constrained".to_owned(),
                cas_sync_ms: 0,
                queue_ms: 0,
                net_rtt_us: 0,
                compute_ms: 0,
                pressure_level: PressureLevel::Nominal,
                abort_reason: None,
            },
        );
        record_mesh_audit(audit, event_kind, Some(&peer_short_id), None, now_ns);
        Ok(serde_json::json!({
            "accepted": true,
            "id": id,
            "peer_short_id": peer_short_id,
        }))
    }

    /// Gates compute job submission for `CMD_MESH_SUBMIT_JOB` (`0x0B0A`).
    pub fn submit_job_gate(
        &mut self,
        egress: EgressTier,
        job_id: &str,
        now_mono: Instant,
        now_ns: i64,
        audit: Option<&AuditStore>,
    ) -> Result<serde_json::Value, String> {
        self.gate_dispatch(
            egress,
            job_id,
            ("mesh_compute", "job_submitted"),
            now_mono,
            now_ns,
            audit,
        )
    }

    /// Gates inference streaming for `CMD_MESH_STREAM_INFER` (`0x0B0B`).
    pub fn stream_infer_gate(
        &mut self,
        egress: EgressTier,
        request_id: &str,
        now_mono: Instant,
        now_ns: i64,
        audit: Option<&AuditStore>,
    ) -> Result<serde_json::Value, String> {
        self.gate_dispatch(
            egress,
            request_id,
            ("mesh_infer", "infer_stream_accepted"),
            now_mono,
            now_ns,
            audit,
        )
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

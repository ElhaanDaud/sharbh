#![forbid(unsafe_code)]

//! `srxd` blob supervision runtime, exit-before-verify promotion, pre-flight quota/fit checks,
//! independent worker crash quarantine, egress-tightening aborts, and ClientPlane RPC handlers
//! (`ADR-0016`, `design/blobs.md`).

use sha2::{Digest, Sha256};
use srx_collab::bencode::{Bep52FileEntry, encode_bep52_torrent_v2, validate_torrent_rel_path};
use srx_collab::{
    BlobManifestFileRow, CollabDb, blob_manifest_signing_jcs, compute_bep52_merkle_root,
    sanitize_url_for_audit,
};
use srx_kernel::{AuditCategory, AuditLedger, AuditOutboxEntry, BlobConfig, OutboxSeq, to_jcs};
use srx_policy::{CedarPolicyEngine, PolicyContext, PolicyRequest, PolicyVerdict};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, BLOB_POINTER_SCHEMA_VERSION, BlobDigestSet, BlobError,
    BlobExplainRequest, BlobExplainResponse, BlobExportRequest, BlobExportResponse, BlobHints,
    BlobImportRequest, BlobPointerManifest, BlobStatusRequest, BlobStatusResponse, BlobStopRequest,
    BlobSwarmSummary, EgressTier, MIN_BLOB_PIECE_LENGTH, SandboxTier, SessionId, StagedBlobReport,
    SurfaceKind, TrustRank,
};
use srx_sandbox_sys::{
    ChildProcessHandle, apply_nocache_hint, flush_and_drop_page_cache, terminate_process_group,
};
use srx_store::AuditStore;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use uuid::Uuid;

const CRASH_QUARANTINE_LIMIT: usize = 5;
const CRASH_WINDOW_NS: i64 = 60 * 1_000_000_000;
const DEFAULT_WEIGHT_QUOTA_GIB: u32 = 16;
const DEFAULT_CTX_TOKENS: u32 = 8_192;
const VERIFY_BUF_BYTES: usize = 64 * 1024;

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn egress_rank(tier: EgressTier) -> u8 {
    match tier {
        EgressTier::AirgapLocal => 0,
        EgressTier::LanVpnMesh => 1,
        EgressTier::InternetRelay => 2,
    }
}

/// Estimates conservative runtime memory footprint (`MiB`) matching `srx-llm::cas::estimate_model_mib`.
pub fn estimate_model_mib(file_size_bytes: u64, ctx_tokens: u32) -> u32 {
    let weights_mib = file_size_bytes
        .saturating_mul(5)
        .div_ceil(4)
        .div_ceil(1024 * 1024);
    let kv_mib = u64::from(ctx_tokens.div_ceil(1024)).saturating_mul(64);
    u32::try_from(weights_mib.saturating_add(kv_mib)).unwrap_or(u32::MAX)
}

/// Daemon-resident coordinator for content-verified blob distribution (zero `rustls`/`iroh`).
pub struct BlobRuntime {
    state_dir: PathBuf,
    config: BlobConfig,
    collab_db: CollabDb,
    active_fetches: Mutex<BTreeMap<String, BlobSwarmSummary>>,
    crash_windows: Mutex<BTreeMap<[u8; 16], Vec<i64>>>,
    active_workers: Mutex<Vec<ChildProcessHandle>>,
}

impl BlobRuntime {
    /// Opens `<state_dir>/srx-collab.db` and removes orphaned staging slots under
    /// `<state_dir>/blobs/.staging/`.
    pub fn open(state_dir: PathBuf, config: BlobConfig) -> Result<Self, String> {
        let collab_path = state_dir.join("srx-collab.db");
        let collab_db =
            CollabDb::open(&collab_path).map_err(|e| format!("open srx-collab.db: {e}"))?;
        let runtime = Self {
            state_dir,
            config,
            collab_db,
            active_fetches: Mutex::new(BTreeMap::new()),
            crash_windows: Mutex::new(BTreeMap::new()),
            active_workers: Mutex::new(Vec::new()),
        };
        let _ = runtime.gc_orphan_staging()?;
        Ok(runtime)
    }

    /// Unified platform data directory for general CAS blobs (`<state_dir>/blobs`).
    pub fn blobs_dir(&self) -> PathBuf {
        self.state_dir.join("blobs")
    }

    /// Flat staging root directory (`<state_dir>/blobs/.staging`).
    pub fn staging_root(&self) -> PathBuf {
        self.blobs_dir().join(".staging")
    }

    /// Unified platform data directory for `WeightCasStore` (`<state_dir>/weights`).
    pub fn weights_dir(&self) -> PathBuf {
        self.state_dir.join("weights")
    }

    /// Removes orphaned entries under `<state_dir>/blobs/.staging/` without following symlinks.
    pub fn gc_orphan_staging(&self) -> Result<usize, String> {
        let root = self.staging_root();
        let meta = match fs::symlink_metadata(&root) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
            Err(e) => return Err(format!("stat staging root: {e}")),
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err("staging root must be a regular non-symlink directory".to_owned());
        }
        let mut removed = 0usize;
        let entries = fs::read_dir(&root).map_err(|e| format!("read staging root: {e}"))?;
        for entry_res in entries {
            let entry = entry_res.map_err(|e| format!("read staging entry: {e}"))?;
            let path = entry.path();
            let ft = entry
                .file_type()
                .map_err(|e| format!("stat staging entry: {e}"))?;
            if ft.is_dir() && !ft.is_symlink() {
                fs::remove_dir_all(&path).map_err(|e| format!("rm orphan staging dir: {e}"))?;
            } else {
                fs::remove_file(&path).map_err(|e| format!("rm orphan staging file: {e}"))?;
            }
            removed += 1;
        }
        Ok(removed)
    }

    /// Pre-flight policy, quota, and conservative LLM fit check before spawning downloads.
    pub fn preflight_fetch(
        &self,
        total_bytes: u64,
        is_model_gguf: bool,
        weight_quota_gib: Option<u32>,
        host_total_bytes: Option<u64>,
    ) -> Result<(), BlobError> {
        if !self.config.enabled {
            return Err(BlobError::PolicyDenied(
                "blob distribution disabled by [collab.blob] enabled = false".to_owned(),
            ));
        }
        if total_bytes > self.config.max_fetch_bytes {
            return Err(BlobError::QuotaExceeded {
                requested_bytes: total_bytes,
                cap_bytes: self.config.max_fetch_bytes,
            });
        }
        if total_bytes > self.config.cas_quota_bytes {
            return Err(BlobError::QuotaExceeded {
                requested_bytes: total_bytes,
                cap_bytes: self.config.cas_quota_bytes,
            });
        }
        if is_model_gguf {
            let q_bytes = u64::from(weight_quota_gib.unwrap_or(DEFAULT_WEIGHT_QUOTA_GIB))
                .saturating_mul(1_073_741_824);
            if total_bytes > q_bytes {
                return Err(BlobError::QuotaExceeded {
                    requested_bytes: total_bytes,
                    cap_bytes: q_bytes,
                });
            }
            if let Some(host_bytes) = host_total_bytes {
                let est_bytes = u64::from(estimate_model_mib(total_bytes, DEFAULT_CTX_TOKENS))
                    .saturating_mul(1_048_576);
                if est_bytes > host_bytes {
                    return Err(BlobError::QuotaExceeded {
                        requested_bytes: est_bytes,
                        cap_bytes: host_bytes,
                    });
                }
            }
        }
        Ok(())
    }

    /// Registers an active fetch keyed by `root_digest`. Returns `false` if already in flight.
    pub fn begin_fetch_dedup(&self, summary: BlobSwarmSummary) -> Result<bool, String> {
        let mut map = self
            .active_fetches
            .lock()
            .map_err(|_| "active_fetches poisoned".to_owned())?;
        if map.contains_key(&summary.root_digest) {
            return Ok(false);
        }
        map.insert(summary.root_digest.clone(), summary);
        Ok(true)
    }

    /// Marks an in-flight fetch completed/stopped.
    pub fn finish_fetch(&self, root_digest: &str) {
        if let Ok(mut map) = self.active_fetches.lock() {
            map.remove(root_digest);
        }
    }

    /// Registers a spawned worker handle for egress-tightening termination.
    pub fn register_worker(&self, handle: ChildProcessHandle) -> Result<(), String> {
        self.active_workers
            .lock()
            .map_err(|_| "active_workers poisoned".to_owned())?
            .push(handle);
        Ok(())
    }

    /// Immediately terminates active blob workers when `EgressTier` tightens.
    pub fn on_egress_tier_tightened(&self, old: EgressTier, new: EgressTier) -> usize {
        if egress_rank(new) >= egress_rank(old) {
            return 0;
        }
        let mut killed = 0usize;
        if let Ok(mut workers) = self.active_workers.lock() {
            for mut handle in workers.drain(..) {
                let _ = terminate_process_group(&mut handle, Duration::from_millis(250));
                killed += 1;
            }
        }
        if let Ok(mut fetches) = self.active_fetches.lock() {
            fetches.clear();
        }
        killed
    }

    /// Records a worker crash keyed independently by `worker_id` (`5` crashes in `60 s`).
    pub fn record_worker_crash(&self, worker_id: [u8; 16], now_ns: i64) -> Result<bool, String> {
        let mut map = self
            .crash_windows
            .lock()
            .map_err(|_| "crash_windows poisoned".to_owned())?;
        let history = map.entry(worker_id).or_default();
        let cutoff = now_ns.saturating_sub(CRASH_WINDOW_NS);
        history.retain(|ts| *ts > cutoff);
        history.push(now_ns);
        Ok(history.len() >= CRASH_QUARANTINE_LIMIT)
    }

    /// Returns `true` when `worker_id` is currently quarantined (`>= 5` crashes in `60 s`).
    pub fn is_quarantined(&self, worker_id: [u8; 16], now_ns: i64) -> bool {
        let Ok(mut map) = self.crash_windows.lock() else {
            return true;
        };
        let Some(history) = map.get_mut(&worker_id) else {
            return false;
        };
        let cutoff = now_ns.saturating_sub(CRASH_WINDOW_NS);
        history.retain(|ts| *ts > cutoff);
        history.len() >= CRASH_QUARANTINE_LIMIT
    }

    /// Exit-before-verify promotion (`ADR-0016`): ensures `worker` has exited (reaped) before
    /// verifying staged digests in one cache-bypassed pass, applying `0400`, moving atomically
    /// into `<state_dir>/blobs/blake3/<hex>`, persisting `srx-collab.db` file-tree rows, and
    /// appending `AuditCategory::BlobTransfer` to `srx-audit.db`.
    pub fn promote_staged_blob(
        &self,
        worker: Option<&mut ChildProcessHandle>,
        report: &StagedBlobReport,
        audit: &AuditStore,
        now_ns: i64,
    ) -> Result<Vec<PathBuf>, BlobError> {
        if let Some(handle) = worker
            && handle
                .try_wait()
                .map_err(|e| BlobError::Io(format!("check worker exit: {e}")))?
                .is_none()
        {
            terminate_process_group(handle, Duration::from_millis(500))
                .map_err(|e| BlobError::Io(format!("reap worker before verify: {e}")))?;
        }

        let cas_root = self.blobs_dir().join("blake3");
        fs::create_dir_all(&cas_root).map_err(|e| BlobError::Io(format!("create CAS dir: {e}")))?;

        let manifest_root_bytes = decode_hex_32(&report.manifest.digests.btmh_sha256)?;
        let meta_b3 = match &report.manifest.torrent_meta_blake3 {
            Some(h) => Some(decode_hex_32(h)?),
            None => None,
        };

        let mut db_rows = Vec::with_capacity(report.files.len());
        let mut promoted = Vec::with_capacity(report.files.len());
        let mut whole_b3 = blake3::Hasher::new();
        let mut whole_sha = Sha256::new();
        let mut total_bytes = 0u64;
        let single_file = report.files.len() == 1;

        for sf in &report.files {
            let clean_rel = validate_torrent_rel_path(&sf.rel_path)
                .map_err(|e| BlobError::InvalidPath(e.to_string()))?;
            let slot_path = Path::new(&sf.staging_slot);
            let meta = fs::symlink_metadata(slot_path)
                .map_err(|e| BlobError::Io(format!("stat staging slot: {e}")))?;
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(BlobError::InvalidPath(
                    "staging slot must be a regular non-symlink file".to_owned(),
                ));
            }
            let mut f = OpenOptions::new()
                .read(true)
                .open(slot_path)
                .map_err(|e| BlobError::Io(format!("open staging slot: {e}")))?;
            let _ = apply_nocache_hint(&f);

            let mut file_b3 = blake3::Hasher::new();
            let mut buf = [0u8; VERIFY_BUF_BYTES];
            let mut file_bytes = 0u64;
            let mut raw_single = if single_file {
                Vec::with_capacity(
                    usize::try_from(sf.byte_len)
                        .unwrap_or(0)
                        .min(16 * 1024 * 1024),
                )
            } else {
                Vec::new()
            };
            loop {
                let n = f
                    .read(&mut buf)
                    .map_err(|e| BlobError::Io(format!("read staging slot: {e}")))?;
                if n == 0 {
                    break;
                }
                file_b3.update(&buf[..n]);
                whole_b3.update(&buf[..n]);
                whole_sha.update(&buf[..n]);
                if single_file && raw_single.len() + n <= 64 * 1024 * 1024 {
                    raw_single.extend_from_slice(&buf[..n]);
                }
                file_bytes = file_bytes.saturating_add(n as u64);
            }
            let _ = flush_and_drop_page_cache(&f, 0, file_bytes);
            drop(f);

            if file_bytes != sf.byte_len {
                let _ = fs::remove_file(slot_path);
                return Err(BlobError::PointerEquivocation);
            }

            if single_file {
                let actual_b3 = hex_lower(file_b3.finalize().as_bytes());
                if actual_b3 != report.manifest.digests.iroh_blake3 {
                    let _ = fs::remove_file(slot_path);
                    return Err(BlobError::PointerEquivocation);
                }
                if !raw_single.is_empty() || file_bytes == 0 {
                    let actual_merkle = hex_lower(&compute_bep52_merkle_root(
                        &raw_single,
                        report.manifest.piece_length as usize,
                    ));
                    if actual_merkle != report.manifest.digests.btmh_sha256 {
                        let _ = fs::remove_file(slot_path);
                        return Err(BlobError::PointerEquivocation);
                    }
                }
            }

            let file_digest = *file_b3.finalize().as_bytes();
            let digest_hex = hex_lower(&file_digest);
            let dest = cas_root.join(&digest_hex);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(slot_path, fs::Permissions::from_mode(0o400))
                    .map_err(|e| BlobError::Io(format!("chmod 0400 staging slot: {e}")))?;
            }
            fs::rename(slot_path, &dest)
                .map_err(|e| BlobError::Io(format!("atomic rename to CAS: {e}")))?;

            db_rows.push(BlobManifestFileRow {
                manifest_root: manifest_root_bytes,
                file_idx: sf.file_idx,
                rel_path: clean_rel,
                byte_len: file_bytes,
                cas_digest: file_digest,
                torrent_meta_blake3: meta_b3,
            });
            promoted.push(dest);
            total_bytes = total_bytes.saturating_add(file_bytes);
        }

        let agg_b3 = hex_lower(whole_b3.finalize().as_bytes());
        let agg_sha = hex_lower(&whole_sha.finalize());
        if total_bytes != report.manifest.total_bytes
            || agg_b3 != report.manifest.digests.iroh_blake3
        {
            return Err(BlobError::PointerEquivocation);
        }
        if let Some(expected_sha) = &report.manifest.digests.file_sha256
            && &agg_sha != expected_sha
        {
            return Err(BlobError::PointerEquivocation);
        }

        self.collab_db
            .put_blob_manifest_files(&db_rows)
            .map_err(|e| BlobError::Io(format!("persist blob_manifest_files: {e}")))?;

        let sanitized_hosts: Vec<String> = report
            .audit
            .tracker_hosts_sanitized
            .iter()
            .map(|h| sanitize_url_for_audit(h))
            .collect();
        let ext_val = serde_json::json!({
            "manifest_name": report.manifest.name,
            "iroh_blake3": report.manifest.digests.iroh_blake3,
            "dht_packets_sent": report.audit.dht_packets_sent,
            "pex_peers_exchanged": report.audit.pex_peers_exchanged,
            "lsd_packets_sent": report.audit.lsd_packets_sent,
            "ssrf_tracker_blocks": report.audit.ssrf_tracker_blocks,
            "byzantine_pieces_dropped": report.audit.byzantine_pieces_dropped,
            "egress_enforcement": report.audit.egress_enforcement,
            "tracker_hosts_sanitized": sanitized_hosts,
        });
        let ext_jcs = to_jcs(&ext_val).map_err(|e| BlobError::Io(format!("ext_jcs: {e}")))?;
        let entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::now_v7(),
            category: AuditCategory::BlobTransfer,
            actor: "srxd".to_owned(),
            payload_jcs: ext_jcs,
            created_ns: now_ns,
        };
        audit
            .append_idempotent(&entry)
            .map_err(|e| BlobError::Io(format!("append blob audit: {e}")))?;

        Ok(promoted)
    }

    /// Imports a local regular file into `<state_dir>/blobs/blake3/<hex>` and returns its manifest.
    pub fn import_local_artifact(
        &self,
        req: &BlobImportRequest,
    ) -> Result<BlobPointerManifest, String> {
        let src = Path::new(&req.source_path);
        let meta = fs::symlink_metadata(src).map_err(|e| format!("stat import source: {e}"))?;
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            return Err("import source must be a regular non-symlink file".to_owned());
        }
        let bytes = fs::read(src).map_err(|e| format!("read import source: {e}"))?;
        let b3 = *blake3::hash(&bytes).as_bytes();
        let merkle = compute_bep52_merkle_root(&bytes, MIN_BLOB_PIECE_LENGTH as usize);
        let sha_hex = hex_lower(&Sha256::digest(&bytes));
        let b3_hex = hex_lower(&b3);
        let merkle_hex = hex_lower(&merkle);

        let cas_root = self.blobs_dir().join("blake3");
        fs::create_dir_all(&cas_root).map_err(|e| format!("create CAS dir: {e}"))?;
        let dest = cas_root.join(&b3_hex);
        if !dest.exists() {
            fs::write(&dest, &bytes).map_err(|e| format!("write CAS blob: {e}"))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&dest, fs::Permissions::from_mode(0o400));
            }
        }

        let row = BlobManifestFileRow {
            manifest_root: merkle,
            file_idx: 0,
            rel_path: validate_torrent_rel_path(&req.name).map_err(|e| e.to_string())?,
            byte_len: bytes.len() as u64,
            cas_digest: b3,
            torrent_meta_blake3: None,
        };
        self.collab_db
            .put_blob_manifest_files(&[row])
            .map_err(|e| format!("persist import manifest row: {e}"))?;

        let manifest = BlobPointerManifest {
            schema_version: BLOB_POINTER_SCHEMA_VERSION,
            name: req.name.clone(),
            private: req.private,
            total_bytes: bytes.len() as u64,
            piece_length: MIN_BLOB_PIECE_LENGTH,
            file_count: 1,
            artifact_kind: req.artifact_kind,
            digests: BlobDigestSet {
                btmh_sha256: merkle_hex,
                iroh_blake3: b3_hex,
                btih_sha1: None,
                file_sha256: Some(sha_hex),
            },
            torrent_meta_blake3: None,
            hints: BlobHints::default(),
            sshsig: None,
        };
        let _ = blob_manifest_signing_jcs(&manifest).map_err(|e| e.to_string())?;
        Ok(manifest)
    }

    /// Exports a deterministic `BEP 52` `.torrent` file from persisted `srx-collab.db` rows.
    pub fn export_torrent(&self, req: &BlobExportRequest) -> Result<BlobExportResponse, String> {
        let root = decode_hex_32(&req.name).map_err(|e| format!("{e:?}"))?;
        let rows = self
            .collab_db
            .list_blob_manifest_files(&root)
            .map_err(|e| format!("list_blob_manifest_files: {e}"))?;
        if rows.is_empty() {
            return Err("manifest not found in srx-collab.db".to_owned());
        }
        let files: Vec<Bep52FileEntry> = rows
            .iter()
            .map(|r| Bep52FileEntry {
                rel_path: r.rel_path.clone(),
                byte_len: r.byte_len,
                pieces_root: Some(r.cas_digest),
            })
            .collect();
        let torrent_bytes = encode_bep52_torrent_v2(
            &rows[0].rel_path,
            true,
            MIN_BLOB_PIECE_LENGTH,
            &files,
            &BTreeMap::new(),
        )
        .map_err(|e| format!("encode_bep52_torrent_v2: {e}"))?;
        fs::write(&req.out_path, &torrent_bytes).map_err(|e| format!("write .torrent: {e}"))?;
        Ok(BlobExportResponse {
            out_path: req.out_path.clone(),
            bytes: torrent_bytes.len() as u64,
            btmh_sha256: hex_lower(&root),
        })
    }

    /// Evaluates `Cedar` `inv-12a..12d` for a target and counts stripped advisory hints.
    pub fn explain_target(
        &self,
        req: &BlobExplainRequest,
        egress_tier: EgressTier,
        policy: &CedarPolicyEngine,
        now_ns: i64,
    ) -> Result<BlobExplainResponse, String> {
        let is_public = req.target.starts_with("magnet:") || req.target.starts_with("https://");
        let ctx = PolicyContext {
            session_id: SessionId([0u8; 16]),
            autonomy_mode: AutonomyMode::PairXp,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier,
            agent_mode: AgentMode::Build,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            target_is_pinned_llm_provider: false,
            source_trust_rank: TrustRank::RepoUnverified,
            action_risk: ActionRisk::ExternalMutation,
            human_approved: false,
            hardware_biometric_verified: false,
            voice_confirmed: false,
            has_verified_tier3_override: false,
            pinned_allowlist_match: false,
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
        };
        let decision = policy
            .evaluate_with_blob_attrs(
                &PolicyRequest {
                    principal_type: "User".to_owned(),
                    principal_id: "operator".to_owned(),
                    action: "FetchBlob".to_owned(),
                    resource_type: "Repo".to_owned(),
                    resource_id: sanitize_url_for_audit(&req.target),
                    context: ctx,
                },
                is_public,
                now_ns,
            )
            .map_err(|e| format!("policy explain failed: {e}"))?;
        let (allowed, reason) = match decision.verdict {
            PolicyVerdict::Permit => (true, "permitted".to_owned()),
            PolicyVerdict::RequireApproval { advice_reason } => (false, advice_reason),
            PolicyVerdict::RequireDeclassification { rule_id, .. } => (false, rule_id),
            PolicyVerdict::Forbid { rule_id } => (false, rule_id),
        };
        let stripped_hints = u32::from(req.target.contains("tr="));
        Ok(BlobExplainResponse {
            target: sanitize_url_for_audit(&req.target),
            egress_tier,
            allowed,
            reason,
            stripped_hints,
        })
    }

    /// Returns active blob swarm summaries.
    pub fn status(&self, req: &BlobStatusRequest) -> BlobStatusResponse {
        let active = self
            .active_fetches
            .lock()
            .map(|m| {
                m.values()
                    .filter(|s| req.name.as_deref().is_none_or(|n| s.name == n))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        BlobStatusResponse { active }
    }

    /// Stops a tracked active blob transfer by name or digest.
    pub fn stop(&self, req: &BlobStopRequest) {
        if let Ok(mut map) = self.active_fetches.lock() {
            map.retain(|k, v| k != &req.id && v.name != req.id);
        }
    }
}

fn decode_hex_32(s: &str) -> Result<[u8; 32], BlobError> {
    if s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(BlobError::InvalidPath("expected 64-hex digest".to_owned()));
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16)
            .map_err(|_| BlobError::InvalidPath("invalid hex byte".to_owned()))?;
    }
    Ok(out)
}

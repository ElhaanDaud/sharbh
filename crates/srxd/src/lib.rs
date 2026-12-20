#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Resident `srxd` control-plane daemon (`< 50 MB` idle RSS, `< 150 ms` cold start).

use serde::{Deserialize, Serialize};
use srx_kernel::{
    AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, ConfigResolver,
    DefaultConfigResolver, DefaultPlanEngine, OutboxRelay, OutboxSeq, PlanEngine, SecurityAxes,
    to_jcs,
};
use srx_policy::{CedarPolicyEngine, PolicyDecision, PolicyEngine, PolicyRequest, PolicyVerdict};
use srx_proto::{
    AutonomyMode, ClientHello, EgressTier, HandshakeAuth, PlanItemSummary, ProtoVersion, Ready,
    RpcEnvelope, SandboxTier, ServerHello, SessionId, SocketPlane,
};
use srx_sandbox::{DoctorReport, LocalSandboxProvider, run_doctor_probes};
use srx_store::{AuditStore, KernelStore, SqliteOutboxRelay};
use srx_sys::{AdvisoryFileLock, ConfinedDir, FileLock, NativeFs, OsClock, OsFs, SystemClock};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use thiserror::Error;

/// Normative `srxd` RPC command kinds (`RpcEnvelope::kind`).
pub const CMD_PING: u16 = 0x0010;
pub const CMD_DOCTOR: u16 = 0x0011;
pub const CMD_CONFIG_SHOW: u16 = 0x0012;
pub const CMD_POLICY_EVAL: u16 = 0x0013;
pub const CMD_PLAN_GRAPH: u16 = 0x0014;
pub const CMD_HOOK_STATUS: u16 = 0x0015;
pub const CMD_SHUTDOWN: u16 = 0x0016;

/// Current wire protocol version spoken by `srxd`.
pub const DAEMON_PROTO_VERSION: ProtoVersion = ProtoVersion { major: 1, minor: 0 };

/// Runtime startup configuration for `srxd`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DaemonConfig {
    pub state_dir: PathBuf,
    pub workspace_root: PathBuf,
    pub cli_overrides_jcs: Option<String>,
}

impl DaemonConfig {
    /// Returns zero-config defaults safe with zero `.srx/` files and zero Docker.
    pub fn zero_config(state_dir: PathBuf, workspace_root: PathBuf) -> Self {
        Self {
            state_dir,
            workspace_root,
            cli_overrides_jcs: None,
        }
    }
}

/// Status payload returned by `CMD_PING`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DaemonStatus {
    pub version: String,
    pub proto_major: u16,
    pub proto_minor: u16,
    pub uptime_ms: u64,
    pub autonomy_mode: AutonomyMode,
    pub sandbox_tier: SandboxTier,
    pub egress_tier: EgressTier,
    pub audit_rows: u64,
    pub pending_outbox: u64,
}

/// Nonce-authenticated hook status report (`FF-123`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HookStatusUpdate {
    pub session_id: SessionId,
    pub state: String,
    pub recorded_ns: i64,
}

/// Error returned by `srxd` runtime operations.
#[derive(Debug, Error)]
pub enum DaemonError {
    #[error("daemon lock is already held: {0}")]
    AlreadyRunning(String),
    #[error("daemon I/O failed: {0}")]
    Io(String),
    #[error("storage error: {0}")]
    Store(String),
    #[error("policy error: {0}")]
    Policy(String),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("invalid RPC request: {0}")]
    BadRequest(String),
    #[error("unauthorized plane for command {0:#06x}")]
    UnauthorizedPlane(u16),
}

/// Single-process resident control-plane runtime.
pub struct DaemonRuntime {
    pub config: DaemonConfig,
    pub axes: SecurityAxes,
    pub client_sock: PathBuf,
    pub admin_sock: PathBuf,
    started_at: Instant,
    next_audit_seq: AtomicU64,
    _lock: AdvisoryFileLock,
    kernel_db: Mutex<KernelStore>,
    audit_db: Mutex<AuditStore>,
    policy: CedarPolicyEngine,
    _sandbox: LocalSandboxProvider,
    hook_states: Mutex<BTreeMap<[u8; 16], HookStatusUpdate>>,
}

impl DaemonRuntime {
    /// Opens SQLite stores, acquires the daemon lock, and resolves fail-closed config.
    pub fn open(config: DaemonConfig) -> Result<Self, DaemonError> {
        std::fs::create_dir_all(&config.state_dir).map_err(|e| DaemonError::Io(e.to_string()))?;
        let state_meta = std::fs::symlink_metadata(&config.state_dir)
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        if state_meta.file_type().is_symlink() || !state_meta.file_type().is_dir() {
            return Err(DaemonError::Io("state_dir cannot be a symlink".to_owned()));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = std::fs::Permissions::from_mode(0o700);
            std::fs::set_permissions(&config.state_dir, perms)
                .map_err(|e| DaemonError::Io(e.to_string()))?;
        }

        let lock_path = config.state_dir.join("srxd.lock");
        let lock = AdvisoryFileLock::new();
        let acquired = lock
            .try_lock_exclusive(&lock_path.to_string_lossy())
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        if !acquired {
            return Err(DaemonError::AlreadyRunning(lock_path.display().to_string()));
        }

        let kernel_path = config.state_dir.join("srx-kernel.db");
        let audit_path = config.state_dir.join("srx-audit.db");
        let kernel_db =
            KernelStore::open(&kernel_path).map_err(|e| DaemonError::Store(e.to_string()))?;
        let audit_db = AuditStore::open(&audit_path, BreakerConfig::default())
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let (head_seq, _) = audit_db
            .head_hash()
            .map_err(|e| DaemonError::Store(e.to_string()))?;

        let resolver = DefaultConfigResolver;
        let axes = resolver
            .resolve(None, config.cli_overrides_jcs.as_deref(), None, None, false)
            .map_err(|e| DaemonError::Config(e.to_string()))?;

        let policy =
            CedarPolicyEngine::new([0u8; 32]).map_err(|e| DaemonError::Policy(e.to_string()))?;

        let client_sock = config.state_dir.join("client.sock");
        let admin_sock = config.state_dir.join("admin.sock");

        Ok(Self {
            config,
            axes,
            client_sock,
            admin_sock,
            started_at: Instant::now(),
            next_audit_seq: AtomicU64::new(head_seq.saturating_add(1)),
            _lock: lock,
            kernel_db: Mutex::new(kernel_db),
            audit_db: Mutex::new(audit_db),
            policy,
            _sandbox: LocalSandboxProvider::default(),
            hook_states: Mutex::new(BTreeMap::new()),
        })
    }

    /// Evaluates the two-step greeting for local IPC connections.
    pub fn handshake(hello: &ClientHello) -> Result<(ServerHello, Ready), DaemonError> {
        let min_pair = (hello.min_ver.major, hello.min_ver.minor);
        let max_pair = (hello.max_ver.major, hello.max_ver.minor);
        let daemon_pair = (DAEMON_PROTO_VERSION.major, DAEMON_PROTO_VERSION.minor);
        if min_pair > max_pair {
            return Err(DaemonError::BadRequest(
                "protocol version range inverted (min_ver > max_ver)".to_owned(),
            ));
        }
        if daemon_pair < min_pair || daemon_pair > max_pair {
            return Err(DaemonError::BadRequest(
                "protocol version outside client supported range".to_owned(),
            ));
        }
        if !matches!(
            hello.auth,
            HandshakeAuth::OsPeerCredOnly
                | HandshakeAuth::CapabilityTokenDigest(_)
                | HandshakeAuth::ReconnectChallenge
        ) {
            return Err(DaemonError::BadRequest("unsupported auth mode".to_owned()));
        }
        let negotiated = ProtoVersion {
            major: DAEMON_PROTO_VERSION.major,
            minor: DAEMON_PROTO_VERSION.minor,
        };
        let mut daemon_nonce = [0u8; 32];
        for i in 0..4usize {
            use std::collections::hash_map::RandomState;
            use std::hash::{BuildHasher, Hasher};
            let mut h = RandomState::new().build_hasher();
            h.write_usize(i);
            h.write_u32(std::process::id());
            h.write(uuid::Uuid::now_v7().as_bytes());
            let chunk = h.finish().to_le_bytes();
            daemon_nonce[i * 8..(i + 1) * 8].copy_from_slice(&chunk);
        }
        if daemon_nonce == [0u8; 32] {
            daemon_nonce[0] = 1;
        }
        let server_hello = ServerHello {
            negotiated,
            daemon_nonce,
            requires_reconnect_mac: false,
            session_caps: hello.client_caps,
        };
        let ready = Ready {
            negotiated,
            reconnect_mac: None,
        };
        Ok((server_hello, ready))
    }

    /// Dispatches one JSON-body `RpcEnvelope` on the given socket plane.
    ///
    /// Returns `(response_json_bytes, should_shutdown)`.
    pub fn handle_rpc(
        &self,
        plane: SocketPlane,
        env: &RpcEnvelope,
    ) -> Result<(Vec<u8>, bool), DaemonError> {
        match env.kind {
            CMD_PING => {
                let status = self.status()?;
                let bytes =
                    serde_json::to_vec(&status).map_err(|e| DaemonError::Io(e.to_string()))?;
                Ok((bytes, false))
            }
            CMD_DOCTOR => {
                let report: DoctorReport = run_doctor_probes();
                let bytes =
                    serde_json::to_vec(&report).map_err(|e| DaemonError::Io(e.to_string()))?;
                Ok((bytes, false))
            }
            CMD_CONFIG_SHOW => {
                let bytes =
                    serde_json::to_vec(&self.axes).map_err(|e| DaemonError::Io(e.to_string()))?;
                Ok((bytes, false))
            }
            CMD_POLICY_EVAL => {
                let req: PolicyRequest = serde_json::from_slice(&env.body_bytes)
                    .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
                let decision = self.evaluate_and_audit(&req)?;
                let bytes =
                    serde_json::to_vec(&decision).map_err(|e| DaemonError::Io(e.to_string()))?;
                Ok((bytes, false))
            }
            CMD_PLAN_GRAPH => {
                let mermaid = self.render_plan_graph(&self.config.workspace_root)?;
                Ok((mermaid.into_bytes(), false))
            }
            CMD_HOOK_STATUS => {
                const MAX_TRACKED_HOOK_SESSIONS: usize = 1024;
                let update: HookStatusUpdate = serde_json::from_slice(&env.body_bytes)
                    .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
                if update.state.is_empty()
                    || update.state.len() > 64
                    || !update
                        .state
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                {
                    return Err(DaemonError::BadRequest(
                        "invalid hook status state".to_owned(),
                    ));
                }
                let mut guard = self
                    .hook_states
                    .lock()
                    .map_err(|_| DaemonError::Io("hook map poisoned".to_owned()))?;
                if !guard.contains_key(&update.session_id.0)
                    && guard.len() >= MAX_TRACKED_HOOK_SESSIONS
                    && let Some(oldest_key) = guard
                        .iter()
                        .min_by_key(|(_, v)| v.recorded_ns)
                        .map(|(k, _)| *k)
                {
                    guard.remove(&oldest_key);
                }
                guard.insert(update.session_id.0, update.clone());
                let bytes =
                    serde_json::to_vec(&update).map_err(|e| DaemonError::Io(e.to_string()))?;
                Ok((bytes, false))
            }
            CMD_SHUTDOWN => {
                if plane != SocketPlane::Admin {
                    return Err(DaemonError::UnauthorizedPlane(CMD_SHUTDOWN));
                }
                let _ = self.drain_outbox()?;
                Ok((b"{\"status\":\"stopping\"}".to_vec(), true))
            }
            other => Err(DaemonError::BadRequest(format!(
                "unknown RPC kind {other:#06x}"
            ))),
        }
    }

    /// Evaluates one `PolicyRequest` and appends an immutable row to `srx-audit.db`.
    pub fn evaluate_and_audit(&self, req: &PolicyRequest) -> Result<PolicyDecision, DaemonError> {
        let now_ns = SystemClock.now_ns();
        let decision = match self.policy.evaluate(req, now_ns) {
            Ok(d) => d,
            Err(err) => PolicyDecision {
                verdict: PolicyVerdict::Forbid {
                    rule_id: format!("policy_error:{err}"),
                },
                cedar_allow: false,
                cedar_forbid: true,
                advice_tags: std::collections::BTreeSet::new(),
                determining_policy_ids: Vec::new(),
                deny_reason: Some(err.to_string()),
            },
        };
        let payload = serde_json::json!({
            "action": req.action,
            "principal_type": req.principal_type,
            "resource_type": req.resource_type,
            "verdict": format!("{:?}", decision.verdict),
        });
        let payload_jcs = to_jcs(&payload).map_err(|e| DaemonError::Io(e.to_string()))?;
        let seq = self.next_audit_seq.fetch_add(1, Ordering::AcqRel);
        let entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(seq),
            event_id: uuid::Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: format!("{}:{}", req.principal_type, req.principal_id),
            payload_jcs,
            created_ns: now_ns,
        };
        let audit = self
            .audit_db
            .lock()
            .map_err(|_| DaemonError::Store("audit lock poisoned".to_owned()))?;
        audit
            .append_idempotent(&entry)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(decision)
    }

    /// Drains pending `audit_outbox` rows from `srx-kernel.db` into `srx-audit.db`.
    pub fn drain_outbox(&self) -> Result<u64, DaemonError> {
        let kernel = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel lock poisoned".to_owned()))?;
        let audit = self
            .audit_db
            .lock()
            .map_err(|_| DaemonError::Store("audit lock poisoned".to_owned()))?;
        let relay = SqliteOutboxRelay::new(&kernel, &audit);
        relay
            .drain_batch(64, SystemClock.now_ns())
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    /// Verifies the full hash chain inside `srx-audit.db`.
    pub fn verify_audit_chain(&self) -> Result<u64, DaemonError> {
        let audit = self
            .audit_db
            .lock()
            .map_err(|_| DaemonError::Store("audit lock poisoned".to_owned()))?;
        audit
            .verify_chain(1, None)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    /// Returns a live status snapshot for `CMD_PING`.
    pub fn status(&self) -> Result<DaemonStatus, DaemonError> {
        let audit_rows = self.verify_audit_chain()?;
        let pending_outbox = {
            let kernel = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel lock poisoned".to_owned()))?;
            let audit = self
                .audit_db
                .lock()
                .map_err(|_| DaemonError::Store("audit lock poisoned".to_owned()))?;
            SqliteOutboxRelay::new(&kernel, &audit)
                .pending_count()
                .map_err(|e| DaemonError::Store(e.to_string()))?
        };
        let uptime_ms = u64::try_from(self.started_at.elapsed().as_millis()).unwrap_or(u64::MAX);
        Ok(DaemonStatus {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            proto_major: DAEMON_PROTO_VERSION.major,
            proto_minor: DAEMON_PROTO_VERSION.minor,
            uptime_ms,
            autonomy_mode: self.axes.autonomy,
            sandbox_tier: self.axes.sandbox,
            egress_tier: self.axes.egress,
            audit_rows,
            pending_outbox,
        })
    }

    /// Loads `plan/tasks/*.md` through root-confined `ConfinedDir` and renders Mermaid.
    pub fn render_plan_graph(&self, workspace_root: &Path) -> Result<String, DaemonError> {
        let items = load_confined_plan_items(workspace_root)?;
        let engine = DefaultPlanEngine;
        engine
            .render_readme_blocks(&items, &[])
            .map_err(|e| DaemonError::Io(e.to_string()))
    }
}

/// Scans `plan/tasks/*.md` via `ConfinedDir` + `DefaultPlanEngine`.
pub fn load_confined_plan_items(
    workspace_root: &Path,
) -> Result<Vec<PlanItemSummary>, DaemonError> {
    let tasks_dir = workspace_root.join("plan").join("tasks");
    if !tasks_dir.is_dir() {
        return Ok(Vec::new());
    }
    let root = ConfinedDir::open(workspace_root).map_err(|e| DaemonError::Io(e.to_string()))?;
    let fs = NativeFs;
    let engine = DefaultPlanEngine;
    let mut items = Vec::new();
    let entries = std::fs::read_dir(&tasks_dir).map_err(|e| DaemonError::Io(e.to_string()))?;
    for entry in entries {
        let entry = entry.map_err(|e| DaemonError::Io(e.to_string()))?;
        let fname = entry.file_name().to_string_lossy().into_owned();
        if let Some(key) = fname.strip_suffix(".md") {
            let rel = format!("plan/tasks/{fname}");
            let bytes = fs
                .read_capped_under(&root, &rel, 64 * 1024)
                .map_err(|e| DaemonError::Io(e.to_string()))?;
            if let Ok(item) = engine.parse_meta_slice(key, &bytes) {
                items.push(item);
            }
        }
    }
    Ok(items)
}

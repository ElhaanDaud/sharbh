#![forbid(unsafe_code)]

//! Pure-Rust CLI for orthogonal BLE 5 proximity mesh sessions (`ADR-0018`).
//!
//! Keeps `srx` completely free of `proximity-ble`, `bao-tree`, `zbus`, `CoreBluetooth`, and `libdbus-sys`.

use clap::Subcommand;
use serde::{Deserialize, Serialize};
use srx_kernel::{AuditCategory, AuditOutboxEntry, BreakerConfig, OutboxSeq};
use srx_policy::{CedarPolicyEngine, PolicyContext, PolicyRequest, PolicyVerdict};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, ProximityPosture, SandboxTier, SessionId,
    SurfaceKind, TrustRank,
};
use srx_store::AuditStore;
use srx_sys::{ConfinedDir, NativeFs};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const SESSION_FILE: &str = "proximity-session.json";
const AUDIT_DB_FILE: &str = "srx-audit.db";
const PROXIMITY_DEFAULT_MAX_BYTES: u64 = 64 * 1024;
const PROXIMITY_HARD_MAX_BYTES: u64 = 256 * 1024;
const PROXIMITY_MAX_TTL_SECS: u64 = 86_400;
const HASH_CHUNK_BYTES: usize = 64 * 1024;

/// Required plain-English pre-session disclosure (`ADR-0018`).
pub const PROXIMITY_DISCLOSURE: &str = "OS 0x2A00 Device Name may expose host name during foreground BLE session. Stopping srx-proximity stops Sharbh listeners only, not OS Bluetooth controller power.";

/// Subcommands under `srx proximity` (`ADR-0018`).
#[derive(Debug, Subcommand)]
pub enum ProximityCommand {
    /// Enable a session-TTL `PairedTeamDtn` proximity window.
    Enable {
        /// Session TTL (`<N>h`, `<N>m`, `<N>s`, or seconds; max `24h`).
        #[arg(long, default_value = "4h")]
        ttl: String,
        /// Active IP egress mode (`lan`, `internet`, or `airgap`).
        #[arg(long, default_value = "lan")]
        egress: String,
        /// Override Sharbh state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Stop the active proximity session and clear active state.
    Disable {
        /// Override Sharbh state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Show privacy-safe status for the foreground proximity session.
    Status {
        /// Optional wall-clock override in Unix nanoseconds (for TTL checks).
        #[arg(long)]
        now_unix_ns: Option<i64>,
        /// Override Sharbh state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Register a pre-paired `Srx::Peer` Ed25519 identity.
    Pair {
        /// 64-char hex Ed25519 public key for the paired peer.
        #[arg(long)]
        peer_id: String,
        /// Local human label for the paired peer.
        #[arg(long)]
        label: String,
        /// Override Sharbh state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Queue a bounded payload (`<= 64 KiB` default, `<= 256 KiB` with `--confirm-large`).
    Enqueue {
        /// Path to regular input file.
        path: PathBuf,
        /// Change identifier used in `srx bundle export --change <id>` fallback hints.
        #[arg(long, default_value = "local")]
        change: String,
        /// Allow payloads between `64 KiB` and `256 KiB`.
        #[arg(long)]
        confirm_large: bool,
        /// Override Sharbh state directory.
        #[arg(long)]
        state_dir: Option<PathBuf>,
        /// Emit JSON output.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PairedPeerRecord {
    node_id_hex: String,
    label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct QueuedPayloadRecord {
    change_id: String,
    blake3_hex: String,
    byte_len: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PersistedProximityState {
    active: bool,
    session_id: Option<String>,
    started_unix_ns: i64,
    ttl_secs: u64,
    paired_peers: Vec<PairedPeerRecord>,
    queued_items: Vec<QueuedPayloadRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct StatusView {
    active: bool,
    posture: ProximityPosture,
    session_id: Option<String>,
    remaining_ttl_secs: u64,
    paired_peers: usize,
    queued_payloads: usize,
    queued_bytes: u64,
    badge: Option<String>,
    disclosure: String,
}

/// Parses `<N>h`, `<N>m`, `<N>s`, or bare seconds into `1..=86_400`.
pub fn parse_ttl_secs(raw: &str) -> Result<u64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("TTL must not be empty".to_owned());
    }
    let secs = if let Some(h) = trimmed.strip_suffix('h') {
        h.parse::<u64>()
            .map_err(|_| format!("invalid TTL `{trimmed}`"))?
            .checked_mul(3_600)
            .ok_or_else(|| format!("TTL overflow `{trimmed}`"))?
    } else if let Some(m) = trimmed.strip_suffix('m') {
        m.parse::<u64>()
            .map_err(|_| format!("invalid TTL `{trimmed}`"))?
            .checked_mul(60)
            .ok_or_else(|| format!("TTL overflow `{trimmed}`"))?
    } else if let Some(s) = trimmed.strip_suffix('s') {
        s.parse::<u64>()
            .map_err(|_| format!("invalid TTL `{trimmed}`"))?
    } else {
        trimmed
            .parse::<u64>()
            .map_err(|_| format!("invalid TTL `{trimmed}`"))?
    };
    if secs == 0 || secs > PROXIMITY_MAX_TTL_SECS {
        return Err(format!(
            "TTL {secs}s out of bounds (1..={PROXIMITY_MAX_TTL_SECS})"
        ));
    }
    Ok(secs)
}

fn now_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(1)
}

fn parse_egress(raw: &str) -> Result<EgressTier, String> {
    match raw.to_ascii_lowercase().as_str() {
        "airgap" | "airgaplocal" => Ok(EgressTier::AirgapLocal),
        "lan" | "lanvpnmesh" => Ok(EgressTier::LanVpnMesh),
        "internet" | "internetrelay" => Ok(EgressTier::InternetRelay),
        other => Err(format!(
            "invalid --egress `{other}` (use lan, internet, or airgap)"
        )),
    }
}

fn load_state(state_dir: &Path) -> Result<PersistedProximityState, String> {
    let path = state_dir.join(SESSION_FILE);
    if !path.exists() {
        return Ok(PersistedProximityState::default());
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("read proximity state: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("parse proximity state: {e}"))
}

fn save_state(state_dir: &Path, state: &PersistedProximityState) -> Result<(), String> {
    fs::create_dir_all(state_dir).map_err(|e| format!("create state dir: {e}"))?;
    let path = state_dir.join(SESSION_FILE);
    let text = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("write proximity state: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn append_audit(state_dir: &Path, event: &str, bytes: u64, now: i64) {
    let _ = fs::create_dir_all(state_dir);
    let Ok(audit) = AuditStore::open(&state_dir.join(AUDIT_DB_FILE), BreakerConfig::default())
    else {
        return;
    };
    let payload = serde_json::json!({
        "event": event,
        "bytes_synced": bytes,
    })
    .to_string();
    let entry = AuditOutboxEntry {
        outbox_seq: OutboxSeq(0),
        event_id: Uuid::now_v7(),
        category: AuditCategory::ProximityDtn,
        actor: "srx-cli".to_owned(),
        payload_jcs: payload,
        created_ns: now,
    };
    let _ = audit.append_event_with_ext(&entry, "{}");
}

fn remaining_ttl(state: &PersistedProximityState, now: i64) -> u64 {
    if !state.active {
        return 0;
    }
    let elapsed_secs = now.saturating_sub(state.started_unix_ns).max(0) as u64 / 1_000_000_000;
    state.ttl_secs.saturating_sub(elapsed_secs)
}

fn make_view(state: &PersistedProximityState, now: i64) -> StatusView {
    let rem = remaining_ttl(state, now);
    let active = state.active && rem > 0;
    let queued_bytes = state
        .queued_items
        .iter()
        .fold(0u64, |acc, item| acc.saturating_add(item.byte_len));
    StatusView {
        active,
        posture: if active {
            ProximityPosture::PairedTeamDtn
        } else {
            ProximityPosture::Disabled
        },
        session_id: if active {
            state.session_id.clone()
        } else {
            None
        },
        remaining_ttl_secs: rem,
        paired_peers: state.paired_peers.len(),
        queued_payloads: state.queued_items.len(),
        queued_bytes,
        badge: active.then(|| "BLE:ACTIVE".to_owned()),
        disclosure: PROXIMITY_DISCLOSURE.to_owned(),
    }
}

fn hash_regular_file_nofollow(path: &Path) -> Result<(u64, String), String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("invalid file path: {}", path.display()))?;
    let root = ConfinedDir::open(parent).map_err(|e| e.to_string())?;
    let mut file: File = NativeFs
        .open_read_nofollow_under(&root, file_name)
        .map_err(|e| e.to_string())?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; HASH_CHUNK_BYTES];
    let mut total = 0u64;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("read `{}` failed: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total = total.saturating_add(n as u64);
        if total > PROXIMITY_HARD_MAX_BYTES {
            return Ok((total, hasher.finalize().to_hex().to_string()));
        }
    }
    Ok((total, hasher.finalize().to_hex().to_string()))
}

fn print_view(view: &StatusView, json: bool) -> ExitCode {
    if json {
        match serde_json::to_string_pretty(view) {
            Ok(rendered) => {
                println!("{rendered}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: failed to serialize status JSON: {e}");
                ExitCode::FAILURE
            }
        }
    } else {
        let badge = view.badge.as_deref().unwrap_or("BLE:OFF");
        println!(
            "[{badge}] active={} posture={:?} remaining_ttl_secs={} peers={} queued={}",
            view.active,
            view.posture,
            view.remaining_ttl_secs,
            view.paired_peers,
            view.queued_payloads
        );
        println!("  {}", view.disclosure);
        ExitCode::SUCCESS
    }
}

/// Dispatches `srx proximity` subcommands.
pub fn cmd_proximity(cmd: ProximityCommand) -> ExitCode {
    match cmd {
        ProximityCommand::Enable {
            ttl,
            egress,
            state_dir,
            json,
        } => {
            let state_path = state_dir.unwrap_or_else(crate::default_state_dir);
            let ttl_secs = match parse_ttl_secs(&ttl) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let egress_tier = match parse_egress(&egress) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let now = now_ns();
            let policy = match CedarPolicyEngine::new([0u8; 32]) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("error: load policy: {e}");
                    return ExitCode::FAILURE;
                }
            };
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
            let decision = match policy.evaluate_with_proximity_attrs(
                &PolicyRequest {
                    principal_type: "User".to_owned(),
                    principal_id: "operator".to_owned(),
                    action: "ProximitySync".to_owned(),
                    resource_type: "Repo".to_owned(),
                    resource_id: "proximity-session".to_owned(),
                    context: ctx,
                },
                ProximityPosture::PairedTeamDtn,
                now,
            ) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("error: policy evaluation failed: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if !matches!(decision.verdict, PolicyVerdict::Permit) {
                eprintln!(
                    "error: proximity enable denied by policy: {:?}",
                    decision.verdict
                );
                return ExitCode::FAILURE;
            }

            let mut state = match load_state(&state_path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            state.active = true;
            state.session_id = Some(Uuid::now_v7().to_string());
            state.started_unix_ns = now;
            state.ttl_secs = ttl_secs;
            if let Err(e) = save_state(&state_path, &state) {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
            append_audit(&state_path, "proximity_enabled", 0, now);
            print_view(&make_view(&state, now), json)
        }
        ProximityCommand::Disable { state_dir, json } => {
            let state_path = state_dir.unwrap_or_else(crate::default_state_dir);
            let now = now_ns();
            let mut state = match load_state(&state_path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            state.active = false;
            state.session_id = None;
            state.started_unix_ns = 0;
            state.ttl_secs = 0;
            if let Err(e) = save_state(&state_path, &state) {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
            append_audit(&state_path, "proximity_disabled", 0, now);
            print_view(&make_view(&state, now), json)
        }
        ProximityCommand::Status {
            now_unix_ns,
            state_dir,
            json,
        } => {
            let state_path = state_dir.unwrap_or_else(crate::default_state_dir);
            let now = now_unix_ns.unwrap_or_else(now_ns);
            let mut state = match load_state(&state_path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if state.active && remaining_ttl(&state, now) == 0 {
                state.active = false;
                state.session_id = None;
                state.started_unix_ns = 0;
                state.ttl_secs = 0;
                let _ = save_state(&state_path, &state);
                append_audit(&state_path, "proximity_ttl_expired", 0, now);
            }
            print_view(&make_view(&state, now), json)
        }
        ProximityCommand::Pair {
            peer_id,
            label,
            state_dir,
            json,
        } => {
            if peer_id.len() != 64 || !peer_id.bytes().all(|b| b.is_ascii_hexdigit()) {
                eprintln!("error: --peer-id must be 64 ASCII hex chars");
                return ExitCode::FAILURE;
            }
            if label.is_empty() || label.len() > 64 || label.chars().any(|c| c.is_control()) {
                eprintln!("error: --label must be 1..=64 printable chars");
                return ExitCode::FAILURE;
            }
            let state_path = state_dir.unwrap_or_else(crate::default_state_dir);
            let now = now_ns();
            let mut state = match load_state(&state_path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let normalized = peer_id.to_ascii_lowercase();
            state.paired_peers.retain(|p| p.node_id_hex != normalized);
            state.paired_peers.push(PairedPeerRecord {
                node_id_hex: normalized,
                label,
            });
            if let Err(e) = save_state(&state_path, &state) {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
            append_audit(&state_path, "proximity_peer_paired", 0, now);
            print_view(&make_view(&state, now), json)
        }
        ProximityCommand::Enqueue {
            path,
            change,
            confirm_large,
            state_dir,
            json,
        } => {
            let state_path = state_dir.unwrap_or_else(crate::default_state_dir);
            let now = now_ns();
            let mut state = match load_state(&state_path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if !state.active || remaining_ttl(&state, now) == 0 {
                eprintln!("error: proximity session is not active; run `srx proximity enable`");
                return ExitCode::FAILURE;
            }
            let (byte_len, blake3_hex) = match hash_regular_file_nofollow(&path) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if byte_len > PROXIMITY_HARD_MAX_BYTES {
                eprintln!(
                    "error: payload exceeds 256 KiB BLE GATT limit; run `srx bundle export --change {change}`"
                );
                return ExitCode::FAILURE;
            }
            if byte_len > PROXIMITY_DEFAULT_MAX_BYTES && !confirm_large {
                eprintln!(
                    "error: payload {byte_len} bytes exceeds 64 KiB default; pass --confirm-large to allow up to 256 KiB"
                );
                return ExitCode::FAILURE;
            }
            state.queued_items.push(QueuedPayloadRecord {
                change_id: change,
                blake3_hex,
                byte_len,
            });
            if let Err(e) = save_state(&state_path, &state) {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
            append_audit(&state_path, "proximity_payload_queued", byte_len, now);
            print_view(&make_view(&state, now), json)
        }
    }
}

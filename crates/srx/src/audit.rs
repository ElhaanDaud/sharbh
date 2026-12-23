//! Read-only CLI subcommands for verifying, exporting, and reporting `srx-audit.db` (`DEF-002`).

use crate::{default_state_dir, print_or_json};
use clap::Subcommand;
use serde_json::{Value, json};
use srx_kernel::{
    AuditCategory, AuditLedger, ConfigResolver, DefaultConfigResolver, FsMdmPolicyLoader,
    MdmPolicyLoader,
};
use srx_policy::{
    CEDAR_BASELINE_POLICIES_SRC, CEDAR_SCHEMA_SRC, LinearSecretMatcher, SecretMatcher,
    sha256_hex_lower,
};
use srx_sandbox::run_doctor_probes;
use srx_store::{AuditExportQuery, AuditStore, AuditTable};
use std::fs::{self, OpenOptions};
use std::io::Read as _;
use std::path::{Component, Path, PathBuf};

const EXPECTED_AUDIT_TABLES: usize = 7;
const EXPECTED_AUDIT_TRIGGERS: usize = 14;
const MAX_ADVISORY_DB_BYTES: u64 = 16 * 1024 * 1024;
const MAX_REDACT_DEPTH: usize = 64;
const MAX_EXPORT_TABLES: usize = 16;

#[cfg(unix)]
pub(crate) const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0o400000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
pub(crate) const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

pub(crate) fn is_unsafe_path_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{202A}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{200E}'
                | '\u{200F}'
                | '\u{061C}'
                | '\u{00AD}'
                | '\u{200B}'..='\u{200D}'
                | '\u{FEFF}'
        )
}

pub(crate) fn check_optional_state_dir(dir: &Path) -> Result<bool, String> {
    let meta = match fs::symlink_metadata(dir) {
        Ok(m) => m,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(err) => return Err(format!("state directory check failed: {err}")),
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
        return Err(format!(
            "state directory '{}' must be a regular non-symlink directory",
            dir.display()
        ));
    }
    Ok(true)
}

/// Subcommands under `srx audit`.
#[derive(Debug, Subcommand)]
pub enum AuditAction {
    /// Verify schema tables, abort triggers, and all seven hash chains.
    Verify {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long, default_value_t = 1)]
        from_seq: u64,
        #[arg(long)]
        to_seq: Option<u64>,
        #[arg(long)]
        json: bool,
    },
    /// Print recent secret-scrubbed audit events in chronological order.
    Tail {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Verify hash chains and export redacted rows as JSONL or JSON.
    Export {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long = "table")]
        tables: Vec<String>,
        #[arg(long, default_value_t = 1)]
        since_seq: u64,
        #[arg(long)]
        until_seq: Option<u64>,
        #[arg(long)]
        change_id: Option<String>,
        #[arg(long, default_value_t = 1000)]
        limit: usize,
        #[arg(long, default_value = "jsonl")]
        format: String,
    },
    /// Print a read-only confinement and audit integrity summary report.
    Report {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

pub(crate) fn baseline_policy_bundle_sha256() -> String {
    let mut bytes =
        Vec::with_capacity(CEDAR_SCHEMA_SRC.len() + 4 + CEDAR_BASELINE_POLICIES_SRC.len());
    bytes.extend_from_slice(CEDAR_SCHEMA_SRC.as_bytes());
    bytes.extend_from_slice(b"\n--\n");
    bytes.extend_from_slice(CEDAR_BASELINE_POLICIES_SRC.as_bytes());
    sha256_hex_lower(&bytes)
}

pub(crate) fn validate_state_dir(state_dir: Option<PathBuf>) -> Result<PathBuf, String> {
    let dir = state_dir.unwrap_or_else(default_state_dir);
    if dir.as_os_str().is_empty()
        || dir.to_string_lossy().chars().any(is_unsafe_path_char)
        || dir.components().any(|c| matches!(c, Component::ParentDir))
    {
        return Err(format!(
            "state directory '{}' is empty, contains control or BiDi characters, or traverses '..'",
            dir.display()
        ));
    }
    Ok(dir)
}

pub(crate) fn probe_advisory_db_sha256(state_dir: &Path) -> Result<Option<String>, String> {
    let path = state_dir.join("srx-advisory.db");
    let meta = match fs::symlink_metadata(&path) {
        Ok(m) => m,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("advisory database check failed: {err}")),
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err("srx-advisory.db must be a regular non-symlink file".to_owned());
    }
    if meta.len() > MAX_ADVISORY_DB_BYTES {
        return Err(format!(
            "srx-advisory.db exceeds {MAX_ADVISORY_DB_BYTES} byte limit"
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts
        .open(&path)
        .map_err(|e| format!("open srx-advisory.db failed: {e}"))?;
    let opened_meta = file
        .metadata()
        .map_err(|e| format!("stat srx-advisory.db failed: {e}"))?;
    if !opened_meta.file_type().is_file() {
        return Err("srx-advisory.db must be a regular non-symlink file".to_owned());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if (opened_meta.dev(), opened_meta.ino()) != (meta.dev(), meta.ino()) {
            return Err("srx-advisory.db changed during open".to_owned());
        }
    }
    let mut bytes = Vec::new();
    file.take(MAX_ADVISORY_DB_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| format!("read srx-advisory.db failed: {e}"))?;
    if bytes.len() as u64 > MAX_ADVISORY_DB_BYTES {
        return Err(format!(
            "srx-advisory.db exceeds {MAX_ADVISORY_DB_BYTES} byte limit"
        ));
    }
    Ok(Some(sha256_hex_lower(&bytes)))
}

fn resolve_audit_db(state_dir: Option<PathBuf>) -> Result<PathBuf, String> {
    let dir = validate_state_dir(state_dir)?;
    let dir_meta = fs::symlink_metadata(&dir)
        .map_err(|e| format!("state directory unavailable ({}): {e}", dir.display()))?;
    if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
        return Err(format!(
            "state directory '{}' must be a regular non-symlink directory",
            dir.display()
        ));
    }
    let db = dir.join("srx-audit.db");
    let db_meta = fs::symlink_metadata(&db)
        .map_err(|e| format!("audit database unavailable ({}): {e}", db.display()))?;
    if db_meta.file_type().is_symlink() || !db_meta.file_type().is_file() {
        return Err(format!(
            "audit database '{}' must be a regular non-symlink file",
            db.display()
        ));
    }
    Ok(db)
}

fn parse_category_arg(raw: &str) -> Result<AuditCategory, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "tasklifecycle" | "task_lifecycle" => Ok(AuditCategory::TaskLifecycle),
        "leaseevent" | "lease_event" => Ok(AuditCategory::LeaseEvent),
        "checkpointevent" | "checkpoint_event" => Ok(AuditCategory::CheckpointEvent),
        "breakerevent" | "breaker_event" => Ok(AuditCategory::BreakerEvent),
        "oraclereceipt" | "oracle_receipt" => Ok(AuditCategory::OracleReceipt),
        "policydecision" | "policy_decision" => Ok(AuditCategory::PolicyDecision),
        "inboxevent" | "inbox_event" => Ok(AuditCategory::InboxEvent),
        "workerhealth" | "worker_health" => Ok(AuditCategory::WorkerHealth),
        "operatoroverride" | "operator_override" => Ok(AuditCategory::OperatorOverride),
        "configdrift" | "config_drift" => Ok(AuditCategory::ConfigDrift),
        "attestation" => Ok(AuditCategory::Attestation),
        "tombstone" => Ok(AuditCategory::Tombstone),
        "pluginevent" | "plugin_event" => Ok(AuditCategory::PluginEvent),
        other => Err(format!(
            "unknown audit category '{other}'; expected one of TaskLifecycle, LeaseEvent, CheckpointEvent, BreakerEvent, OracleReceipt, PolicyDecision, InboxEvent, WorkerHealth, OperatorOverride, ConfigDrift, Attestation, Tombstone, PluginEvent"
        )),
    }
}

fn redact_json_value(
    value: &mut Value,
    matcher: &LinearSecretMatcher,
    depth: usize,
) -> Result<(), String> {
    if depth > MAX_REDACT_DEPTH {
        return Err("audit JSON nesting depth exceeds redaction limit".to_owned());
    }
    match value {
        Value::String(s) => {
            *s = matcher.redact(s).0;
        }
        Value::Array(items) => {
            for item in items {
                redact_json_value(item, matcher, depth + 1)?;
            }
        }
        Value::Object(map) => {
            let old = std::mem::take(map);
            for (k, mut v) in old {
                let redacted_key = matcher.redact(&k).0;
                redact_json_value(&mut v, matcher, depth + 1)?;
                map.insert(redacted_key, v);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
    Ok(())
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub(crate) fn sanitize_terminal_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for c in chars.by_ref() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                Some(']' | 'P' | '_' | '^' | 'X') => {
                    let _ = chars.next();
                    let mut prev_esc = false;
                    for c in chars.by_ref() {
                        if c == '\x07' || (prev_esc && c == '\\') {
                            break;
                        }
                        prev_esc = c == '\x1b';
                    }
                }
                _ => {
                    let _ = chars.next();
                }
            }
            continue;
        }
        if ch == '\u{009B}' {
            for c in chars.by_ref() {
                if ('@'..='~').contains(&c) {
                    break;
                }
            }
            continue;
        }
        if matches!(
            ch,
            '\u{009D}' | '\u{0090}' | '\u{009F}' | '\u{009E}' | '\u{0098}'
        ) {
            let mut prev_esc = false;
            for c in chars.by_ref() {
                if c == '\u{009C}' || c == '\x07' || (prev_esc && c == '\\') {
                    break;
                }
                prev_esc = c == '\x1b';
            }
            continue;
        }
        if matches!(
            ch,
            '\u{202A}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{200E}'
                | '\u{200F}'
                | '\u{061C}'
                | '\u{00AD}'
                | '\u{200B}'..='\u{200D}'
                | '\u{FEFF}'
        ) {
            continue;
        }
        match ch {
            '\r' | '\n' | '\t' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// Executes `srx audit <verify|tail|export|report>` strictly read-only.
pub fn cmd_audit(action: AuditAction) -> Result<(), String> {
    match action {
        AuditAction::Verify {
            state_dir,
            from_seq,
            to_seq,
            json,
        } => {
            if from_seq == 0 {
                return Err("--from-seq must be >= 1".to_owned());
            }
            if let Some(to) = to_seq
                && to < from_seq
            {
                return Err(format!(
                    "--to-seq ({to}) must be >= --from-seq ({from_seq})"
                ));
            }
            let db_path = resolve_audit_db(state_dir)?;
            let store = AuditStore::open_read_only(&db_path).map_err(|e| e.to_string())?;
            let tables = store.table_count().map_err(|e| e.to_string())?;
            let triggers = store.trigger_count().map_err(|e| e.to_string())?;
            if tables < EXPECTED_AUDIT_TABLES || triggers < EXPECTED_AUDIT_TRIGGERS {
                return Err(format!(
                    "audit integrity check failed: tables={tables} (expected >= {EXPECTED_AUDIT_TABLES}), triggers={triggers} (expected >= {EXPECTED_AUDIT_TRIGGERS})"
                ));
            }
            let table_chains = store
                .verify_all_chains()
                .map_err(|e| format!("audit hash chain verification failed: {e}"))?;
            let verified = if from_seq > 1 || to_seq.is_some() {
                store
                    .verify_chain(from_seq, to_seq)
                    .map_err(|e| format!("audit hash chain verification failed: {e}"))?
            } else {
                table_chains
                    .iter()
                    .find(|s| s.table == AuditTable::AuditEvents)
                    .map_or(0, |s| s.row_count)
            };
            let (head_seq, head_digest) = store.head_hash().map_err(|e| e.to_string())?;
            let head_hex = hex_lower(&head_digest.0);
            let total_rows: u64 = table_chains.iter().map(|s| s.row_count).sum();
            let payload = json!({
                "ok": true,
                "db_path": db_path.display().to_string(),
                "tables": tables,
                "triggers": triggers,
                "verified": verified,
                "head_seq": head_seq,
                "head_hash": head_hex,
                "table_chains": table_chains,
            });
            let human = format!(
                "OK: audit db verified (tables={tables} triggers={triggers} verified={verified} total_rows={total_rows} head_seq={head_seq} head_hash={head_hex})"
            );
            print_or_json(&payload, json, &human)
        }
        AuditAction::Tail {
            state_dir,
            limit,
            category,
            json,
        } => {
            let parsed_cat = match category.as_deref() {
                Some(raw) => Some(parse_category_arg(raw)?),
                None => None,
            };
            let db_path = resolve_audit_db(state_dir)?;
            let store = AuditStore::open_read_only(&db_path).map_err(|e| e.to_string())?;
            let events = store
                .recent_events(limit, parsed_cat)
                .map_err(|e| e.to_string())?;
            let matcher = LinearSecretMatcher::new();
            let mut rows = Vec::with_capacity(events.len());
            let mut lines = Vec::with_capacity(events.len());
            for ev in &events {
                let actor = matcher.redact(&ev.actor).0;
                let payload_jcs = matcher.redact(&ev.payload_jcs).0;
                let cat_label = format!("{:?}", ev.category);
                lines.push(format!(
                    "#{} [{cat_label}] {} {}",
                    ev.seq,
                    sanitize_terminal_text(&actor),
                    sanitize_terminal_text(&payload_jcs)
                ));
                rows.push(json!({
                    "seq": ev.seq,
                    "event_id": ev.event_id.to_string(),
                    "category": cat_label,
                    "actor": actor,
                    "payload_jcs": payload_jcs,
                    "created_ns": ev.created_ns,
                }));
            }
            let payload = json!({
                "count": rows.len(),
                "events": rows,
            });
            let human = if lines.is_empty() {
                "No audit events recorded.".to_owned()
            } else {
                lines.join("\n")
            };
            print_or_json(&payload, json, &human)
        }
        AuditAction::Export {
            state_dir,
            tables,
            since_seq,
            until_seq,
            change_id,
            limit,
            format,
        } => {
            if since_seq == 0 {
                return Err("--since-seq must be >= 1".to_owned());
            }
            if limit == 0 {
                return Err("--limit must be >= 1".to_owned());
            }
            if tables.len() > MAX_EXPORT_TABLES {
                return Err(format!(
                    "--table count ({}) exceeds limit {MAX_EXPORT_TABLES}",
                    tables.len()
                ));
            }
            let fmt = format.trim().to_ascii_lowercase();
            if fmt != "jsonl" && fmt != "json" {
                return Err(format!(
                    "unsupported --format '{format}'; expected 'jsonl' or 'json'"
                ));
            }
            let mut parsed_tables = Vec::with_capacity(tables.len());
            for raw in &tables {
                parsed_tables.push(AuditTable::parse(raw).map_err(|e| e.to_string())?);
            }
            let db_path = resolve_audit_db(state_dir)?;
            let store = AuditStore::open_read_only(&db_path).map_err(|e| e.to_string())?;
            let report = store
                .export_verified(&AuditExportQuery {
                    tables: parsed_tables,
                    since_seq,
                    until_seq,
                    change_id_hex: change_id,
                    max_rows: limit,
                })
                .map_err(|e| format!("audit export failed: {e}"))?;

            let matcher = LinearSecretMatcher::new();
            if fmt == "jsonl" {
                for row in &report.rows {
                    let mut val = serde_json::to_value(row).map_err(|e| e.to_string())?;
                    redact_json_value(&mut val, &matcher, 0)?;
                    let line = serde_json::to_string(&val).map_err(|e| e.to_string())?;
                    println!("{line}");
                }
                Ok(())
            } else {
                let mut val = serde_json::to_value(&report).map_err(|e| e.to_string())?;
                redact_json_value(&mut val, &matcher, 0)?;
                let out = serde_json::to_string_pretty(&val).map_err(|e| e.to_string())?;
                println!("{out}");
                Ok(())
            }
        }
        AuditAction::Report { state_dir, json } => {
            let dir = validate_state_dir(state_dir)?;
            let doctor = run_doctor_probes();
            let mdm_jcs = FsMdmPolicyLoader::os_default()
                .load_org_policy()
                .map_err(|e| e.to_string())?;
            let org_mdm_active = mdm_jcs.is_some();
            let org_mdm_sha256 = mdm_jcs.as_deref().map(|s| sha256_hex_lower(s.as_bytes()));
            let axes = DefaultConfigResolver
                .resolve(mdm_jcs.as_deref(), None, None, None, false)
                .map_err(|e| e.to_string())?;
            let policy_bundle_sha256 = baseline_policy_bundle_sha256();
            let dir_present = check_optional_state_dir(&dir)?;
            let advisory_db_sha256 = if dir_present {
                probe_advisory_db_sha256(&dir)?
            } else {
                None
            };

            let audit_db_path = dir.join("srx-audit.db");
            let (audit_db_present, audit_chain_ok, table_chains) =
                match fs::symlink_metadata(&audit_db_path) {
                    Ok(meta) if !meta.file_type().is_symlink() && meta.file_type().is_file() => {
                        let store = AuditStore::open_read_only(&audit_db_path)
                            .map_err(|e| e.to_string())?;
                        let chains = store
                            .verify_all_chains()
                            .map_err(|e| format!("audit hash chain verification failed: {e}"))?;
                        (true, true, chains)
                    }
                    Ok(_) => {
                        return Err("srx-audit.db must be a regular non-symlink file".to_owned());
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                        (false, false, Vec::new())
                    }
                    Err(err) => return Err(format!("audit database check failed: {err}")),
                };

            let payload = json!({
                "srx_version": env!("CARGO_PKG_VERSION"),
                "os": std::env::consts::OS,
                "arch": std::env::consts::ARCH,
                "autonomy_mode": axes.autonomy,
                "sandbox_tier": axes.sandbox,
                "egress_tier": axes.egress,
                "org_mdm_active": org_mdm_active,
                "org_mdm_sha256": org_mdm_sha256,
                "policy_bundle_sha256": policy_bundle_sha256,
                "advisory_db_sha256": advisory_db_sha256,
                "sandbox_backend": doctor.backend_id,
                "recommended_tier": doctor.recommended_tier,
                "egress_enforcement": doctor.egress_enforcement,
                "can_enforce_airgap_alone": doctor.can_enforce_airgap_alone,
                "same_uid_ptrace_isolated": doctor.same_uid_ptrace_isolated,
                "cedar_schema_valid": doctor.cedar_schema_valid,
                "audit_db_present": audit_db_present,
                "audit_chain_ok": audit_chain_ok,
                "table_chains": table_chains,
            });
            let human = format!(
                "Sharbh Confinement Report v{}\n  Platform: {} ({})\n  Axes: autonomy={:?} sandbox={:?} egress={:?}\n  OrgMdm active: {}\n  Policy bundle SHA-256: {}\n  Advisory DB SHA-256: {}\n  Sandbox backend: {} (egress_enforcement={:?}, airgap_alone={})\n  Cedar schema valid: {}\n  Audit DB present: {} (chain_ok={}, tables={})",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::OS,
                std::env::consts::ARCH,
                axes.autonomy,
                axes.sandbox,
                axes.egress,
                org_mdm_active,
                policy_bundle_sha256,
                advisory_db_sha256.as_deref().unwrap_or("none"),
                doctor.backend_id,
                doctor.egress_enforcement,
                doctor.can_enforce_airgap_alone,
                doctor.cedar_schema_valid,
                audit_db_present,
                audit_chain_ok,
                table_chains.len(),
            );
            print_or_json(&payload, json, &human)
        }
    }
}

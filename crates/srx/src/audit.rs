//! Read-only CLI subcommands for verifying and inspecting `srx-audit.db` (`DEF-002`).

use crate::{default_state_dir, print_or_json};
use clap::Subcommand;
use serde_json::json;
use srx_kernel::{AuditCategory, AuditLedger};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_store::AuditStore;
use std::fs;
use std::path::{Component, PathBuf};

const EXPECTED_AUDIT_TABLES: usize = 7;
const EXPECTED_AUDIT_TRIGGERS: usize = 14;

/// Subcommands under `srx audit`.
#[derive(Debug, Subcommand)]
pub enum AuditAction {
    /// Verify schema tables, abort triggers, and SHA-256 hash chain integrity.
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
}

fn resolve_audit_db(state_dir: Option<PathBuf>) -> Result<PathBuf, String> {
    let dir = state_dir.unwrap_or_else(default_state_dir);
    if dir.as_os_str().is_empty()
        || dir.to_string_lossy().chars().any(|c| {
            c.is_control()
                || matches!(
                    c,
                    '\u{202A}'..='\u{202E}'
                        | '\u{2066}'..='\u{2069}'
                        | '\u{200E}'
                        | '\u{200F}'
                        | '\u{061C}'
                )
        })
        || dir.components().any(|c| matches!(c, Component::ParentDir))
    {
        return Err(format!(
            "state directory '{}' is empty, contains control or BiDi characters, or traverses '..'",
            dir.display()
        ));
    }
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
        other => Err(format!(
            "unknown audit category '{other}'; expected one of TaskLifecycle, LeaseEvent, CheckpointEvent, BreakerEvent, OracleReceipt, PolicyDecision, InboxEvent, WorkerHealth, OperatorOverride, ConfigDrift, Attestation, Tombstone"
        )),
    }
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn sanitize_terminal_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                // CSI: ESC [ ... final byte 0x40..=0x7E
                Some('[') => {
                    let _ = chars.next();
                    for c in chars.by_ref() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                // OSC: ESC ] ... BEL or ST (ESC \)
                Some(']') => {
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
        if matches!(
            ch,
            '\u{202A}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{200E}'
                | '\u{200F}'
                | '\u{061C}'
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

/// Executes `srx audit <verify|tail>` strictly read-only.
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
            let verified = store
                .verify_chain(from_seq, to_seq)
                .map_err(|e| format!("audit hash chain verification failed: {e}"))?;
            let (head_seq, head_digest) = store.head_hash().map_err(|e| e.to_string())?;
            let head_hex = hex_lower(&head_digest.0);
            let payload = json!({
                "ok": true,
                "db_path": db_path.display().to_string(),
                "tables": tables,
                "triggers": triggers,
                "verified": verified,
                "head_seq": head_seq,
                "head_hash": head_hex,
            });
            let human = format!(
                "OK: audit db verified (tables={tables} triggers={triggers} verified={verified} head_seq={head_seq} head_hash={head_hex})"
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
    }
}

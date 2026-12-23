//! Append-only hash-chained `srx-audit.db` store and monotonic circuit breaker ledger.

use crate::ddl::{
    AUDIT_V1_DDL, apply_pragmas, chmod_sidecars_0600_nofollow, is_invisible_format,
    open_db_nofollow, open_db_read_only_nofollow,
};
use crate::{ComputeReceiptRow, RouteDecisionEvent};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde_json::json;
use sha2::{Digest, Sha256};
use srx_kernel::{
    AuditCategory, AuditEvent, AuditLedger, AuditOutboxEntry, BreakerConfig, BreakerKind,
    BreakerLedger, BreakerState, BreakerStatus, CampaignId, ChangeId, Generation, KernelError,
    MicroUsd, OutboxSeq, Sha256Digest, SwarmComputeReceiptInput, SwarmVerifyReceiptInput, TaskId,
    WorkerId, canonicalize_json_str, to_jcs,
};
use std::path::Path;
use std::sync::Mutex;
use subtle::ConstantTimeEq as _;
use uuid::Uuid;

/// Maximum rows returned by [`AuditStore::recent_events`].
pub const MAX_RECENT_AUDIT_EVENTS: usize = 256;
/// Maximum permitted `payload_jcs` size for one audit event (`1 MiB`).
pub const MAX_AUDIT_PAYLOAD_BYTES: usize = 1024 * 1024;
/// Maximum permitted `ext_jcs` size for one audit event or receipt (`64 KiB`).
pub const MAX_AUDIT_EXT_JCS_BYTES: usize = 64 * 1024;

fn checked_i64(field: &str, value: u64) -> Result<i64, KernelError> {
    i64::try_from(value)
        .map_err(|_| KernelError::Storage(format!("{field} exceeds i64::MAX ({value})")))
}

fn require_clean_text(field: &str, value: &str) -> Result<(), KernelError> {
    if value
        .chars()
        .any(|c| c.is_control() || is_invisible_format(c))
        || value.trim().is_empty()
        || value.len() > 1_024
    {
        return Err(KernelError::Storage(format!(
            "{field} must be 1..=1024 bytes and free of control or BiDi characters"
        )));
    }
    Ok(())
}

/// Single-writer SQLite adapter for append-only `srx-audit.db`.
pub struct AuditStore {
    conn: Mutex<Connection>,
    breaker_cfg: BreakerConfig,
}

impl AuditStore {
    /// Opens or initializes an on-disk `srx-audit.db` file with append-only `ABORT` triggers.
    pub fn open(path: &Path, breaker_cfg: BreakerConfig) -> Result<Self, KernelError> {
        let conn = open_db_nofollow(path)?;
        let store = Self::init(conn, false, breaker_cfg)?;
        chmod_sidecars_0600_nofollow(path)?;
        Ok(store)
    }

    /// Opens an existing on-disk `srx-audit.db` strictly read-only without running DDL.
    ///
    /// Rejects missing files, symlinks, non-regular files, and uninitialized or future schemas.
    pub fn open_read_only(path: &Path) -> Result<Self, KernelError> {
        let conn = open_db_read_only_nofollow(path)?;
        conn.pragma_update(None, "query_only", "ON")
            .map_err(|e| KernelError::Storage(format!("set query_only pragma failed: {e}")))?;
        conn.busy_timeout(std::time::Duration::from_millis(2000))
            .map_err(|e| KernelError::Storage(format!("set busy_timeout failed: {e}")))?;
        let current_ver: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|e| KernelError::Storage(format!("read audit user_version failed: {e}")))?;
        if current_ver != 1 {
            return Err(KernelError::Storage(format!(
                "unsupported audit user_version {current_ver}; expected 1"
            )));
        }
        Ok(Self {
            conn: Mutex::new(conn),
            breaker_cfg: BreakerConfig::default(),
        })
    }

    /// Returns up to `limit` (clamped to `1..=MAX_RECENT_AUDIT_EVENTS`) recent events in ascending `seq` order.
    pub fn recent_events(
        &self,
        limit: usize,
        category: Option<AuditCategory>,
    ) -> Result<Vec<AuditEvent>, KernelError> {
        let effective_limit = limit.clamp(1, MAX_RECENT_AUDIT_EVENTS) as i64;
        let conn = self.lock()?;
        let mut out = Vec::new();
        if let Some(cat) = category {
            let mut stmt = conn
                .prepare(
                    "SELECT seq, event_id, category, actor, payload_jcs, prev_row_hash, row_hash, created_ns
                     FROM audit_events WHERE category = ?1 ORDER BY seq DESC LIMIT ?2",
                )
                .map_err(|e| KernelError::Storage(format!("prepare recent_events: {e}")))?;
            let rows = stmt
                .query_map(params![audit_category_name(cat), effective_limit], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, Vec<u8>>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, Vec<u8>>(5)?,
                        r.get::<_, Vec<u8>>(6)?,
                        r.get::<_, i64>(7)?,
                    ))
                })
                .map_err(|e| KernelError::Storage(format!("query recent_events: {e}")))?;
            for row in rows {
                let (seq, eid, cat_s, actor, payload_jcs, prev_b, row_b, created_ns) =
                    row.map_err(|e| KernelError::Storage(format!("read recent_event row: {e}")))?;
                out.push(AuditEvent {
                    seq: seq as u64,
                    event_id: bytes_to_uuid(&eid)?,
                    category: parse_audit_category(&cat_s)?,
                    actor,
                    payload_jcs,
                    prev_row_hash: Sha256Digest(bytes_to_32(&prev_b)?),
                    row_hash: Sha256Digest(bytes_to_32(&row_b)?),
                    created_ns,
                });
            }
        } else {
            let mut stmt = conn
                .prepare(
                    "SELECT seq, event_id, category, actor, payload_jcs, prev_row_hash, row_hash, created_ns
                     FROM audit_events ORDER BY seq DESC LIMIT ?1",
                )
                .map_err(|e| KernelError::Storage(format!("prepare recent_events: {e}")))?;
            let rows = stmt
                .query_map(params![effective_limit], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, Vec<u8>>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, Vec<u8>>(5)?,
                        r.get::<_, Vec<u8>>(6)?,
                        r.get::<_, i64>(7)?,
                    ))
                })
                .map_err(|e| KernelError::Storage(format!("query recent_events: {e}")))?;
            for row in rows {
                let (seq, eid, cat_s, actor, payload_jcs, prev_b, row_b, created_ns) =
                    row.map_err(|e| KernelError::Storage(format!("read recent_event row: {e}")))?;
                out.push(AuditEvent {
                    seq: seq as u64,
                    event_id: bytes_to_uuid(&eid)?,
                    category: parse_audit_category(&cat_s)?,
                    actor,
                    payload_jcs,
                    prev_row_hash: Sha256Digest(bytes_to_32(&prev_b)?),
                    row_hash: Sha256Digest(bytes_to_32(&row_b)?),
                    created_ns,
                });
            }
        }
        out.reverse();
        Ok(out)
    }

    /// Opens an in-memory `srx-audit.db` instance for tests.
    pub fn open_in_memory(breaker_cfg: BreakerConfig) -> Result<Self, KernelError> {
        let conn = Connection::open_in_memory()
            .map_err(|e| KernelError::Storage(format!("open memory audit db failed: {e}")))?;
        Self::init(conn, true, breaker_cfg)
    }

    fn init(
        conn: Connection,
        is_memory: bool,
        breaker_cfg: BreakerConfig,
    ) -> Result<Self, KernelError> {
        apply_pragmas(&conn, 2048, is_memory)?;
        let current_ver: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|e| KernelError::Storage(format!("read audit user_version failed: {e}")))?;
        if current_ver > 1 {
            return Err(KernelError::Storage(format!(
                "unsupported future audit user_version {current_ver}"
            )));
        }
        if current_ver == 0 {
            conn.execute_batch("BEGIN IMMEDIATE;")
                .map_err(|e| KernelError::Storage(format!("audit init begin failed: {e}")))?;
            let result = (|| -> Result<(), KernelError> {
                let live_ver: u32 = conn
                    .pragma_query_value(None, "user_version", |row| row.get(0))
                    .map_err(|e| {
                        KernelError::Storage(format!("read audit user_version failed: {e}"))
                    })?;
                if live_ver > 1 {
                    return Err(KernelError::Storage(format!(
                        "unsupported future audit user_version {live_ver}"
                    )));
                }
                if live_ver == 0 {
                    conn.execute_batch(&format!("{AUDIT_V1_DDL}\nPRAGMA user_version = 1;"))
                        .map_err(|e| {
                            KernelError::Storage(format!("audit v1 migration failed: {e}"))
                        })?;
                }
                Ok(())
            })();
            match result {
                Ok(()) => conn
                    .execute_batch("COMMIT;")
                    .map_err(|e| KernelError::Storage(format!("audit init commit failed: {e}")))?,
                Err(e) => {
                    let _ = conn.execute_batch("ROLLBACK;");
                    return Err(e);
                }
            }
        }
        Ok(Self {
            conn: Mutex::new(conn),
            breaker_cfg,
        })
    }

    /// Returns the number of user tables in `srx-audit.db` (must equal `7`).
    pub fn table_count(&self) -> Result<usize, KernelError> {
        let conn = self.lock()?;
        let n: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
                [],
                |r| r.get(0),
            )
            .map_err(|e| KernelError::Storage(format!("count audit tables: {e}")))?;
        Ok(n as usize)
    }

    /// Returns the number of triggers in `srx-audit.db` (must equal `14`).
    pub fn trigger_count(&self) -> Result<usize, KernelError> {
        let conn = self.lock()?;
        let n: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'trigger'",
                [],
                |r| r.get(0),
            )
            .map_err(|e| KernelError::Storage(format!("count audit triggers: {e}")))?;
        Ok(n as usize)
    }

    /// Executes raw SQL inside tests to verify `ABORT` triggers and tamper detection.
    pub fn execute_raw(&self, sql: &str) -> Result<usize, KernelError> {
        let conn = self.lock()?;
        conn.execute(sql, [])
            .map_err(|e| KernelError::Storage(format!("sql aborted: {e}")))
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, KernelError> {
        self.conn
            .lock()
            .map_err(|_| KernelError::Storage("audit db mutex poisoned".into()))
    }

    fn latest_breaker(
        conn: &Connection,
        scope_id: &str,
        kind: BreakerKind,
    ) -> Result<Option<(BreakerStatus, f64, u32)>, KernelError> {
        let row: Option<(String, f64, i64)> = conn
            .query_row(
                "SELECT status, current_value, sample_count FROM breaker_events
                 WHERE scope_id = ?1 AND kind = ?2
                 ORDER BY seq DESC LIMIT 1",
                params![scope_id, kind.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("query breaker: {e}")))?;
        match row {
            Some((s, val, cnt)) => Ok(Some((parse_breaker_status(&s)?, val, cnt as u32))),
            None => Ok(None),
        }
    }

    fn latest_attempt_cap_status(
        conn: &Connection,
        task_id: TaskId,
    ) -> Result<Option<BreakerStatus>, KernelError> {
        let exact = task_id.0.to_string();
        let gen_prefix = format!("{}:g%", task_id.0);
        let status: Option<String> = conn
            .query_row(
                "SELECT status FROM breaker_events
                 WHERE kind = 'AttemptCap' AND (scope_id = ?1 OR scope_id LIKE ?2)
                 ORDER BY seq DESC LIMIT 1",
                params![exact, gen_prefix],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("query AttemptCap breaker: {e}")))?;
        status.map(|s| parse_breaker_status(&s)).transpose()
    }

    #[allow(clippy::too_many_arguments)]
    fn append_breaker_event(
        conn: &Connection,
        scope_id: &str,
        kind: BreakerKind,
        status: BreakerStatus,
        current_value: f64,
        threshold_value: f64,
        sample_count: u32,
        delta: serde_json::Value,
        now_ns: i64,
    ) -> Result<BreakerState, KernelError> {
        let prev_hash = conn
            .query_row(
                "SELECT row_hash FROM breaker_events ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("breaker head hash: {e}")))?
            .map(|b| bytes_to_32(&b))
            .transpose()?
            .unwrap_or([0u8; 32]);

        let event_id = Uuid::now_v7();
        let delta_jcs = to_jcs(&delta)?;
        let row_jcs = to_jcs(&json!({
            "event_id": event_id.to_string(),
            "scope_id": scope_id,
            "kind": kind.as_str(),
            "status": status.as_str(),
            "current_value": current_value,
            "threshold_value": threshold_value,
            "sample_count": sample_count,
            "delta_jcs": delta_jcs,
            "created_ns": now_ns
        }))?;
        let row_hash = compute_row_hash(&prev_hash, &row_jcs);

        conn.execute(
            "INSERT INTO breaker_events (
                event_id, scope_id, kind, status, current_value, threshold_value,
                sample_count, delta_jcs, prev_row_hash, row_hash, created_ns
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                event_id.as_bytes().as_slice(),
                scope_id,
                kind.as_str(),
                status.as_str(),
                current_value,
                threshold_value,
                i64::from(sample_count),
                delta_jcs,
                prev_hash.as_slice(),
                row_hash.as_slice(),
                now_ns
            ],
        )
        .map_err(|e| KernelError::Storage(format!("insert breaker_event: {e}")))?;

        Ok(BreakerState {
            scope_id: scope_id.to_owned(),
            kind,
            status,
            current_value,
            threshold_value,
            sample_count,
            trip_reason: if status == BreakerStatus::Open {
                Some(delta_jcs)
            } else {
                None
            },
            updated_ns: now_ns,
        })
    }

    /// Appends an `audit_events` row carrying canonical `ext_jcs` metadata.
    pub fn append_event_with_ext(
        &self,
        entry: &AuditOutboxEntry,
        ext_jcs: &str,
    ) -> Result<AuditEvent, KernelError> {
        require_clean_text("actor", &entry.actor)?;
        if entry.payload_jcs.len() > MAX_AUDIT_PAYLOAD_BYTES {
            return Err(KernelError::Storage(format!(
                "audit payload_jcs exceeds {MAX_AUDIT_PAYLOAD_BYTES} bytes"
            )));
        }
        if ext_jcs.len() > MAX_AUDIT_EXT_JCS_BYTES {
            return Err(KernelError::Storage(format!(
                "audit ext_jcs exceeds {MAX_AUDIT_EXT_JCS_BYTES} bytes"
            )));
        }
        let norm_ext = normalize_ext_jcs(ext_jcs)?;
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| KernelError::Storage(format!("begin audit tx failed: {e}")))?;
        let existing: Option<RawAuditRowWithExt> = tx
            .query_row(
                "SELECT seq, event_id, category, actor, payload_jcs, ext_jcs, prev_row_hash, row_hash, created_ns
                 FROM audit_events WHERE event_id = ?1",
                params![entry.event_id.as_bytes().as_slice()],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("lookup audit_event: {e}")))?;

        if let Some((seq, eid, cat, actor, payload_jcs, stored_ext, prev_b, row_b, created_ns)) =
            existing
        {
            let parsed_cat = parse_audit_category(&cat)?;
            if parsed_cat != entry.category
                || actor != entry.actor
                || payload_jcs != entry.payload_jcs
                || stored_ext != norm_ext
            {
                return Err(KernelError::Storage(format!(
                    "audit event_id conflict for {}",
                    entry.event_id
                )));
            }
            tx.commit()
                .map_err(|e| KernelError::Storage(format!("commit audit tx failed: {e}")))?;
            return Ok(AuditEvent {
                seq: seq as u64,
                event_id: bytes_to_uuid(&eid)?,
                category: parsed_cat,
                actor,
                payload_jcs,
                prev_row_hash: Sha256Digest(bytes_to_32(&prev_b)?),
                row_hash: Sha256Digest(bytes_to_32(&row_b)?),
                created_ns,
            });
        }

        let prev_hash = tx
            .query_row(
                "SELECT row_hash FROM audit_events ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("audit head hash: {e}")))?
            .map(|b| bytes_to_32(&b))
            .transpose()?
            .unwrap_or([0u8; 32]);

        let cat_str = format!("{:?}", entry.category);
        let row_jcs = audit_row_jcs_with_ext(
            &entry.event_id,
            &cat_str,
            &entry.actor,
            &entry.payload_jcs,
            &norm_ext,
            entry.created_ns,
        )?;
        let row_hash = compute_row_hash(&prev_hash, &row_jcs);

        tx.execute(
            "INSERT INTO audit_events (event_id, category, actor, payload_jcs, ext_jcs, prev_row_hash, row_hash, created_ns)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                entry.event_id.as_bytes().as_slice(),
                cat_str,
                entry.actor,
                entry.payload_jcs,
                norm_ext,
                prev_hash.as_slice(),
                row_hash.as_slice(),
                entry.created_ns
            ],
        )
        .map_err(|e| KernelError::Storage(format!("insert audit_event: {e}")))?;

        let seq = tx.last_insert_rowid() as u64;
        tx.commit()
            .map_err(|e| KernelError::Storage(format!("commit audit tx failed: {e}")))?;
        Ok(AuditEvent {
            seq,
            event_id: entry.event_id,
            category: entry.category,
            actor: entry.actor.clone(),
            payload_jcs: entry.payload_jcs.clone(),
            prev_row_hash: Sha256Digest(prev_hash),
            row_hash: Sha256Digest(row_hash),
            created_ns: entry.created_ns,
        })
    }

    /// Appends one hash-chained row into `verify_receipts` (zero `ALTER TABLE`).
    pub fn record_verify_receipt(
        &self,
        input: &SwarmVerifyReceiptInput,
    ) -> Result<(u64, Sha256Digest), KernelError> {
        require_clean_text("lane", &input.lane)?;
        require_clean_text("bucket", &input.bucket)?;
        require_clean_text("status_tag", &input.status_tag)?;
        require_clean_text("verdict", &input.verdict)?;
        require_clean_text("attribution", &input.attribution)?;
        let norm_ext = normalize_ext_jcs(&input.ext_jcs)?;
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| KernelError::Storage(format!("begin verify_receipt tx: {e}")))?;
        let prev_hash = tx
            .query_row(
                "SELECT row_hash FROM verify_receipts ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("verify_receipts head hash: {e}")))?
            .map(|b| bytes_to_32(&b))
            .transpose()?
            .unwrap_or([0u8; 32]);

        let row_jcs = to_jcs(&json!({
            "envelope_id": input.envelope_id.to_string(),
            "change_id": hex_lower(&input.change_id.0),
            "lane": input.lane,
            "bucket": input.bucket,
            "evidence_tier": input.evidence_tier,
            "assurance_rank": input.assurance_rank,
            "disposition": input.disposition,
            "status_tag": input.status_tag,
            "verdict": input.verdict,
            "attribution": input.attribution,
            "read_only_ok": input.read_only_ok,
            "pre_tree_sha384": hex_lower(&input.pre_tree_sha384.0),
            "post_tree_sha384": hex_lower(&input.post_tree_sha384.0),
            "ext_jcs": norm_ext,
            "created_ns": input.created_ns
        }))?;
        let row_hash = compute_row_hash(&prev_hash, &row_jcs);

        tx.execute(
            "INSERT INTO verify_receipts (
                envelope_id, change_id, lane, bucket, evidence_tier, assurance_rank, disposition,
                status_tag, verdict, attribution, read_only_ok, pre_tree_sha384, post_tree_sha384,
                ext_jcs, prev_row_hash, row_hash, created_ns
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                input.envelope_id.as_bytes().as_slice(),
                input.change_id.0.as_slice(),
                input.lane,
                input.bucket,
                i64::from(input.evidence_tier),
                i64::from(input.assurance_rank),
                i64::from(input.disposition),
                input.status_tag,
                input.verdict,
                input.attribution,
                i64::from(input.read_only_ok),
                input.pre_tree_sha384.0.as_slice(),
                input.post_tree_sha384.0.as_slice(),
                norm_ext,
                prev_hash.as_slice(),
                row_hash.as_slice(),
                input.created_ns
            ],
        )
        .map_err(|e| KernelError::Storage(format!("insert verify_receipt: {e}")))?;

        let seq = tx.last_insert_rowid() as u64;
        tx.commit()
            .map_err(|e| KernelError::Storage(format!("commit verify_receipt tx: {e}")))?;
        Ok((seq, Sha256Digest(row_hash)))
    }

    /// Appends one hash-chained row into `compute_receipts` (zero `ALTER TABLE`).
    pub fn record_compute_receipt(
        &self,
        input: &SwarmComputeReceiptInput,
    ) -> Result<(u64, Sha256Digest), KernelError> {
        require_clean_text("leg_id", &input.leg_id)?;
        require_clean_text("class", &input.class)?;
        require_clean_text("target_id", &input.target_id)?;
        require_clean_text("target_kind", &input.target_kind)?;
        require_clean_text("platform_os", &input.platform_os)?;
        require_clean_text("platform_arch", &input.platform_arch)?;
        let norm_ext = normalize_ext_jcs(&input.ext_jcs)?;
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| KernelError::Storage(format!("begin compute_receipt tx: {e}")))?;
        let prev_hash = tx
            .query_row(
                "SELECT row_hash FROM compute_receipts ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("compute_receipts head hash: {e}")))?
            .map(|b| bytes_to_32(&b))
            .transpose()?
            .unwrap_or([0u8; 32]);

        let row_jcs = to_jcs(&json!({
            "receipt_id": input.receipt_id.to_string(),
            "idempotency_key": hex_lower(&input.idempotency_key.0),
            "leg_id": input.leg_id,
            "request_digest": hex_lower(&input.request_digest.0),
            "change_id": hex_lower(&input.change_id.0),
            "class": input.class,
            "target_id": input.target_id,
            "target_kind": input.target_kind,
            "platform_os": input.platform_os,
            "platform_arch": input.platform_arch,
            "input_digest": hex_lower(&input.input_digest.0),
            "output_digest": input.output_digest.as_ref().map(|d| hex_lower(&d.0)),
            "exit_code": input.exit_code,
            "availability_hold": input.availability_hold,
            "duration_ms": input.duration_ms,
            "llm_ms": input.llm_ms,
            "remote_compute_ms": input.remote_compute_ms,
            "queue_ms": input.queue_ms,
            "human_wait_ms": input.human_wait_ms,
            "local_tool_ms": input.local_tool_ms,
            "cost_micro_usd": input.cost_micro_usd.0,
            "ext_jcs": norm_ext,
            "created_ns": input.created_ns
        }))?;
        let row_hash = compute_row_hash(&prev_hash, &row_jcs);

        tx.execute(
            "INSERT INTO compute_receipts (
                receipt_id, idempotency_key, leg_id, request_digest, change_id, class, target_id,
                target_kind, platform_os, platform_arch, input_digest, output_digest, exit_code,
                availability_hold, duration_ms, llm_ms, remote_compute_ms, queue_ms, human_wait_ms,
                local_tool_ms, cost_micro_usd, ext_jcs, prev_row_hash, row_hash, created_ns
             ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7,
                ?8, ?9, ?10, ?11, ?12, ?13,
                ?14, ?15, ?16, ?17, ?18, ?19,
                ?20, ?21, ?22, ?23, ?24, ?25
             )",
            params![
                input.receipt_id.as_bytes().as_slice(),
                input.idempotency_key.0.as_slice(),
                input.leg_id,
                input.request_digest.0.as_slice(),
                input.change_id.0.as_slice(),
                input.class,
                input.target_id,
                input.target_kind,
                input.platform_os,
                input.platform_arch,
                input.input_digest.0.as_slice(),
                input.output_digest.as_ref().map(|d| d.0.as_slice()),
                input.exit_code.map(i64::from),
                i64::from(input.availability_hold),
                checked_i64("duration_ms", input.duration_ms)?,
                checked_i64("llm_ms", input.llm_ms)?,
                checked_i64("remote_compute_ms", input.remote_compute_ms)?,
                checked_i64("queue_ms", input.queue_ms)?,
                checked_i64("human_wait_ms", input.human_wait_ms)?,
                checked_i64("local_tool_ms", input.local_tool_ms)?,
                checked_i64("cost_micro_usd", input.cost_micro_usd.0)?,
                norm_ext,
                prev_hash.as_slice(),
                row_hash.as_slice(),
                input.created_ns
            ],
        )
        .map_err(|e| KernelError::Storage(format!("insert compute_receipt: {e}")))?;

        let seq = tx.last_insert_rowid() as u64;
        tx.commit()
            .map_err(|e| KernelError::Storage(format!("commit compute_receipt tx: {e}")))?;
        Ok((seq, Sha256Digest(row_hash)))
    }

    /// Appends one local-first inference route decision event (`AuditCategory::PolicyDecision`).
    pub fn append_route_decision(
        &self,
        actor: &str,
        event: &RouteDecisionEvent,
        now_ns: i64,
    ) -> Result<u64, KernelError> {
        let payload_jcs = to_jcs(&json!({
            "trace_id": hex_lower(&event.trace_id),
            "span_id": hex_lower(&event.span_id),
            "intent": event.intent,
            "egress_tier": event.egress_tier,
            "engine_kind": event.engine_kind,
            "model_sha256": event.model_sha256,
            "reason": event.reason,
        }))?;
        let ext_jcs = to_jcs(&json!({
            "trace_id": hex_lower(&event.trace_id),
            "span_id": hex_lower(&event.span_id),
        }))?;
        let entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(0),
            event_id: Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: actor.to_owned(),
            payload_jcs,
            created_ns: now_ns,
        };
        Ok(self.append_event_with_ext(&entry, &ext_jcs)?.seq)
    }

    /// Appends one worker health/crash event (`AuditCategory::WorkerHealth`) with `ext_jcs`.
    pub fn append_worker_crash(
        &self,
        actor: &str,
        worker_id: WorkerId,
        reason: &str,
        ext_jcs: &str,
        now_ns: i64,
    ) -> Result<u64, KernelError> {
        let payload_jcs = to_jcs(&json!({
            "worker_id": worker_id.0.to_string(),
            "reason": reason,
        }))?;
        let entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(0),
            event_id: Uuid::now_v7(),
            category: AuditCategory::WorkerHealth,
            actor: actor.to_owned(),
            payload_jcs,
            created_ns: now_ns,
        };
        Ok(self.append_event_with_ext(&entry, ext_jcs)?.seq)
    }

    /// Idempotently appends one LLM `compute_receipts` row and returns its `seq`.
    pub fn append_compute_receipt(&self, row: &ComputeReceiptRow) -> Result<u64, KernelError> {
        let norm_ext = normalize_ext_jcs(&row.ext_jcs)?;
        let class = "llm";
        let target_kind = "engine";
        let leg_id = "primary";
        let platform_os = std::env::consts::OS;
        let platform_arch = std::env::consts::ARCH;

        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| KernelError::Storage(format!("begin append_compute_receipt tx: {e}")))?;

        let prev_hash = tx
            .query_row(
                "SELECT row_hash FROM compute_receipts ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("compute_receipts head hash: {e}")))?
            .map(|b| bytes_to_32(&b))
            .transpose()?
            .unwrap_or([0u8; 32]);

        let row_jcs = to_jcs(&json!({
            "receipt_id": Uuid::from_bytes(row.receipt_id).to_string(),
            "idempotency_key": hex_lower(&row.idempotency_key),
            "leg_id": leg_id,
            "request_digest": hex_lower(&row.request_digest),
            "change_id": hex_lower(&row.change_id),
            "class": class,
            "target_id": row.target_id,
            "target_kind": target_kind,
            "platform_os": platform_os,
            "platform_arch": platform_arch,
            "input_digest": hex_lower(&row.input_digest),
            "output_digest": serde_json::Value::Null,
            "exit_code": serde_json::Value::Null,
            "availability_hold": false,
            "duration_ms": row.duration_ms,
            "llm_ms": row.llm_ms,
            "remote_compute_ms": 0u64,
            "queue_ms": 0u64,
            "human_wait_ms": 0u64,
            "local_tool_ms": 0u64,
            "cost_micro_usd": row.cost_micro_usd,
            "ext_jcs": norm_ext,
            "created_ns": row.created_ns
        }))?;
        let row_hash = compute_row_hash(&prev_hash, &row_jcs);

        let inserted = tx
            .execute(
                "INSERT OR IGNORE INTO compute_receipts (
                    receipt_id, idempotency_key, leg_id, request_digest, change_id, class, target_id,
                    target_kind, platform_os, platform_arch, input_digest, output_digest, exit_code,
                    availability_hold, duration_ms, llm_ms, remote_compute_ms, queue_ms, human_wait_ms,
                    local_tool_ms, cost_micro_usd, ext_jcs, prev_row_hash, row_hash, created_ns
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7,
                    ?8, ?9, ?10, ?11, NULL, NULL,
                    0, ?12, ?13, 0, 0, 0,
                    0, ?14, ?15, ?16, ?17, ?18
                 )",
                params![
                    row.receipt_id.as_slice(),
                    row.idempotency_key.as_slice(),
                    leg_id,
                    row.request_digest.as_slice(),
                    row.change_id.as_slice(),
                    class,
                    row.target_id,
                    target_kind,
                    platform_os,
                    platform_arch,
                    row.input_digest.as_slice(),
                    i64::try_from(row.duration_ms).unwrap_or(i64::MAX),
                    i64::try_from(row.llm_ms).unwrap_or(i64::MAX),
                    i64::try_from(row.cost_micro_usd).unwrap_or(i64::MAX),
                    norm_ext,
                    prev_hash.as_slice(),
                    row_hash.as_slice(),
                    row.created_ns,
                ],
            )
            .map_err(|e| KernelError::Storage(format!("append compute_receipt: {e}")))?;

        let seq: i64 = if inserted > 0 {
            tx.last_insert_rowid()
        } else {
            tx.query_row(
                "SELECT seq FROM compute_receipts WHERE idempotency_key = ?1 AND leg_id = ?2",
                params![row.idempotency_key.as_slice(), leg_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("lookup duplicate compute_receipt: {e}")))?
            .ok_or_else(|| {
                KernelError::Storage(
                    "duplicate receipt_id yielded zero rows for (idempotency_key, leg_id)".into(),
                )
            })?
        };
        tx.commit()
            .map_err(|e| KernelError::Storage(format!("commit append_compute_receipt tx: {e}")))?;
        Ok(seq as u64)
    }

    /// Returns the latest `availability_hold` flag recorded for `change_id`.
    pub fn latest_compute_availability_hold(
        &self,
        change_id: ChangeId,
    ) -> Result<Option<bool>, KernelError> {
        let conn = self.lock()?;
        let val: Option<i64> = conn
            .query_row(
                "SELECT availability_hold FROM compute_receipts
                 WHERE change_id = ?1 ORDER BY seq DESC LIMIT 1",
                params![change_id.0.as_slice()],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("query availability_hold: {e}")))?;
        Ok(val.map(|v| v != 0))
    }
}

fn compute_row_hash(prev_hash: &[u8; 32], row_jcs: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(prev_hash);
    hasher.update(row_jcs.as_bytes());
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn normalize_ext_jcs(raw: &str) -> Result<String, KernelError> {
    if raw.len() > MAX_AUDIT_EXT_JCS_BYTES {
        return Err(KernelError::Storage(format!(
            "audit ext_jcs exceeds {MAX_AUDIT_EXT_JCS_BYTES} bytes"
        )));
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok("{}".into());
    }
    let canonical = canonicalize_json_str(trimmed)?;
    if canonical.len() > MAX_AUDIT_EXT_JCS_BYTES {
        return Err(KernelError::Storage(format!(
            "audit ext_jcs exceeds {MAX_AUDIT_EXT_JCS_BYTES} bytes"
        )));
    }
    if !canonical.starts_with('{') {
        return Err(KernelError::Storage("ext_jcs must be a JSON object".into()));
    }
    Ok(canonical)
}

fn audit_row_jcs_with_ext(
    event_id: &Uuid,
    category: &str,
    actor: &str,
    payload_jcs: &str,
    ext_jcs: &str,
    created_ns: i64,
) -> Result<String, KernelError> {
    if ext_jcs == "{}" {
        to_jcs(&json!({
            "event_id": event_id.to_string(),
            "category": category,
            "actor": actor,
            "payload_jcs": payload_jcs,
            "created_ns": created_ns
        }))
    } else {
        to_jcs(&json!({
            "event_id": event_id.to_string(),
            "category": category,
            "actor": actor,
            "payload_jcs": payload_jcs,
            "ext_jcs": ext_jcs,
            "created_ns": created_ns
        }))
    }
}

type RawAuditRowWithExt = (
    i64,
    Vec<u8>,
    String,
    String,
    String,
    String,
    Vec<u8>,
    Vec<u8>,
    i64,
);

impl AuditLedger for AuditStore {
    fn append_idempotent(&self, entry: &AuditOutboxEntry) -> Result<AuditEvent, KernelError> {
        self.append_event_with_ext(entry, "{}")
    }

    fn verify_chain(&self, from_seq: u64, to_seq: Option<u64>) -> Result<u64, KernelError> {
        if from_seq > i64::MAX as u64 {
            return Err(KernelError::Storage("from_seq exceeds i64::MAX".to_owned()));
        }
        if to_seq.is_some_and(|end| from_seq > end) {
            return Ok(0);
        }
        let conn = self.lock()?;
        let mut expected_prev = if from_seq <= 1 {
            [0u8; 32]
        } else {
            let b: Vec<u8> = conn
                .query_row(
                    "SELECT row_hash FROM audit_events WHERE seq = ?1",
                    params![(from_seq - 1) as i64],
                    |r| r.get(0),
                )
                .map_err(|e| KernelError::Storage(format!("anchor hash missing: {e}")))?;
            bytes_to_32(&b)?
        };

        let upper = to_seq.unwrap_or(i64::MAX as u64).min(i64::MAX as u64);
        let mut stmt = conn
            .prepare(
                "SELECT seq, event_id, category, actor, payload_jcs, ext_jcs, prev_row_hash, row_hash, created_ns
                 FROM audit_events WHERE seq >= ?1 AND seq <= ?2 ORDER BY seq ASC",
            )
            .map_err(|e| KernelError::Storage(format!("prepare verify_chain: {e}")))?;
        let rows = stmt
            .query_map(params![from_seq as i64, upper as i64], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Vec<u8>>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, Vec<u8>>(6)?,
                    r.get::<_, Vec<u8>>(7)?,
                    r.get::<_, i64>(8)?,
                ))
            })
            .map_err(|e| KernelError::Storage(format!("query verify_chain: {e}")))?;

        let mut verified = 0u64;
        for (expected_seq, row) in (from_seq.max(1)..).zip(rows) {
            let (seq, eid, cat, actor, payload_jcs, ext_jcs, prev_b, row_b, created_ns) =
                row.map_err(|e| KernelError::Storage(format!("read chain row: {e}")))?;
            if seq < 0 || seq as u64 != expected_seq {
                return Err(KernelError::Storage(format!(
                    "hash chain sequence gap: expected {expected_seq}, got {seq}"
                )));
            }
            let prev = bytes_to_32(&prev_b)?;
            let stored = bytes_to_32(&row_b)?;
            if !bool::from(prev.ct_eq(&expected_prev)) {
                return Err(KernelError::Storage(format!(
                    "hash chain prev_row_hash mismatch at seq {seq}"
                )));
            }
            let event_id = bytes_to_uuid(&eid)?;
            let jcs = audit_row_jcs_with_ext(
                &event_id,
                &cat,
                &actor,
                &payload_jcs,
                &ext_jcs,
                created_ns,
            )?;
            let computed = compute_row_hash(&prev, &jcs);
            if !bool::from(computed.ct_eq(&stored)) {
                return Err(KernelError::Storage(format!(
                    "hash chain row_hash mismatch at seq {seq}"
                )));
            }
            expected_prev = stored;
            verified += 1;
        }
        Ok(verified)
    }

    fn head_hash(&self) -> Result<(u64, Sha256Digest), KernelError> {
        let conn = self.lock()?;
        let row: Option<(i64, Vec<u8>)> = conn
            .query_row(
                "SELECT seq, row_hash FROM audit_events ORDER BY seq DESC LIMIT 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("head_hash query: {e}")))?;
        match row {
            Some((seq, bytes)) => Ok((seq as u64, Sha256Digest(bytes_to_32(&bytes)?))),
            None => Ok((0, Sha256Digest([0u8; 32]))),
        }
    }
}

impl BreakerLedger for AuditStore {
    fn check_dispatch_allowed(
        &self,
        campaign_id: CampaignId,
        task_id: TaskId,
    ) -> Result<(), KernelError> {
        let conn = self.lock()?;
        if let Some(BreakerStatus::Open) = Self::latest_attempt_cap_status(&conn, task_id)? {
            return Err(KernelError::BreakerOpen(BreakerKind::AttemptCap));
        }
        let camp = campaign_id.0.to_string();
        let task = task_id.0.to_string();
        for (scope, kind) in [
            (task.as_str(), BreakerKind::TaskUsdCap),
            (camp.as_str(), BreakerKind::CampaignUsdCap),
            (camp.as_str(), BreakerKind::SystemicFaultStreak),
            (camp.as_str(), BreakerKind::RollingCleanRate),
        ] {
            if let Some((BreakerStatus::Open, _, _)) = Self::latest_breaker(&conn, scope, kind)? {
                return Err(KernelError::BreakerOpen(kind));
            }
        }
        Ok(())
    }

    fn record_attempt(
        &self,
        task_id: TaskId,
        generation: Generation,
        now_ns: i64,
    ) -> Result<BreakerState, KernelError> {
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| KernelError::Storage(format!("begin record_attempt tx: {e}")))?;
        let scope = format!("{}:g{}", task_id.0, generation.0);
        let (prev_status, prev) = Self::latest_breaker(&tx, &scope, BreakerKind::AttemptCap)?
            .map(|(s, v, _)| (s, v))
            .unwrap_or((BreakerStatus::Closed, 0.0));
        let next = prev + 1.0;
        let threshold = f64::from(self.breaker_cfg.attempt_cap);
        let status = if prev_status == BreakerStatus::Open || next >= threshold {
            BreakerStatus::Open
        } else {
            BreakerStatus::Closed
        };
        let state = Self::append_breaker_event(
            &tx,
            &scope,
            BreakerKind::AttemptCap,
            status,
            next,
            threshold,
            next as u32,
            json!({"delta": 1}),
            now_ns,
        )?;
        tx.commit()
            .map_err(|e| KernelError::Storage(format!("commit record_attempt tx: {e}")))?;
        Ok(state)
    }

    fn record_spend(
        &self,
        campaign_id: CampaignId,
        task_id: TaskId,
        cost: MicroUsd,
        now_ns: i64,
    ) -> Result<Vec<BreakerState>, KernelError> {
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| KernelError::Storage(format!("begin record_spend tx: {e}")))?;
        let task_scope = task_id.0.to_string();
        let camp_scope = campaign_id.0.to_string();

        let (prev_task_status, prev_task) =
            Self::latest_breaker(&tx, &task_scope, BreakerKind::TaskUsdCap)?
                .map(|(s, v, _)| (s, v))
                .unwrap_or((BreakerStatus::Closed, 0.0));
        let next_task = prev_task + cost.0 as f64;
        let task_thr = self.breaker_cfg.task_usd_cap.0 as f64;
        let task_status = if prev_task_status == BreakerStatus::Open || next_task >= task_thr {
            BreakerStatus::Open
        } else {
            BreakerStatus::Closed
        };
        let t_state = Self::append_breaker_event(
            &tx,
            &task_scope,
            BreakerKind::TaskUsdCap,
            task_status,
            next_task,
            task_thr,
            1,
            json!({"cost_micro_usd": cost.0}),
            now_ns,
        )?;

        let (prev_camp_status, prev_camp) =
            Self::latest_breaker(&tx, &camp_scope, BreakerKind::CampaignUsdCap)?
                .map(|(s, v, _)| (s, v))
                .unwrap_or((BreakerStatus::Closed, 0.0));
        let next_camp = prev_camp + cost.0 as f64;
        let camp_thr = self.breaker_cfg.campaign_usd_cap.0 as f64;
        let camp_status = if prev_camp_status == BreakerStatus::Open || next_camp >= camp_thr {
            BreakerStatus::Open
        } else {
            BreakerStatus::Closed
        };
        let c_state = Self::append_breaker_event(
            &tx,
            &camp_scope,
            BreakerKind::CampaignUsdCap,
            camp_status,
            next_camp,
            camp_thr,
            1,
            json!({"cost_micro_usd": cost.0}),
            now_ns,
        )?;

        tx.commit()
            .map_err(|e| KernelError::Storage(format!("commit record_spend tx: {e}")))?;
        Ok(vec![t_state, c_state])
    }

    fn record_fault(
        &self,
        campaign_id: CampaignId,
        is_rate_limit: bool,
        reason: &str,
        now_ns: i64,
    ) -> Result<BreakerState, KernelError> {
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| KernelError::Storage(format!("begin record_fault tx: {e}")))?;
        let scope = campaign_id.0.to_string();
        let (prev_status, prev_val, prev_samples) = Self::latest_breaker(
            &tx,
            &scope,
            BreakerKind::SystemicFaultStreak,
        )?
        .unwrap_or((BreakerStatus::Closed, 0.0, 0));
        if is_rate_limit {
            return Ok(BreakerState {
                scope_id: scope,
                kind: BreakerKind::SystemicFaultStreak,
                status: prev_status,
                current_value: prev_val,
                threshold_value: f64::from(self.breaker_cfg.systemic_fault_streak),
                sample_count: prev_samples,
                trip_reason: None,
                updated_ns: now_ns,
            });
        }
        let next = prev_val + 1.0;
        let threshold = f64::from(self.breaker_cfg.systemic_fault_streak);
        let status = if prev_status == BreakerStatus::Open || next >= threshold {
            BreakerStatus::Open
        } else {
            BreakerStatus::Closed
        };
        let state = Self::append_breaker_event(
            &tx,
            &scope,
            BreakerKind::SystemicFaultStreak,
            status,
            next,
            threshold,
            prev_samples + 1,
            json!({"reason": reason}),
            now_ns,
        )?;
        tx.commit()
            .map_err(|e| KernelError::Storage(format!("commit record_fault tx: {e}")))?;
        Ok(state)
    }

    fn clear_fault_streak(&self, campaign_id: CampaignId, now_ns: i64) -> Result<(), KernelError> {
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| KernelError::Storage(format!("begin clear_fault_streak tx: {e}")))?;
        let scope = campaign_id.0.to_string();
        if let Some((BreakerStatus::Open, _, _)) =
            Self::latest_breaker(&tx, &scope, BreakerKind::SystemicFaultStreak)?
        {
            return Err(KernelError::BreakerOpen(BreakerKind::SystemicFaultStreak));
        }
        Self::append_breaker_event(
            &tx,
            &scope,
            BreakerKind::SystemicFaultStreak,
            BreakerStatus::Closed,
            0.0,
            f64::from(self.breaker_cfg.systemic_fault_streak),
            0,
            json!({"event": "clean_reset"}),
            now_ns,
        )?;
        tx.commit()
            .map_err(|e| KernelError::Storage(format!("commit clear_fault_streak tx: {e}")))?;
        Ok(())
    }

    fn record_task_outcome(
        &self,
        campaign_id: CampaignId,
        clean: bool,
        now_ns: i64,
    ) -> Result<BreakerState, KernelError> {
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| KernelError::Storage(format!("begin record_task_outcome tx: {e}")))?;
        let scope = campaign_id.0.to_string();
        let already_open = matches!(
            Self::latest_breaker(&tx, &scope, BreakerKind::RollingCleanRate)?,
            Some((BreakerStatus::Open, _, _))
        );
        let past: Vec<String> = {
            let mut stmt = tx
                .prepare(
                    "SELECT delta_jcs FROM breaker_events
                     WHERE scope_id = ?1 AND kind = 'RollingCleanRate'
                     ORDER BY seq DESC LIMIT ?2",
                )
                .map_err(|e| KernelError::Storage(format!("prepare clean window: {e}")))?;
            stmt.query_map(
                params![
                    scope,
                    i64::from(self.breaker_cfg.rolling_window_n.saturating_sub(1))
                ],
                |r| r.get(0),
            )
            .map_err(|e| KernelError::Storage(format!("query clean window: {e}")))?
            .filter_map(Result::ok)
            .collect()
        };

        let mut total = 1u32;
        let mut clean_count = u32::from(clean);
        for d in past {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&d) {
                if val
                    .get("operator_reset")
                    .and_then(serde_json::Value::as_bool)
                    == Some(true)
                {
                    break;
                }
                if let Some(c) = val.get("clean").and_then(serde_json::Value::as_bool) {
                    total += 1;
                    if c {
                        clean_count += 1;
                    }
                }
            }
        }
        let rate = f64::from(clean_count) / f64::from(total);
        let status = if already_open
            || (total >= self.breaker_cfg.rolling_min_samples
                && rate < self.breaker_cfg.rolling_clean_rate_min)
        {
            BreakerStatus::Open
        } else {
            BreakerStatus::Closed
        };
        let state = Self::append_breaker_event(
            &tx,
            &scope,
            BreakerKind::RollingCleanRate,
            status,
            rate,
            self.breaker_cfg.rolling_clean_rate_min,
            total,
            json!({"clean": clean}),
            now_ns,
        )?;
        tx.commit()
            .map_err(|e| KernelError::Storage(format!("commit record_task_outcome tx: {e}")))?;
        Ok(state)
    }

    fn operator_reset(
        &self,
        scope_id: &str,
        kind: BreakerKind,
        actor: &str,
        reason: &str,
        now_ns: i64,
    ) -> Result<BreakerState, KernelError> {
        require_clean_text("scope_id", scope_id)?;
        require_clean_text("actor", actor)?;
        require_clean_text("reason", reason)?;
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| KernelError::Storage(format!("begin operator_reset tx: {e}")))?;
        let threshold = match kind {
            BreakerKind::AttemptCap => f64::from(self.breaker_cfg.attempt_cap),
            BreakerKind::TaskUsdCap => self.breaker_cfg.task_usd_cap.0 as f64,
            BreakerKind::CampaignUsdCap => self.breaker_cfg.campaign_usd_cap.0 as f64,
            BreakerKind::SystemicFaultStreak => f64::from(self.breaker_cfg.systemic_fault_streak),
            BreakerKind::RollingCleanRate => self.breaker_cfg.rolling_clean_rate_min,
        };
        let state = Self::append_breaker_event(
            &tx,
            scope_id,
            kind,
            BreakerStatus::Closed,
            0.0,
            threshold,
            0,
            json!({"operator_reset": true, "actor": actor, "reason": reason}),
            now_ns,
        )?;
        tx.commit()
            .map_err(|e| KernelError::Storage(format!("commit operator_reset tx: {e}")))?;
        Ok(state)
    }
}

fn bytes_to_uuid(raw: &[u8]) -> Result<Uuid, KernelError> {
    Uuid::from_slice(raw).map_err(|e| KernelError::Storage(format!("invalid uuid blob: {e}")))
}

fn bytes_to_32(raw: &[u8]) -> Result<[u8; 32], KernelError> {
    raw.try_into()
        .map_err(|_| KernelError::Storage("expected 32-byte blob".into()))
}

fn parse_breaker_status(s: &str) -> Result<BreakerStatus, KernelError> {
    match s {
        "Closed" => Ok(BreakerStatus::Closed),
        "Open" => Ok(BreakerStatus::Open),
        "HalfOpen" => Ok(BreakerStatus::HalfOpen),
        other => Err(KernelError::Storage(format!(
            "unknown BreakerStatus `{other}`"
        ))),
    }
}

fn audit_category_name(cat: AuditCategory) -> &'static str {
    match cat {
        AuditCategory::TaskLifecycle => "TaskLifecycle",
        AuditCategory::LeaseEvent => "LeaseEvent",
        AuditCategory::CheckpointEvent => "CheckpointEvent",
        AuditCategory::BreakerEvent => "BreakerEvent",
        AuditCategory::OracleReceipt => "OracleReceipt",
        AuditCategory::PolicyDecision => "PolicyDecision",
        AuditCategory::InboxEvent => "InboxEvent",
        AuditCategory::WorkerHealth => "WorkerHealth",
        AuditCategory::OperatorOverride => "OperatorOverride",
        AuditCategory::ConfigDrift => "ConfigDrift",
        AuditCategory::Attestation => "Attestation",
        AuditCategory::Tombstone => "Tombstone",
    }
}

fn parse_audit_category(s: &str) -> Result<AuditCategory, KernelError> {
    match s {
        "TaskLifecycle" => Ok(AuditCategory::TaskLifecycle),
        "LeaseEvent" => Ok(AuditCategory::LeaseEvent),
        "CheckpointEvent" => Ok(AuditCategory::CheckpointEvent),
        "BreakerEvent" => Ok(AuditCategory::BreakerEvent),
        "OracleReceipt" => Ok(AuditCategory::OracleReceipt),
        "PolicyDecision" => Ok(AuditCategory::PolicyDecision),
        "InboxEvent" => Ok(AuditCategory::InboxEvent),
        "WorkerHealth" => Ok(AuditCategory::WorkerHealth),
        "OperatorOverride" => Ok(AuditCategory::OperatorOverride),
        "ConfigDrift" => Ok(AuditCategory::ConfigDrift),
        "Attestation" => Ok(AuditCategory::Attestation),
        "Tombstone" => Ok(AuditCategory::Tombstone),
        other => Err(KernelError::Storage(format!(
            "unknown AuditCategory `{other}`"
        ))),
    }
}

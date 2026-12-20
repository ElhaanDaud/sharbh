//! Sole DDL owner and WAL single-writer store for `srx-oracle.db` (`specs/pty.md` §3.5).

use crate::{AuthorView, OracleError, OracleReceipt, ProbeLiveness};
use rusqlite::{Connection, OptionalExtension, params};
use srx_proto::{
    Bucket, ChangeId, ContentDigest, EvidenceTier, Oid, ProtoVersion, RepoHashAlgo, Sha384Digest,
    UnknownReason, Verdict, VerificationEnvelope, VerificationStatus,
};
use std::path::Path;
use std::sync::Mutex;

/// Exact 3-table `STRICT` schema for `srx-oracle.db` (`specs/pty.md` Section 3.5).
pub const ORACLE_V1_DDL: &str = r#"
CREATE TABLE probe_budgets (
    suite_id            TEXT PRIMARY KEY,
    campaign_id         BLOB NOT NULL CHECK (length(campaign_id) = 16),
    rule_pack_sha256    BLOB NOT NULL CHECK (length(rule_pack_sha256) = 32),
    max_probes          INTEGER NOT NULL CHECK (max_probes >= 0),
    probes_consumed     INTEGER NOT NULL CHECK (probes_consumed >= 0 AND probes_consumed <= max_probes),
    updated_ns          INTEGER NOT NULL
) STRICT;

CREATE TABLE probe_executions (
    receipt_id              BLOB PRIMARY KEY CHECK (length(receipt_id) = 16),
    run_id                  BLOB NOT NULL CHECK (length(run_id) = 16),
    suite_id                TEXT NOT NULL REFERENCES probe_budgets(suite_id),
    candidate_bundle_sha256 BLOB NOT NULL CHECK (length(candidate_bundle_sha256) = 32),
    pre_tree_sha384         BLOB NOT NULL CHECK (length(pre_tree_sha384) = 48),
    post_tree_sha384        BLOB CHECK (post_tree_sha384 IS NULL OR length(post_tree_sha384) = 48),
    read_only_verified      INTEGER NOT NULL DEFAULT 0 CHECK (read_only_verified IN (0, 1)),
    bucket                  TEXT NOT NULL CHECK (bucket IN ('deterministic', 'non_deterministic')),
    envelope_json           TEXT,
    status                  TEXT NOT NULL CHECK (status IN ('reserved', 'completed', 'crashed')),
    eval_ns                 INTEGER NOT NULL,
    mirrored_to_audit       INTEGER NOT NULL DEFAULT 0 CHECK (mirrored_to_audit IN (0, 1))
) STRICT;

CREATE TABLE detector_liveness (
    detector_id         TEXT PRIMARY KEY,
    detector_version    TEXT NOT NULL,
    clean_control_ok    INTEGER NOT NULL CHECK (clean_control_ok IN (0, 1)),
    planted_positive_ok INTEGER NOT NULL CHECK (planted_positive_ok IN (0, 1)),
    checked_ns          INTEGER NOT NULL
) STRICT;
"#;

/// Single-writer SQLite adapter owning `srx-oracle.db` with pre-execution budget decrement.
pub struct OracleStore {
    conn: Mutex<Connection>,
}

impl OracleStore {
    /// Opens or initializes an on-disk `srx-oracle.db` (`0600` on Unix) and recovers stale rows.
    pub fn open(path: &Path, now_ns: i64) -> Result<Self, OracleError> {
        let conn = Connection::open(path).map_err(|e| OracleError::IsolationCheckFailed {
            reason: format!("open srx-oracle.db failed: {e}"),
        })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
        Self::init(conn, false, now_ns)
    }

    /// Opens an in-memory `srx-oracle.db` for unit and integration tests.
    pub fn open_in_memory(now_ns: i64) -> Result<Self, OracleError> {
        let conn = Connection::open_in_memory().map_err(|e| OracleError::IsolationCheckFailed {
            reason: format!("open memory srx-oracle.db failed: {e}"),
        })?;
        Self::init(conn, true, now_ns)
    }

    fn init(conn: Connection, is_memory: bool, now_ns: i64) -> Result<Self, OracleError> {
        let mut pragmas = String::from(
            "PRAGMA foreign_keys = ON;\n\
             PRAGMA busy_timeout = 5000;\n\
             PRAGMA temp_store = MEMORY;\n\
             PRAGMA mmap_size = 0;\n\
             PRAGMA trusted_schema = OFF;\n\
             PRAGMA synchronous = FULL;\n",
        );
        if !is_memory {
            pragmas.insert_str(0, "PRAGMA journal_mode = WAL;\n");
        }
        conn.execute_batch(&pragmas)
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("pragma setup failed: {e}"),
            })?;
        let ver: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("read user_version failed: {e}"),
            })?;
        if ver > 1 {
            return Err(OracleError::IsolationCheckFailed {
                reason: format!("unsupported future oracle user_version {ver}"),
            });
        }
        if ver == 0 {
            conn.execute_batch(&format!(
                "BEGIN IMMEDIATE;\n{ORACLE_V1_DDL}\nPRAGMA user_version = 1;\nCOMMIT;"
            ))
            .map_err(|e| {
                let _ = conn.execute_batch("ROLLBACK;");
                OracleError::IsolationCheckFailed {
                    reason: format!("oracle v1 migration failed: {e}"),
                }
            })?;
        }
        let store = Self {
            conn: Mutex::new(conn),
        };
        let _ = store.recover_stale_reserved(now_ns)?;
        Ok(store)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, OracleError> {
        self.conn
            .lock()
            .map_err(|_| OracleError::IsolationCheckFailed {
                reason: "oracle db mutex poisoned".to_owned(),
            })
    }

    /// Transitions any interrupted `'reserved'` rows to `'crashed'` without refunding budget.
    pub fn recover_stale_reserved(&self, now_ns: i64) -> Result<u64, OracleError> {
        let conn = self.lock()?;
        conn.execute_batch("BEGIN IMMEDIATE;")
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("begin recovery tx: {e}"),
            })?;
        let rows: Vec<([u8; 16], Vec<u8>)> = {
            let mut stmt = conn
                .prepare("SELECT receipt_id, pre_tree_sha384 FROM probe_executions WHERE status = 'reserved'")
                .map_err(|e| OracleError::IsolationCheckFailed {
                    reason: format!("prepare recovery query: {e}"),
                })?;
            let iter = stmt
                .query_map([], |r| {
                    let rid: Vec<u8> = r.get(0)?;
                    let pre: Vec<u8> = r.get(1)?;
                    let mut rid_arr = [0u8; 16];
                    if rid.len() == 16 {
                        rid_arr.copy_from_slice(&rid);
                    }
                    Ok((rid_arr, pre))
                })
                .map_err(|e| OracleError::IsolationCheckFailed {
                    reason: format!("query reserved rows: {e}"),
                })?;
            let mut out = Vec::new();
            for item in iter {
                out.push(item.map_err(|e| OracleError::IsolationCheckFailed {
                    reason: format!("read reserved row: {e}"),
                })?);
            }
            out
        };

        let mut recovered = 0u64;
        for (receipt_id, pre_bytes) in rows {
            let mut pre = [0u8; 48];
            if pre_bytes.len() == 48 {
                pre.copy_from_slice(&pre_bytes);
            }
            let envelope = VerificationEnvelope {
                schema_version: ProtoVersion::CURRENT,
                envelope_id: receipt_id,
                change_id: ChangeId([0u8; 16]),
                tree_oid: Oid {
                    algo: RepoHashAlgo::Sha256,
                    bytes: [0u8; 32],
                },
                pre_tree_sha384: Sha384Digest(pre),
                post_tree_sha384: Sha384Digest(pre),
                bucket: Bucket::Deterministic,
                tier: EvidenceTier::Unverified,
                status: VerificationStatus::Error {
                    code: "OracleCrash".to_owned(),
                    detail: "probe interrupted before completion".to_owned(),
                },
                verdict: Verdict::Unknown {
                    reason: UnknownReason::InternalError,
                },
                verifier_id: "srx-oracle".to_owned(),
                tool_version: env!("CARGO_PKG_VERSION").to_owned(),
                eval_utc: "1970-01-01T00:00:00Z".to_owned(),
                duration_ms: 0,
                evidence_digest: ContentDigest([0u8; 32]),
                read_only_verified: false,
                summary: "probe interrupted before completion".to_owned(),
            };
            let env_json = serde_json::to_string(&envelope).map_err(|e| {
                OracleError::IsolationCheckFailed {
                    reason: format!("serialize crash envelope: {e}"),
                }
            })?;
            conn.execute(
                "UPDATE probe_executions
                 SET status = 'crashed', envelope_json = ?1, read_only_verified = 0, eval_ns = ?2
                 WHERE receipt_id = ?3 AND status = 'reserved'",
                params![env_json, now_ns, receipt_id.as_slice()],
            )
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("mark crashed row: {e}"),
            })?;
            recovered += 1;
        }
        conn.execute_batch("COMMIT;")
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("commit recovery tx: {e}"),
            })?;
        Ok(recovered)
    }

    /// Registers or keeps an existing probe budget for `suite_id`.
    pub fn register_budget(
        &self,
        suite_id: &str,
        campaign_id: [u8; 16],
        rule_pack_sha256: [u8; 32],
        max_probes: u32,
        now_ns: i64,
    ) -> Result<(), OracleError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT OR IGNORE INTO probe_budgets
             (suite_id, campaign_id, rule_pack_sha256, max_probes, probes_consumed, updated_ns)
             VALUES (?1, ?2, ?3, ?4, 0, ?5)",
            params![
                suite_id,
                campaign_id.as_slice(),
                rule_pack_sha256.as_slice(),
                i64::from(max_probes),
                now_ns
            ],
        )
        .map_err(|e| OracleError::IsolationCheckFailed {
            reason: format!("register_budget failed: {e}"),
        })?;
        Ok(())
    }

    /// Returns `(probes_consumed, probes_remaining)` for `suite_id`.
    pub fn budget_status(&self, suite_id: &str) -> Result<(u32, u32), OracleError> {
        let conn = self.lock()?;
        let row: Option<(i64, i64)> = conn
            .query_row(
                "SELECT probes_consumed, max_probes FROM probe_budgets WHERE suite_id = ?1",
                params![suite_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("query budget failed: {e}"),
            })?;
        let Some((consumed, max)) = row else {
            return Err(OracleError::IsolationCheckFailed {
                reason: format!("unknown probe suite `{suite_id}`"),
            });
        };
        let remaining = (max - consumed).max(0) as u32;
        Ok((consumed.max(0) as u32, remaining))
    }

    /// Records the latest two-halves detector liveness self-test outcome.
    pub fn record_liveness(
        &self,
        liveness: &ProbeLiveness,
        now_ns: i64,
    ) -> Result<(), OracleError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO detector_liveness
             (detector_id, detector_version, clean_control_ok, planted_positive_ok, checked_ns)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(detector_id) DO UPDATE SET
               detector_version = excluded.detector_version,
               clean_control_ok = excluded.clean_control_ok,
               planted_positive_ok = excluded.planted_positive_ok,
               checked_ns = excluded.checked_ns",
            params![
                liveness.detector_id,
                liveness.detector_version,
                i64::from(liveness.clean_control_ok),
                i64::from(liveness.planted_positive_ok),
                now_ns,
            ],
        )
        .map_err(|e| OracleError::IsolationCheckFailed {
            reason: format!("record_liveness failed: {e}"),
        })?;
        Ok(())
    }

    /// Atomically decrements budget and commits a `'reserved'` row BEFORE probe execution.
    pub fn reserve_probe(
        &self,
        receipt_id: [u8; 16],
        view: &AuthorView,
        pre_tree_sha384: Sha384Digest,
        bucket: Bucket,
        now_ns: i64,
    ) -> Result<(u32, u32), OracleError> {
        let conn = self.lock()?;
        conn.execute_batch("BEGIN IMMEDIATE;")
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("begin reserve tx: {e}"),
            })?;

        let row: Option<(i64, i64)> = conn
            .query_row(
                "SELECT probes_consumed, max_probes FROM probe_budgets WHERE suite_id = ?1",
                params![view.requested_suite_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| {
                let _ = conn.execute_batch("ROLLBACK;");
                OracleError::IsolationCheckFailed {
                    reason: format!("read budget in reserve tx: {e}"),
                }
            })?;
        let Some((consumed, max_probes)) = row else {
            let _ = conn.execute_batch("ROLLBACK;");
            return Err(OracleError::IsolationCheckFailed {
                reason: format!("unknown probe suite `{}`", view.requested_suite_id),
            });
        };
        if consumed >= max_probes {
            let _ = conn.execute_batch("ROLLBACK;");
            return Err(OracleError::ProbeBudgetExhausted {
                suite_id: view.requested_suite_id.clone(),
            });
        }

        let new_consumed = consumed + 1;
        conn.execute(
            "UPDATE probe_budgets SET probes_consumed = ?1, updated_ns = ?2 WHERE suite_id = ?3",
            params![new_consumed, now_ns, view.requested_suite_id],
        )
        .map_err(|e| {
            let _ = conn.execute_batch("ROLLBACK;");
            OracleError::IsolationCheckFailed {
                reason: format!("decrement budget: {e}"),
            }
        })?;

        let bucket_str = match bucket {
            Bucket::Deterministic => "deterministic",
            Bucket::NonDeterministic => "non_deterministic",
        };
        conn.execute(
            "INSERT INTO probe_executions
             (receipt_id, run_id, suite_id, candidate_bundle_sha256, pre_tree_sha384,
              post_tree_sha384, read_only_verified, bucket, envelope_json, status, eval_ns,
              mirrored_to_audit)
             VALUES (?1, ?2, ?3, ?4, ?5, NULL, 0, ?6, NULL, 'reserved', ?7, 0)",
            params![
                receipt_id.as_slice(),
                view.run_id.as_slice(),
                view.requested_suite_id,
                view.candidate_bundle_sha256.0.as_slice(),
                pre_tree_sha384.0.as_slice(),
                bucket_str,
                now_ns,
            ],
        )
        .map_err(|e| {
            let _ = conn.execute_batch("ROLLBACK;");
            OracleError::IsolationCheckFailed {
                reason: format!("insert reserved probe: {e}"),
            }
        })?;

        conn.execute_batch("COMMIT;")
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("commit reserve tx: {e}"),
            })?;
        Ok((new_consumed as u32, (max_probes - new_consumed) as u32))
    }

    /// Completes a previously reserved execution row with post-tree custody and verdict envelope.
    pub fn complete_probe(
        &self,
        receipt_id: [u8; 16],
        post_tree_sha384: Sha384Digest,
        read_only_verified: bool,
        envelope: &VerificationEnvelope,
        now_ns: i64,
    ) -> Result<(), OracleError> {
        let env_json =
            serde_json::to_string(envelope).map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("serialize envelope: {e}"),
            })?;
        let conn = self.lock()?;
        conn.execute(
            "UPDATE probe_executions
             SET post_tree_sha384 = ?1, read_only_verified = ?2, envelope_json = ?3,
                 status = 'completed', eval_ns = ?4
             WHERE receipt_id = ?5",
            params![
                post_tree_sha384.0.as_slice(),
                i64::from(read_only_verified),
                env_json,
                now_ns,
                receipt_id.as_slice(),
            ],
        )
        .map_err(|e| OracleError::IsolationCheckFailed {
            reason: format!("complete_probe failed: {e}"),
        })?;
        Ok(())
    }

    /// Lists unmirrored completed/crashed receipts for idempotent mirroring into `srx-audit.db`.
    pub fn pending_receipts(&self, limit: usize) -> Result<Vec<OracleReceipt>, OracleError> {
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare(
                "SELECT e.receipt_id, e.run_id, e.suite_id, e.pre_tree_sha384, e.post_tree_sha384,
                        e.read_only_verified, e.bucket, e.envelope_json, e.eval_ns,
                        b.probes_consumed, b.max_probes
                 FROM probe_executions e
                 JOIN probe_budgets b ON b.suite_id = e.suite_id
                 WHERE e.mirrored_to_audit = 0 AND e.status IN ('completed', 'crashed')
                 ORDER BY e.eval_ns ASC, e.receipt_id ASC
                 LIMIT ?1",
            )
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("prepare pending_receipts: {e}"),
            })?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                let rid: Vec<u8> = r.get(0)?;
                let run_id: Vec<u8> = r.get(1)?;
                let suite_id: String = r.get(2)?;
                let pre: Vec<u8> = r.get(3)?;
                let post: Option<Vec<u8>> = r.get(4)?;
                let ro: i64 = r.get(5)?;
                let bucket_s: String = r.get(6)?;
                let env_json: String = r.get(7)?;
                let eval_ns: i64 = r.get(8)?;
                let consumed: i64 = r.get(9)?;
                let max_p: i64 = r.get(10)?;
                Ok((
                    rid, run_id, suite_id, pre, post, ro, bucket_s, env_json, eval_ns, consumed,
                    max_p,
                ))
            })
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("query pending_receipts: {e}"),
            })?;

        let mut out = Vec::new();
        for item in rows {
            let (
                rid,
                run_id,
                suite_id,
                pre,
                post,
                ro,
                bucket_s,
                env_json,
                eval_ns,
                consumed,
                max_p,
            ) = item.map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("read receipt row: {e}"),
            })?;
            let mut rid_arr = [0u8; 16];
            let mut run_arr = [0u8; 16];
            let mut pre_arr = [0u8; 48];
            if rid.len() != 16 || run_id.len() != 16 || pre.len() != 48 {
                return Err(OracleError::IsolationCheckFailed {
                    reason: "corrupt receipt digest lengths".to_owned(),
                });
            }
            rid_arr.copy_from_slice(&rid);
            run_arr.copy_from_slice(&run_id);
            pre_arr.copy_from_slice(&pre);
            let mut post_arr = pre_arr;
            if let Some(p) = post
                && p.len() == 48
            {
                post_arr.copy_from_slice(&p);
            }
            let envelope: VerificationEnvelope =
                serde_json::from_str(&env_json).map_err(|e| OracleError::IsolationCheckFailed {
                    reason: format!("decode envelope_json: {e}"),
                })?;
            let bucket = if bucket_s == "non_deterministic" {
                Bucket::NonDeterministic
            } else {
                Bucket::Deterministic
            };
            out.push(OracleReceipt {
                receipt_id: rid_arr,
                run_id: run_arr,
                suite_id,
                pre_tree_sha384: Sha384Digest(pre_arr),
                post_tree_sha384: Sha384Digest(post_arr),
                read_only_verified: ro == 1,
                bucket,
                eval_utc: crate::EvalUtc(envelope.eval_utc.clone()),
                envelope,
                probes_consumed_total: consumed.max(0) as u32,
                probes_remaining: (max_p - consumed).max(0) as u32,
                recorded_ns: eval_ns,
            });
        }
        Ok(out)
    }

    /// Marks receipts as mirrored into `srx-audit.db` idempotently.
    pub fn ack_receipts(&self, receipt_ids: &[[u8; 16]]) -> Result<(), OracleError> {
        let conn = self.lock()?;
        conn.execute_batch("BEGIN IMMEDIATE;")
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("begin ack tx: {e}"),
            })?;
        for id in receipt_ids {
            conn.execute(
                "UPDATE probe_executions SET mirrored_to_audit = 1 WHERE receipt_id = ?1",
                params![id.as_slice()],
            )
            .map_err(|e| {
                let _ = conn.execute_batch("ROLLBACK;");
                OracleError::IsolationCheckFailed {
                    reason: format!("ack receipt failed: {e}"),
                }
            })?;
        }
        conn.execute_batch("COMMIT;")
            .map_err(|e| OracleError::IsolationCheckFailed {
                reason: format!("commit ack tx: {e}"),
            })?;
        Ok(())
    }

    /// Inserts a synthetic `'reserved'` row directly for crash-recovery testing.
    #[doc(hidden)]
    pub fn insert_raw_reserved_for_test(
        &self,
        receipt_id: [u8; 16],
        run_id: [u8; 16],
        suite_id: &str,
        pre_tree_sha384: Sha384Digest,
        now_ns: i64,
    ) -> Result<(), OracleError> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE probe_budgets SET probes_consumed = probes_consumed + 1 WHERE suite_id = ?1",
            params![suite_id],
        )
        .map_err(|e| OracleError::IsolationCheckFailed {
            reason: format!("test increment: {e}"),
        })?;
        conn.execute(
            "INSERT INTO probe_executions
             (receipt_id, run_id, suite_id, candidate_bundle_sha256, pre_tree_sha384,
              post_tree_sha384, read_only_verified, bucket, envelope_json, status, eval_ns,
              mirrored_to_audit)
             VALUES (?1, ?2, ?3, ?4, ?5, NULL, 0, 'deterministic', NULL, 'reserved', ?6, 0)",
            params![
                receipt_id.as_slice(),
                run_id.as_slice(),
                suite_id,
                [0u8; 32].as_slice(),
                pre_tree_sha384.0.as_slice(),
                now_ns,
            ],
        )
        .map_err(|e| OracleError::IsolationCheckFailed {
            reason: format!("test reserved insert: {e}"),
        })?;
        Ok(())
    }
}

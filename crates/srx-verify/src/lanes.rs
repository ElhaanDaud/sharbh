//! Remaining Checkpoint `0F` verification lanes: SQLite `verify_cache`, structural assertion
//! scanner, mutation/migration gates, Lean 4 anti-cheat, bug refutation, and `DEFERRED.md` ratchet.

use crate::engine::MAX_VERIFY_CACHE_ENTRIES;
use crate::lattice::is_transient_unknown;
use crate::{
    CacheKey, DeferredEntry, FailureAttribution, FileAssertionDelta, MigrationCheck,
    MigrationCheckResult, MutationReport, StructuralRuleEngine, VerificationFinding, VerifyError,
    VerifyReport,
};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use srx_proto::{
    AssuranceRank, Bucket, BufferRev, ByteOffset, ByteSpan, ContentDigest, Disposition,
    EvidenceTier, Oid, ProtoVersion, RepoHashAlgo, Sha384Digest, UnknownReason, Verdict,
    VerificationEnvelope, VerificationStatus, VerifyLane,
};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use uuid::Uuid;

fn sidecar_path(base: &Path, suffix: &str) -> PathBuf {
    let mut os: OsString = base.as_os_str().to_owned();
    os.push(suffix);
    PathBuf::from(os)
}

fn reject_if_symlink_or_nonfile(path: &Path) -> Result<(), VerifyError> {
    if let Ok(meta) = std::fs::symlink_metadata(path)
        && (meta.file_type().is_symlink() || !meta.file_type().is_file())
    {
        return Err(VerifyError::SandboxViolation(format!(
            "verify_cache path must be a regular non-symlink file: {}",
            path.display()
        )));
    }
    Ok(())
}

/// Summary counters for a persistent or in-memory `verify_cache` database.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyCacheStats {
    pub entries: u64,
    pub capacity: u64,
    pub oldest_created_ns: Option<i64>,
    pub newest_hit_ns: Option<i64>,
}

/// Maximum serialized JSON byte size permitted for one `verify_cache` row (`1 MiB`).
pub const MAX_VERIFY_CACHE_JSON_BYTES: usize = 1024 * 1024;

const VERIFY_CACHE_DDL: &str = "
CREATE TABLE IF NOT EXISTS verify_cache (
  cache_key_sha256 BLOB PRIMARY KEY CHECK (length(cache_key_sha256) = 32),
  tool_id          TEXT NOT NULL,
  tool_version     TEXT NOT NULL,
  lane             TEXT NOT NULL CHECK (lane IN ('lane0', 'lane1', 'lane2')),
  status_tag       TEXT NOT NULL CHECK (status_tag NOT IN ('timed_out', 'error')),
  envelope_json    TEXT NOT NULL,
  created_ns       INTEGER NOT NULL,
  last_hit_ns      INTEGER NOT NULL
) STRICT;
";

fn lane_to_str(lane: VerifyLane) -> &'static str {
    match lane {
        VerifyLane::Lane0 => "lane0",
        VerifyLane::Lane1 => "lane1",
        VerifyLane::Lane2 => "lane2",
    }
}

fn status_tag(status: &VerificationStatus) -> &'static str {
    match status {
        VerificationStatus::Verified => "verified",
        VerificationStatus::BoundedVerified { .. } => "bounded_verified",
        VerificationStatus::CounterexampleFound => "counterexample_found",
        VerificationStatus::Violated => "violated",
        VerificationStatus::Unknown { .. } => "unknown",
        VerificationStatus::TimedOut => "timed_out",
        VerificationStatus::Unsupported { .. } => "unsupported",
        VerificationStatus::Error { .. } => "error",
    }
}

fn is_cacheable_report(report: &VerifyReport) -> bool {
    report.envelope.bucket == Bucket::Deterministic
        && !is_transient_unknown(&report.envelope.status)
        && !matches!(
            report.envelope.status,
            VerificationStatus::TimedOut | VerificationStatus::Error { .. }
        )
        && report.envelope.read_only_verified
        && report.envelope.pre_tree_sha384 == report.envelope.post_tree_sha384
        && !matches!(
            report.envelope.verdict,
            Verdict::Unknown {
                reason: UnknownReason::TimedOut
                    | UnknownReason::ResourceExhausted
                    | UnknownReason::Cancelled
                    | UnknownReason::AvailabilityHold
                    | UnknownReason::InternalError
                    | UnknownReason::DetectorInert
                    | UnknownReason::TreeMutated
            }
        )
}

/// Persistent SQLite `verify_cache` store backing `specs/verify.md` §3.2 (`V-TEST-08`).
#[derive(Debug)]
pub struct SqliteVerifyCache {
    conn: Connection,
}

impl SqliteVerifyCache {
    /// Opens an in-memory `verify_cache` store.
    pub fn open_in_memory() -> Result<Self, VerifyError> {
        let conn = Connection::open_in_memory()
            .map_err(|e| VerifyError::Io(format!("open in-memory verify_cache: {e}")))?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;\n\
             PRAGMA busy_timeout = 5000;\n\
             PRAGMA temp_store = MEMORY;\n\
             PRAGMA mmap_size = 0;\n\
             PRAGMA trusted_schema = OFF;\n",
        )
        .map_err(|e| VerifyError::Io(format!("verify_cache pragma setup: {e}")))?;
        conn.execute_batch(VERIFY_CACHE_DDL)
            .map_err(|e| VerifyError::Io(format!("init verify_cache schema: {e}")))?;
        Ok(Self { conn })
    }

    /// Opens or creates an on-disk `verify_cache` rejecting symlinks and non-regular files.
    pub fn open(path: &Path) -> Result<Self, VerifyError> {
        let wal_path = sidecar_path(path, "-wal");
        let shm_path = sidecar_path(path, "-shm");
        reject_if_symlink_or_nonfile(path)?;
        reject_if_symlink_or_nonfile(&wal_path)?;
        reject_if_symlink_or_nonfile(&shm_path)?;

        let conn = Connection::open(path)
            .map_err(|e| VerifyError::Io(format!("open verify_cache {}: {e}", path.display())))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(
                |e| {
                    VerifyError::Io(format!(
                        "set_permissions 0600 on verify_cache {}: {e}",
                        path.display()
                    ))
                },
            )?;
        }
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;\n\
             PRAGMA foreign_keys = ON;\n\
             PRAGMA busy_timeout = 5000;\n\
             PRAGMA temp_store = MEMORY;\n\
             PRAGMA mmap_size = 0;\n\
             PRAGMA trusted_schema = OFF;\n\
             PRAGMA synchronous = NORMAL;\n",
        )
        .map_err(|e| VerifyError::Io(format!("verify_cache pragma setup: {e}")))?;
        conn.execute_batch(VERIFY_CACHE_DDL)
            .map_err(|e| VerifyError::Io(format!("init verify_cache schema: {e}")))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for sidecar in [&wal_path, &shm_path] {
                if let Ok(meta) = std::fs::symlink_metadata(sidecar)
                    && meta.file_type().is_file()
                {
                    std::fs::set_permissions(sidecar, std::fs::Permissions::from_mode(0o600))
                        .map_err(|e| {
                            VerifyError::Io(format!(
                                "set_permissions 0600 on {}: {e}",
                                sidecar.display()
                            ))
                        })?;
                }
            }
        }
        Ok(Self { conn })
    }

    /// Opens an existing on-disk `verify_cache` in strict read-only mode without creating files.
    pub fn open_read_only(path: &Path) -> Result<Self, VerifyError> {
        let meta = std::fs::symlink_metadata(path).map_err(|e| {
            VerifyError::Io(format!("inspect verify_cache {}: {e}", path.display()))
        })?;
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            return Err(VerifyError::SandboxViolation(format!(
                "verify_cache path must be a regular non-symlink file: {}",
                path.display()
            )));
        }
        let wal_path = sidecar_path(path, "-wal");
        let shm_path = sidecar_path(path, "-shm");
        reject_if_symlink_or_nonfile(&wal_path)?;
        reject_if_symlink_or_nonfile(&shm_path)?;

        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|e| {
            VerifyError::Io(format!(
                "open read-only verify_cache {}: {e}",
                path.display()
            ))
        })?;
        conn.execute_batch(
            "PRAGMA query_only = ON;\n\
             PRAGMA foreign_keys = ON;\n\
             PRAGMA busy_timeout = 5000;\n\
             PRAGMA temp_store = MEMORY;\n\
             PRAGMA mmap_size = 0;\n\
             PRAGMA trusted_schema = OFF;\n",
        )
        .map_err(|e| VerifyError::Io(format!("read-only verify_cache pragma setup: {e}")))?;
        let table_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'verify_cache'",
                [],
                |row| row.get(0),
            )
            .map_err(|e| VerifyError::Io(format!("verify verify_cache schema: {e}")))?;
        if table_count != 1 {
            return Err(VerifyError::InvalidInput(
                "missing verify_cache table".to_owned(),
            ));
        }
        Ok(Self { conn })
    }

    /// Looks up a cached [`VerifyReport`] by [`CacheKey`] digest and updates `last_hit_ns`.
    pub fn get(&self, key: &CacheKey, now_ns: i64) -> Result<Option<VerifyReport>, VerifyError> {
        let digest = key.digest_sha256();
        let raw_json: Option<String> = self
            .conn
            .query_row(
                "SELECT envelope_json FROM verify_cache WHERE cache_key_sha256 = ?1",
                params![digest.as_slice()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| VerifyError::Io(format!("query verify_cache: {e}")))?;
        let Some(json) = raw_json else {
            return Ok(None);
        };
        if json.len() > MAX_VERIFY_CACHE_JSON_BYTES {
            return Err(VerifyError::InvalidInput(
                "verify_cache entry exceeds size cap".to_owned(),
            ));
        }
        self.conn
            .execute(
                "UPDATE verify_cache SET last_hit_ns = ?1 WHERE cache_key_sha256 = ?2",
                params![now_ns, digest.as_slice()],
            )
            .map_err(|e| VerifyError::Io(format!("update verify_cache last_hit_ns: {e}")))?;
        let report: VerifyReport = serde_json::from_str(&json)
            .map_err(|e| VerifyError::InvalidInput(format!("corrupt verify_cache entry: {e}")))?;
        Ok(Some(report))
    }

    /// Stores a deterministic, non-transient, read-only [`VerifyReport`] in `verify_cache`.
    ///
    /// Returns `Ok(false)` when the report is ineligible for permanent caching.
    pub fn insert(&self, report: &VerifyReport, now_ns: i64) -> Result<bool, VerifyError> {
        if !is_cacheable_report(report) {
            return Ok(false);
        }
        let digest = report.cache_key.digest_sha256();
        let json = serde_json::to_string(report)
            .map_err(|e| VerifyError::InvalidInput(format!("serialize verify_cache entry: {e}")))?;
        if json.len() > MAX_VERIFY_CACHE_JSON_BYTES {
            return Err(VerifyError::InvalidInput(
                "verify_cache entry exceeds size cap".to_owned(),
            ));
        }
        let exists: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM verify_cache WHERE cache_key_sha256 = ?1",
                params![digest.as_slice()],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| VerifyError::Io(format!("check verify_cache key: {e}")))?;
        if exists.is_none() {
            let current = self.count()?;
            let cap = MAX_VERIFY_CACHE_ENTRIES as u64;
            if current >= cap {
                let to_evict = current.saturating_sub(cap).saturating_add(1);
                let limit_i64 = i64::try_from(to_evict).unwrap_or(i64::MAX);
                self.conn
                    .execute(
                        "DELETE FROM verify_cache WHERE cache_key_sha256 IN (
                            SELECT cache_key_sha256 FROM verify_cache
                            ORDER BY last_hit_ns ASC, created_ns ASC
                            LIMIT ?1
                        )",
                        params![limit_i64],
                    )
                    .map_err(|e| VerifyError::Io(format!("evict verify_cache LRU: {e}")))?;
            }
        }
        self.conn
            .execute(
                "INSERT OR REPLACE INTO verify_cache
                 (cache_key_sha256, tool_id, tool_version, lane, status_tag, envelope_json, created_ns, last_hit_ns)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
                params![
                    digest.as_slice(),
                    report.cache_key.tool_id,
                    report.cache_key.tool_version,
                    lane_to_str(report.lane),
                    status_tag(&report.envelope.status),
                    json,
                    now_ns,
                ],
            )
            .map_err(|e| VerifyError::Io(format!("insert verify_cache: {e}")))?;
        Ok(true)
    }

    /// Returns the number of rows currently stored in `verify_cache`.
    pub fn count(&self) -> Result<u64, VerifyError> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM verify_cache", [], |row| row.get(0))
            .map_err(|e| VerifyError::Io(format!("count verify_cache: {e}")))?;
        Ok(u64::try_from(count).unwrap_or(0))
    }

    /// Returns summary counters for `verify_cache`.
    pub fn stats(&self) -> Result<VerifyCacheStats, VerifyError> {
        let (count, oldest, newest): (i64, Option<i64>, Option<i64>) = self
            .conn
            .query_row(
                "SELECT COUNT(*), MIN(created_ns), MAX(last_hit_ns) FROM verify_cache",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .map_err(|e| VerifyError::Io(format!("stats verify_cache: {e}")))?;
        Ok(VerifyCacheStats {
            entries: u64::try_from(count).unwrap_or(0),
            capacity: MAX_VERIFY_CACHE_ENTRIES as u64,
            oldest_created_ns: oldest,
            newest_hit_ns: newest,
        })
    }

    /// Deletes all entries from `verify_cache` and returns the deleted row count.
    pub fn clear(&self) -> Result<u64, VerifyError> {
        let deleted = self
            .conn
            .execute("DELETE FROM verify_cache", [])
            .map_err(|e| VerifyError::Io(format!("clear verify_cache: {e}")))?;
        Ok(u64::try_from(deleted).unwrap_or(0))
    }
}

/// Pure-Rust structural assertion anti-cheat scanner implementing [`StructuralRuleEngine`] (`W-05`, `V-TEST-28`).
#[derive(Debug, Default, Clone)]
pub struct StructuralAssertionScanner {
    extra_blocked: Vec<String>,
}

impl StructuralAssertionScanner {
    /// Creates a scanner with default anti-cheat patterns plus optional custom patterns.
    pub fn new(extra_blocked: Vec<String>) -> Self {
        Self { extra_blocked }
    }
}

fn find_assert_eq_tautology(line: &str) -> Option<&'static str> {
    if line.contains("assert_ne!(false, true)") || line.contains("assert_ne!(true, false)") {
        return Some("assert_ne!(bool, !bool)");
    }
    let start = line.find("assert_eq!(")?;
    let rest = &line[start + "assert_eq!(".len()..];
    let mut depth = 0usize;
    let mut split_idx = None;
    let mut close_idx = None;
    for (idx, ch) in rest.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' if depth == 0 => {
                close_idx = Some(idx);
                break;
            }
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 && split_idx.is_none() => split_idx = Some(idx),
            _ => {}
        }
    }
    let comma = split_idx?;
    let end = close_idx?;
    let lhs = rest[..comma].trim();
    let rhs_part = &rest[comma + 1..end];
    let rhs = rhs_part.split(',').next()?.trim();
    if !lhs.is_empty() && lhs == rhs {
        Some("assert_eq!(x, x)")
    } else {
        None
    }
}

fn is_real_assertion_line(trimmed: &str) -> bool {
    trimmed.starts_with("assert!(")
        || trimmed.starts_with("assert_eq!(")
        || trimmed.starts_with("assert_ne!(")
        || trimmed.starts_with("assert ")
        || trimmed.contains("expect(")
}

fn scan_blocked_patterns(source: &str, extra_blocked: &[String]) -> Vec<String> {
    const BUILTIN_MARKERS: &[&str] = &[
        ".skip(",
        ".skip",
        "#[ignore]",
        "#[ignore =",
        "xfail",
        "except: pass",
        "sys.exit(0)",
        "assert!(true)",
    ];
    let mut hits = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        for marker in BUILTIN_MARKERS {
            if trimmed.contains(marker) {
                hits.push((*marker).to_owned());
                // Avoid double-reporting `.skip` when `.skip(` matched.
                if *marker == ".skip(" {
                    break;
                }
            }
        }
        if let Some(taut) = find_assert_eq_tautology(trimmed) {
            hits.push(taut.to_owned());
        }
        for pat in extra_blocked {
            if !pat.is_empty() && trimmed.contains(pat.as_str()) {
                hits.push(pat.clone());
            }
        }
    }
    hits
}

impl StructuralRuleEngine for StructuralAssertionScanner {
    fn engine_version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }

    fn scan_file(
        &self,
        _lang: &str,
        rel_path: &str,
        content: &[u8],
        rule_pack_sha256: [u8; 32],
    ) -> Result<Vec<VerificationFinding>, VerifyError> {
        let _ = rule_pack_sha256;
        let text = std::str::from_utf8(content)
            .map_err(|e| VerifyError::InvalidInput(format!("non-utf8 source {rel_path}: {e}")))?;
        let hits = scan_blocked_patterns(text, &self.extra_blocked);
        let zero_span = ByteSpan {
            start: ByteOffset(0),
            end: ByteOffset(0),
            rev: BufferRev(0),
        };
        Ok(hits
            .into_iter()
            .map(|hit| VerificationFinding {
                rule_id: "ASSERT-ANTI-CHEAT".to_owned(),
                bucket: Bucket::Deterministic,
                evidence_tier: EvidenceTier::BoundedProof,
                assurance_rank: AssuranceRank::DeterministicProof,
                attribution: FailureAttribution::CodeDefect,
                path: rel_path.to_owned(),
                span: zero_span,
                message: format!("blocked assertion anti-cheat pattern: {hit}"),
                replay_token: None,
            })
            .collect())
    }
}

fn max_timeout_secs(source: &str) -> u64 {
    let mut max_secs = 0u64;
    let mut rest = source;
    while let Some(idx) = rest.find("Duration::from_secs(") {
        let after = &rest[idx + "Duration::from_secs(".len()..];
        let digits: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '_')
            .filter(|c| *c != '_')
            .collect();
        if let Ok(val) = digits.parse::<u64>() {
            max_secs = max_secs.max(val);
        }
        rest = after;
    }
    let mut rest_ms = source;
    while let Some(idx) = rest_ms.find("timeout_ms") {
        let after = &rest_ms[idx + "timeout_ms".len()..];
        let trimmed = after
            .trim_start()
            .trim_start_matches([':', '='])
            .trim_start();
        let digits: String = trimmed
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '_')
            .filter(|c| *c != '_')
            .collect();
        if let Ok(ms) = digits.parse::<u64>() {
            max_secs = max_secs.max(ms / 1_000);
        }
        rest_ms = after;
    }
    max_secs
}

/// Computes a [`FileAssertionDelta`] across base and candidate source snapshots (`W-05`, `V-TEST-28`).
pub fn compute_file_assertion_delta(
    rel_path: &str,
    before_src: &str,
    after_src: &str,
    extra_blocked: &[String],
) -> FileAssertionDelta {
    let count_assertions = |src: &str| -> u32 {
        let mut n = 0u32;
        for line in src.lines() {
            if is_real_assertion_line(line.trim()) {
                n = n.saturating_add(1);
            }
        }
        n
    };
    let mut blocked_hits = scan_blocked_patterns(after_src, extra_blocked);
    let before_max_t = max_timeout_secs(before_src);
    let after_max_t = max_timeout_secs(after_src);
    if after_max_t >= 300 && after_max_t > before_max_t {
        blocked_hits.push(format!("widened_timeout:{after_max_t}s"));
    }
    FileAssertionDelta {
        rel_path: rel_path.to_owned(),
        before_assertions: count_assertions(before_src),
        after_assertions: count_assertions(after_src),
        blocked_hits,
    }
}

/// Evaluates a `VerifyLane::Lane2` [`MutationReport`] (`W-06`, `V-TEST-29`, `V-INV-19`).
pub fn evaluate_mutation_report(
    report: &MutationReport,
) -> (VerificationStatus, Disposition, AssuranceRank) {
    if report.survived_mutants >= 1 {
        (
            VerificationStatus::Unknown {
                reason: UnknownReason::SolverInconclusive,
            },
            Disposition::Hold,
            AssuranceRank::UnverifiedCandidate,
        )
    } else if report.total_mutants == 0 {
        (
            VerificationStatus::Unknown {
                reason: UnknownReason::NotApplicable,
            },
            Disposition::Hold,
            AssuranceRank::CoverageGap,
        )
    } else {
        (
            VerificationStatus::Verified,
            Disposition::ShipEligible,
            AssuranceRank::ScopedExecutedClean,
        )
    }
}

fn strip_sql_comments(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let mut chars = sql.char_indices().peekable();
    while let Some((_, ch)) = chars.next() {
        if ch == '-' && chars.peek().is_some_and(|&(_, next)| next == '-') {
            let _ = chars.next();
            for (_, c) in chars.by_ref() {
                if c == '\n' {
                    out.push('\n');
                    break;
                }
            }
        } else if ch == '/' && chars.peek().is_some_and(|&(_, next)| next == '*') {
            let _ = chars.next();
            let mut prev_star = false;
            for (_, c) in chars.by_ref() {
                if prev_star && c == '/' {
                    break;
                }
                prev_star = c == '*';
            }
            out.push(' ');
        } else if ch == '\'' {
            // Replace single-quoted string literal contents so SQL keywords inside data do not trigger.
            out.push('\'');
            while let Some((_, c)) = chars.next() {
                if c == '\'' {
                    if chars.peek().is_some_and(|&(_, next)| next == '\'') {
                        let _ = chars.next();
                    } else {
                        break;
                    }
                }
            }
            out.push('\'');
        } else {
            out.push(ch);
        }
    }
    out
}

/// Evaluates expand-contract SQL migration safety (`W-10`, `V-TEST-30`, `V-INV-20`).
pub fn evaluate_migration_sql(
    check: &MigrationCheck,
    sql_files: &[(String, String)],
    eval_utc: &str,
    now_ns: i64,
) -> MigrationCheckResult {
    let mut destructive_drops_found = Vec::new();
    let mut backward_compat_ok = true;

    for (path, sql) in sql_files {
        let stripped = strip_sql_comments(sql);
        for raw_stmt in stripped.split(';') {
            let norm = raw_stmt
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_ascii_uppercase();
            if norm.is_empty() {
                continue;
            }
            for pattern in ["DROP TABLE", "DROP COLUMN", "TRUNCATE TABLE"] {
                if norm.contains(pattern) && !check.allow_destructive_drop {
                    destructive_drops_found.push(format!("{path}: {pattern}"));
                }
            }
            if norm.contains("RENAME COLUMN") {
                backward_compat_ok = false;
                destructive_drops_found.push(format!("{path}: RENAME COLUMN"));
            }
        }
    }

    let ok = destructive_drops_found.is_empty() && backward_compat_ok;
    let status = if ok {
        VerificationStatus::Verified
    } else {
        VerificationStatus::Violated
    };
    let verdict = status.to_verdict();
    let disposition = if ok {
        Disposition::ShipEligible
    } else {
        Disposition::Block
    };

    let envelope = VerificationEnvelope {
        schema_version: ProtoVersion::CURRENT,
        envelope_id: *Uuid::now_v7().as_bytes(),
        change_id: check.change_id,
        tree_oid: Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: check.candidate_digest.0,
        },
        pre_tree_sha384: Sha384Digest([0u8; 48]),
        post_tree_sha384: Sha384Digest([0u8; 48]),
        bucket: Bucket::Deterministic,
        tier: EvidenceTier::BoundedProof,
        status,
        verdict,
        verifier_id: "srx-verify-migration".to_owned(),
        tool_version: env!("CARGO_PKG_VERSION").to_owned(),
        eval_utc: eval_utc.to_owned(),
        duration_ms: 0,
        evidence_digest: ContentDigest::compute(check.candidate_digest.0.as_slice()),
        read_only_verified: true,
        summary: if ok {
            "expand-contract migration check passed".to_owned()
        } else {
            format!(
                "migration check blocked {} finding(s)",
                destructive_drops_found.len()
            )
        },
    };

    MigrationCheckResult {
        forward_ok: destructive_drops_found.is_empty(),
        backward_compat_ok,
        destructive_drops_found,
        envelope,
        disposition,
        checked_ns: now_ns,
    }
}

fn strip_lean4_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.char_indices().peekable();
    let mut block_depth = 0usize;
    while let Some((_, ch)) = chars.next() {
        if block_depth == 0 && ch == '-' && chars.peek().is_some_and(|&(_, next)| next == '-') {
            let _ = chars.next();
            for (_, c) in chars.by_ref() {
                if c == '\n' {
                    out.push('\n');
                    break;
                }
            }
        } else if ch == '/' && chars.peek().is_some_and(|&(_, next)| next == '-') {
            let _ = chars.next();
            block_depth = block_depth.saturating_add(1);
        } else if block_depth > 0 && ch == '-' && chars.peek().is_some_and(|&(_, next)| next == '/')
        {
            let _ = chars.next();
            block_depth = block_depth.saturating_sub(1);
            if block_depth == 0 {
                out.push(' ');
            }
        } else if block_depth == 0 && ch == '"' {
            // Skip Lean 4 double-quoted string literals so quoted words do not trigger anti-cheat.
            let mut escaped = false;
            for (_, c) in chars.by_ref() {
                if escaped {
                    escaped = false;
                    continue;
                }
                if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    break;
                }
            }
            out.push(' ');
        } else if block_depth == 0 {
            out.push(ch);
        }
    }
    out
}

/// Rejects Lean 4 proofs containing `sorry`, `admit`, or custom `axiom` tokens (`V-INV-13`, `V-TEST-14`).
pub fn validate_lean4_proof_source(
    rel_path: &str,
    source: &str,
) -> (
    VerificationStatus,
    Verdict,
    Disposition,
    Vec<VerificationFinding>,
) {
    let stripped = strip_lean4_comments(source);
    let zero_span = ByteSpan {
        start: ByteOffset(0),
        end: ByteOffset(0),
        rev: BufferRev(0),
    };
    let mut findings = Vec::new();
    for token in stripped.split(|c: char| !c.is_alphanumeric() && c != '_') {
        if matches!(token, "sorry" | "admit" | "axiom") {
            findings.push(VerificationFinding {
                rule_id: "LEAN4-ANTI-CHEAT".to_owned(),
                bucket: Bucket::Deterministic,
                evidence_tier: EvidenceTier::FormalProof,
                assurance_rank: AssuranceRank::DeterministicProof,
                attribution: FailureAttribution::CodeDefect,
                path: rel_path.to_owned(),
                span: zero_span,
                message: format!("forbidden Lean 4 proof token: {token}"),
                replay_token: None,
            });
        }
    }
    if findings.is_empty() {
        (
            VerificationStatus::Verified,
            Verdict::Pass,
            Disposition::ShipEligible,
            findings,
        )
    } else {
        (
            VerificationStatus::Violated,
            Verdict::Fail,
            Disposition::Block,
            findings,
        )
    }
}

/// Verifies deterministic Red-to-Green bug refutation (`Fail(base_oid) && Pass(candidate_oid)`, `V-INV-21`).
pub fn evaluate_bug_refutation(
    base_report: &VerifyReport,
    candidate_report: &VerifyReport,
) -> (VerificationStatus, Disposition, Option<String>) {
    if base_report.envelope.bucket != Bucket::Deterministic
        || candidate_report.envelope.bucket != Bucket::Deterministic
    {
        return (
            VerificationStatus::Unknown {
                reason: UnknownReason::SolverInconclusive,
            },
            Disposition::Hold,
            Some("bug refutation requires Bucket::Deterministic reports".to_owned()),
        );
    }
    if base_report.envelope.change_id != candidate_report.envelope.change_id {
        return (
            VerificationStatus::Violated,
            Disposition::Block,
            Some("change_id mismatch between base and candidate reports".to_owned()),
        );
    }
    if base_report.envelope.tree_oid == candidate_report.envelope.tree_oid {
        return (
            VerificationStatus::Violated,
            Disposition::Block,
            Some("base_oid and candidate_oid must differ".to_owned()),
        );
    }
    if !base_report.envelope.read_only_verified
        || base_report.envelope.pre_tree_sha384 != base_report.envelope.post_tree_sha384
    {
        return (
            VerificationStatus::Violated,
            Disposition::Block,
            Some("base report failed read-only custody check".to_owned()),
        );
    }
    if base_report.envelope.verdict != Verdict::Fail {
        return (
            VerificationStatus::Violated,
            Disposition::Block,
            Some("base report did not fail (missing Red reproduction)".to_owned()),
        );
    }
    if !candidate_report.envelope.is_pass() {
        return (
            VerificationStatus::Violated,
            Disposition::Block,
            Some("candidate report did not pass with intact read-only custody".to_owned()),
        );
    }
    (
        VerificationStatus::Verified,
        Disposition::ShipEligible,
        None,
    )
}

/// Parses `| DEF-... | spec_ref | enforced_by | rationale |` rows from `DEFERRED.md` (`V-TEST-18`).
pub fn parse_deferred_register(markdown: &str) -> Vec<DeferredEntry> {
    let mut entries = Vec::new();
    for line in markdown.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        let cols: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().trim_matches('`'))
            .collect();
        if cols.len() < 4 || !cols[0].starts_with("DEF-") {
            continue;
        }
        let enforced_by =
            if cols[2].is_empty() || cols[2] == "-" || cols[2].eq_ignore_ascii_case("none") {
                None
            } else {
                Some(cols[2].to_owned())
            };
        entries.push(DeferredEntry {
            id: cols[0].to_owned(),
            spec_ref: cols[1].to_owned(),
            enforced_by,
            rationale: cols[3].to_owned(),
        });
    }
    entries
}

/// Enforces the shrink-only ratchet on open `DEFERRED.md` entries (`V-TEST-18`).
pub fn check_deferred_ratchet(
    baseline_open: usize,
    entries: &[DeferredEntry],
    adr_exception_granted: bool,
) -> (VerificationStatus, Disposition, usize) {
    let open = entries.iter().filter(|e| e.enforced_by.is_none()).count();
    if open > baseline_open && !adr_exception_granted {
        (VerificationStatus::Violated, Disposition::Block, open)
    } else {
        (
            VerificationStatus::Verified,
            Disposition::ShipEligible,
            open,
        )
    }
}

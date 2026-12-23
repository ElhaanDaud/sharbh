//! Read-only MCP contract for database introspection (`W-09`, `specs/compute.md` Section 2.6).

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use srx_proto::{ContentDigest, SessionId, TrustRank};
use thiserror::Error;

/// Database object kind exposed through `information_schema` inspection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DbObjectKind {
    Table,
    Column,
    ForeignKey,
    EnumType,
    Index,
}

/// Summary row for one database schema object.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DbObjectSummary {
    pub schema_name: String,
    pub object_name: String,
    pub kind: DbObjectKind,
    pub definition_digest: ContentDigest,
}

/// Read-only schema snapshot returned by [`DbIntrospect`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DbSchemaSnapshot {
    pub session_id: SessionId,
    pub handle_alias: String,
    pub objects: Vec<DbObjectSummary>,
    pub trust_rank: TrustRank,
    pub read_only_verified: bool,
    pub captured_ns: i64,
}

/// Errors returned by read-only guards for database introspection.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DbIntrospectError {
    #[error("read-only transaction rejected write statement")]
    ReadOnlyViolation,
    #[error("raw connection URL with secret blocked; use a host proxy alias")]
    RawSecretUrlBlocked,
    #[error("schema introspection failed: {detail}")]
    QueryFailed { detail: String },
}

/// Read-only `information_schema` MCP tool inside `srx-mcp` (`W-09`).
#[async_trait]
pub trait DbIntrospect: Send + Sync {
    async fn inspect_schema(
        &self,
        session_id: SessionId,
        proxy_alias: &str,
        kinds: &[DbObjectKind],
    ) -> Result<DbSchemaSnapshot, DbIntrospectError>;
}

/// Pure-Rust guard that rejects raw connection strings and non-read-only SQL statements.
#[derive(Clone, Copy, Debug, Default)]
pub struct ReadOnlyDbGuard;

/// Maximum SQL statement length accepted by [`ReadOnlyDbGuard::validate_read_only_sql`].
pub const MAX_SQL_BYTES: usize = 16 * 1024;

const fn is_bidi_or_invisible_control(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn contains_dollar_quote(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'$' {
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'$' {
                return true;
            }
        }
        i += 1;
    }
    false
}

impl ReadOnlyDbGuard {
    /// Rejects raw connection URLs or credential snippets passed in place of a proxy alias.
    pub fn validate_proxy_alias(proxy_alias: &str) -> Result<(), DbIntrospectError> {
        let trimmed = proxy_alias.trim();
        if trimmed.is_empty()
            || trimmed == "."
            || trimmed == ".."
            || trimmed.starts_with('.')
            || trimmed.ends_with('.')
            || trimmed.contains("..")
            || trimmed.len() > 128
            || !trimmed
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return Err(DbIntrospectError::RawSecretUrlBlocked);
        }
        Ok(())
    }

    /// Rejects multi-statement SQL, comments, dollar-quoting, and all DDL/DML/filesystem keywords.
    pub fn validate_read_only_sql(sql: &str) -> Result<(), DbIntrospectError> {
        let trimmed = sql.trim();
        let lower_sql = trimmed.to_ascii_lowercase();
        if trimmed.is_empty()
            || trimmed.len() > MAX_SQL_BYTES
            || trimmed.chars().any(|c| {
                (c.is_control() && !matches!(c, '\t' | '\n' | '\r'))
                    || is_bidi_or_invisible_control(c)
            })
            || trimmed.contains("--")
            || trimmed.contains("/*")
            || trimmed.contains("*/")
            || trimmed.contains('#')
            || lower_sql.contains("u&\"")
            || lower_sql.contains("u&'")
            || contains_dollar_quote(trimmed)
        {
            return Err(DbIntrospectError::ReadOnlyViolation);
        }
        let body = trimmed.strip_suffix(';').unwrap_or(trimmed);
        if body.contains(';') {
            return Err(DbIntrospectError::ReadOnlyViolation);
        }

        const FORBIDDEN: &[&str] = &[
            "insert",
            "update",
            "delete",
            "drop",
            "alter",
            "create",
            "truncate",
            "grant",
            "revoke",
            "copy",
            "merge",
            "replace",
            "upsert",
            "vacuum",
            "pragma",
            "attach",
            "detach",
            "into",
            "call",
            "exec",
            "execute",
            "do",
            "set",
            "reset",
            "load",
            "import",
            "prepare",
            "deallocate",
            "lock",
            "begin",
            "commit",
            "rollback",
            "savepoint",
            "release",
            "start",
            "analyze",
            "reindex",
            "cluster",
            "refresh",
            "checkpoint",
            "discard",
            "notify",
            "listen",
            "unlisten",
            "comment",
            "reassign",
            "security",
            "dblink",
            "pg_read_file",
            "pg_write_file",
            "lo_import",
            "lo_export",
            "pg_terminate_backend",
            "pg_cancel_backend",
            "set_config",
            "pg_read_binary_file",
            "pg_ls_dir",
            "pg_stat_file",
            "lo_get",
            "lo_put",
            "lo_from_bytea",
            "lo_create",
            "pg_sleep",
            "pg_reload_conf",
            "pg_advisory_lock",
            "nextval",
            "setval",
            "query_to_xml",
            "load_extension",
            "read_csv",
            "read_blob",
            "read_parquet",
            "read_json",
            "glob",
            "getenv",
            "pg_notify",
            "current_setting",
            "pg_ls_waldir",
            "pg_ls_logdir",
            "pg_ls_tmpdir",
            "fts3_tokenizer",
            "readfile",
            "writefile",
            "edit",
            "read_csv_auto",
            "read_json_auto",
            "read_ndjson",
            "read_ndjson_auto",
            "read_text",
            "sqlite_attach",
            "postgres_attach",
            "mysql_attach",
            "pg_file_write",
            "pg_rotate_logfile",
            "pg_switch_wal",
            "pg_create_restore_point",
            "pg_stat_reset",
            "pg_advisory_xact_lock",
            "pg_try_advisory_lock",
            "pg_try_advisory_xact_lock",
            "lo_unlink",
            "lo_open",
            "lo_truncate",
            "lo_truncate64",
            "lo_creat",
            "lo_write",
            "lo_lseek",
            "lo_lseek64",
            "lo_close",
            "lo_tell",
            "pg_sleep_for",
            "pg_sleep_until",
            "pg_export_snapshot",
            "pg_logical_emit_message",
            "pg_start_backup",
            "pg_stop_backup",
            "pg_backup_start",
            "pg_backup_stop",
            "pg_promote",
            "load_file",
            "outfile",
            "dumpfile",
            "sleep",
            "benchmark",
            "get_lock",
            "release_lock",
            "release_all_locks",
            "parquet_scan",
            "csv_scan",
            "iceberg_scan",
            "delta_scan",
            "sqlite_scan",
            "postgres_scan",
            "mysql_scan",
            "read_xlsx",
            "http_get",
            "http_post",
            "http_put",
            "http_delete",
            "http_head",
            "export",
            "install",
            "force_install",
            "sniff_csv",
            "current_env",
            "sqlite_dbpage",
            "sqlite_dbdata",
            "query_to_xml_and_xmlschema",
            "table_to_xml",
            "database_to_xml",
            "cursor_to_xml",
        ];

        let mut prev_lower = String::new();
        for token in body.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if token.is_empty() {
                continue;
            }
            let lower = token.to_ascii_lowercase();
            if FORBIDDEN.contains(&lower.as_str())
                || lower.starts_with("dblink_")
                || lower.starts_with("pg_advisory_")
                || lower.starts_with("pg_try_advisory_")
                || lower.starts_with("pg_ls_")
                || lower.starts_with("pg_stat_reset")
            {
                return Err(DbIntrospectError::ReadOnlyViolation);
            }
            if (prev_lower == "for" || prev_lower == "key")
                && (lower == "update" || lower == "share")
            {
                return Err(DbIntrospectError::ReadOnlyViolation);
            }
            prev_lower = lower;
        }

        let first = body
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if first != "select" && first != "with" && first != "show" && first != "explain" {
            return Err(DbIntrospectError::ReadOnlyViolation);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db_schema_types_reject_unknown_serde_fields() {
        let bad_summary = r#"{"schema_name":"public","object_name":"users","kind":"Table","definition_digest":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"extra":1}"#;
        assert!(serde_json::from_str::<DbObjectSummary>(bad_summary).is_err());

        let bad_snap = r#"{"session_id":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"handle_alias":"db","objects":[],"trust_rank":"VerifiedArtifact","read_only_verified":true,"captured_ns":0,"extra":1}"#;
        assert!(serde_json::from_str::<DbSchemaSnapshot>(bad_snap).is_err());
    }
}

//! Read-only database introspection MCP contract (`W-09`, `specs/compute.md` Section 2.6).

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
pub struct DbObjectSummary {
    pub schema_name: String,
    pub object_name: String,
    pub kind: DbObjectKind,
    pub definition_digest: ContentDigest,
}

/// Read-only schema snapshot returned by [`DbIntrospect`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DbSchemaSnapshot {
    pub session_id: SessionId,
    pub handle_alias: String,
    pub objects: Vec<DbObjectSummary>,
    pub trust_rank: TrustRank,
    pub read_only_verified: bool,
    pub captured_ns: i64,
}

/// Errors emitted by read-only database introspection guards.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DbIntrospectError {
    #[error("read-only transaction rejected write statement")]
    ReadOnlyViolation,
    #[error("raw secret connection URL blocked; use host proxy alias")]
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

impl ReadOnlyDbGuard {
    /// Rejects raw connection URLs or credential snippets passed in place of a proxy alias.
    pub fn validate_proxy_alias(proxy_alias: &str) -> Result<(), DbIntrospectError> {
        let trimmed = proxy_alias.trim();
        let lower = trimmed.to_ascii_lowercase();
        if trimmed.is_empty()
            || lower.contains("://")
            || lower.contains("password=")
            || lower.contains("secret=")
            || lower.contains('@')
        {
            return Err(DbIntrospectError::RawSecretUrlBlocked);
        }
        Ok(())
    }

    /// Rejects multi-statement SQL and all DDL or DML write keywords.
    pub fn validate_read_only_sql(sql: &str) -> Result<(), DbIntrospectError> {
        let trimmed = sql.trim();
        if trimmed.is_empty() {
            return Err(DbIntrospectError::ReadOnlyViolation);
        }
        let body = trimmed.trim_end_matches(';');
        if body.contains(';') {
            return Err(DbIntrospectError::ReadOnlyViolation);
        }

        const FORBIDDEN: &[&str] = &[
            "insert", "update", "delete", "drop", "alter", "create", "truncate", "grant", "revoke",
            "copy", "merge", "replace", "vacuum", "pragma", "attach", "detach",
        ];

        for token in body.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if token.is_empty() {
                continue;
            }
            let lower = token.to_ascii_lowercase();
            if FORBIDDEN.contains(&lower.as_str()) {
                return Err(DbIntrospectError::ReadOnlyViolation);
            }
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

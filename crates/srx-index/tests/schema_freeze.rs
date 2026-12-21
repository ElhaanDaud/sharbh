//! Frozen schema snapshot test for `srx-index.db` (`t-v10-schema-wire-freeze`).

use rusqlite::{Connection, OpenFlags};
use srx_index::{INDEX_SCHEMA_VERSION, SqliteSearchIndex};
use srx_onnx::OfflineEmbedder;
use std::collections::BTreeSet;
use std::fs;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn srx_index_db_schema_frozen_and_rebuild_safe() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-index-freeze-{}-{nanos}", std::process::id()));
    let _ = fs::create_dir_all(&dir);
    let db_path = dir.join("srx-index.db");

    const {
        assert!(INDEX_SCHEMA_VERSION >= 1);
    }
    let idx = SqliteSearchIndex::open(&db_path, Arc::new(OfflineEmbedder::unavailable()))
        .unwrap_or_else(|e| panic!("open srx-index.db failed: {e}"));
    drop(idx);

    let conn = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap_or_else(|e| panic!("ro open failed: {e}"));
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .unwrap_or_else(|e| panic!("prepare failed: {e}"));
    let tables: BTreeSet<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap_or_else(|e| panic!("query failed: {e}"))
        .filter_map(Result::ok)
        .collect();
    for expected in [
        "index_meta",
        "doc_chunks",
        "doc_vec_store",
        "scip_edges",
        "scip_symbols",
        "transcript_imports",
        "cas_blobs",
    ] {
        assert!(
            tables.contains(expected),
            "missing frozen table {expected} in srx-index.db"
        );
    }
    drop(stmt);
    drop(conn);

    // Corrupt and verify open_or_rebuild recovers cleanly.
    let _ = fs::write(&db_path, b"not-a-sqlite-database");
    let rebuilt =
        SqliteSearchIndex::open_or_rebuild(&db_path, Arc::new(OfflineEmbedder::unavailable()))
            .unwrap_or_else(|e| panic!("open_or_rebuild failed: {e}"));
    drop(rebuilt);
    let _ = fs::remove_dir_all(&dir);
}

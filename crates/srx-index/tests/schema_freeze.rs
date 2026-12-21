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

#[cfg(unix)]
#[test]
fn srx_index_db_rejects_symlinks_and_sidecar_symlinks() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir =
        std::env::temp_dir().join(format!("srx-index-nofollow-{}-{nanos}", std::process::id()));
    let _ = fs::create_dir_all(&dir);

    let real_db = dir.join("real-index.db");
    let link_db = dir.join("link-index.db");
    let idx = SqliteSearchIndex::open(&real_db, Arc::new(OfflineEmbedder::unavailable()))
        .unwrap_or_else(|e| panic!("open real srx-index.db: {e}"));
    let mode = fs::metadata(&real_db)
        .map(|m| m.permissions().mode() & 0o777)
        .unwrap_or(0);
    assert_eq!(mode, 0o600);
    drop(idx);

    symlink(&real_db, &link_db).unwrap_or_else(|e| panic!("symlink index db: {e}"));
    assert!(SqliteSearchIndex::open(&link_db, Arc::new(OfflineEmbedder::unavailable())).is_err());
    assert!(
        SqliteSearchIndex::open_or_rebuild(&link_db, Arc::new(OfflineEmbedder::unavailable()))
            .is_err()
    );

    let wal_target = dir.join("wal-target");
    let _ = fs::write(&wal_target, b"x");
    let db_with_wal_link = dir.join("wal-link-index.db");
    let wal_link = dir.join("wal-link-index.db-wal");
    let _ = fs::write(&db_with_wal_link, b"");
    symlink(&wal_target, &wal_link).unwrap_or_else(|e| panic!("symlink index wal: {e}"));
    assert!(
        SqliteSearchIndex::open(&db_with_wal_link, Arc::new(OfflineEmbedder::unavailable()))
            .is_err()
    );
    assert!(
        SqliteSearchIndex::open_or_rebuild(
            &db_with_wal_link,
            Arc::new(OfflineEmbedder::unavailable())
        )
        .is_err()
    );

    let _ = fs::remove_dir_all(&dir);
}

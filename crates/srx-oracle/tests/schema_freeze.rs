//! Frozen schema snapshot and future-version refusal test for `srx-oracle.db`
//! (`t-v10-schema-wire-freeze`).

use rusqlite::{Connection, OpenFlags};
use srx_oracle::OracleStore;
use std::collections::BTreeSet;
use std::fs;
use uuid::Uuid;

#[test]
fn srx_oracle_db_schema_frozen_and_rejects_future_user_version() {
    let dir = std::env::temp_dir().join(format!("srx-oracle-freeze-{}", Uuid::now_v7()));
    let _ = fs::create_dir_all(&dir);
    let db_path = dir.join("srx-oracle.db");

    let store = OracleStore::open(&db_path, 1_700_000_000_000_000_000)
        .unwrap_or_else(|e| panic!("open srx-oracle.db failed: {e}"));
    drop(store);

    let conn = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap_or_else(|e| panic!("ro open failed: {e}"));
    let ver: i64 = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap_or_else(|e| panic!("user_version failed: {e}"));
    assert_eq!(ver, 1);

    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .unwrap_or_else(|e| panic!("prepare failed: {e}"));
    let tables: BTreeSet<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap_or_else(|e| panic!("query failed: {e}"))
        .filter_map(Result::ok)
        .collect();
    let expected: BTreeSet<String> = ["probe_budgets", "probe_executions", "detector_liveness"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(tables, expected);
    drop(stmt);
    drop(conn);

    // Bump user_version to 99 and verify read-only open fails closed.
    let rw = Connection::open(&db_path).unwrap_or_else(|e| panic!("rw open failed: {e}"));
    rw.execute_batch("PRAGMA user_version = 99;")
        .unwrap_or_else(|e| panic!("bump user_version failed: {e}"));
    drop(rw);
    assert!(OracleStore::open_read_only(&db_path).is_err());

    let _ = fs::remove_dir_all(&dir);
}

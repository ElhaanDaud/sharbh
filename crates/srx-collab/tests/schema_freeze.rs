//! Frozen schema snapshot test for `srx-collab.db` (`t-v10-schema-wire-freeze`).

use rusqlite::{Connection, OpenFlags};
use srx_collab::CollabDb;
use std::collections::BTreeSet;
use std::fs;
use uuid::Uuid;

#[test]
fn srx_collab_db_schema_frozen() {
    let dir = std::env::temp_dir().join(format!("srx-collab-freeze-{}", Uuid::now_v7()));
    let _ = fs::create_dir_all(&dir);
    let db_path = dir.join("srx-collab.db");

    let db = CollabDb::open(&db_path).unwrap_or_else(|e| panic!("open srx-collab.db failed: {e}"));
    drop(db);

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
    let expected: BTreeSet<String> = [
        "crdt_snapshots",
        "cob_ops",
        "peer_identities",
        "mailbox_entries",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(tables, expected);

    let _ = fs::remove_dir_all(&dir);
}

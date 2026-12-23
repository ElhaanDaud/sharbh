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
        "blob_manifest_files",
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

#[cfg(unix)]
#[test]
fn srx_collab_db_rejects_symlinks_and_sets_0600() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let dir = std::env::temp_dir().join(format!("srx-collab-nofollow-{}", Uuid::now_v7()));
    let _ = fs::create_dir_all(&dir);

    let real_db = dir.join("real-collab.db");
    let link_db = dir.join("link-collab.db");
    let db = CollabDb::open(&real_db).unwrap_or_else(|e| panic!("open real srx-collab.db: {e}"));
    let mode = fs::metadata(&real_db)
        .map(|m| m.permissions().mode() & 0o777)
        .unwrap_or(0);
    assert_eq!(mode, 0o600);
    drop(db);

    symlink(&real_db, &link_db).unwrap_or_else(|e| panic!("symlink collab db: {e}"));
    assert!(CollabDb::open(&link_db).is_err());

    let wal_target = dir.join("wal-target");
    let _ = fs::write(&wal_target, b"x");
    let db_with_wal_link = dir.join("wal-link-collab.db");
    let wal_link = dir.join("wal-link-collab.db-wal");
    let _ = fs::write(&db_with_wal_link, b"");
    symlink(&wal_target, &wal_link).unwrap_or_else(|e| panic!("symlink collab wal: {e}"));
    assert!(CollabDb::open(&db_with_wal_link).is_err());

    let _ = fs::remove_dir_all(&dir);
}

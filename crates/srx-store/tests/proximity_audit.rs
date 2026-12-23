#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `ADR-0018` `AuditCategory::ProximityDtn` aggregated rollups
//! and frozen `srx-audit.db` schema invariants.

use rusqlite::Connection;
use srx_kernel::{AuditCategory, AuditOutboxEntry, BreakerConfig, OutboxSeq};
use srx_store::AuditStore;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "srx-store-prox-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn proximity_dtn_aggregated_rollup_round_trip_keeps_audit_db_frozen()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("rollup")?;
    let db_path = dir.join("srx-audit.db");
    let audit = AuditStore::open(&db_path, BreakerConfig::default())?;

    // Append one aggregated counter rollup (never per-packet reject rows).
    let payload = serde_json::json!({
        "event": "proximity_rollup",
        "dropped_invalid_packets": 14u64,
        "handshake_rejects": 2u64,
        "bytes_synced": 16_384u64,
        "window_secs": 60u64,
    })
    .to_string();
    let entry = AuditOutboxEntry {
        outbox_seq: OutboxSeq(1),
        event_id: Uuid::now_v7(),
        category: AuditCategory::ProximityDtn,
        actor: "srx-proximity".to_owned(),
        payload_jcs: payload,
        created_ns: 1_000_000,
    };
    let _ = audit.append_event_with_ext(&entry, "{}")?;

    let events = audit.recent_events(10, Some(AuditCategory::ProximityDtn))?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].category, AuditCategory::ProximityDtn);
    assert!(events[0].payload_jcs.contains("dropped_invalid_packets"));
    assert!(events[0].payload_jcs.contains("handshake_rejects"));
    assert!(events[0].payload_jcs.contains("bytes_synced"));

    // Frozen srx-audit.db v1 contract: 7 STRICT tables and 14 ABORT triggers.
    let conn = Connection::open(&db_path)?;
    let uv: u32 = conn.query_row("PRAGMA user_version;", [], |r| r.get(0))?;
    assert_eq!(uv, 1);
    assert_eq!(audit.table_count()?, 7);
    assert_eq!(audit.trigger_count()?, 14);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

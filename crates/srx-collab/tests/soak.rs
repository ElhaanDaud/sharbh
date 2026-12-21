use srx_collab::run_collab_soak_cycles;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn collab_soak_cycles_converge_and_preserve_audit_hash_chain() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-clb-soak-{}-{nanos}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    let first = run_collab_soak_cycles(8, &dir)
        .unwrap_or_else(|e| panic!("first collab soak run failed: {e}"));
    assert_eq!(first.cycles, 8);
    assert_eq!(first.crdt_ops_applied, 16);
    assert_eq!(first.cob_ops_verified, 8);
    assert_eq!(first.compacted_snapshots, 8);
    assert_eq!(first.audit_rows_verified, 8);

    // Second invocation reuses existing DBs and extends the audit hash chain monotonically.
    let second = run_collab_soak_cycles(4, &dir)
        .unwrap_or_else(|e| panic!("second collab soak run failed: {e}"));
    assert_eq!(second.audit_rows_verified, 12);

    assert!(run_collab_soak_cycles(0, &dir).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
mod unix_soak_tests {
    use srx_kernel::{AuditCategory, AuditLedger, AuditOutboxEntry, BreakerConfig, OutboxSeq};
    use srx_proto::{
        CMD_PING, CMD_SHUTDOWN, LocalRpcClient, PlanMutationOp, SocketPlane, rpc_kind,
    };
    use srx_store::AuditStore;
    use srxd::{DaemonConfig, DaemonRuntime, DaemonStatus, server::serve_daemon};
    use std::path::PathBuf;
    #[cfg(not(target_os = "linux"))]
    use std::process::Command;
    use std::sync::Arc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tokio::sync::Notify;
    use uuid::Uuid;

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sx-sk-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
        dir
    }

    fn current_rss_kib() -> Option<u64> {
        #[cfg(target_os = "linux")]
        {
            let text = std::fs::read_to_string("/proc/self/status").ok()?;
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("VmRSS:") {
                    return rest.split_whitespace().next()?.parse::<u64>().ok();
                }
            }
            None
        }
        #[cfg(not(target_os = "linux"))]
        {
            let out = Command::new("ps")
                .args(["-o", "rss=", "-p", &std::process::id().to_string()])
                .output()
                .ok()?;
            if !out.status.success() {
                return None;
            }
            String::from_utf8_lossy(&out.stdout)
                .trim()
                .parse::<u64>()
                .ok()
        }
    }

    fn current_open_fds() -> Option<u64> {
        for dir in ["/proc/self/fd", "/dev/fd"] {
            if let Ok(entries) = std::fs::read_dir(dir) {
                return Some(entries.count() as u64);
            }
        }
        None
    }

    fn ols_slope(points: &[(f64, f64)]) -> f64 {
        if points.len() < 2 {
            return 0.0;
        }
        let n = points.len() as f64;
        let mean_x = points.iter().map(|(x, _)| *x).sum::<f64>() / n;
        let mean_y = points.iter().map(|(_, y)| *y).sum::<f64>() / n;
        let mut num = 0.0;
        let mut den = 0.0;
        for (x, y) in points {
            let dx = *x - mean_x;
            num += dx * (*y - mean_y);
            den += dx * dx;
        }
        if den.abs() <= f64::EPSILON {
            0.0
        } else {
            num / den
        }
    }

    #[tokio::test]
    async fn live_srxd_smoke_soak_bounds_rss_fds_and_preserves_audit_hash_chain() {
        let state_dir = temp_dir("s");
        let work_dir = temp_dir("w");
        let rt = Arc::new(
            DaemonRuntime::open(DaemonConfig::zero_config(
                state_dir.clone(),
                work_dir.clone(),
            ))
            .unwrap_or_else(|e| panic!("open runtime: {e}")),
        );
        let client_sock = rt.client_sock.clone();
        let admin_sock = rt.admin_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));

        for _ in 0..40 {
            if client_sock.exists() && admin_sock.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }

        let rt_check = Arc::clone(&rt);
        let samples = tokio::task::spawn_blocking(move || {
            let mut client = LocalRpcClient::connect(&client_sock, SocketPlane::Client)
                .unwrap_or_else(|e| panic!("connect client: {e}"));

            let mut out: Vec<(u64, u64, u64)> = Vec::new();
            let mut prev_audit_rows = 0u64;

            for cycle in 0u32..8u32 {
                let op = if cycle == 0 {
                    PlanMutationOp::CreateTask {
                        key: "t-soak-live".to_owned(),
                        title: "Live soak task".to_owned(),
                        kind: None,
                        status: None,
                        priority: Some("p2".to_owned()),
                        epic: None,
                        depends_on: Vec::new(),
                        labels: vec!["soak".to_owned()],
                    }
                } else {
                    let next_status = if cycle % 2 == 1 {
                        "in_progress"
                    } else {
                        "done"
                    };
                    PlanMutationOp::SetStatus {
                        key: "t-soak-live".to_owned(),
                        status: next_status.to_owned(),
                        expected_blake3_hex: None,
                    }
                };
                let _ = client
                    .call_raw(
                        rpc_kind::PLAN_MUTATE,
                        serde_json::to_vec(&op).unwrap_or_default(),
                    )
                    .unwrap_or_else(|e| panic!("plan mutate cycle {cycle}: {e}"));

                let ping_bytes = client
                    .call_raw(CMD_PING, Vec::new())
                    .unwrap_or_else(|e| panic!("ping cycle {cycle}: {e}"));
                let status: DaemonStatus =
                    serde_json::from_slice(&ping_bytes).unwrap_or_else(|e| panic!("status: {e}"));
                assert!(
                    status.audit_rows >= prev_audit_rows,
                    "audit_rows regressed: {} < {}",
                    status.audit_rows,
                    prev_audit_rows
                );
                prev_audit_rows = status.audit_rows;

                let verified = rt_check
                    .verify_audit_chain()
                    .unwrap_or_else(|e| panic!("verify_audit_chain cycle {cycle}: {e}"));
                assert_eq!(verified, status.audit_rows);

                let rss_kib = current_rss_kib().unwrap_or(0);
                let fds = current_open_fds().unwrap_or(0);
                out.push((status.audit_rows, rss_kib, fds));
            }

            let mut admin = LocalRpcClient::connect(&admin_sock, SocketPlane::Admin)
                .unwrap_or_else(|e| panic!("connect admin: {e}"));
            let _ = admin
                .call_raw(CMD_SHUTDOWN, Vec::new())
                .unwrap_or_else(|e| panic!("shutdown: {e}"));
            out
        })
        .await
        .unwrap_or_else(|e| panic!("join soak task: {e}"));

        let _ = server_task.await;
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);

        assert_eq!(samples.len(), 8);
        let last_audit = samples.last().map(|s| s.0).unwrap_or(0);
        assert!(
            last_audit >= 8,
            "expected >= 8 audit rows, got {last_audit}"
        );

        let rss_pts: Vec<(f64, f64)> = samples
            .iter()
            .enumerate()
            .filter(|(_, s)| s.1 > 0)
            .map(|(i, s)| (i as f64, s.1 as f64))
            .collect();
        if rss_pts.len() >= 2 {
            let rss_slope = ols_slope(&rss_pts);
            assert!(
                rss_slope <= 4_096.0,
                "RSS slope exceeded smoke ceiling: {rss_slope:.2} KiB/cycle"
            );
        }

        let fd_pts: Vec<(f64, f64)> = samples
            .iter()
            .enumerate()
            .filter(|(_, s)| s.2 > 0)
            .map(|(i, s)| (i as f64, s.2 as f64))
            .collect();
        if fd_pts.len() >= 2 {
            let fd_slope = ols_slope(&fd_pts);
            assert!(
                fd_slope <= 2.0,
                "FD slope exceeded smoke ceiling: {fd_slope:.2} FDs/cycle"
            );
        }
    }

    #[test]
    fn soak_detects_tampered_audit_db_hash_chain_break() {
        let dir = temp_dir("tamper");
        let db_path = dir.join("srx-audit.db");
        {
            let store = AuditStore::open(&db_path, BreakerConfig::default())
                .unwrap_or_else(|e| panic!("open audit store: {e}"));
            for seq in 1u64..=4u64 {
                let entry = AuditOutboxEntry {
                    outbox_seq: OutboxSeq(seq),
                    event_id: Uuid::now_v7(),
                    category: AuditCategory::PolicyDecision,
                    actor: "srxd:soak-test".to_owned(),
                    payload_jcs: format!("{{\"seq\":{seq}}}"),
                    created_ns: 1_700_000_000_000_000_000i64 + seq as i64,
                };
                store
                    .append_event_with_ext(&entry, "{}")
                    .unwrap_or_else(|e| panic!("append event {seq}: {e}"));
            }
            let count = store
                .verify_chain(1, None)
                .unwrap_or_else(|e| panic!("initial verify_chain: {e}"));
            assert_eq!(count, 4);
        }

        // Simulate out-of-band storage tampering by dropping UPDATE triggers on a test DB.
        {
            let conn = rusqlite::Connection::open(&db_path)
                .unwrap_or_else(|e| panic!("raw open audit db: {e}"));
            let triggers: Vec<String> = {
                let mut stmt = conn
                    .prepare(
                        "SELECT name FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'audit_events'",
                    )
                    .unwrap_or_else(|e| panic!("prepare triggers: {e}"));
                let rows = stmt
                    .query_map([], |row| row.get::<_, String>(0))
                    .unwrap_or_else(|e| panic!("query triggers: {e}"));
                rows.filter_map(Result::ok).collect()
            };
            for trig in triggers {
                conn.execute_batch(&format!("DROP TRIGGER IF EXISTS \"{trig}\";"))
                    .unwrap_or_else(|e| panic!("drop trigger {trig}: {e}"));
            }
            let updated = conn
                .execute(
                    "UPDATE audit_events SET payload_jcs = '{\"tampered\":true}' WHERE seq = 2",
                    [],
                )
                .unwrap_or_else(|e| panic!("tamper row 2: {e}"));
            assert_eq!(updated, 1);
        }

        let reopened = AuditStore::open_read_only(&db_path)
            .unwrap_or_else(|e| panic!("reopen read-only: {e}"));
        let verify_res = reopened.verify_chain(1, None);
        assert!(
            verify_res.is_err(),
            "expected hash-chain verification to fail on tampered audit row, got {verify_res:?}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}

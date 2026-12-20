#[cfg(unix)]
mod unix_tests {
    use srx_proto::{
        CMD_GATE_CREATE, CMD_GATE_RESOLVE, CMD_MAILBOX_CHECK, CMD_MAILBOX_SEND, CMD_PAIR_CREATE,
        CMD_PAIR_LIST, CMD_PAIR_REVOKE, CMD_PING, CMD_RUN_CREATE, CMD_SESSION_KILL,
        CMD_SESSION_READ, CMD_SESSION_SPAWN, CMD_SESSION_WRITE, CMD_SHUTDOWN, CMD_TASK_CREATE,
        CMD_TASK_LIST, CMD_WORKER_DONE, CMD_WORKER_START, DispatchRecord, GateCreateReq,
        GateRecord, GateResolveReq, GateResolveResp, LiveSessionInfo, LocalRpcClient,
        MailboxCheckReq, MailboxMessage, MailboxSendReq, OrchTaskStatus, PairCreateReq,
        PairRevokeReq, PairedDeviceRecord, RunCreateReq, RunRecord, SessionKillReq, SessionReadReq,
        SessionReadResp, SessionSpawnReq, SessionWriteReq, SocketPlane, TaskCreateReq, TaskListReq,
        TaskRecord, WorkerDoneReq, WorkerStartReq,
    };
    use srxd::{DaemonConfig, DaemonRuntime, DaemonStatus, server::serve_daemon};
    use std::sync::Arc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tokio::sync::Notify;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("srxd-live-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    #[tokio::test]
    async fn live_uds_orchestration_pty_pairing_and_plane_enforcement() {
        let state_dir = temp_dir("state");
        let work_dir = temp_dir("work");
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

        // Wait briefly for socket bind.
        for _ in 0..40 {
            if client_sock.exists() && admin_sock.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }

        let client_sock_t = client_sock.clone();
        let admin_sock_t = admin_sock.clone();
        tokio::task::spawn_blocking(move || {
            let mut client = LocalRpcClient::connect(&client_sock_t, SocketPlane::Client)
                .unwrap_or_else(|e| panic!("connect client: {e}"));

            // Live CMD_PING works.
            let ping_bytes = client
                .call_raw(CMD_PING, Vec::new())
                .unwrap_or_else(|e| panic!("ping: {e}"));
            let status: DaemonStatus =
                serde_json::from_slice(&ping_bytes).unwrap_or_else(|e| panic!("ping json: {e}"));
            assert_eq!(status.proto_major, 1);

            // Client plane MUST NOT execute CMD_SHUTDOWN.
            assert!(client.call_raw(CMD_SHUTDOWN, Vec::new()).is_err());

            // Full ORCA orchestration loop: run -> DAG tasks A -> B -> worker -> mailbox -> gate.
            let run_bytes = client
                .call_raw(
                    CMD_RUN_CREATE,
                    serde_json::to_vec(&RunCreateReq {
                        name: "wave-1".to_owned(),
                        worktree_id: None,
                        max_depth: Some(2),
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("run_create: {e}"));
            let run: RunRecord =
                serde_json::from_slice(&run_bytes).unwrap_or_else(|e| panic!("{e}"));

            let task_a_bytes = client
                .call_raw(
                    CMD_TASK_CREATE,
                    serde_json::to_vec(&TaskCreateReq {
                        run_id: run.id.clone(),
                        title: "Task A".to_owned(),
                        spec: "first".to_owned(),
                        depends_on: vec![],
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("task A: {e}"));
            let task_a: TaskRecord =
                serde_json::from_slice(&task_a_bytes).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(task_a.status, OrchTaskStatus::Ready);

            let task_b_bytes = client
                .call_raw(
                    CMD_TASK_CREATE,
                    serde_json::to_vec(&TaskCreateReq {
                        run_id: run.id.clone(),
                        title: "Task B".to_owned(),
                        spec: "second".to_owned(),
                        depends_on: vec![task_a.id.clone()],
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("task B: {e}"));
            let task_b: TaskRecord =
                serde_json::from_slice(&task_b_bytes).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(task_b.status, OrchTaskStatus::Pending);

            // Depth cap enforced.
            assert!(
                client
                    .call_raw(
                        CMD_WORKER_START,
                        serde_json::to_vec(&WorkerStartReq {
                            run_id: run.id.clone(),
                            task_id: task_a.id.clone(),
                            worktree_id: None,
                            agent: "claude".to_owned(),
                            command: vec![],
                            parent_depth: 2,
                        })
                        .unwrap_or_default(),
                    )
                    .is_err()
            );

            let disp_bytes = client
                .call_raw(
                    CMD_WORKER_START,
                    serde_json::to_vec(&WorkerStartReq {
                        run_id: run.id.clone(),
                        task_id: task_a.id.clone(),
                        worktree_id: None,
                        agent: "claude".to_owned(),
                        command: vec![],
                        parent_depth: 0,
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("worker_start: {e}"));
            let disp: DispatchRecord =
                serde_json::from_slice(&disp_bytes).unwrap_or_else(|e| panic!("{e}"));

            // Mismatched task_id/dispatch_id rejected.
            assert!(
                client
                    .call_raw(
                        CMD_WORKER_DONE,
                        serde_json::to_vec(&WorkerDoneReq {
                            task_id: task_b.id.clone(),
                            dispatch_id: disp.dispatch_id.clone(),
                            outcome: OrchTaskStatus::Completed,
                            summary: "bad".to_owned(),
                        })
                        .unwrap_or_default(),
                    )
                    .is_err()
            );

            // Valid worker_done promotes Task B from Pending to Ready.
            let _ = client
                .call_raw(
                    CMD_WORKER_DONE,
                    serde_json::to_vec(&WorkerDoneReq {
                        task_id: task_a.id.clone(),
                        dispatch_id: disp.dispatch_id,
                        outcome: OrchTaskStatus::Completed,
                        summary: "ok".to_owned(),
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("worker_done: {e}"));

            let tasks_bytes = client
                .call_raw(
                    CMD_TASK_LIST,
                    serde_json::to_vec(&TaskListReq {
                        run_id: run.id.clone(),
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("task_list: {e}"));
            let tasks: Vec<TaskRecord> =
                serde_json::from_slice(&tasks_bytes).unwrap_or_else(|e| panic!("{e}"));
            assert!(
                tasks
                    .iter()
                    .any(|t| t.id == task_b.id && t.status == OrchTaskStatus::Ready)
            );

            // Mailbox @all FIFO check.
            let _ = client
                .call_raw(
                    CMD_MAILBOX_SEND,
                    serde_json::to_vec(&MailboxSendReq {
                        run_id: run.id.clone(),
                        sender: "coord".to_owned(),
                        recipient: "@all".to_owned(),
                        body: "sync up".to_owned(),
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("send: {e}"));
            let msgs_bytes = client
                .call_raw(
                    CMD_MAILBOX_CHECK,
                    serde_json::to_vec(&MailboxCheckReq {
                        run_id: run.id.clone(),
                        recipient: "w1".to_owned(),
                        mark_read: true,
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("check: {e}"));
            let msgs: Vec<MailboxMessage> =
                serde_json::from_slice(&msgs_bytes).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(msgs.len(), 1);

            // Gate first-wins + conflict detection.
            let gate_bytes = client
                .call_raw(
                    CMD_GATE_CREATE,
                    serde_json::to_vec(&GateCreateReq {
                        run_id: run.id.clone(),
                        task_id: None,
                        question: "Ship?".to_owned(),
                        options: vec!["yes".to_owned(), "no".to_owned()],
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("gate_create: {e}"));
            let gate: GateRecord =
                serde_json::from_slice(&gate_bytes).unwrap_or_else(|e| panic!("{e}"));
            let r1: GateResolveResp = serde_json::from_slice(
                &client
                    .call_raw(
                        CMD_GATE_RESOLVE,
                        serde_json::to_vec(&GateResolveReq {
                            gate_id: gate.id.clone(),
                            actor: "a1".to_owned(),
                            decision: "yes".to_owned(),
                            note: None,
                        })
                        .unwrap_or_default(),
                    )
                    .unwrap_or_else(|e| panic!("gate_resolve 1: {e}")),
            )
            .unwrap_or_else(|e| panic!("{e}"));
            assert!(!r1.conflict);
            let r2: GateResolveResp = serde_json::from_slice(
                &client
                    .call_raw(
                        CMD_GATE_RESOLVE,
                        serde_json::to_vec(&GateResolveReq {
                            gate_id: gate.id,
                            actor: "a2".to_owned(),
                            decision: "no".to_owned(),
                            note: None,
                        })
                        .unwrap_or_default(),
                    )
                    .unwrap_or_default(),
            )
            .unwrap_or_else(|e| panic!("{e}"));
            assert!(r2.conflict);
            assert_eq!(r2.gate.decision.as_deref(), Some("yes"));

            // Live OS PTY spawn + read + write + kill.
            let pty_bytes = client
                .call_raw(
                    CMD_SESSION_SPAWN,
                    serde_json::to_vec(&SessionSpawnReq {
                        worktree_id: None,
                        cwd: None,
                        program: Some("/bin/sh".to_owned()),
                        args: vec!["-c".to_owned(), "echo SHARBH_LIVE_PTY; cat".to_owned()],
                        cols: Some(80),
                        rows: Some(24),
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("spawn pty: {e}"));
            let pty: LiveSessionInfo =
                serde_json::from_slice(&pty_bytes).unwrap_or_else(|e| panic!("{e}"));
            let mut saw_banner = false;
            let mut cursor = 0u64;
            for _ in 0..30 {
                let read_bytes = client
                    .call_raw(
                        CMD_SESSION_READ,
                        serde_json::to_vec(&SessionReadReq {
                            session_id: pty.session_id.clone(),
                            after_seq: cursor,
                            max_bytes: None,
                        })
                        .unwrap_or_default(),
                    )
                    .unwrap_or_else(|e| panic!("read pty: {e}"));
                let out: SessionReadResp =
                    serde_json::from_slice(&read_bytes).unwrap_or_else(|e| panic!("{e}"));
                cursor = out.next_seq;
                if out.data_utf8.contains("SHARBH_LIVE_PTY") {
                    saw_banner = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            assert!(saw_banner, "expected live PTY echo output");
            let _ = client.call_raw(
                CMD_SESSION_WRITE,
                serde_json::to_vec(&SessionWriteReq {
                    session_id: pty.session_id.clone(),
                    data_utf8: "ping\n".to_owned(),
                })
                .unwrap_or_default(),
            );
            let _ = client
                .call_raw(
                    CMD_SESSION_KILL,
                    serde_json::to_vec(&SessionKillReq {
                        session_id: pty.session_id,
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("kill pty: {e}"));

            // Pairing ticket create, list, revoke.
            let pair: PairedDeviceRecord = serde_json::from_slice(
                &client
                    .call_raw(
                        CMD_PAIR_CREATE,
                        serde_json::to_vec(&PairCreateReq {
                            surface: "mobile".to_owned(),
                            ttl_secs: Some(60),
                        })
                        .unwrap_or_default(),
                    )
                    .unwrap_or_else(|e| panic!("pair_create: {e}")),
            )
            .unwrap_or_else(|e| panic!("{e}"));
            assert!(!pair.revoked);
            let _ = client
                .call_raw(
                    CMD_PAIR_REVOKE,
                    serde_json::to_vec(&PairRevokeReq {
                        device_id: pair.id.clone(),
                    })
                    .unwrap_or_default(),
                )
                .unwrap_or_else(|e| panic!("pair_revoke: {e}"));
            let pairs: Vec<PairedDeviceRecord> = serde_json::from_slice(
                &client
                    .call_raw(CMD_PAIR_LIST, Vec::new())
                    .unwrap_or_else(|e| panic!("pair_list: {e}")),
            )
            .unwrap_or_else(|e| panic!("{e}"));
            assert!(pairs.iter().any(|p| p.id == pair.id && p.revoked));

            // Admin plane shuts daemon down cleanly.
            let mut admin = LocalRpcClient::connect(&admin_sock_t, SocketPlane::Admin)
                .unwrap_or_else(|e| panic!("connect admin: {e}"));
            let _ = admin
                .call_raw(CMD_SHUTDOWN, Vec::new())
                .unwrap_or_else(|e| panic!("shutdown: {e}"));
        })
        .await
        .unwrap_or_else(|e| panic!("join blocking: {e}"));

        let _ = server_task.await;
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}

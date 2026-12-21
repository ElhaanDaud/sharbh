#[cfg(unix)]
mod unix_desktop_tests {
    use srx_icons::theme::ThemeId;
    use srx_kit::SurfaceError;
    use srx_proto::{
        ApprovalDecideReq, CMD_APPROVAL_DECIDE, CMD_APPROVAL_LIST, CMD_PAIR_CREATE, CMD_PAIR_LIST,
        CMD_PING, CMD_RUN_LIST, CMD_SESSION_LIST, CMD_WORKTREE_CREATE, CMD_WORKTREE_LIST,
        ContentDigest, FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, MapRpcNode, MapRpcRequest,
        MapRpcResponse, PairCreateReq, PairedDeviceRecord, PendingApprovalRecord, PlanItemId,
        PlanKind, PlanOp, PlanProposalApplyResponse, PlanProposalBatch, PlanProposalEntry,
        PlanProposeRequest, PlanProposeResponse, ProtoVersion, RpcEnvelope, ServerHello,
        SessionSpawnReq, SocketPlane, StreamSeqTracker, WorktreeCardState, WorktreeCreateReq,
        WorktreeRecord, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use srx_ui::{DesktopLiveAction, DesktopLiveResult, DesktopShell, HeadlessDesktopBackend};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("srx-ui-live-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    fn spawn_mock_daemon(state_dir: PathBuf) {
        let sock_path = state_dir.join("client.sock");
        let _ = std::fs::remove_file(&sock_path);
        let listener = std::os::unix::net::UnixListener::bind(&sock_path)
            .unwrap_or_else(|e| panic!("bind: {e}"));
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut stream = conn;
                    let mut recv_seq = StreamSeqTracker::new();
                    let Ok((_h, hello_env)) = read_wire_frame(&mut stream, true, &mut recv_seq)
                    else {
                        return;
                    };
                    if hello_env.kind != KIND_CLIENT_HELLO {
                        return;
                    }
                    let sh = ServerHello {
                        negotiated: ProtoVersion::CURRENT,
                        daemon_nonce: [3u8; 32],
                        requires_reconnect_mac: false,
                        session_caps: 0,
                    };
                    let Ok(sh_bytes) = postcard::to_allocvec(&sh) else {
                        return;
                    };
                    let sh_env = RpcEnvelope {
                        proto_version: ProtoVersion::CURRENT,
                        kind: KIND_SERVER_HELLO,
                        body_bytes: sh_bytes,
                        ext_bytes: Vec::new(),
                    };
                    if write_wire_frame(
                        &mut stream,
                        SocketPlane::Client,
                        FrameFlags::empty(),
                        0,
                        &sh_env,
                        true,
                    )
                    .is_err()
                    {
                        return;
                    }
                    if read_wire_frame(&mut stream, true, &mut recv_seq).is_err() {
                        return;
                    }
                    let mut send_seq = 1u64;
                    while let Ok((_hdr, env)) = read_wire_frame(&mut stream, false, &mut recv_seq) {
                        let body = match env.kind {
                            CMD_PING => serde_json::json!({ "ok": true }).to_string().into_bytes(),
                            CMD_WORKTREE_LIST => {
                                let wt = WorktreeRecord {
                                    id: "wt-1".to_owned(),
                                    slug: "alpha".to_owned(),
                                    branch: "task/alpha".to_owned(),
                                    path: "/tmp/alpha".to_owned(),
                                    base_ref: "HEAD".to_owned(),
                                    card_state: WorktreeCardState::InProgress,
                                    created_ns: 1,
                                    updated_ns: 1,
                                };
                                serde_json::to_vec(&vec![wt]).unwrap_or_default()
                            }
                            CMD_WORKTREE_CREATE => {
                                let req: WorktreeCreateReq = serde_json::from_slice(
                                    &env.body_bytes,
                                )
                                .unwrap_or(WorktreeCreateReq {
                                    slug: "fallback".to_owned(),
                                    branch: None,
                                    base_ref: None,
                                    cow_seed: false,
                                });
                                let wt = WorktreeRecord {
                                    id: "wt-2".to_owned(),
                                    slug: req.slug.clone(),
                                    branch: format!("task/{}", req.slug),
                                    path: format!("/tmp/{}", req.slug),
                                    base_ref: "HEAD".to_owned(),
                                    card_state: WorktreeCardState::Todo,
                                    created_ns: 2,
                                    updated_ns: 2,
                                };
                                serde_json::to_vec(&wt).unwrap_or_default()
                            }
                            CMD_RUN_LIST | CMD_SESSION_LIST | CMD_PAIR_LIST => b"[]".to_vec(),
                            CMD_APPROVAL_LIST => {
                                let ap = PendingApprovalRecord {
                                    id: "ap-1".to_owned(),
                                    session_id: Some("s-1".to_owned()),
                                    title: "Run cargo test".to_owned(),
                                    scope: "exec".to_owned(),
                                    status: "pending".to_owned(),
                                    created_ns: 1,
                                    decided_ns: None,
                                };
                                serde_json::to_vec(&vec![ap]).unwrap_or_default()
                            }
                            CMD_APPROVAL_DECIDE => {
                                let req: ApprovalDecideReq = serde_json::from_slice(
                                    &env.body_bytes,
                                )
                                .unwrap_or(ApprovalDecideReq {
                                    approval_id: "ap-1".to_owned(),
                                    allow: true,
                                    actor: "desktop".to_owned(),
                                    note: None,
                                });
                                let ap = PendingApprovalRecord {
                                    id: req.approval_id,
                                    session_id: Some("s-1".to_owned()),
                                    title: "Run cargo test".to_owned(),
                                    scope: "exec".to_owned(),
                                    status: if req.allow { "allowed" } else { "denied" }.to_owned(),
                                    created_ns: 1,
                                    decided_ns: Some(2),
                                };
                                serde_json::to_vec(&ap).unwrap_or_default()
                            }
                            CMD_PAIR_CREATE => {
                                let req: PairCreateReq = serde_json::from_slice(&env.body_bytes)
                                    .unwrap_or(PairCreateReq {
                                        surface: "mobile".to_owned(),
                                        ttl_secs: Some(60),
                                    });
                                let pair = PairedDeviceRecord {
                                    id: "dev-1".to_owned(),
                                    surface: req.surface,
                                    ticket_code: "SRX-DESK-1".to_owned(),
                                    revoked: false,
                                    created_ns: 1,
                                    expires_ns: 100,
                                };
                                serde_json::to_vec(&pair).unwrap_or_default()
                            }
                            rpc_kind::PLAN_PROPOSE => {
                                let req: PlanProposeRequest = serde_json::from_slice(
                                    &env.body_bytes,
                                )
                                .unwrap_or(PlanProposeRequest {
                                    topic: "fallback".to_owned(),
                                    epic: None,
                                    budget_micro_usd: None,
                                    max_rounds: None,
                                    dry_run: false,
                                    batch: None,
                                });
                                let batch = PlanProposalBatch {
                                    entries: vec![PlanProposalEntry {
                                        expected_blake3: None,
                                        op: PlanOp::CreateTask {
                                            id: PlanItemId([2u8; 16]),
                                            key: "t-ui".to_owned(),
                                            kind: PlanKind::Task,
                                            title: req.topic,
                                            priority: None,
                                            epic: req.epic,
                                            depends_on: vec![],
                                            labels: vec![],
                                            body_cas: None,
                                        },
                                    }],
                                    tainted_sources: vec![],
                                    bundle_blake3: ContentDigest([0x77; 32]),
                                };
                                serde_json::to_vec(&PlanProposeResponse {
                                    run_id: [2u8; 16],
                                    dry_run: req.dry_run,
                                    availability_hold: true,
                                    valid: true,
                                    conflicts: vec![],
                                    batch,
                                })
                                .unwrap_or_default()
                            }
                            rpc_kind::PLAN_PROPOSE_APPLY => {
                                serde_json::to_vec(&PlanProposalApplyResponse::Applied {
                                    applied_count: 1,
                                    bundle_blake3: ContentDigest([0x77; 32]),
                                })
                                .unwrap_or_default()
                            }
                            rpc_kind::INDEX_RANGE_START => serde_json::to_vec(&MapRpcResponse {
                                completeness: "Partial".to_owned(),
                                offline_capable: true,
                                total_scanned: 5,
                                nodes: vec![MapRpcNode {
                                    file_path: "src/auth.rs".to_owned(),
                                    kind: "file".to_owned(),
                                    line: 1,
                                }],
                            })
                            .unwrap_or_default(),
                            _ => b"{}".to_vec(),
                        };
                        let resp = RpcEnvelope {
                            proto_version: ProtoVersion::CURRENT,
                            kind: env.kind,
                            body_bytes: body,
                            ext_bytes: Vec::new(),
                        };
                        if write_wire_frame(
                            &mut stream,
                            SocketPlane::Client,
                            FrameFlags::RESPONSE,
                            send_seq,
                            &resp,
                            false,
                        )
                        .is_err()
                        {
                            break;
                        }
                        send_seq = send_seq.saturating_add(1);
                    }
                });
            }
        });
    }

    #[test]
    fn desktop_shell_syncs_and_dispatches_live_actions_with_kiosk_guard() {
        let dir = temp_dir("desktop");
        spawn_mock_daemon(dir.clone());

        let mut shell = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            false,
            ThemeId::SharbhDark,
        );
        shell.attach_daemon(dir.clone());

        let state = shell
            .sync_daemon()
            .unwrap_or_else(|e| panic!("sync failed: {e}"));
        assert!(state.connected);
        assert_eq!(state.worktrees.len(), 1);
        assert_eq!(state.pending_approval_count, 1);

        let created = shell
            .dispatch_live_action(DesktopLiveAction::CreateWorktree(WorktreeCreateReq {
                slug: "beta".to_owned(),
                branch: None,
                base_ref: None,
                cow_seed: false,
            }))
            .unwrap_or_else(|e| panic!("create worktree: {e}"));
        assert!(matches!(created, DesktopLiveResult::Worktree(w) if w.slug == "beta"));

        let paired = shell
            .dispatch_live_action(DesktopLiveAction::CreatePair(PairCreateReq {
                surface: "mobile".to_owned(),
                ttl_secs: Some(60),
            }))
            .unwrap_or_else(|e| panic!("create pair: {e}"));
        assert!(matches!(paired, DesktopLiveResult::Pair(p) if p.ticket_code == "SRX-DESK-1"));

        let decided = shell
            .dispatch_live_action(DesktopLiveAction::DecideApproval(ApprovalDecideReq {
                approval_id: "ap-1".to_owned(),
                allow: true,
                actor: "desktop".to_owned(),
                note: None,
            }))
            .unwrap_or_else(|e| panic!("decide approval: {e}"));
        assert!(matches!(decided, DesktopLiveResult::Approval(a) if a.status == "allowed"));

        // TV kiosk mode allows Refresh, rejects every mutating live action.
        let mut kiosk = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            true,
            ThemeId::ShunyaDark,
        );
        kiosk.attach_daemon(dir.clone());
        assert!(
            kiosk
                .dispatch_live_action(DesktopLiveAction::Refresh)
                .is_ok()
        );
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::CreateWorktree(WorktreeCreateReq {
                slug: "blocked".to_owned(),
                branch: None,
                base_ref: None,
                cow_seed: false,
            })),
            Err(SurfaceError::TvKioskReadOnly)
        ));
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::DecideApproval(ApprovalDecideReq {
                approval_id: "ap-1".to_owned(),
                allow: true,
                actor: "tv".to_owned(),
                note: None,
            })),
            Err(SurfaceError::TvKioskReadOnly)
        ));
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::SpawnSession(SessionSpawnReq {
                worktree_id: None,
                cwd: None,
                program: None,
                args: vec![],
                cols: None,
                rows: None,
            })),
            Err(SurfaceError::TvKioskReadOnly)
        ));
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::CreatePair(PairCreateReq {
                surface: "tv".to_owned(),
                ttl_secs: Some(60),
            })),
            Err(SurfaceError::TvKioskReadOnly)
        ));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn desktop_shell_live_swarm_propose_apply_map_and_kiosk_guard() {
        let dir = temp_dir("sw");
        spawn_mock_daemon(dir.clone());

        let mut shell = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            false,
            ThemeId::SharbhDark,
        );
        shell.attach_daemon(dir.clone());

        let prop = shell
            .dispatch_live_action(DesktopLiveAction::ProposePlan(PlanProposeRequest {
                topic: "Plan auth".to_owned(),
                epic: Some("e-ui".to_owned()),
                budget_micro_usd: Some(500_000),
                max_rounds: Some(3),
                dry_run: false,
                batch: None,
            }))
            .unwrap_or_else(|e| panic!("propose failed: {e}"));
        assert!(matches!(prop, DesktopLiveResult::PlanProposal(r) if r.valid));
        assert!(shell.proposal_review.is_some());

        // Tainted proposal fails closed before IPC.
        if let Some(rev) = shell.proposal_review.as_mut() {
            rev.batch.tainted_sources.push(ContentDigest([0xCC; 32]));
        }
        assert!(shell.apply_active_proposal(None).is_err());

        // Clean proposal applies and clears proposal_review.
        if let Some(rev) = shell.proposal_review.as_mut() {
            rev.batch.tainted_sources.clear();
        }
        let applied = shell
            .apply_active_proposal(None)
            .unwrap_or_else(|e| panic!("apply failed: {e}"));
        assert_eq!(
            applied,
            PlanProposalApplyResponse::Applied {
                applied_count: 1,
                bundle_blake3: ContentDigest([0x77; 32]),
            }
        );
        assert!(shell.proposal_review.is_none());

        let map = shell
            .dispatch_live_action(DesktopLiveAction::QueryMap(MapRpcRequest {
                query: "auth".to_owned(),
                max_depth: 4,
            }))
            .unwrap_or_else(|e| panic!("map failed: {e}"));
        assert!(matches!(
            map,
            DesktopLiveResult::Map(r) if r.completeness == "Partial" && r.offline_capable
        ));

        // TV kiosk allows read-only QueryMap and dry-run ProposePlan, denies mutations.
        let mut kiosk = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            true,
            ThemeId::ShunyaDark,
        );
        kiosk.attach_daemon(dir.clone());
        assert!(
            kiosk
                .dispatch_live_action(DesktopLiveAction::QueryMap(MapRpcRequest {
                    query: "auth".to_owned(),
                    max_depth: 2,
                }))
                .is_ok()
        );
        assert!(
            kiosk
                .dispatch_live_action(DesktopLiveAction::ProposePlan(PlanProposeRequest {
                    topic: "Read only".to_owned(),
                    epic: None,
                    budget_micro_usd: None,
                    max_rounds: None,
                    dry_run: true,
                    batch: None,
                }))
                .is_ok()
        );
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::ProposePlan(PlanProposeRequest {
                topic: "Mutating".to_owned(),
                epic: None,
                budget_micro_usd: None,
                max_rounds: None,
                dry_run: false,
                batch: None,
            })),
            Err(SurfaceError::TvKioskReadOnly)
        ));
        assert!(matches!(
            kiosk.apply_active_proposal(None),
            Err(SurfaceError::TvKioskReadOnly)
        ));

        let _ = std::fs::remove_dir_all(&dir);
    }
}

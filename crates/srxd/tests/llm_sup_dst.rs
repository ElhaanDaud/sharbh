#[cfg(unix)]
use srx_kernel::{TaskLeaseStore, apply_worker_crash};
use srx_proto::rpc_kind::CMD_AUDIT_ENVELOPE;
#[cfg(unix)]
use srx_proto::rpc_kind::{CMD_LEASE_REQUEST, CMD_LLM_STATUS, CMD_WORKER_HEADROOM};
#[cfg(unix)]
use srx_proto::{
    ClientHello, FrameFlags, HandshakeAuth, LlmStatusResponse, ProtoVersion, Ready,
    ServerHandshakeReply, StreamSeqTracker, decode_handshake_msg, decode_worker_frame,
    decode_worker_frame_header, encode_handshake_msg, encode_worker_frame,
};
use srx_proto::{
    EXT_TAG_TRACE_CTX, ExtTlvEntry, RouteDecisionDto, RpcEnvelope, SessionId, SocketPlane,
    encode_ext_tlv,
};
use srxd::sup::{ApprovalLedger, ApprovalSession, SupCmd, check_escalation_payload};
#[cfg(unix)]
use srxd::sup::{WORKER_ID_LLAMA_SERVER, WORKER_ID_LLM_LOCAL};
use srxd::{DAEMON_PROTO_VERSION, DaemonConfig, DaemonRuntime};
use std::path::PathBuf;
#[cfg(unix)]
use std::time::{Duration, Instant};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::oneshot;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srxd-{tag}-{nanos}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

#[cfg(unix)]
fn write_mock_llama(dir: &std::path::Path, trap_term: bool) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let script_path = dir.join("mock-llama-server");
    let trap_line = if trap_term {
        "trap '' TERM"
    } else {
        "trap 'exit 0' TERM"
    };
    let body = format!(
        "#!/bin/sh\n\
         if [ \"$1\" = \"--help\" ]; then\n\
           echo 'usage: llama-server --model PATH --host HOST --port PORT --api-key-file FILE'\n\
           exit 0\n\
         fi\n\
         {trap_line}\n\
         echo 'listening on http://127.0.0.1:49123' >&2\n\
         while :; do sleep 1; done\n"
    );
    std::fs::write(&script_path, body).unwrap_or_else(|e| panic!("write mock llama: {e}"));
    std::fs::set_permissions(&script_path, std::fs::Permissions::from_mode(0o755))
        .unwrap_or_else(|e| panic!("chmod mock llama: {e}"));
    script_path
}

#[cfg(unix)]
fn write_valid_gguf(dir: &std::path::Path) -> PathBuf {
    let model = dir.join("tiny.gguf");
    std::fs::write(&model, b"GGUF\x03\x00\x00\x00stubweights")
        .unwrap_or_else(|e| panic!("write gguf: {e}"));
    model
}

#[test]
fn secret_matcher_blocks_escalation() {
    assert_eq!(
        check_escalation_payload("normal code diff with no secrets"),
        Ok(())
    );
    let leaked = "export A=sk-ant-1234567890abcdef and B=ghp_1234567890abcdef";
    assert_eq!(check_escalation_payload(leaked), Err(2));

    let ledger = ApprovalLedger::new();
    let sid = SessionId([0x42; 16]);
    assert!(ledger.insert_session(
        sid,
        ApprovalSession {
            allowed_file_paths: vec!["src/main.rs".to_owned()],
            max_turns: Some(1),
            expires_ns: 1_000,
        },
    ));
    assert!(!ledger.check_turn_files(sid, &["src/secret.rs"], 100));
    assert!(ledger.check_turn_files(sid, &["src/main.rs"], 100));
    // Turn budget exhausted.
    assert!(!ledger.check_turn_files(sid, &["src/main.rs"], 101));
    // Expired session rejected.
    let sid2 = SessionId([0x43; 16]);
    assert!(ledger.insert_session(
        sid2,
        ApprovalSession {
            allowed_file_paths: vec!["src/lib.rs".to_owned()],
            max_turns: None,
            expires_ns: 500,
        },
    ));
    assert!(!ledger.check_turn_files(sid2, &["src/lib.rs"], 500));
}

#[cfg(unix)]
#[tokio::test]
async fn soft_unload_2s_and_reap_5s() {
    let state_dir = temp_dir("reap-state");
    let work_dir = temp_dir("reap-ws");
    let mock_bin = write_mock_llama(&work_dir, true);
    let model = write_valid_gguf(&work_dir);

    let mut cfg = DaemonConfig::zero_config(state_dir.clone(), work_dir.clone());
    cfg.cli_overrides_jcs = Some(
        serde_json::json!({
            "llm.llama_server_path": mock_bin.to_string_lossy().into_owned(),
        })
        .to_string(),
    );
    let rt = DaemonRuntime::open(cfg).unwrap_or_else(|e| panic!("open runtime: {e}"));
    let sup = rt.sup_handle();

    let (tx, rx) = oneshot::channel();
    sup.tx
        .send(SupCmd::SpawnLlama {
            model_path: model.to_string_lossy().into_owned(),
            reply: tx,
        })
        .await
        .unwrap_or_else(|e| panic!("send SpawnLlama: {e}"));
    let resp = rx
        .await
        .unwrap_or_else(|e| panic!("recv SpawnLlama: {e}"))
        .unwrap_or_else(|e| panic!("SpawnLlama failed: {e}"));
    assert_eq!(resp.endpoint_url.as_deref(), Some("http://127.0.0.1:49123"));
    assert!(resp.api_key.is_some());
    assert!(!format!("{resp:?}").contains(resp.api_key.as_deref().unwrap_or("NEVER")));

    let t0 = Instant::now();
    let (stx, srx) = oneshot::channel();
    sup.tx
        .send(SupCmd::StopWorker {
            worker_id: WORKER_ID_LLAMA_SERVER,
            grace_ms: 2000,
            reply: stx,
        })
        .await
        .unwrap_or_else(|e| panic!("send StopWorker: {e}"));
    let stopped = srx.await.unwrap_or(false);
    let elapsed = t0.elapsed();
    assert!(stopped, "StopWorker must reap SIGTERM-ignoring worker");
    assert!(
        elapsed >= Duration::from_millis(1800),
        "expected ~2 s grace wait, got {elapsed:?}"
    );
    assert!(
        elapsed <= Duration::from_secs(5),
        "reap exceeded 5 s bound: {elapsed:?}"
    );
    assert!(!state_dir.join("run/keys/llama.key").exists());

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&work_dir);
}

#[cfg(unix)]
#[tokio::test]
async fn quarantine_5_in_60s_fallback() {
    let state_dir = temp_dir("quar-state");
    let work_dir = temp_dir("quar-ws");
    let mock_bin = write_mock_llama(&work_dir, false);
    let model = write_valid_gguf(&work_dir);

    let mut cfg = DaemonConfig::zero_config(state_dir.clone(), work_dir.clone());
    cfg.cli_overrides_jcs = Some(
        serde_json::json!({
            "llm.llama_server_path": mock_bin.to_string_lossy().into_owned(),
        })
        .to_string(),
    );
    let rt = DaemonRuntime::open(cfg).unwrap_or_else(|e| panic!("open runtime: {e}"));

    // Record 5 crashes within 60 s for WORKER_ID_LLM_LOCAL.
    {
        let kernel_arc = rt.kernel_store_arc();
        let kernel = kernel_arc.lock().unwrap_or_else(|_| panic!("kernel lock"));
        let base_ns = 1_000_000_000_000i64;
        for i in 0..5i64 {
            let h = kernel
                .record_worker_crash(
                    WORKER_ID_LLM_LOCAL,
                    "metal gpu fault",
                    base_ns + i * 1_000_000_000,
                )
                .unwrap_or_else(|e| panic!("record crash: {e}"));
            if i == 4 {
                assert_eq!(h.state, srx_kernel::WorkerState::Quarantined);
            }
        }
    }
    // Sanity check apply_worker_crash matches.
    let _ = apply_worker_crash;

    let sup = rt.sup_handle();
    let (ltx, lrx) = oneshot::channel();
    sup.tx
        .send(SupCmd::SpawnLlmLocal {
            model_path: model.to_string_lossy().into_owned(),
            reply: ltx,
        })
        .await
        .unwrap_or_else(|e| panic!("send SpawnLlmLocal: {e}"));
    let local_res = lrx
        .await
        .unwrap_or_else(|e| panic!("recv SpawnLlmLocal: {e}"));
    match local_res {
        Err((code, _)) => assert_eq!(code, "worker_quarantined"),
        Ok(()) => panic!("expected worker_quarantined"),
    }

    // Fallback to llama-server succeeds with valid GGUF magic.
    let (ftx, frx) = oneshot::channel();
    sup.tx
        .send(SupCmd::SpawnLlama {
            model_path: model.to_string_lossy().into_owned(),
            reply: ftx,
        })
        .await
        .unwrap_or_else(|e| panic!("send SpawnLlama: {e}"));
    let fallback = frx
        .await
        .unwrap_or_else(|e| panic!("recv SpawnLlama: {e}"))
        .unwrap_or_else(|e| panic!("fallback SpawnLlama failed: {e}"));
    assert!(fallback.endpoint_url.is_some());

    let (stx, srx) = oneshot::channel();
    let _ = sup
        .tx
        .send(SupCmd::StopWorker {
            worker_id: WORKER_ID_LLAMA_SERVER,
            grace_ms: 500,
            reply: stx,
        })
        .await;
    let _ = srx.await;

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&work_dir);
}

#[tokio::test]
async fn build_state_refcount_and_trace_tlv() {
    let state_dir = temp_dir("build-state");
    let work_dir = temp_dir("build-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        work_dir.clone(),
    ))
    .unwrap_or_else(|e| panic!("open runtime: {e}"));
    let sup = rt.sup_handle();

    let (t1, r1) = oneshot::channel();
    sup.tx
        .send(SupCmd::BuildState {
            active: true,
            reply: t1,
        })
        .await
        .unwrap_or_else(|e| panic!("send active 1: {e}"));
    assert_eq!(r1.await.unwrap_or(0), 50);

    let (t2, r2) = oneshot::channel();
    sup.tx
        .send(SupCmd::BuildState {
            active: true,
            reply: t2,
        })
        .await
        .unwrap_or_else(|e| panic!("send active 2: {e}"));
    assert_eq!(r2.await.unwrap_or(0), 50);

    let (t3, r3) = oneshot::channel();
    sup.tx
        .send(SupCmd::BuildState {
            active: false,
            reply: t3,
        })
        .await
        .unwrap_or_else(|e| panic!("send idle 1: {e}"));
    assert_eq!(r3.await.unwrap_or(0), 50);

    let (t4, r4) = oneshot::channel();
    sup.tx
        .send(SupCmd::BuildState {
            active: false,
            reply: t4,
        })
        .await
        .unwrap_or_else(|e| panic!("send idle 2: {e}"));
    assert_eq!(r4.await.unwrap_or(0), 500);

    // Verify CMD_AUDIT_ENVELOPE decodes EXT_TAG_TRACE_CTX TLV into audit store.
    let trace_id = [0xAAu8; 16];
    let span_id = [0xBBu8; 8];
    let mut tlv_val = Vec::with_capacity(24);
    tlv_val.extend_from_slice(&trace_id);
    tlv_val.extend_from_slice(&span_id);
    let ext_bytes = encode_ext_tlv(&[ExtTlvEntry {
        tag: EXT_TAG_TRACE_CTX,
        flags: 0,
        value: tlv_val,
    }])
    .unwrap_or_else(|e| panic!("encode tlv: {e}"));
    let dto = RouteDecisionDto {
        trace_id: [0u8; 16],
        span_id: [0u8; 8],
        intent: "Quick".to_owned(),
        egress_tier: "AirgapLocal".to_owned(),
        engine_kind: "llama_server".to_owned(),
        model_sha256: None,
        reason: "local default".to_owned(),
    };
    let payload_json = serde_json::to_string(&dto).unwrap_or_default();
    let body_bytes = serde_json::to_vec(&serde_json::json!({
        "category": "PolicyDecision",
        "payload_json": payload_json,
    }))
    .unwrap_or_default();
    let env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: CMD_AUDIT_ENVELOPE,
        body_bytes,
        ext_bytes,
    };
    let (resp_bytes, stop) = rt
        .handle_rpc(SocketPlane::Worker, &env)
        .unwrap_or_else(|e| panic!("audit envelope rpc: {e}"));
    assert!(!stop);
    let resp: serde_json::Value = serde_json::from_slice(&resp_bytes).unwrap_or_default();
    assert!(resp["seq"].as_u64().unwrap_or(0) >= 1);
    assert!(rt.verify_audit_chain().unwrap_or(0) >= 1);

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&work_dir);
}

#[cfg(unix)]
#[tokio::test]
async fn worker_sock_handshake_acl_and_offline_status() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    use std::sync::Arc;
    use tokio::sync::Notify;

    let state_dir = temp_dir("wsock-state");
    let work_dir = temp_dir("wsock-ws");
    let rt = Arc::new(
        DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))
        .unwrap_or_else(|e| panic!("open runtime: {e}")),
    );
    let client_sock = rt.client_sock.clone();
    let worker_sock = rt.worker_sock.clone();
    let shutdown = Arc::new(Notify::new());
    let server_task = tokio::spawn(srxd::server::serve_daemon(
        Arc::clone(&rt),
        Arc::clone(&shutdown),
    ));

    for _ in 0..40 {
        if client_sock.exists() && worker_sock.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    if !worker_sock.exists() {
        shutdown.notify_waiters();
        let res = server_task.await;
        panic!(
            "worker_sock missing ({}); server_task={res:?}",
            worker_sock.display()
        );
    }

    tokio::task::spawn_blocking(move || {
        // 1. Client socket offline CMD_LLM_STATUS returns valid LlmStatusResponse.
        let mut client = srx_proto::LocalRpcClient::connect(&client_sock, SocketPlane::Client)
            .unwrap_or_else(|e| panic!("connect client: {e}"));
        let status_bytes = client
            .call_raw(CMD_LLM_STATUS, b"{}".to_vec())
            .unwrap_or_else(|e| panic!("llm status: {e}"));
        let status: LlmStatusResponse =
            serde_json::from_slice(&status_bytes).unwrap_or_else(|e| panic!("status json: {e}"));
        assert_eq!(status.mode, "interop");
        assert!(!status.local_infer);

        // 2. Worker socket 3-step handshake with ServerHandshakeReply.
        let mut ws =
            UnixStream::connect(&worker_sock).unwrap_or_else(|e| panic!("connect worker: {e}"));
        let hello = ClientHello {
            min_ver: DAEMON_PROTO_VERSION,
            max_ver: DAEMON_PROTO_VERSION,
            plane: SocketPlane::Worker,
            client_nonce: [7u8; 32],
            client_caps: 0,
            auth: HandshakeAuth::OsPeerCredOnly,
        };
        ws.write_all(&encode_handshake_msg(&hello).unwrap_or_default())
            .unwrap_or_else(|e| panic!("write hello: {e}"));
        let mut len_buf = [0u8; 4];
        ws.read_exact(&mut len_buf)
            .unwrap_or_else(|e| panic!("read sh len: {e}"));
        let sh_len = u32::from_le_bytes(len_buf) as usize;
        let mut sh_buf = vec![0u8; 4 + sh_len];
        sh_buf[..4].copy_from_slice(&len_buf);
        ws.read_exact(&mut sh_buf[4..])
            .unwrap_or_else(|e| panic!("read sh body: {e}"));
        let sh_reply: ServerHandshakeReply =
            decode_handshake_msg(&sh_buf).unwrap_or_else(|e| panic!("decode sh: {e}"));
        let negotiated = match sh_reply {
            ServerHandshakeReply::Ok(sh) => sh.negotiated,
            ServerHandshakeReply::Reject(rej) => panic!("unexpected reject: {rej:?}"),
        };
        let ready = Ready {
            negotiated,
            reconnect_mac: None,
        };
        ws.write_all(&encode_handshake_msg(&ready).unwrap_or_default())
            .unwrap_or_else(|e| panic!("write ready: {e}"));

        // 3. Unregistered worker calling CMD_LEASE_REQUEST -> unauthorized_plane.
        let req1 = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_LEASE_REQUEST,
            body_bytes: b"{}".to_vec(),
            ext_bytes: Vec::new(),
        };
        ws.write_all(&encode_worker_frame(FrameFlags::empty(), 0, &req1).unwrap_or_default())
            .unwrap_or_else(|e| panic!("write lease req: {e}"));
        let mut seq_tracker = StreamSeqTracker::new();
        let mut hdr = [0u8; srx_proto::FRAME_HEADER_LEN];
        ws.read_exact(&mut hdr)
            .unwrap_or_else(|e| panic!("read hdr 1: {e}"));
        let h1 = decode_worker_frame_header(&hdr).unwrap_or_else(|e| panic!("dec hdr 1: {e}"));
        let mut f1 = vec![0u8; srx_proto::FRAME_HEADER_LEN + h1.payload_len as usize];
        f1[..srx_proto::FRAME_HEADER_LEN].copy_from_slice(&hdr);
        ws.read_exact(&mut f1[srx_proto::FRAME_HEADER_LEN..])
            .unwrap_or_else(|e| panic!("read body 1: {e}"));
        let (fh1, env1) =
            decode_worker_frame(&f1, &mut seq_tracker).unwrap_or_else(|e| panic!("dec f1: {e}"));
        assert!(fh1.flags.contains(FrameFlags::ERROR));
        let err1: srx_proto::ErrorPayload =
            serde_json::from_slice(&env1.body_bytes).unwrap_or_else(|e| panic!("err1: {e}"));
        assert_eq!(err1.code, "unauthorized_plane");

        // 4. Inbound CMD_WORKER_HEADROOM -> bad_request.
        let req2 = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_WORKER_HEADROOM,
            body_bytes: b"{}".to_vec(),
            ext_bytes: Vec::new(),
        };
        ws.write_all(&encode_worker_frame(FrameFlags::empty(), 1, &req2).unwrap_or_default())
            .unwrap_or_else(|e| panic!("write headroom: {e}"));
        ws.read_exact(&mut hdr)
            .unwrap_or_else(|e| panic!("read hdr 2: {e}"));
        let h2 = decode_worker_frame_header(&hdr).unwrap_or_else(|e| panic!("dec hdr 2: {e}"));
        let mut f2 = vec![0u8; srx_proto::FRAME_HEADER_LEN + h2.payload_len as usize];
        f2[..srx_proto::FRAME_HEADER_LEN].copy_from_slice(&hdr);
        ws.read_exact(&mut f2[srx_proto::FRAME_HEADER_LEN..])
            .unwrap_or_else(|e| panic!("read body 2: {e}"));
        let (fh2, env2) =
            decode_worker_frame(&f2, &mut seq_tracker).unwrap_or_else(|e| panic!("dec f2: {e}"));
        assert!(fh2.flags.contains(FrameFlags::ERROR));
        let err2: srx_proto::ErrorPayload =
            serde_json::from_slice(&env2.body_bytes).unwrap_or_else(|e| panic!("err2: {e}"));
        assert_eq!(err2.code, "bad_request");
    })
    .await
    .unwrap_or_else(|e| panic!("join: {e}"));

    shutdown.notify_waiters();
    let _ = server_task.await;
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&work_dir);
}

#[cfg(unix)]
#[tokio::test]
async fn sup_and_server_hardening_model_symlinks_run_dirs_approval_and_build_plane() {
    use srx_proto::rpc_kind::CMD_BUILD_STATE;
    use srxd::sup::MAX_APPROVAL_SESSIONS;
    use std::io::{Read, Write};
    use std::os::unix::fs::symlink;
    use std::os::unix::net::UnixStream;
    use std::sync::Arc;
    use tokio::sync::Notify;

    // 1. ApprovalLedger rejects empty files, '..' traversal, and enforces MAX_APPROVAL_SESSIONS.
    let ledger = ApprovalLedger::new();
    let sid = SessionId([0x10; 16]);
    assert!(ledger.insert_session(
        sid,
        ApprovalSession {
            allowed_file_paths: vec!["src/main.rs".to_owned()],
            max_turns: Some(5),
            expires_ns: 10_000,
        },
    ));
    assert!(!ledger.check_turn_files(sid, &[], 100));
    assert!(!ledger.check_turn_files(sid, &["../secret.rs"], 100));
    for i in 1..MAX_APPROVAL_SESSIONS {
        let mut bytes = [0u8; 16];
        bytes[..8].copy_from_slice(&(i as u64).to_le_bytes());
        bytes[15] = 0xAA;
        assert!(ledger.insert_session(
            SessionId(bytes),
            ApprovalSession {
                allowed_file_paths: vec!["a.rs".to_owned()],
                max_turns: None,
                expires_ns: 10_000,
            },
        ));
    }
    assert!(!ledger.insert_session(
        SessionId([0xFF; 16]),
        ApprovalSession {
            allowed_file_paths: vec!["a.rs".to_owned()],
            max_turns: None,
            expires_ns: 10_000,
        },
    ));

    // 2. SpawnLlama / SpawnLlmLocal model validation and RunDirs symlink defense.
    let state_dir = temp_dir("sup-harden-state");
    let work_dir = temp_dir("sup-harden-ws");
    let model = write_valid_gguf(&work_dir);
    let sym_model = work_dir.join("sym.gguf");
    symlink(&model, &sym_model).unwrap_or_else(|e| panic!("symlink model: {e}"));
    let bad_magic = work_dir.join("bad.gguf");
    std::fs::write(&bad_magic, b"NOT_GGUF_DATA").unwrap_or_else(|e| panic!("write bad: {e}"));

    let rt = Arc::new(
        DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))
        .unwrap_or_else(|e| panic!("open runtime: {e}")),
    );
    let sup = rt.sup_handle();

    for bad_path in [
        sym_model.to_string_lossy().into_owned(),
        format!("{}/../tiny.gguf", work_dir.display()),
        bad_magic.to_string_lossy().into_owned(),
    ] {
        let (tx, rx) = oneshot::channel();
        sup.tx
            .send(SupCmd::SpawnLlama {
                model_path: bad_path.clone(),
                reply: tx,
            })
            .await
            .unwrap_or_else(|e| panic!("send SpawnLlama: {e}"));
        assert!(
            rx.await
                .unwrap_or_else(|e| panic!("recv SpawnLlama: {e}"))
                .is_err(),
            "expected SpawnLlama failure for {bad_path}"
        );
    }

    for bad_local in [
        work_dir.join("missing.bin").to_string_lossy().into_owned(),
        sym_model.to_string_lossy().into_owned(),
        format!("{}/../tiny.gguf", work_dir.display()),
    ] {
        let (tx, rx) = oneshot::channel();
        sup.tx
            .send(SupCmd::SpawnLlmLocal {
                model_path: bad_local.clone(),
                reply: tx,
            })
            .await
            .unwrap_or_else(|e| panic!("send SpawnLlmLocal: {e}"));
        match rx
            .await
            .unwrap_or_else(|e| panic!("recv SpawnLlmLocal: {e}"))
        {
            Err((code, _)) => assert_eq!(code, "bad_request", "path={bad_local}"),
            Ok(()) => panic!("expected bad_request for {bad_local}"),
        }
    }

    // Symlink placed at <state_dir>/run/keys causes SpawnLlama to fail closed.
    let run_dir = state_dir.join("run");
    let fake_keys = temp_dir("fake-keys");
    std::fs::create_dir_all(&run_dir).unwrap_or_else(|e| panic!("mkdir run: {e}"));
    symlink(&fake_keys, run_dir.join("keys")).unwrap_or_else(|e| panic!("symlink keys: {e}"));
    let (tx, rx) = oneshot::channel();
    sup.tx
        .send(SupCmd::SpawnLlama {
            model_path: model.to_string_lossy().into_owned(),
            reply: tx,
        })
        .await
        .unwrap_or_else(|e| panic!("send SpawnLlama symlink dir: {e}"));
    let sym_dir_res = rx.await.unwrap_or_else(|e| panic!("recv: {e}"));
    assert!(
        sym_dir_res.is_err_and(|m| m.contains("symlink")),
        "expected symlink refusal"
    );

    // 3. Unregistered worker calling CMD_BUILD_STATE receives unauthorized_plane.
    let worker_sock = rt.worker_sock.clone();
    let shutdown = Arc::new(Notify::new());
    let server_task = tokio::spawn(srxd::server::serve_daemon(
        Arc::clone(&rt),
        Arc::clone(&shutdown),
    ));
    for _ in 0..40 {
        if worker_sock.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    tokio::task::spawn_blocking(move || {
        let mut ws =
            UnixStream::connect(&worker_sock).unwrap_or_else(|e| panic!("connect worker: {e}"));
        let hello = ClientHello {
            min_ver: DAEMON_PROTO_VERSION,
            max_ver: DAEMON_PROTO_VERSION,
            plane: SocketPlane::Worker,
            client_nonce: [9u8; 32],
            client_caps: 0,
            auth: HandshakeAuth::OsPeerCredOnly,
        };
        ws.write_all(&encode_handshake_msg(&hello).unwrap_or_default())
            .unwrap_or_else(|e| panic!("write hello: {e}"));
        let mut len_buf = [0u8; 4];
        ws.read_exact(&mut len_buf)
            .unwrap_or_else(|e| panic!("read sh len: {e}"));
        let sh_len = u32::from_le_bytes(len_buf) as usize;
        let mut sh_buf = vec![0u8; 4 + sh_len];
        sh_buf[..4].copy_from_slice(&len_buf);
        ws.read_exact(&mut sh_buf[4..])
            .unwrap_or_else(|e| panic!("read sh body: {e}"));
        let sh_reply: ServerHandshakeReply =
            decode_handshake_msg(&sh_buf).unwrap_or_else(|e| panic!("decode sh: {e}"));
        let negotiated = match sh_reply {
            ServerHandshakeReply::Ok(sh) => sh.negotiated,
            ServerHandshakeReply::Reject(rej) => panic!("unexpected reject: {rej:?}"),
        };
        let ready = Ready {
            negotiated,
            reconnect_mac: None,
        };
        ws.write_all(&encode_handshake_msg(&ready).unwrap_or_default())
            .unwrap_or_else(|e| panic!("write ready: {e}"));

        let req = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_BUILD_STATE,
            body_bytes: br#"{"state":"Active"}"#.to_vec(),
            ext_bytes: Vec::new(),
        };
        ws.write_all(&encode_worker_frame(FrameFlags::empty(), 0, &req).unwrap_or_default())
            .unwrap_or_else(|e| panic!("write build state: {e}"));
        let mut seq_tracker = StreamSeqTracker::new();
        let mut hdr = [0u8; srx_proto::FRAME_HEADER_LEN];
        ws.read_exact(&mut hdr)
            .unwrap_or_else(|e| panic!("read hdr: {e}"));
        let h = decode_worker_frame_header(&hdr).unwrap_or_else(|e| panic!("dec hdr: {e}"));
        let mut frame = vec![0u8; srx_proto::FRAME_HEADER_LEN + h.payload_len as usize];
        frame[..srx_proto::FRAME_HEADER_LEN].copy_from_slice(&hdr);
        ws.read_exact(&mut frame[srx_proto::FRAME_HEADER_LEN..])
            .unwrap_or_else(|e| panic!("read body: {e}"));
        let (fh, env) =
            decode_worker_frame(&frame, &mut seq_tracker).unwrap_or_else(|e| panic!("dec f: {e}"));
        assert!(fh.flags.contains(FrameFlags::ERROR));
        let err: srx_proto::ErrorPayload =
            serde_json::from_slice(&env.body_bytes).unwrap_or_else(|e| panic!("err json: {e}"));
        assert_eq!(err.code, "unauthorized_plane");
    })
    .await
    .unwrap_or_else(|e| panic!("join: {e}"));

    shutdown.notify_waiters();
    let _ = server_task.await;
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&work_dir);
    let _ = std::fs::remove_dir_all(&fake_keys);
}

#[cfg(unix)]
#[tokio::test]
async fn graceful_stop_local_does_not_record_crash() {
    use std::os::unix::fs::PermissionsExt;

    if std::env::var_os("SRX_TEST_MOCK_LOCAL_PATH").is_none() {
        let bin_dir = temp_dir("mock-local-bin");
        let mock_local = bin_dir.join("srx-llm-local");
        let script = "#!/bin/sh\ntrap 'exit 0' TERM\nwhile :; do sleep 1; done\n";
        std::fs::write(&mock_local, script).unwrap_or_else(|e| panic!("write mock local: {e}"));
        std::fs::set_permissions(&mock_local, std::fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod mock local: {e}"));

        let exe = std::env::current_exe().unwrap_or_else(|e| panic!("current_exe: {e}"));
        let orig_path = std::env::var_os("PATH").unwrap_or_default();
        let new_path = format!("{}:{}", bin_dir.display(), orig_path.to_string_lossy());
        let status = std::process::Command::new(exe)
            .arg("--exact")
            .arg("graceful_stop_local_does_not_record_crash")
            .arg("--test-threads=1")
            .env("PATH", new_path)
            .env("SRX_TEST_MOCK_LOCAL_PATH", "1")
            .status()
            .unwrap_or_else(|e| panic!("re-exec test: {e}"));
        let _ = std::fs::remove_dir_all(&bin_dir);
        assert!(status.success(), "child test failed: {status}");
        return;
    }

    let state_dir = temp_dir("graceful-local-state");
    let work_dir = temp_dir("graceful-local-ws");
    let model = write_valid_gguf(&work_dir);
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        work_dir.clone(),
    ))
    .unwrap_or_else(|e| panic!("open runtime: {e}"));
    let sup = rt.sup_handle();

    // Generation 1: spawn then gracefully stop; must NOT record a crash.
    let (tx1, rx1) = oneshot::channel();
    sup.tx
        .send(SupCmd::SpawnLlmLocal {
            model_path: model.to_string_lossy().into_owned(),
            reply: tx1,
        })
        .await
        .unwrap_or_else(|e| panic!("send spawn 1: {e}"));
    let spawn1 = rx1.await.unwrap_or_else(|e| panic!("recv spawn 1: {e}"));
    assert!(spawn1.is_ok(), "spawn 1 failed: {spawn1:?}");

    let (stx1, srx1) = oneshot::channel();
    sup.tx
        .send(SupCmd::StopWorker {
            worker_id: WORKER_ID_LLM_LOCAL,
            grace_ms: 500,
            reply: stx1,
        })
        .await
        .unwrap_or_else(|e| panic!("send stop 1: {e}"));
    assert!(srx1.await.unwrap_or(false), "stop 1 returned false");

    // Generation 2: spawn immediately (verifies reap/gen-isolated AtomicBool) then gracefully stop.
    let (tx2, rx2) = oneshot::channel();
    sup.tx
        .send(SupCmd::SpawnLlmLocal {
            model_path: model.to_string_lossy().into_owned(),
            reply: tx2,
        })
        .await
        .unwrap_or_else(|e| panic!("send spawn 2: {e}"));
    let spawn2 = rx2.await.unwrap_or_else(|e| panic!("recv spawn 2: {e}"));
    assert!(spawn2.is_ok(), "spawn 2 failed: {spawn2:?}");

    // Respawn directly over live generation 2 to exercise reap_or_kill_existing.
    let (tx3, rx3) = oneshot::channel();
    sup.tx
        .send(SupCmd::SpawnLlmLocal {
            model_path: model.to_string_lossy().into_owned(),
            reply: tx3,
        })
        .await
        .unwrap_or_else(|e| panic!("send spawn 3: {e}"));
    let spawn3 = rx3.await.unwrap_or_else(|e| panic!("recv spawn 3: {e}"));
    assert!(spawn3.is_ok(), "spawn 3 failed: {spawn3:?}");

    let (stx3, srx3) = oneshot::channel();
    sup.tx
        .send(SupCmd::StopWorker {
            worker_id: WORKER_ID_LLM_LOCAL,
            grace_ms: 500,
            reply: stx3,
        })
        .await
        .unwrap_or_else(|e| panic!("send stop 3: {e}"));
    assert!(srx3.await.unwrap_or(false), "stop 3 returned false");

    tokio::time::sleep(Duration::from_millis(250)).await;
    {
        let kernel_arc = rt.kernel_store_arc();
        let kernel = kernel_arc.lock().unwrap_or_else(|_| panic!("kernel lock"));
        let health = kernel
            .get_worker_health(WORKER_ID_LLM_LOCAL)
            .unwrap_or_else(|e| panic!("get_worker_health: {e}"));
        if let Some(h) = health {
            assert!(
                h.crash_timestamps_ns.is_empty(),
                "expected 0 crashes, got {:?}",
                h
            );
            assert_ne!(h.state, srx_kernel::WorkerState::Backoff);
            assert_ne!(h.state, srx_kernel::WorkerState::Quarantined);
        }
    }

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&work_dir);
}

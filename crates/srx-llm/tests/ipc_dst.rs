//! Phase 2 pipe IPC DST tests (`T-INF-12` and `T-INF-13`).

#![cfg(feature = "local-infer")]

use srx_llm::ipc::{
    WorkerPipeClient, WorkerRequest, decode_worker_request, encode_worker_request,
};
use srx_llm::{GrammarConstraint, LeaseRevoke, LlmError, ModelIntent, WorkerInferReq};
use srx_proto::{MAX_GRAMMAR_BYTES, MAX_WORKER_PROMPT_BYTES, StreamSeqTracker};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn spawn_local_worker() -> (std::process::Child, WorkerPipeClient) {
    let bin = env!("CARGO_BIN_EXE_srx-llm-local");
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn srx-llm-local: {e}"));

    let mut child_stdin = child.stdin.take().unwrap_or_else(|| panic!("missing stdin"));
    let mut child_stdout = child
        .stdout
        .take()
        .unwrap_or_else(|| panic!("missing stdout"));

    let (to_worker_async, mut to_worker_pump) = tokio::io::duplex(512 * 1024);
    let (mut from_worker_pump, from_worker_async) = tokio::io::duplex(512 * 1024);

    tokio::spawn(async move {
        use tokio::io::AsyncReadExt;
        let mut buf = vec![0u8; 64 * 1024];
        while let Ok(n) = to_worker_pump.read(&mut buf).await {
            if n == 0 {
                break;
            }
            if child_stdin.write_all(&buf[..n]).is_err() || child_stdin.flush().is_err() {
                break;
            }
        }
    });

    let (out_tx, mut out_rx) = tokio::sync::mpsc::channel::<Vec<u8>>(64);
    std::thread::spawn(move || {
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            match child_stdout.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if out_tx.blocking_send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
    });
    tokio::spawn(async move {
        use tokio::io::AsyncWriteExt;
        while let Some(chunk) = out_rx.recv().await {
            if from_worker_pump.write_all(&chunk).await.is_err() {
                break;
            }
        }
    });

    (child, WorkerPipeClient::new(from_worker_async, to_worker_async))
}

// T-INF-12: Max-size 4 MiB prompt + mid-stream Cancel completes <= 50 ms without duplicate terminal frames.
#[tokio::test]
async fn pipe_cancel_under_max_prompt() {
    let (mut child, client) = spawn_local_worker();
    assert!(
        client
            .load("nonexistent-stub.gguf".to_owned())
            .await
            .unwrap_or_else(|e| panic!("load: {e}"))
    );
    assert!(client.last_headroom().is_some());

    let prompt = "a".repeat(MAX_WORKER_PROMPT_BYTES);
    let (req_id, mut rx) = client
        .infer_stream(WorkerInferReq {
            req_id: 1,
            model_label: "local".to_owned(),
            prompt,
            max_tokens: 32,
            grammar: GrammarConstraint::None,
            intent: ModelIntent::Quick,
        })
        .await
        .unwrap_or_else(|e| panic!("infer_stream: {e}"));

    let first = tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for first chunk"))
        .unwrap_or_else(|| panic!("stream closed before first chunk"))
        .unwrap_or_else(|e| panic!("first chunk error: {e}"));
    assert!(!first.done);

    let cancel_t0 = Instant::now();
    let ok = tokio::time::timeout(Duration::from_secs(2), client.cancel(req_id))
        .await
        .unwrap_or_else(|_| panic!("cancel RPC timed out"))
        .unwrap_or_else(|e| panic!("cancel RPC failed: {e}"));
    assert!(ok);

    let mut saw_cancel = false;
    let mut terminal_count = 0usize;
    while let Some(item) = tokio::time::timeout(Duration::from_secs(2), rx.recv())
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for stream termination"))
    {
        match item {
            Ok(ch) if ch.done => {
                terminal_count += 1;
            }
            Ok(_) => {}
            Err(LlmError::StreamCancelled) => {
                saw_cancel = true;
                terminal_count += 1;
            }
            Err(e) => panic!("unexpected stream error: {e}"),
        }
    }
    let cancel_elapsed = cancel_t0.elapsed();
    assert!(saw_cancel, "expected StreamCancelled after cancel()");
    assert_eq!(terminal_count, 1, "expected exactly one terminal frame");
    assert!(
        cancel_elapsed <= Duration::from_millis(50),
        "cancel took {:?} (> 50 ms)",
        cancel_elapsed
    );

    let ack = client
        .lease_revoke(LeaseRevoke {
            grant_id: [7u8; 16],
            grace_ms: 2_000,
        })
        .await
        .unwrap_or_else(|e| panic!("lease_revoke: {e}"));
    assert!(ack.released);

    drop(client);
    let _ = child.kill();
    let _ = child.wait();
}

// T-INF-13: Prompts above 4 MiB and grammars above 4 KiB fail with PromptTooLarge pre-encode and post-decode.
#[tokio::test]
async fn prompt_too_large_above_cap() {
    let (_tx_read, rx_read) = tokio::io::duplex(1024);
    let (tx_write, _rx_write) = tokio::io::duplex(1024);
    let client = WorkerPipeClient::new(rx_read, tx_write);

    let over_prompt = WorkerInferReq {
        req_id: 2,
        model_label: "local".to_owned(),
        prompt: "p".repeat(MAX_WORKER_PROMPT_BYTES + 1),
        max_tokens: 8,
        grammar: GrammarConstraint::None,
        intent: ModelIntent::Quick,
    };
    assert!(matches!(
        client.infer_stream(over_prompt.clone()).await,
        Err(LlmError::PromptTooLarge { .. })
    ));
    assert!(matches!(
        encode_worker_request(2, 0, &WorkerRequest::Infer { req: over_prompt.clone() }),
        Err(LlmError::PromptTooLarge { .. })
    ));

    let over_grammar = WorkerInferReq {
        req_id: 3,
        model_label: "local".to_owned(),
        prompt: "hi".to_owned(),
        max_tokens: 8,
        grammar: GrammarConstraint::JsonSchema("g".repeat(MAX_GRAMMAR_BYTES + 1)),
        intent: ModelIntent::Quick,
    };
    assert!(matches!(
        client.infer_stream(over_grammar).await,
        Err(LlmError::PromptTooLarge { .. })
    ));

    // Verify receiver-side cap enforcement after decoding a raw frame bypassing encode_worker_request.
    let raw_body = serde_json::to_vec(&over_prompt).unwrap_or_else(|e| panic!("json: {e}"));
    let env = srx_proto::RpcEnvelope {
        proto_version: srx_proto::ProtoVersion::CURRENT,
        kind: srx_proto::rpc_kind::CMD_WORKER_INFER,
        body_bytes: raw_body,
        ext_bytes: Vec::new(),
    };
    let raw_frame = srx_proto::encode_worker_frame(srx_proto::FrameFlags::empty(), 0, &env)
        .unwrap_or_else(|e| panic!("encode raw frame: {e}"));
    let mut seq = StreamSeqTracker::new();
    assert!(matches!(
        decode_worker_request(&raw_frame, &mut seq),
        Err(LlmError::PromptTooLarge { .. })
    ));
}

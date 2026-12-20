use srx_agent::{AgentLoopConfig, AgentLoopRunner, BuiltinWorkspaceTools, compute_line_anchor};
use srx_llm::{CancelToken, LoopbackProxyTransport, WireProtocol};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-agent-live-{tag}-{nanos}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    dir
}

fn sse_response(text: &str) -> String {
    let payload = serde_json::json!({
        "choices": [{ "delta": { "content": text }, "finish_reason": "stop" }],
        "usage": { "prompt_tokens": 10, "completion_tokens": 5 }
    });
    let body = format!("data: {payload}\n\ndata: [DONE]\n\n");
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

#[tokio::test]
async fn live_three_turn_read_edit_and_finish_loop() {
    let ws = temp_dir("three-turn");
    std::fs::write(ws.join("hello.txt"), "old line\n").unwrap_or_else(|e| panic!("write: {e}"));
    let (_h, tag) = compute_line_anchor("old line");
    let tag_str = std::str::from_utf8(&tag).unwrap_or("000").to_owned();

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();
    let turn_counter = Arc::new(AtomicUsize::new(0));
    let counter_bg = Arc::clone(&turn_counter);

    tokio::spawn(async move {
        for _ in 0..3 {
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 8192];
                let _ = sock.read(&mut buf).await;
                let step = counter_bg.fetch_add(1, Ordering::SeqCst);
                let content = match step {
                    0 => serde_json::json!({
                        "tool_calls": [{
                            "id": "c1",
                            "name": "read_file",
                            "arguments": { "path": "hello.txt" }
                        }]
                    })
                    .to_string(),
                    1 => serde_json::json!({
                        "tool_calls": [{
                            "id": "c2",
                            "name": "edit_file",
                            "arguments": {
                                "path": "hello.txt",
                                "line": 1,
                                "anchor": tag_str,
                                "replacement": "new line"
                            }
                        }]
                    })
                    .to_string(),
                    _ => "Updated hello.txt".to_owned(),
                };
                let _ = sock.write_all(sse_response(&content).as_bytes()).await;
            }
        }
    });

    let transport = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("transport: {e}"))
        .with_protocol(WireProtocol::OpenAiChat);
    let mut runner = AgentLoopRunner::new(
        transport,
        AgentLoopConfig::for_workspace(ws.clone(), "gpt-test"),
    )
    .unwrap_or_else(|e| panic!("runner: {e}"));
    let outcome = runner
        .run_prompt("Update hello.txt", CancelToken::new(), |_| {})
        .await
        .unwrap_or_else(|e| panic!("run_prompt: {e}"));

    assert!(!outcome.halted);
    assert_eq!(outcome.turns, 3);
    assert_eq!(outcome.tool_calls_executed, 2);
    assert_eq!(outcome.checkpoint_count, 1);
    assert_eq!(outcome.final_text, "Updated hello.txt");
    let updated = std::fs::read_to_string(ws.join("hello.txt")).unwrap_or_default();
    assert_eq!(updated, "new line\n");
    let _ = std::fs::remove_dir_all(&ws);
}

#[test]
fn workspace_tools_reject_path_traversal() {
    let ws = temp_dir("traversal");
    let mut tools = BuiltinWorkspaceTools::new(&ws).unwrap_or_else(|e| panic!("tools: {e}"));
    let (ok, msg) = tools.execute(
        1,
        "read_file",
        &serde_json::json!({ "path": "../../etc/passwd" }),
    );
    assert!(!ok);
    assert!(msg.contains("escapes workspace root"));
    let _ = std::fs::remove_dir_all(&ws);
}

#[tokio::test]
async fn loop_thrash_guard_halts_after_three_identical_errors() {
    let ws = temp_dir("thrash");
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    tokio::spawn(async move {
        for _ in 0..3 {
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 8192];
                let _ = sock.read(&mut buf).await;
                let content = serde_json::json!({
                    "tool_calls": [{
                        "id": "bad",
                        "name": "read_file",
                        "arguments": { "path": "missing.txt" }
                    }]
                })
                .to_string();
                let _ = sock.write_all(sse_response(&content).as_bytes()).await;
            }
        }
    });

    let transport = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("transport: {e}"))
        .with_protocol(WireProtocol::OpenAiChat);
    let mut runner = AgentLoopRunner::new(
        transport,
        AgentLoopConfig::for_workspace(ws.clone(), "gpt-test"),
    )
    .unwrap_or_else(|e| panic!("runner: {e}"));
    let outcome = runner
        .run_prompt("Read missing.txt", CancelToken::new(), |_| {})
        .await
        .unwrap_or_else(|e| panic!("run_prompt: {e}"));

    assert!(outcome.halted);
    assert_eq!(outcome.turns, 3);
    assert_eq!(outcome.tool_calls_executed, 3);
    let _ = std::fs::remove_dir_all(&ws);
}

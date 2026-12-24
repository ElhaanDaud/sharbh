use srx_llm::{
    AccountHandle, BlobDigest, CacheRetention, CancelToken, EngineKind, GrammarConstraint,
    HyperLocalClient, LlmError, LlmRequest, LlmTransport, ModelIntent,
};
use srx_proto::{ContentDigest, IdempotencyKey, SessionId};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn sample_req(model: &str) -> LlmRequest {
    LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([2u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([3u8; 32])),
        model_id: model.to_owned(),
        intent: ModelIntent::Standard,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 128,
        messages_json: r#"[{"role":"user","content":"say hello"}]"#.to_owned(),
        declassification_receipt_b64: None,
        upstream_host: None,
        upstream_scheme: None,
        upstream_path: None,
        wire_protocol: None,
        trace_ctx: None,
    }
}

fn chunk(data: &str) -> String {
    format!("{:x}\r\n{data}\r\n", data.len())
}

#[tokio::test]
async fn openai_chunked_sse_streams_incrementally_with_usage() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    tokio::spawn(async move {
        if let Ok((mut sock, _)) = listener.accept().await {
            let mut req_buf = [0u8; 4096];
            let _ = sock.read(&mut req_buf).await;
            let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
            let _ = sock.write_all(header.as_bytes()).await;
            let e1 = "data: {\"choices\":[{\"delta\":{\"content\":\"Hello \"}}]}\n\n";
            let _ = sock.write_all(chunk(e1).as_bytes()).await;
            tokio::time::sleep(Duration::from_millis(15)).await;
            let e2 = "data: {\"choices\":[{\"delta\":{\"content\":\"Sharbh\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":4,\"prompt_tokens_details\":{\"cached_tokens\":8}}}\n\n";
            let _ = sock.write_all(chunk(e2).as_bytes()).await;
            let e3 = "data: [DONE]\n\n";
            let _ = sock.write_all(chunk(e3).as_bytes()).await;
            let _ = sock.write_all(b"0\r\n\r\n").await;
        }
    });

    let transport = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::LlamaServer,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("transport: {e}"));
    let mut rx = transport
        .stream(
            &AccountHandle("acct-oai".to_owned()),
            sample_req("local-gguf"),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream: {e}"));

    let mut seen = Vec::new();
    let mut usage = None;
    while let Some(item) = rx.recv().await {
        let c = item.unwrap_or_else(|e| panic!("chunk: {e}"));
        if !c.text_delta.is_empty() {
            seen.push(c.text_delta);
        }
        if c.usage.is_some() {
            usage = c.usage;
        }
    }
    let usage = usage.unwrap_or_else(|| panic!("expected usage on final chunk"));
    assert_eq!(seen, vec!["Hello ".to_owned(), "Sharbh".to_owned()]);
    assert_eq!(usage.input_tokens, 12);
    assert_eq!(usage.output_tokens, 4);
    assert_eq!(usage.cached_input_tokens, 8);
}

#[tokio::test]
async fn ollama_ndjson_streams_with_token_counts() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    tokio::spawn(async move {
        if let Ok((mut sock, _)) = listener.accept().await {
            let mut req_buf = [0u8; 4096];
            let _ = sock.read(&mut req_buf).await;
            let body = concat!(
                "{\"message\":{\"content\":\"Pure \"},\"done\":false}\n",
                "{\"message\":{\"content\":\"Rust\"},\"done\":false}\n",
                "{\"message\":{\"content\":\"\"},\"done\":true,\"prompt_eval_count\":20,\"eval_count\":6}\n",
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = sock.write_all(resp.as_bytes()).await;
        }
    });

    let transport = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::Ollama,
        None,
        Some("qwen2.5-coder:3b".to_owned()),
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("transport: {e}"));
    let mut rx = transport
        .stream(
            &AccountHandle("acct-ollama".to_owned()),
            sample_req("qwen2.5-coder:3b"),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream: {e}"));

    let mut full = String::new();
    let mut usage = None;
    while let Some(item) = rx.recv().await {
        let c = item.unwrap_or_else(|e| panic!("chunk: {e}"));
        full.push_str(&c.text_delta);
        if c.usage.is_some() {
            usage = c.usage;
        }
    }
    let usage = usage.unwrap_or_else(|| panic!("expected usage"));
    assert_eq!(full, "Pure Rust");
    assert_eq!(usage.input_tokens, 20);
    assert_eq!(usage.output_tokens, 6);
}

#[tokio::test]
async fn cancel_token_aborts_stalled_sse_stream_promptly() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    tokio::spawn(async move {
        if let Ok((mut sock, _)) = listener.accept().await {
            let mut req_buf = [0u8; 4096];
            let _ = sock.read(&mut req_buf).await;
            let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
            let _ = sock.write_all(header.as_bytes()).await;
            let e1 = "data: {\"choices\":[{\"delta\":{\"content\":\"First\"}}]}\n\n";
            let _ = sock.write_all(chunk(e1).as_bytes()).await;
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
    });

    let transport = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::LlamaServer,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("transport: {e}"));
    let cancel = CancelToken::new();
    let cancel_trigger = cancel.clone();
    let start = Instant::now();
    let mut rx = transport
        .stream(
            &AccountHandle("acct-cancel".to_owned()),
            sample_req("local-gguf"),
            cancel,
        )
        .await
        .unwrap_or_else(|e| panic!("stream: {e}"));

    let mut saw_cancel = false;
    while let Some(item) = rx.recv().await {
        match item {
            Ok(c) if c.text_delta == "First" => cancel_trigger.cancel(),
            Ok(_) => {}
            Err(LlmError::StreamCancelled) => {
                saw_cancel = true;
                break;
            }
            Err(e) => panic!("unexpected error: {e}"),
        }
    }
    assert!(saw_cancel);
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn non_loopback_endpoint_is_rejected() {
    assert!(matches!(
        HyperLocalClient::new(
            "http://8.8.8.8:443".to_owned(),
            EngineKind::LlamaServer,
            None,
            None,
            None,
            0,
        ),
        Err(LlmError::NonLoopbackRejected { .. })
    ));
}

#[tokio::test]
async fn llama_server_cache_prompt_false_and_timings_stream_merge() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    let server = tokio::spawn(async move {
        let mut raw_req = Vec::new();
        if let Ok((mut sock, _)) = listener.accept().await {
            let mut tmp = [0u8; 4096];
            let mut header_end = None;
            let mut content_len = 0usize;
            while let Ok(n) = sock.read(&mut tmp).await {
                if n == 0 {
                    break;
                }
                raw_req.extend_from_slice(&tmp[..n]);
                if header_end.is_none()
                    && let Some(pos) = raw_req.windows(4).position(|w| w == b"\r\n\r\n")
                {
                    let end = pos + 4;
                    header_end = Some(end);
                    let hdr_str = String::from_utf8_lossy(&raw_req[..end]);
                    for line in hdr_str.lines() {
                        if let Some((k, v)) = line.split_once(':')
                            && k.trim().eq_ignore_ascii_case("content-length")
                        {
                            content_len = v.trim().parse::<usize>().unwrap_or(0);
                        }
                    }
                }
                if let Some(end) = header_end
                    && raw_req.len() >= end + content_len
                {
                    break;
                }
            }
            let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
            let _ = sock.write_all(header.as_bytes()).await;
            let e1 = "data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}],\"usage\":{\"prompt_tokens\":100,\"completion_tokens\":5}}\n\n";
            let _ = sock.write_all(chunk(e1).as_bytes()).await;
            let e2 = "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"timings\":{\"cache_n\":80,\"prompt_n\":20,\"predicted_n\":5}}\n\n";
            let _ = sock.write_all(chunk(e2).as_bytes()).await;
            let e3 = "data: [DONE]\n\n";
            let _ = sock.write_all(chunk(e3).as_bytes()).await;
            let _ = sock.write_all(b"0\r\n\r\n").await;
        }
        String::from_utf8_lossy(&raw_req).into_owned()
    });

    let transport = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::LlamaServer,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("transport: {e}"));

    let default_body = transport
        .build_chat_body_bytes(&sample_req("local-gguf"), true)
        .unwrap_or_else(|e| panic!("default body: {e}"));
    let default_str = String::from_utf8_lossy(&default_body);
    assert!(!default_str.contains("cache_prompt"));

    let mut eph_req = sample_req("local-gguf");
    eph_req.cache_retention = CacheRetention::None;
    let mut rx = transport
        .stream(
            &AccountHandle("acct-llama".to_owned()),
            eph_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream: {e}"));

    let mut usage = None;
    while let Some(item) = rx.recv().await {
        let c = item.unwrap_or_else(|e| panic!("chunk: {e}"));
        if c.done {
            usage = c.usage;
        }
    }
    let captured_req = server.await.unwrap_or_else(|e| panic!("server join: {e}"));
    assert!(
        captured_req.contains("\"cache_prompt\":false"),
        "expected cache_prompt:false in request: {captured_req}"
    );
    let usage = usage.unwrap_or_else(|| panic!("expected merged usage on final chunk"));
    assert_eq!(usage.input_tokens, 100);
    assert_eq!(usage.cached_input_tokens, 80);
    assert_eq!(usage.output_tokens, 5);
}

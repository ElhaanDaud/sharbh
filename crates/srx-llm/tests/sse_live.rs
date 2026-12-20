use srx_llm::{
    AccountHandle, BlobDigest, CacheRetention, CancelToken, GrammarConstraint, LlmError,
    LlmRequest, LlmTransport, LoopbackProxyTransport, ModelIntent, WireProtocol,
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
        messages_json: "say hello".to_owned(),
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

    let transport = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("transport: {e}"))
        .with_protocol(WireProtocol::OpenAiChat);
    let mut seen = Vec::new();
    let (_chunks, usage) = transport
        .stream_with_callback(
            &AccountHandle("acct-oai".to_owned()),
            sample_req("gpt-test"),
            CancelToken::new(),
            |c| {
                if !c.text_delta.is_empty() {
                    seen.push(c.text_delta.clone());
                }
            },
        )
        .await
        .unwrap_or_else(|e| panic!("stream: {e}"));

    assert_eq!(seen, vec!["Hello ".to_owned(), "Sharbh".to_owned()]);
    assert_eq!(usage.input_tokens, 12);
    assert_eq!(usage.output_tokens, 4);
    assert_eq!(usage.cached_input_tokens, 8);
}

#[tokio::test]
async fn anthropic_sse_streams_with_cached_tokens() {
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
                "event: message_start\n",
                "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":20,\"cache_read_input_tokens\":15}}}\n\n",
                "event: content_block_delta\n",
                "data: {\"type\":\"content_block_delta\",\"delta\":{\"text\":\"Pure \"}}\n\n",
                "event: content_block_delta\n",
                "data: {\"type\":\"content_block_delta\",\"delta\":{\"text\":\"Rust\"}}\n\n",
                "event: message_delta\n",
                "data: {\"type\":\"message_delta\",\"usage\":{\"output_tokens\":6}}\n\n",
                "event: message_stop\n",
                "data: {\"type\":\"message_stop\"}\n\n"
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = sock.write_all(resp.as_bytes()).await;
        }
    });

    let transport = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("transport: {e}"))
        .with_protocol(WireProtocol::AnthropicMessages);
    let (chunks, usage) = transport
        .stream(
            &AccountHandle("acct-anth".to_owned()),
            sample_req("claude-test"),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream: {e}"));

    let full: String = chunks.iter().map(|c| c.text_delta.as_str()).collect();
    assert_eq!(full, "Pure Rust");
    assert_eq!(usage.input_tokens, 20);
    assert_eq!(usage.cached_input_tokens, 15);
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

    let transport = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("transport: {e}"))
        .with_protocol(WireProtocol::OpenAiChat);
    let cancel = CancelToken::new();
    let cancel_trigger = cancel.clone();
    let start = Instant::now();
    let res = transport
        .stream_with_callback(
            &AccountHandle("acct-cancel".to_owned()),
            sample_req("gpt-test"),
            cancel,
            move |c| {
                if c.text_delta == "First" {
                    cancel_trigger.cancel();
                }
            },
        )
        .await;

    assert!(matches!(res, Err(LlmError::StreamCancelled)));
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn non_loopback_endpoint_is_rejected() {
    assert!(matches!(
        LoopbackProxyTransport::new("8.8.8.8", 443),
        Err(LlmError::NonLoopbackRejected { .. })
    ));
}

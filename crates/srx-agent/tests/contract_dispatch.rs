//! Contract envelope and blanket `SrxContract` tests (`T-INF-16`).

use schemars::JsonSchema;
use serde::Deserialize;
use srx_agent::{ContractError, SrxContract, TOOL_ENVELOPE_DELIM, split_tool_envelope};

#[derive(Debug, Deserialize, JsonSchema, PartialEq, Eq)]
struct SampleToolCall {
    tool: String,
    count: u32,
}

// T-INF-16: Blanket SrxContract schema generation and delimiter split/rejection.
#[test]
fn blanket_contract_split_envelope() {
    let schema = SampleToolCall::json_schema_str();
    let parsed_schema: serde_json::Value =
        serde_json::from_str(&schema).unwrap_or_else(|e| panic!("invalid schema json: {e}"));
    assert_eq!(parsed_schema["type"], "object");
    assert!(parsed_schema["properties"]["tool"].is_object());
    assert!(parsed_schema["properties"]["count"].is_object());

    let valid =
        format!("reasoning prefix\n{TOOL_ENVELOPE_DELIM}\n{{\"tool\":\"read\",\"count\":2}}");
    let (head, tail) = split_tool_envelope(&valid).unwrap_or_else(|e| panic!("split: {e}"));
    assert!(head.contains("reasoning prefix"));
    let call: SampleToolCall =
        serde_json::from_str(tail.trim()).unwrap_or_else(|e| panic!("decode tail: {e}"));
    assert_eq!(
        call,
        SampleToolCall {
            tool: "read".to_owned(),
            count: 2,
        }
    );

    assert_eq!(
        split_tool_envelope("no delimiter here"),
        Err(ContractError::MissingDelimiter)
    );
    let dup = format!("{TOOL_ENVELOPE_DELIM}a{TOOL_ENVELOPE_DELIM}b");
    assert_eq!(
        split_tool_envelope(&dup),
        Err(ContractError::DuplicateDelimiter)
    );
}

#[cfg(unix)]
#[tokio::test]
async fn ipc_client_cancel_infer_sends_cmd_llm_cancel() {
    use srx_agent::AgentIpcClient;
    use srx_proto::rpc_kind::{CMD_LLM_CANCEL, CMD_LLM_INFER};
    use srx_proto::{
        CacheRetention, ClientHello, EgressTier, ErrorPayload, ExtTlvEntry, FRAME_HEADER_LEN,
        FrameFlags, LlmInferRequest, MAX_FRAME_BYTES, MAX_HANDSHAKE_FRAME_BYTES, ModelIntent,
        ProtoVersion, Ready, RpcEnvelope, ServerHandshakeReply, ServerHello, StreamSeqTracker,
        decode_ext_tlv, decode_handshake_msg, decode_worker_frame, decode_worker_frame_header,
        encode_ext_tlv, encode_handshake_msg, encode_worker_frame,
    };
    use std::path::PathBuf;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::UnixListener;

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_nanos() % 1_000_000_000) as u64)
        .unwrap_or(0);
    let sock_path = PathBuf::from(format!("/tmp/srx-ac-{}-{nanos}.sock", std::process::id()));
    let _ = std::fs::remove_file(&sock_path);
    let listener =
        UnixListener::bind(&sock_path).unwrap_or_else(|e| panic!("bind mock worker.sock: {e}"));

    let srv = tokio::spawn(async move {
        let (stream, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept: {e}"));
        let (mut rd, mut wr) = stream.into_split();

        let mut len_buf = [0u8; 4];
        rd.read_exact(&mut len_buf)
            .await
            .unwrap_or_else(|e| panic!("read hello len: {e}"));
        let hlen = u32::from_le_bytes(len_buf) as usize;
        assert!(hlen <= MAX_HANDSHAKE_FRAME_BYTES);
        let mut hbuf = vec![0u8; 4 + hlen];
        hbuf[..4].copy_from_slice(&len_buf);
        rd.read_exact(&mut hbuf[4..])
            .await
            .unwrap_or_else(|e| panic!("read hello body: {e}"));
        let _hello: ClientHello =
            decode_handshake_msg(&hbuf).unwrap_or_else(|e| panic!("decode hello: {e}"));

        let sh = ServerHandshakeReply::Ok(ServerHello {
            negotiated: ProtoVersion::CURRENT,
            daemon_nonce: [0x11; 32],
            requires_reconnect_mac: false,
            session_caps: 0,
        });
        let sh_bytes = encode_handshake_msg(&sh).unwrap_or_else(|e| panic!("encode sh: {e}"));
        wr.write_all(&sh_bytes)
            .await
            .unwrap_or_else(|e| panic!("write sh: {e}"));
        wr.flush().await.unwrap_or_else(|e| panic!("flush sh: {e}"));

        rd.read_exact(&mut len_buf)
            .await
            .unwrap_or_else(|e| panic!("read ready len: {e}"));
        let rlen = u32::from_le_bytes(len_buf) as usize;
        let mut rbuf = vec![0u8; 4 + rlen];
        rbuf[..4].copy_from_slice(&len_buf);
        rd.read_exact(&mut rbuf[4..])
            .await
            .unwrap_or_else(|e| panic!("read ready body: {e}"));
        let _ready: Ready =
            decode_handshake_msg(&rbuf).unwrap_or_else(|e| panic!("decode ready: {e}"));

        let mut recv_seq = StreamSeqTracker::new();
        let mut send_seq = 0u64;
        let mut infer_req_id = None;
        let mut saw_cancel = false;
        while !saw_cancel {
            let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
            rd.read_exact(&mut hdr_buf)
                .await
                .unwrap_or_else(|e| panic!("read hdr: {e}"));
            let hdr =
                decode_worker_frame_header(&hdr_buf).unwrap_or_else(|e| panic!("dec hdr: {e}"));
            let total = FRAME_HEADER_LEN + hdr.payload_len as usize;
            assert!(total <= MAX_FRAME_BYTES);
            let mut frame = vec![0u8; total];
            frame[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
            rd.read_exact(&mut frame[FRAME_HEADER_LEN..])
                .await
                .unwrap_or_else(|e| panic!("read body: {e}"));
            let (_fhdr, env) =
                decode_worker_frame(&frame, &mut recv_seq).unwrap_or_else(|e| panic!("dec: {e}"));
            let ext_req_id = decode_ext_tlv(&env.ext_bytes, &[srx_proto::EXT_TAG_REQ_ID])
                .ok()
                .and_then(|entries| {
                    entries
                        .into_iter()
                        .find(|e| e.tag == srx_proto::EXT_TAG_REQ_ID)
                })
                .and_then(|e| e.value.as_slice().try_into().ok())
                .map(u64::from_le_bytes)
                .unwrap_or(0);

            if env.kind == CMD_LLM_INFER {
                infer_req_id = Some(ext_req_id);
            } else if env.kind == CMD_LLM_CANCEL {
                let req_val: serde_json::Value =
                    serde_json::from_slice(&env.body_bytes).unwrap_or_default();
                let target = req_val["req_id"].as_u64();
                assert_eq!(target, infer_req_id);
                let err_ext = encode_ext_tlv(&[ExtTlvEntry {
                    tag: srx_proto::EXT_TAG_REQ_ID,
                    flags: 0,
                    value: target.unwrap_or(0).to_le_bytes().to_vec(),
                }])
                .unwrap_or_default();
                let err_frame = encode_worker_frame(
                    FrameFlags::RESPONSE | FrameFlags::ERROR,
                    send_seq,
                    &RpcEnvelope {
                        proto_version: ProtoVersion::CURRENT,
                        kind: CMD_LLM_INFER,
                        body_bytes: serde_json::to_vec(&ErrorPayload {
                            code: "stream_cancelled".to_owned(),
                            message: "cancelled".to_owned(),
                        })
                        .unwrap_or_default(),
                        ext_bytes: err_ext,
                    },
                )
                .unwrap_or_default();
                send_seq += 1;
                wr.write_all(&err_frame)
                    .await
                    .unwrap_or_else(|e| panic!("write err: {e}"));

                let ack_ext = encode_ext_tlv(&[ExtTlvEntry {
                    tag: srx_proto::EXT_TAG_REQ_ID,
                    flags: 0,
                    value: ext_req_id.to_le_bytes().to_vec(),
                }])
                .unwrap_or_default();
                let ack_frame = encode_worker_frame(
                    FrameFlags::RESPONSE,
                    send_seq,
                    &RpcEnvelope {
                        proto_version: ProtoVersion::CURRENT,
                        kind: CMD_LLM_CANCEL,
                        body_bytes: br#"{"cancelled":true}"#.to_vec(),
                        ext_bytes: ack_ext,
                    },
                )
                .unwrap_or_default();
                send_seq += 1;
                wr.write_all(&ack_frame)
                    .await
                    .unwrap_or_else(|e| panic!("write ack: {e}"));
                wr.flush()
                    .await
                    .unwrap_or_else(|e| panic!("flush ack: {e}"));
                saw_cancel = true;
            }
        }
    });

    let client = AgentIpcClient::connect(sock_path.clone())
        .await
        .unwrap_or_else(|e| panic!("connect: {e}"));
    let (req_id, mut rx) = client
        .infer_stream_with_id(
            LlmInferRequest {
                req_id: 0,
                session: [0x22; 16],
                intent: ModelIntent::Quick,
                model_id: "local".to_owned(),
                prompt: "hello".to_owned(),
                max_tokens: 16,
                grammar_json: None,
                cache_retention: CacheRetention::Default,
                egress_tier: EgressTier::AirgapLocal,
                upstream_host: None,
                upstream_scheme: None,
                declassification_receipt_b64: None,
                prefix_hash: None,
            },
            None,
        )
        .await
        .unwrap_or_else(|e| panic!("infer_stream_with_id: {e}"));

    let cancelled = client
        .cancel_infer(req_id)
        .await
        .unwrap_or_else(|e| panic!("cancel_infer: {e}"));
    assert!(cancelled);

    let item = tokio::time::timeout(std::time::Duration::from_secs(2), rx.recv())
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for stream cancel"))
        .unwrap_or_else(|| panic!("stream closed before error"));
    match item {
        Err(err) => assert!(
            err.to_string().contains("stream_cancelled"),
            "unexpected error: {err}"
        ),
        Ok(ch) => panic!("expected stream_cancelled error, got chunk {ch:?}"),
    }

    srv.await.unwrap_or_else(|e| panic!("srv join: {e}"));
    let _ = std::fs::remove_file(&sock_path);
}

#[cfg(unix)]
#[tokio::test]
async fn ipc_client_hardening_rejects_bad_paths_zero_nonce_and_duplicate_req_id() {
    use srx_agent::AgentIpcClient;
    use srx_proto::{
        CacheRetention, ClientHello, EgressTier, LlmInferRequest, MAX_HANDSHAKE_FRAME_BYTES,
        ModelIntent, ProtoVersion, Ready, ServerHandshakeReply, ServerHello, decode_handshake_msg,
        encode_handshake_msg,
    };
    use std::path::PathBuf;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::UnixListener;

    // 1. Path validation: empty, parent traversal, and control characters rejected pre-connect.
    assert!(AgentIpcClient::connect(PathBuf::new()).await.is_err());
    assert!(
        AgentIpcClient::connect(PathBuf::from("/tmp/../escape.sock"))
            .await
            .is_err()
    );
    assert!(
        AgentIpcClient::connect(PathBuf::from("/tmp/bad\nsock.sock"))
            .await
            .is_err()
    );

    // 2. Zero daemon_nonce rejected during handshake.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_nanos() % 1_000_000_000) as u64)
        .unwrap_or(0);
    let zero_sock = PathBuf::from(format!("/tmp/srx-az-{}-{nanos}.sock", std::process::id()));
    let _ = std::fs::remove_file(&zero_sock);
    let zero_listener =
        UnixListener::bind(&zero_sock).unwrap_or_else(|e| panic!("bind zero mock: {e}"));
    let zero_srv = tokio::spawn(async move {
        let (stream, _) = zero_listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept: {e}"));
        let (mut rd, mut wr) = stream.into_split();
        let mut len_buf = [0u8; 4];
        rd.read_exact(&mut len_buf)
            .await
            .unwrap_or_else(|e| panic!("read len: {e}"));
        let hlen = u32::from_le_bytes(len_buf) as usize;
        assert!(hlen <= MAX_HANDSHAKE_FRAME_BYTES);
        let mut hbuf = vec![0u8; 4 + hlen];
        hbuf[..4].copy_from_slice(&len_buf);
        rd.read_exact(&mut hbuf[4..])
            .await
            .unwrap_or_else(|e| panic!("read hello: {e}"));
        let _hello: ClientHello =
            decode_handshake_msg(&hbuf).unwrap_or_else(|e| panic!("decode hello: {e}"));
        let sh = ServerHandshakeReply::Ok(ServerHello {
            negotiated: ProtoVersion::CURRENT,
            daemon_nonce: [0u8; 32],
            requires_reconnect_mac: false,
            session_caps: 0,
        });
        let sh_bytes = encode_handshake_msg(&sh).unwrap_or_default();
        let _ = wr.write_all(&sh_bytes).await;
        let _ = wr.flush().await;
    });
    let zero_err = AgentIpcClient::connect(zero_sock.clone()).await;
    assert!(zero_err.is_err(), "expected zero daemon_nonce rejection");
    zero_srv.await.unwrap_or_else(|e| panic!("zero srv: {e}"));
    let _ = std::fs::remove_file(&zero_sock);

    // 3. Duplicate active req_id rejected and next_req_id advances past caller-supplied req_id.
    let dup_sock = PathBuf::from(format!("/tmp/srx-ad-{}-{nanos}.sock", std::process::id()));
    let _ = std::fs::remove_file(&dup_sock);
    let dup_listener =
        UnixListener::bind(&dup_sock).unwrap_or_else(|e| panic!("bind dup mock: {e}"));
    let dup_srv = tokio::spawn(async move {
        let (stream, _) = dup_listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept: {e}"));
        let (mut rd, mut wr) = stream.into_split();
        let mut len_buf = [0u8; 4];
        rd.read_exact(&mut len_buf)
            .await
            .unwrap_or_else(|e| panic!("read len: {e}"));
        let hlen = u32::from_le_bytes(len_buf) as usize;
        let mut hbuf = vec![0u8; 4 + hlen];
        hbuf[..4].copy_from_slice(&len_buf);
        rd.read_exact(&mut hbuf[4..])
            .await
            .unwrap_or_else(|e| panic!("read hello: {e}"));
        let _hello: ClientHello = decode_handshake_msg(&hbuf).unwrap_or_else(|e| panic!("{e}"));
        let sh = ServerHandshakeReply::Ok(ServerHello {
            negotiated: ProtoVersion::CURRENT,
            daemon_nonce: [0x44; 32],
            requires_reconnect_mac: false,
            session_caps: 0,
        });
        let sh_bytes = encode_handshake_msg(&sh).unwrap_or_default();
        let _ = wr.write_all(&sh_bytes).await;
        let _ = wr.flush().await;

        rd.read_exact(&mut len_buf)
            .await
            .unwrap_or_else(|e| panic!("read ready len: {e}"));
        let rlen = u32::from_le_bytes(len_buf) as usize;
        let mut rbuf = vec![0u8; 4 + rlen];
        rbuf[..4].copy_from_slice(&len_buf);
        rd.read_exact(&mut rbuf[4..])
            .await
            .unwrap_or_else(|e| panic!("read ready: {e}"));
        let _ready: Ready = decode_handshake_msg(&rbuf).unwrap_or_else(|e| panic!("{e}"));
        // Keep connection open briefly while client runs checks.
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    });

    let client = AgentIpcClient::connect(dup_sock.clone())
        .await
        .unwrap_or_else(|e| panic!("connect dup: {e}"));
    let mk_req = |rid: u64| LlmInferRequest {
        req_id: rid,
        session: [0x22; 16],
        intent: ModelIntent::Quick,
        model_id: "local".to_owned(),
        prompt: "hi".to_owned(),
        max_tokens: 4,
        grammar_json: None,
        cache_retention: CacheRetention::Default,
        egress_tier: EgressTier::AirgapLocal,
        upstream_host: None,
        upstream_scheme: None,
        declassification_receipt_b64: None,
        prefix_hash: None,
    };
    let (rid1, _rx1) = client
        .infer_stream_with_id(mk_req(50), None)
        .await
        .unwrap_or_else(|e| panic!("first infer: {e}"));
    assert_eq!(rid1, 50);
    assert!(
        client.infer_stream_with_id(mk_req(50), None).await.is_err(),
        "duplicate active req_id must fail"
    );
    let (rid2, _rx2) = client
        .infer_stream_with_id(mk_req(0), None)
        .await
        .unwrap_or_else(|e| panic!("auto req_id infer: {e}"));
    assert!(rid2 > 50, "expected auto req_id > 50, got {rid2}");

    drop(client);
    dup_srv.await.unwrap_or_else(|e| panic!("dup srv: {e}"));
    let _ = std::fs::remove_file(&dup_sock);
}

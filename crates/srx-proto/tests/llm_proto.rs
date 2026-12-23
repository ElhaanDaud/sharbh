#![forbid(unsafe_code)]

use srx_proto::*;

#[test]
fn handshake_round_trip_and_bounds() {
    let reply = ServerHandshakeReply::Ok(ServerHello {
        negotiated: ProtoVersion { major: 1, minor: 0 },
        daemon_nonce: [7u8; 32],
        requires_reconnect_mac: false,
        session_caps: 1,
    });
    let encoded = encode_handshake_msg(&reply).unwrap_or_else(|e| panic!("encode: {e}"));
    let decoded: ServerHandshakeReply =
        decode_handshake_msg(&encoded).unwrap_or_else(|e| panic!("decode: {e}"));
    assert_eq!(decoded, reply);

    let mut with_trailing = encoded.clone();
    let new_len = (with_trailing.len() - 4 + 1) as u32;
    with_trailing[..4].copy_from_slice(&new_len.to_le_bytes());
    with_trailing.push(0xAA);
    assert!(matches!(
        decode_handshake_msg::<ServerHandshakeReply>(&with_trailing),
        Err(ProtoError::Codec(_))
    ));

    let too_short = &encoded[..3];
    assert!(matches!(
        decode_handshake_msg::<ServerHandshakeReply>(too_short),
        Err(ProtoError::TruncatedFrame {
            needed: 4,
            available: 3
        })
    ));

    let oversized_len = ((MAX_HANDSHAKE_FRAME_BYTES as u32) + 1).to_le_bytes();
    assert!(matches!(
        decode_handshake_msg::<ServerHandshakeReply>(&oversized_len),
        Err(ProtoError::FrameTooLarge { .. })
    ));
}

#[test]
fn worker_large_inline_flag_guards() {
    let env = RpcEnvelope {
        proto_version: ProtoVersion { major: 1, minor: 0 },
        kind: rpc_kind::CMD_LLM_INFER,
        body_bytes: vec![0x5Au8; INLINE_PAYLOAD_CAP + 128],
        ext_bytes: Vec::new(),
    };
    let encoded = encode_worker_frame(FrameFlags::empty(), 0, &env)
        .unwrap_or_else(|e| panic!("worker encode: {e}"));
    let mut seq = StreamSeqTracker::new();
    let (hdr, decoded) =
        decode_worker_frame(&encoded, &mut seq).unwrap_or_else(|e| panic!("worker decode: {e}"));
    assert!(hdr.flags.contains(FrameFlags::WORKER_LARGE_INLINE));
    assert_eq!(decoded, env);

    // Client and Admin frames reject payloads above INLINE_PAYLOAD_CAP and WORKER_LARGE_INLINE.
    assert!(matches!(
        encode_frame(
            SocketPlane::Client,
            FrameFlags::WORKER_LARGE_INLINE,
            0,
            &env,
            false
        ),
        Err(ProtoError::PlaneMismatch {
            expected: SocketPlane::Worker,
            actual: SocketPlane::Client
        })
    ));
    assert!(matches!(
        encode_frame(SocketPlane::Admin, FrameFlags::empty(), 0, &env, false),
        Err(ProtoError::InlineCapExceeded { .. })
    ));
    assert!(matches!(
        encode_frame(
            SocketPlane::Worker,
            FrameFlags::WORKER_LARGE_INLINE,
            0,
            &env,
            true
        ),
        Err(ProtoError::ReservedFlagsSet(_))
    ));
    // Non-Worker header below 64 KiB must fail decode_worker_frame.
    let small_env = RpcEnvelope {
        proto_version: ProtoVersion { major: 1, minor: 0 },
        kind: rpc_kind::CMD_LLM_STATUS,
        body_bytes: vec![1, 2, 3],
        ext_bytes: Vec::new(),
    };
    let client_frame = encode_frame(
        SocketPlane::Client,
        FrameFlags::empty(),
        0,
        &small_env,
        false,
    )
    .unwrap_or_else(|e| panic!("client encode: {e}"));
    let mut seq2 = StreamSeqTracker::new();
    assert!(matches!(
        decode_worker_frame(&client_frame, &mut seq2),
        Err(ProtoError::PlaneMismatch {
            expected: SocketPlane::Worker,
            actual: SocketPlane::Client
        })
    ));
}

#[test]
fn llm_dtos_round_trip_and_redact_debug() {
    let handle = AccountHandle("secret-account-label".into());
    assert!(!format!("{handle:?}").contains("secret-account-label"));

    let digest = BlobDigest(ContentDigest([0xAB; 32]));
    assert!(format!("{digest:?}").contains("REDACTED"));

    let spawn = SpawnLlamaResp {
        endpoint_url: Some("http://127.0.0.1:8080".into()),
        uds_path: None,
        api_key: Some("ephemeral-key-123".into()),
    };
    assert!(!format!("{spawn:?}").contains("ephemeral-key-123"));

    assert_eq!(
        serde_json::to_string(&LlmEngineMode::LocalInfer)
            .ok()
            .as_deref(),
        Some("\"local_infer\"")
    );
    assert_eq!(
        serde_json::to_string(&StandardProfile::LocalOnly)
            .ok()
            .as_deref(),
        Some("\"local_only\"")
    );
    assert_eq!(
        serde_json::to_string(&PressureLevel::Critical)
            .ok()
            .as_deref(),
        Some("2")
    );
    assert_eq!(
        serde_json::to_string(&LeaseState::Revoking).ok().as_deref(),
        Some("1")
    );
    assert_eq!(
        serde_json::to_string(&ModelIntent::EditPredict)
            .ok()
            .as_deref(),
        Some("5")
    );
    assert_ne!(WORKER_ID_LLM_LOCAL_BYTES, WORKER_ID_LLAMA_SERVER_BYTES);
    assert_ne!(WORKER_ID_LLAMA_SERVER_BYTES, WORKER_ID_LLM_SERVE_BYTES);
}

#[test]
fn llm_kv_quant_serde_and_as_str() {
    assert_eq!(LlmKvQuant::default(), LlmKvQuant::F16);
    for (variant, expected_str, expected_json) in [
        (LlmKvQuant::F16, "f16", "\"f16\""),
        (LlmKvQuant::Q8_0, "q8_0", "\"q8_0\""),
        (LlmKvQuant::Q4_0, "q4_0", "\"q4_0\""),
    ] {
        assert_eq!(variant.as_str(), expected_str);
        let serialized = serde_json::to_string(&variant).ok();
        assert_eq!(serialized.as_deref(), Some(expected_json));
        let parsed: Option<LlmKvQuant> = serde_json::from_str(expected_json).ok();
        assert_eq!(parsed, Some(variant));
    }
}

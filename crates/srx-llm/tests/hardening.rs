#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Security hardening regression tests for `srx-llm` CAS, calibration, IPC, and loopback HTTP/UDS guards.

use srx_llm::fit::CalibrationStore;
use srx_llm::{
    EngineKind, HyperLocalClient, MAX_WORKER_MODEL_PATH_BYTES, WorkerEvent, WorkerRequest,
    decode_worker_event, decode_worker_request, encode_worker_event, encode_worker_request,
    import_model, parse_gguf_header, verify_model,
};
use srx_proto::rpc_kind::{CMD_WORKER_INFER, CMD_WORKER_LOAD};
use srx_proto::{FrameFlags, ProtoVersion, RpcEnvelope, StreamSeqTracker, encode_worker_frame};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-llm-harden-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn calibration_store_rejects_unknown_fields_bidi_and_traversal() {
    let unknown_json = r#"{"schema_version":1,"records":[],"unexpected":true}"#;
    assert!(serde_json::from_str::<CalibrationStore>(unknown_json).is_err());

    let store = CalibrationStore::empty();
    let traversal = PathBuf::from("/tmp/srx-llm/../evil-cal.json");
    assert!(CalibrationStore::load(&traversal).is_err());
    assert!(store.save(&traversal).is_err());

    let bidi = PathBuf::from("/tmp/srx-llm-\u{202E}cal.json");
    assert!(CalibrationStore::load(&bidi).is_err());
    assert!(store.save(&bidi).is_err());
}

#[test]
fn hyper_local_client_rejects_bad_uds_and_model_chars() {
    // Non-loopback endpoint rejected.
    assert!(
        HyperLocalClient::new(
            "http://example.com:8080".to_owned(),
            EngineKind::LlamaServer,
            None,
            None,
            None,
            0,
        )
        .is_err()
    );

    // Parent traversal in uds_path rejected.
    assert!(
        HyperLocalClient::new(
            "http://localhost".to_owned(),
            EngineKind::Proxy,
            Some(PathBuf::from("/tmp/../bad.sock")),
            None,
            None,
            0,
        )
        .is_err()
    );

    // BiDi override in uds_path rejected.
    assert!(
        HyperLocalClient::new(
            "http://localhost".to_owned(),
            EngineKind::Proxy,
            Some(PathBuf::from("/tmp/\u{202E}bad.sock")),
            None,
            None,
            0,
        )
        .is_err()
    );

    // Control and BiDi characters in active_model rejected.
    assert!(
        HyperLocalClient::new(
            "http://127.0.0.1:8080".to_owned(),
            EngineKind::LlamaServer,
            None,
            Some("model\nInjected".to_owned()),
            None,
            0,
        )
        .is_err()
    );
    assert!(
        HyperLocalClient::new(
            "http://127.0.0.1:8080".to_owned(),
            EngineKind::LlamaServer,
            None,
            Some("model\u{202E}spoof".to_owned()),
            None,
            0,
        )
        .is_err()
    );
}

#[cfg(unix)]
#[test]
fn cas_calibration_and_uds_reject_symlinks() {
    use srx_llm::cas::WeightCasStore;
    use srx_llm::{
        AccountHandle, BlobDigest, CacheRetention, CancelToken, GrammarConstraint, LlmRequest,
        LlmTransport, ModelIntent,
    };
    use srx_proto::{ContentDigest, IdempotencyKey, SessionId};
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::net::UnixListener;

    static DIR_SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let base = std::env::temp_dir().join(format!(
        "srx-llm-harden-{}-{nanos}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&base).unwrap_or_else(|e| panic!("mkdir base: {e}"));

    // 1. WeightCasStore / verify_model rejects symlinked <weights>/<sha256> dir.
    let weights_dir = base.join("weights");
    let src_model = base.join("tiny.gguf");
    let mut gguf = Vec::from(*b"GGUF");
    gguf.extend_from_slice(&3u32.to_le_bytes());
    gguf.extend_from_slice(&0u64.to_le_bytes());
    gguf.extend_from_slice(&0u64.to_le_bytes());
    fs::write(&src_model, &gguf).unwrap_or_else(|e| panic!("write gguf: {e}"));

    let cas = WeightCasStore::new(weights_dir.clone(), 1);
    let imported = cas
        .import(&src_model)
        .unwrap_or_else(|e| panic!("import gguf: {e}"));
    let real_entry = weights_dir.join(&imported.sha256);
    let moved_entry = base.join("moved-entry");
    fs::rename(&real_entry, &moved_entry).unwrap_or_else(|e| panic!("rename entry: {e}"));
    symlink(&moved_entry, &real_entry).unwrap_or_else(|e| panic!("symlink entry: {e}"));
    assert!(verify_model(&real_entry.join("model.gguf")).is_err());

    // 2. CalibrationStore::save rejects dangling symlink parent dir and symlink target file.
    let store = CalibrationStore::empty();
    let dangling_parent = base.join("dangling-parent");
    symlink(base.join("missing-dir"), &dangling_parent)
        .unwrap_or_else(|e| panic!("symlink dangling parent: {e}"));
    assert!(store.save(&dangling_parent.join("cal.json")).is_err());

    let target_file = base.join("target-cal.json");
    fs::write(&target_file, b"{}").unwrap_or_else(|e| panic!("write target cal: {e}"));
    let sym_cal = base.join("sym-cal.json");
    symlink(&target_file, &sym_cal).unwrap_or_else(|e| panic!("symlink cal: {e}"));
    assert!(store.save(&sym_cal).is_err());

    // 3. HyperLocalClient rejects symlinked UDS socket path before connecting.
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("build tokio rt: {e}"));
    rt.block_on(async {
        let real_sock = base.join("real.sock");
        let link_sock = base.join("link.sock");
        let _listener =
            UnixListener::bind(&real_sock).unwrap_or_else(|e| panic!("bind real.sock: {e}"));
        symlink(&real_sock, &link_sock).unwrap_or_else(|e| panic!("symlink sock: {e}"));

        let client = HyperLocalClient::new(
            "http://localhost".to_owned(),
            EngineKind::Proxy,
            Some(link_sock),
            Some("test-model".to_owned()),
            None,
            0,
        )
        .unwrap_or_else(|e| panic!("new client: {e}"));
        let req = LlmRequest {
            session: SessionId([1u8; 16]),
            idempotency_key: IdempotencyKey([2u8; 16]),
            prefix_hash: BlobDigest(ContentDigest([3u8; 32])),
            model_id: "test-model".to_owned(),
            intent: ModelIntent::LocalPrivate,
            cache_retention: CacheRetention::None,
            grammar: GrammarConstraint::None,
            max_output_tokens: 16,
            messages_json: r#"[{"role":"user","content":"hi"}]"#.to_owned(),
            declassification_receipt_b64: None,
            upstream_host: None,
            upstream_scheme: None,
            upstream_path: None,
            wire_protocol: None,
            trace_ctx: None,
        };
        let account = AccountHandle("test-acct".to_owned());
        let cancel = CancelToken::new();
        assert!(client.stream(&account, req, cancel).await.is_err());
    });

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn parse_gguf_header_rejects_empty_bidi_and_symlink() {
    assert!(parse_gguf_header(Path::new("")).is_err());
    assert!(parse_gguf_header(Path::new("/tmp/model\u{202E}.gguf")).is_err());

    #[cfg(unix)]
    {
        let dir = temp_dir("gguf-sym");
        let target = dir.join("real.gguf");
        std::fs::write(&target, b"GGUF\x03\x00\x00\x00").unwrap_or_else(|e| panic!("write: {e}"));
        let link = dir.join("link.gguf");
        std::os::unix::fs::symlink(&target, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(parse_gguf_header(&link).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn hyper_local_client_rejects_invalid_uds_and_bidi_fields() {
    // Relative UDS path.
    assert!(
        HyperLocalClient::new(
            "http://localhost".to_owned(),
            EngineKind::Ollama,
            Some(PathBuf::from("relative/engine.sock")),
            None,
            None,
            0,
        )
        .is_err()
    );
    // Parent traversal in UDS path.
    assert!(
        HyperLocalClient::new(
            "http://localhost".to_owned(),
            EngineKind::Ollama,
            Some(PathBuf::from("/tmp/../run/engine.sock")),
            None,
            None,
            0,
        )
        .is_err()
    );
    // BiDi override in UDS path.
    assert!(
        HyperLocalClient::new(
            "http://localhost".to_owned(),
            EngineKind::Ollama,
            Some(PathBuf::from("/tmp/eng\u{202E}ine.sock")),
            None,
            None,
            0,
        )
        .is_err()
    );
    // BiDi override in api_key.
    assert!(
        HyperLocalClient::new(
            "http://127.0.0.1:11434".to_owned(),
            EngineKind::Ollama,
            None,
            None,
            Some("sk-\u{2066}secret".to_owned()),
            0,
        )
        .is_err()
    );
    // BiDi override in base_url.
    assert!(
        HyperLocalClient::new(
            "http://127.0.0.1:11434\u{200F}".to_owned(),
            EngineKind::Ollama,
            None,
            None,
            None,
            0,
        )
        .is_err()
    );
}

#[test]
fn worker_load_validates_model_path_on_encode_and_decode() {
    let clean = "/models/sha256/model.gguf".to_owned();
    let frame = encode_worker_request(
        1,
        0,
        &WorkerRequest::Load {
            model_path: clean.clone(),
        },
    )
    .unwrap_or_else(|e| panic!("encode clean load failed: {e}"));
    let mut seq = StreamSeqTracker::new();
    let (_, req) =
        decode_worker_request(&frame, &mut seq).unwrap_or_else(|e| panic!("decode failed: {e}"));
    assert_eq!(req, WorkerRequest::Load { model_path: clean });

    let oversized = format!("/models/{}.gguf", "a".repeat(MAX_WORKER_MODEL_PATH_BYTES));
    for bad in [
        "",
        "/models/../escape.gguf",
        "/models/bad\nname.gguf",
        "/models/bad\u{202E}name.gguf",
        "/models/bad\0name.gguf",
        oversized.as_str(),
    ] {
        assert!(
            encode_worker_request(
                2,
                1,
                &WorkerRequest::Load {
                    model_path: bad.to_owned(),
                },
            )
            .is_err(),
            "encode must reject: {bad:?}"
        );

        let body = serde_json::json!({ "model_path": bad }).to_string();
        let env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_WORKER_LOAD,
            body_bytes: body.into_bytes(),
            ext_bytes: Vec::new(),
        };
        let raw_frame = encode_worker_frame(FrameFlags::empty(), 0, &env)
            .unwrap_or_else(|e| panic!("raw frame encode failed: {e}"));
        let mut rx_seq = StreamSeqTracker::new();
        assert!(
            decode_worker_request(&raw_frame, &mut rx_seq).is_err(),
            "decode must reject: {bad:?}"
        );
    }
}

#[test]
fn worker_event_sanitizes_and_caps_error_fields() {
    let raw_code = format!("err\u{202E}\n{}", "c".repeat(300));
    let raw_msg = format!("bad\u{0085}\t{}", "m".repeat(5_000));
    let frame = encode_worker_event(
        CMD_WORKER_INFER,
        Some(7),
        0,
        &WorkerEvent::Error {
            code: raw_code,
            message: raw_msg,
        },
    )
    .unwrap_or_else(|e| panic!("encode error event failed: {e}"));

    let mut seq = StreamSeqTracker::new();
    let (_, req_id, event) =
        decode_worker_event(&frame, &mut seq).unwrap_or_else(|e| panic!("decode failed: {e}"));
    assert_eq!(req_id, Some(7));
    match event {
        WorkerEvent::Error { code, message } => {
            assert_eq!(code.len(), 128);
            assert!(code.starts_with("err"));
            assert!(!code.contains('\u{202E}'));
            assert!(!code.contains('\n'));
            assert_eq!(message.len(), 4_096);
            assert!(message.starts_with("bad"));
            assert!(!message.contains('\u{0085}'));
            assert!(!message.contains('\t'));
        }
        other => panic!("expected Error event, got {other:?}"),
    }
}

#[test]
fn cas_rejects_empty_and_bidi_paths() {
    assert!(import_model(Path::new(""), Path::new("/tmp"), 1).is_err());
    assert!(import_model(Path::new("/tmp/m\u{202E}.gguf"), Path::new("/tmp"), 1).is_err());
    assert!(import_model(Path::new("/tmp/m.gguf"), Path::new(""), 1).is_err());
    assert!(import_model(Path::new("/tmp/m.gguf"), Path::new("/tmp/w\u{2066}"), 1).is_err());
    assert!(verify_model(Path::new("")).is_err());
    assert!(verify_model(Path::new("/tmp/m\u{202E}.gguf")).is_err());
}

#[test]
fn chunked_and_sse_parser_bounds() {
    use srx_llm::sse::{ChunkedDecoder, MAX_SSE_DATA_LINES, SseParser};

    // Fail fast on declared chunk header > max_total_bytes before payload arrives.
    let mut dec = ChunkedDecoder::new(1024);
    let mut out = Vec::new();
    assert!(dec.feed(b"100000\r\n", &mut out).is_err());

    // Cumulative overflow across sequential chunks rejected on the second chunk header.
    let mut dec2 = ChunkedDecoder::new(10);
    let mut out2 = Vec::new();
    assert!(dec2.feed(b"6\r\nabcdef\r\n", &mut out2).is_ok());
    assert!(dec2.feed(b"5\r\n", &mut out2).is_err());

    // Repeated empty `data:\n` lines cannot bypass MAX_SSE_DATA_LINES.
    let mut parser = SseParser::new();
    let mut stream = Vec::with_capacity((MAX_SSE_DATA_LINES + 2) * 6);
    for _ in 0..=MAX_SSE_DATA_LINES {
        stream.extend_from_slice(b"data:\n");
    }
    assert!(parser.feed(&stream).is_err());
}

#[test]
fn calibration_store_load_rejects_bad_schema_overflow_and_corrupt_records() {
    let dir = temp_dir("cal-load");
    let path = dir.join("llm-calibration.json");

    for bad_schema in [0u32, 99u32] {
        let json = serde_json::json!({
            "schema_version": bad_schema,
            "records": [],
        })
        .to_string();
        std::fs::write(&path, json).unwrap_or_else(|e| panic!("write schema: {e}"));
        assert!(CalibrationStore::load(&path).is_err());
    }

    // More than MAX_CALIBRATION_RECORDS (64) entries rejected on load.
    let many: Vec<_> = (0..65u64)
        .map(|i| {
            serde_json::json!({
                "model_key": format!("file:m{i}.gguf:10"),
                "device": "cpu",
                "ctx_tokens": 2048,
                "observed_peak_rss_mib": 100,
                "updated_unix_s": i,
            })
        })
        .collect();
    let many_json = serde_json::json!({
        "schema_version": 2,
        "records": many,
    })
    .to_string();
    std::fs::write(&path, many_json).unwrap_or_else(|e| panic!("write many: {e}"));
    assert!(CalibrationStore::load(&path).is_err());

    let bad_records = [
        serde_json::json!({
            "model_key": "m",
            "device": "cpu",
            "ctx_tokens": 2048,
            "observed_peak_rss_mib": 100,
            "observed_ttft_ms": -1.0,
            "updated_unix_s": 1,
        }),
        serde_json::json!({
            "model_key": "m",
            "device": "cpu",
            "ctx_tokens": 2048,
            "observed_peak_rss_mib": 100,
            "observed_decode_tok_per_s": 0.0,
            "updated_unix_s": 1,
        }),
        serde_json::json!({
            "model_key": "bad\u{202E}model",
            "device": "cpu",
            "ctx_tokens": 2048,
            "observed_peak_rss_mib": 100,
            "updated_unix_s": 1,
        }),
        serde_json::json!({
            "model_key": "m",
            "device": "cpu",
            "ctx_tokens": 2048,
            "observed_peak_rss_mib": 100,
            "kv_quant": "F16\n",
            "updated_unix_s": 1,
        }),
        serde_json::json!({
            "model_key": "m",
            "device": "cpu",
            "ctx_tokens": 2048,
            "observed_peak_rss_mib": 100,
            "engine_profile": "nat\u{2066}ive",
            "updated_unix_s": 1,
        }),
    ];
    for rec in bad_records {
        let json = serde_json::json!({
            "schema_version": 2,
            "records": [rec],
        })
        .to_string();
        std::fs::write(&path, json).unwrap_or_else(|e| panic!("write bad rec: {e}"));
        assert!(CalibrationStore::load(&path).is_err());
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(feature = "local-infer")]
#[test]
fn gqa_arch_spec_and_kv_slot_hardening() {
    use candle_core::quantized::gguf_file;
    use candle_core::{DType, Device, Tensor};
    use srx_llm::gqa::{
        ArchSpec, MAX_GQA_EMBEDDING_LENGTH, MAX_GQA_HEAD_DIM, MAX_GQA_HEADS, MAX_GQA_LAYERS,
    };
    use srx_llm::kv::{KvSlot, MAX_KV_LAYERS};
    use std::io::Cursor;

    enum MetaVal {
        U32(u32),
        F32(f32),
    }

    fn read_meta_gguf(entries: &[(&str, MetaVal)]) -> gguf_file::Content {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"GGUF");
        buf.extend_from_slice(&3u32.to_le_bytes());
        buf.extend_from_slice(&0u64.to_le_bytes()); // tensor_count
        buf.extend_from_slice(&(entries.len() as u64).to_le_bytes());
        for (k, v) in entries {
            buf.extend_from_slice(&(k.len() as u64).to_le_bytes());
            buf.extend_from_slice(k.as_bytes());
            match v {
                MetaVal::U32(n) => {
                    buf.extend_from_slice(&4u32.to_le_bytes()); // GGUF_TYPE_UINT32
                    buf.extend_from_slice(&n.to_le_bytes());
                }
                MetaVal::F32(f) => {
                    buf.extend_from_slice(&6u32.to_le_bytes()); // GGUF_TYPE_FLOAT32
                    buf.extend_from_slice(&f.to_le_bytes());
                }
            }
        }
        gguf_file::Content::read(&mut Cursor::new(&buf))
            .unwrap_or_else(|e| panic!("read synthetic gguf meta: {e}"))
    }

    let make_ct =
        |blocks: u32, emb: u32, heads: u32, kv_heads: u32, key_len: u32, eps: f32, rope: f32| {
            read_meta_gguf(&[
                ("llama.block_count", MetaVal::U32(blocks)),
                ("llama.embedding_length", MetaVal::U32(emb)),
                ("llama.attention.head_count", MetaVal::U32(heads)),
                ("llama.attention.head_count_kv", MetaVal::U32(kv_heads)),
                ("llama.attention.key_length", MetaVal::U32(key_len)),
                ("llama.attention.layer_norm_rms_epsilon", MetaVal::F32(eps)),
                ("llama.rope.freq_base", MetaVal::F32(rope)),
            ])
        };

    // Valid baseline succeeds.
    let ok_ct = make_ct(1, 64, 4, 2, 16, 1e-5, 10_000.0);
    assert!(ArchSpec::from_gguf("llama", &ok_ct).is_ok());

    let bad_specs = [
        make_ct(0, 64, 4, 2, 16, 1e-5, 10_000.0),
        make_ct((MAX_GQA_LAYERS + 1) as u32, 64, 4, 2, 16, 1e-5, 10_000.0),
        make_ct(1, 0, 4, 2, 16, 1e-5, 10_000.0),
        make_ct(
            1,
            (MAX_GQA_EMBEDDING_LENGTH + 1) as u32,
            4,
            2,
            16,
            1e-5,
            10_000.0,
        ),
        make_ct(1, 64, (MAX_GQA_HEADS + 1) as u32, 1, 16, 1e-5, 10_000.0),
        make_ct(1, 64, 4, 2, (MAX_GQA_HEAD_DIM + 2) as u32, 1e-5, 10_000.0),
        make_ct(1, 64, 4, 2, 16, f32::NAN, 10_000.0),
        make_ct(1, 64, 4, 2, 16, -1e-5, 10_000.0),
        make_ct(1, 64, 4, 2, 16, 1e-5, 0.0),
        make_ct(1, 64, 4, 2, 16, 1e-5, f32::INFINITY),
    ];
    for ct in bad_specs {
        assert!(ArchSpec::from_gguf("llama", &ct).is_err());
    }

    // KvSlot::ensure_capacity rejects invalid geometries.
    let dev = Device::Cpu;
    assert!(
        KvSlot::new(0, 2, 4, 16, DType::F32, dev.clone())
            .ensure_capacity(1)
            .is_err()
    );
    assert!(
        KvSlot::new(MAX_KV_LAYERS + 1, 2, 4, 16, DType::F32, dev.clone())
            .ensure_capacity(1)
            .is_err()
    );
    assert!(
        KvSlot::new(1, 0, 4, 16, DType::F32, dev.clone())
            .ensure_capacity(1)
            .is_err()
    );
    assert!(
        KvSlot::new(1, 2, 0, 16, DType::F32, dev.clone())
            .ensure_capacity(1)
            .is_err()
    );

    // KvSlot::append_layer validates dtype, head_dim/n_kv_head, and non-zero seq_len.
    let mut slot = KvSlot::new(1, 2, 4, 4, DType::F32, dev.clone());
    assert!(slot.ensure_capacity(4).is_ok());
    let f16_k = Tensor::zeros((1, 2, 1, 4), DType::F16, &dev).unwrap_or_else(|e| panic!("k: {e}"));
    let f16_v = Tensor::zeros((1, 2, 1, 4), DType::F16, &dev).unwrap_or_else(|e| panic!("v: {e}"));
    assert!(slot.append_layer(0, &f16_k, &f16_v, 0).is_err());

    let bad_h = Tensor::zeros((1, 3, 1, 4), DType::F32, &dev).unwrap_or_else(|e| panic!("h: {e}"));
    let ok_t = Tensor::zeros((1, 2, 1, 4), DType::F32, &dev).unwrap_or_else(|e| panic!("ok: {e}"));
    assert!(slot.append_layer(0, &bad_h, &ok_t, 0).is_err());

    let bad_d = Tensor::zeros((1, 2, 1, 8), DType::F32, &dev).unwrap_or_else(|e| panic!("d: {e}"));
    assert!(slot.append_layer(0, &bad_d, &ok_t, 0).is_err());

    let empty_t =
        Tensor::zeros((1, 2, 0, 4), DType::F32, &dev).unwrap_or_else(|e| panic!("e: {e}"));
    assert!(slot.append_layer(0, &empty_t, &empty_t, 0).is_err());

    // KvSlot::commit_tokens caps valid_len() at max_tokens().
    slot.commit_tokens(&[1, 2, 3, 4, 5, 6], 0);
    assert_eq!(slot.valid_len(), 4);
}

#[tokio::test]
async fn hyper_local_client_anthropic_proxy_complete_stream_and_host_spoof_guards() {
    use srx_llm::{
        AccountHandle, BlobDigest, CacheRetention, CancelToken, GrammarConstraint, LlmRequest,
        LlmTransport, ModelIntent,
    };
    use srx_proto::{ContentDigest, IdempotencyKey, SessionId};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let make_req = |host: &str, receipt: &str| LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([2u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([3u8; 32])),
        model_id: "claude-sonnet-4".to_owned(),
        intent: ModelIntent::Standard,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 64,
        messages_json: r#"[{"role":"user","content":"hi"}]"#.to_owned(),
        declassification_receipt_b64: Some(receipt.to_owned()),
        upstream_host: Some(host.to_owned()),
        upstream_scheme: Some("https".to_owned()),
        upstream_path: None,
        wire_protocol: None,
        trace_ctx: None,
    };

    // 1. Complete() against Anthropic proxy parses content[].text + cache token counts.
    let l1 = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind l1: {e}"));
    let p1 = l1
        .local_addr()
        .unwrap_or_else(|e| panic!("addr l1: {e}"))
        .port();
    let s1 = tokio::spawn(async move {
        if let Ok((mut sock, _)) = l1.accept().await {
            let mut buf = [0u8; 4096];
            let n = sock.read(&mut buf).await.unwrap_or(0);
            let req_line = String::from_utf8_lossy(&buf[..n]);
            assert!(
                req_line.starts_with("POST /v1/messages "),
                "expected /v1/messages, got: {req_line}"
            );
            let body = r#"{"content":[{"type":"text","text":"Hello Anthropic"}],"usage":{"input_tokens":10,"cache_read_input_tokens":8,"cache_creation_input_tokens":2,"output_tokens":4}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = sock.write_all(resp.as_bytes()).await;
        }
    });
    let client1 = HyperLocalClient::new(
        format!("http://127.0.0.1:{p1}"),
        EngineKind::Proxy,
        None,
        None,
        Some("sk-ant-test".to_owned()),
        0,
    )
    .unwrap_or_else(|e| panic!("client1: {e}"));
    let (text, usage) = client1
        .complete(
            &AccountHandle("acct".to_owned()),
            make_req("api.anthropic.com", "dGVzdC1yZWNlaXB0"),
        )
        .await
        .unwrap_or_else(|e| panic!("anthropic complete: {e}"));
    let _ = s1.await;
    assert_eq!(text, "Hello Anthropic");
    assert_eq!(usage.input_tokens, 10);
    assert_eq!(usage.cached_input_tokens, 8);
    assert_eq!(usage.cache_creation_input_tokens, 2);
    assert_eq!(usage.output_tokens, 4);

    // 2. Stream() against Anthropic proxy parses SSE events and merges usage.
    let l2 = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind l2: {e}"));
    let p2 = l2
        .local_addr()
        .unwrap_or_else(|e| panic!("addr l2: {e}"))
        .port();
    let s2 = tokio::spawn(async move {
        if let Ok((mut sock, _)) = l2.accept().await {
            let mut buf = [0u8; 4096];
            let n = sock.read(&mut buf).await.unwrap_or(0);
            let req_line = String::from_utf8_lossy(&buf[..n]);
            assert!(
                req_line.starts_with("POST /v1/messages "),
                "expected /v1/messages, got: {req_line}"
            );
            let sse = concat!(
                "event: message_start\n",
                "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":12,\"cache_read_input_tokens\":6,\"cache_creation_input_tokens\":3,\"output_tokens\":0}}}\n\n",
                "event: content_block_delta\n",
                "data: {\"type\":\"content_block_delta\",\"delta\":{\"text\":\"Hi \"}}\n\n",
                "event: content_block_delta\n",
                "data: {\"type\":\"content_block_delta\",\"delta\":{\"text\":\"there\"}}\n\n",
                "event: message_delta\n",
                "data: {\"type\":\"message_delta\",\"usage\":{\"output_tokens\":5}}\n\n",
                "event: message_stop\n",
                "data: {\"type\":\"message_stop\"}\n\n",
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{sse}",
                sse.len()
            );
            let _ = sock.write_all(resp.as_bytes()).await;
        }
    });
    let client2 = HyperLocalClient::new(
        format!("http://127.0.0.1:{p2}"),
        EngineKind::Proxy,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("client2: {e}"));
    let mut rx = client2
        .stream(
            &AccountHandle("acct".to_owned()),
            make_req("api.anthropic.com", "dGVzdC1yZWNlaXB0"),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("anthropic stream: {e}"));
    let mut streamed = String::new();
    let mut stream_usage = None;
    while let Some(item) = rx.recv().await {
        let ch = item.unwrap_or_else(|e| panic!("chunk: {e}"));
        streamed.push_str(&ch.text_delta);
        if ch.usage.is_some() {
            stream_usage = ch.usage;
        }
    }
    let _ = s2.await;
    assert_eq!(streamed, "Hi there");
    let su = stream_usage.unwrap_or_else(|| panic!("expected stream usage"));
    assert_eq!(su.input_tokens, 12);
    assert_eq!(su.cached_input_tokens, 6);
    assert_eq!(su.cache_creation_input_tokens, 3);
    assert_eq!(su.output_tokens, 5);

    // 3. Spoofed host containing "anthropic" must NOT trigger /v1/messages.
    let l3 = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind l3: {e}"));
    let p3 = l3
        .local_addr()
        .unwrap_or_else(|e| panic!("addr l3: {e}"))
        .port();
    let s3 = tokio::spawn(async move {
        if let Ok((mut sock, _)) = l3.accept().await {
            let mut buf = [0u8; 4096];
            let n = sock.read(&mut buf).await.unwrap_or(0);
            let req_line = String::from_utf8_lossy(&buf[..n]);
            assert!(
                req_line.starts_with("POST /v1/chat/completions "),
                "spoofed host must stay on /v1/chat/completions, got: {req_line}"
            );
            let body = r#"{"choices":[{"message":{"content":"oai"}}],"usage":{"prompt_tokens":1,"completion_tokens":1}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = sock.write_all(resp.as_bytes()).await;
        }
    });
    let client3 = HyperLocalClient::new(
        format!("http://127.0.0.1:{p3}"),
        EngineKind::Proxy,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("client3: {e}"));
    let (spoof_text, _) = client3
        .complete(
            &AccountHandle("acct".to_owned()),
            make_req("evil-anthropic.attacker.com", "dGVzdC1yZWNlaXB0"),
        )
        .await
        .unwrap_or_else(|e| panic!("spoof complete: {e}"));
    let _ = s3.await;
    assert_eq!(spoof_text, "oai");

    // 4. Reject backslash host, whitespace/BiDi receipt, and zero-width api_key/active_model.
    assert!(
        client3
            .complete(
                &AccountHandle("acct".to_owned()),
                make_req("api.anthropic.com\\evil", "dGVzdA=="),
            )
            .await
            .is_err()
    );
    assert!(
        client3
            .complete(
                &AccountHandle("acct".to_owned()),
                make_req("api.anthropic.com", "bad receipt"),
            )
            .await
            .is_err()
    );
    assert!(
        client3
            .complete(
                &AccountHandle("acct".to_owned()),
                make_req("api.anthropic.com", "bad\u{202E}receipt"),
            )
            .await
            .is_err()
    );
    assert!(
        HyperLocalClient::new(
            "http://127.0.0.1:8080".to_owned(),
            EngineKind::LlamaServer,
            None,
            None,
            Some("sk-\u{200B}key".to_owned()),
            0,
        )
        .is_err()
    );
    assert!(
        HyperLocalClient::new(
            "http://127.0.0.1:8080".to_owned(),
            EngineKind::LlamaServer,
            None,
            Some("model\u{200B}name".to_owned()),
            None,
            0,
        )
        .is_err()
    );
}

#[tokio::test]
async fn sse_and_calibration_profile_and_probe_hardening_guards() {
    use srx_llm::fit::{CalibrationRecord, record_calibration};
    use srx_llm::{
        BlobDigest, CacheRetention, GrammarConstraint, LlmRequest, LocalEndpointProbe,
        MAX_HTTP_HEADER_COUNT, MAX_HTTP_RESPONSE_BYTES, MAX_PROBE_TARGETS, MAX_SSE_EVENT_BYTES,
        ModelIntent, WireProtocol, build_provider_request_body, parse_non_stream_response,
        parse_sse_event,
    };
    use srx_proto::{ContentDigest, IdempotencyKey, SessionId};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let big_sse = "x".repeat(MAX_SSE_EVENT_BYTES + 1);
    assert!(parse_sse_event(WireProtocol::OpenAiChat, None, &big_sse).is_err());
    let big_json = " ".repeat(MAX_HTTP_RESPONSE_BYTES as usize + 1);
    assert!(parse_non_stream_response(WireProtocol::OpenAiChat, &big_json).is_err());

    for bad_model in ["", "bad\nmodel", "bad\u{200B}model"] {
        let req = LlmRequest {
            session: SessionId([0u8; 16]),
            idempotency_key: IdempotencyKey([0u8; 16]),
            prefix_hash: BlobDigest(ContentDigest([0u8; 32])),
            model_id: bad_model.to_owned(),
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::None,
            grammar: GrammarConstraint::None,
            max_output_tokens: 16,
            messages_json: "[]".to_owned(),
            declassification_receipt_b64: None,
            upstream_host: None,
            upstream_scheme: None,
            upstream_path: None,
            wire_protocol: None,
            trace_ctx: None,
        };
        assert!(build_provider_request_body(WireProtocol::OpenAiChat, &req, false).is_err());
        assert!(build_provider_request_body(WireProtocol::AnthropicMessages, &req, false).is_err());
    }

    // CalibrationStore::upsert keeps distinct engine_profile entries at same (model, device, ctx).
    let mut store = CalibrationStore::empty();
    let mk_rec = |profile: &str, rss: u32| CalibrationRecord {
        model_key: "file:m.gguf:100".to_owned(),
        device: "metal".to_owned(),
        ctx_tokens: 8_192,
        observed_peak_rss_mib: rss,
        observed_decode_tok_per_s: Some(40.0),
        observed_ttft_ms: Some(100.0),
        kv_quant: Some("F16".to_owned()),
        engine_profile: Some(profile.to_owned()),
        updated_unix_s: 100,
    };
    store.upsert(mk_rec("native", 2_000));
    store.upsert(mk_rec("legacy", 3_000));
    assert_eq!(store.records.len(), 2);

    assert!(
        record_calibration(
            Path::new("/tmp/srx-llm-unused-cal.json"),
            Path::new("/tmp/srx-llm-unused.gguf"),
            "cpu\u{200B}bad",
            4_096,
            1_000,
            None,
            None,
        )
        .is_err()
    );
    assert!(
        record_calibration(
            Path::new("/tmp/srx-llm-unused-cal.json"),
            Path::new("/tmp/srx-llm-unused.gguf"),
            "cpu",
            0,
            1_000,
            None,
            None,
        )
        .is_err()
    );

    // Probe rejects responses exceeding MAX_HTTP_HEADER_COUNT and caps target count.
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind probe: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr probe: {e}"))
        .port();
    let srv = tokio::spawn(async move {
        if let Ok((mut sock, _)) = listener.accept().await {
            let mut req_buf = [0u8; 1024];
            let _ = sock.read(&mut req_buf).await;
            let mut resp = String::from("HTTP/1.1 200 OK\r\n");
            for i in 0..=MAX_HTTP_HEADER_COUNT {
                resp.push_str(&format!("X-H-{i}: v\r\n"));
            }
            resp.push_str("Content-Length: 2\r\n\r\n{}");
            let _ = sock.write_all(resp.as_bytes()).await;
        }
    });
    let mut targets = Vec::new();
    for _ in 0..MAX_PROBE_TARGETS {
        targets.push(("ollama".to_owned(), port));
    }
    targets.push(("vllm".to_owned(), port));
    let probe = LocalEndpointProbe::with_targets(150, targets);
    assert!(probe.probe_all().await.is_empty());
    srv.abort();
}

#[cfg(unix)]
#[tokio::test]
async fn worker_client_connect_rejects_traversal_bidi_regular_and_symlink_paths() {
    use srx_llm::SrxdWorkerClient;
    use std::os::unix::fs::symlink;

    let dir = temp_dir("worker-sock");
    let reg = dir.join("not-a-sock");
    std::fs::write(&reg, b"x").unwrap_or_else(|e| panic!("write reg: {e}"));
    let link = dir.join("sym.sock");
    symlink(&reg, &link).unwrap_or_else(|e| panic!("symlink: {e}"));

    for bad in [
        PathBuf::from(""),
        PathBuf::from("/tmp/../bad.sock"),
        PathBuf::from("/tmp/bad\u{202E}.sock"),
        PathBuf::from("/tmp/bad\u{200B}.sock"),
        reg,
        link,
    ] {
        assert!(
            SrxdWorkerClient::connect(&bad).await.is_err(),
            "SrxdWorkerClient::connect must reject {bad:?}"
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn probe_rejects_overflow_chunked_smuggling_headers_and_bad_status() {
    use srx_llm::{LocalEndpointProbe, MAX_HTTP_HEADER_COUNT, MAX_PROBE_TARGETS};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn serve_raw(resp: String) -> (u16, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap_or_else(|e| panic!("bind: {e}"));
        let port = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("local_addr: {e}"))
            .port();
        let task = tokio::spawn(async move {
            loop {
                let Ok((mut s, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf).await;
                let _ = s.write_all(resp.as_bytes()).await;
            }
        });
        (port, task)
    }

    let too_many_headers = {
        let mut h = String::from("HTTP/1.1 200 OK\r\n");
        for i in 0..=MAX_HTTP_HEADER_COUNT {
            h.push_str(&format!("X-H-{i}: v\r\n"));
        }
        h.push_str("Content-Length: 11\r\n\r\n{\"data\":[]}");
        h
    };
    let cases = vec![
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nffffffffffffffff\r\n".to_owned(),
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n+10\r\n{\"data\":[]}\r\n0\r\n\r\n"
            .to_owned(),
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Length: 11\r\n\r\nb\r\n{\"data\":[]}\r\n0\r\n\r\n"
            .to_owned(),
        too_many_headers,
        "NOTHTTP 200 OK\r\nContent-Length: 11\r\n\r\n{\"data\":[]}".to_owned(),
        "HTTP/1.1 200 OK\r\nContent-Length: 99\r\n\r\n{\"data\":[]}".to_owned(),
    ];

    let mut targets = Vec::new();
    let mut handles = Vec::new();
    for raw in cases {
        let (port, task) = serve_raw(raw).await;
        targets.push(("sglang".to_owned(), port));
        handles.push(task);
    }

    targets.push(("sglang\u{202E}".to_owned(), 49999));
    for i in 0..MAX_PROBE_TARGETS {
        targets.push((format!("sglang-{i}"), (40000 + i) as u16));
    }

    let probe = LocalEndpointProbe::with_targets(150, targets);
    let found = probe.probe_all().await;
    for h in handles {
        h.abort();
    }
    assert!(
        found.is_empty(),
        "expected malformed probe responses to be rejected, got {found:?}"
    );
}

#[tokio::test]
async fn proxy_routing_rejects_anthropic_spoof_host_and_bidi_model_id() {
    use srx_llm::{
        AccountHandle, BlobDigest, CacheRetention, GrammarConstraint, LlmRequest, LlmTransport,
        ModelIntent,
    };
    use srx_proto::{ContentDigest, IdempotencyKey, SessionId};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("local_addr: {e}"))
        .port();
    let srv = tokio::spawn(async move {
        let (mut s, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept: {e}"));
        let mut buf = [0u8; 4096];
        let n = s.read(&mut buf).await.unwrap_or(0);
        let req_line = String::from_utf8_lossy(&buf[..n])
            .lines()
            .next()
            .unwrap_or("")
            .to_owned();
        let body = r#"{"choices":[{"message":{"content":"ok"}}],"usage":{"prompt_tokens":1,"completion_tokens":1}}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = s.write_all(resp.as_bytes()).await;
        req_line
    });

    let client = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::Proxy,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("client: {e}"));
    let acct = AccountHandle("local".to_owned());

    let spoof_req = LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([2u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([3u8; 32])),
        model_id: "gpt-4o".to_owned(),
        intent: ModelIntent::LocalPrivate,
        cache_retention: CacheRetention::None,
        grammar: GrammarConstraint::None,
        max_output_tokens: 16,
        messages_json: r#"[{"role":"user","content":"hi"}]"#.to_owned(),
        declassification_receipt_b64: Some("cmVjZWlwdA==".to_owned()),
        upstream_host: Some("anthropic.evil.com".to_owned()),
        upstream_scheme: None,
        upstream_path: None,
        wire_protocol: None,
        trace_ctx: None,
    };
    let _ = client
        .complete(&acct, spoof_req)
        .await
        .unwrap_or_else(|e| panic!("complete: {e}"));
    let req_line = srv.await.unwrap_or_else(|e| panic!("join: {e}"));
    assert!(
        req_line.starts_with("POST /v1/chat/completions "),
        "spoofed host routed unexpectedly: {req_line}"
    );

    let bad_model_req = LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([3u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([4u8; 32])),
        model_id: "bad\u{202E}model".to_owned(),
        intent: ModelIntent::LocalPrivate,
        cache_retention: CacheRetention::None,
        grammar: GrammarConstraint::None,
        max_output_tokens: 16,
        messages_json: r#"[{"role":"user","content":"hi"}]"#.to_owned(),
        declassification_receipt_b64: Some("cmVjZWlwdA==".to_owned()),
        upstream_host: Some("api.example.com".to_owned()),
        upstream_scheme: None,
        upstream_path: None,
        wire_protocol: None,
        trace_ctx: None,
    };
    assert!(client.complete(&acct, bad_model_req).await.is_err());
}

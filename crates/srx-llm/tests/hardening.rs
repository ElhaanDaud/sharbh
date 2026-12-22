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
#[cfg(unix)]
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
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

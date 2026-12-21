//! Security hardening regression tests for `srx-llm` CAS, calibration, and loopback HTTP/UDS guards.

use srx_llm::fit::CalibrationStore;
use srx_llm::{EngineKind, HyperLocalClient};
use std::path::PathBuf;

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
    use srx_llm::cas::{WeightCasStore, verify_model};
    use srx_llm::{
        AccountHandle, BlobDigest, CacheRetention, CancelToken, GrammarConstraint, LlmRequest,
        LlmTransport, ModelIntent,
    };
    use srx_proto::{ContentDigest, IdempotencyKey, SessionId};
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::sync::atomic::{AtomicU64, Ordering};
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

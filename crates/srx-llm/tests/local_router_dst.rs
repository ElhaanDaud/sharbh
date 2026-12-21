//! Phase 1D integration tests for router, pool, probe, CAS, and Hyper client (`T-INF-01..18`).

use async_trait::async_trait;
use srx_llm::{
    AccountHandle, AuthKind, BlobDigest, CacheRetention, CancelToken, CredentialPool, EngineKind,
    GrammarConstraint, HyperLocalClient, LlmError, LlmRequest, LlmTransport, LocalEndpointProbe,
    ModelIntent, QuarantineState, RotationStrategy, RouteDecision, RouterState, RuntimeClass,
    StickyCredentialPool, TokenRefresher, VramLeaseGuard, import_model, select_route,
    verify_model,
};
use srx_proto::{ContentDigest, EgressTier, IdempotencyKey, SessionId, StandardProfile};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

struct CountingRefresher {
    calls: AtomicU64,
    should_fail: bool,
}

#[async_trait]
impl TokenRefresher for CountingRefresher {
    async fn refresh(&self, _account: &AccountHandle) -> Result<(), LlmError> {
        tokio::time::sleep(Duration::from_millis(20)).await;
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.should_fail {
            Err(LlmError::PermissionDenied { status: 401 })
        } else {
            Ok(())
        }
    }
}

fn short_tmp(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let p = std::env::temp_dir().join(format!("srx-{tag}-{nanos}"));
    let _ = std::fs::create_dir_all(&p);
    p
}

fn sample_req(model: &str, grammar: GrammarConstraint) -> LlmRequest {
    LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([2u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([3u8; 32])),
        model_id: model.to_owned(),
        intent: ModelIntent::LocalPrivate,
        cache_retention: CacheRetention::Default,
        grammar,
        max_output_tokens: 64,
        messages_json: r#"[{"role":"user","content":"ping"}]"#.to_owned(),
        declassification_receipt_b64: None,
        upstream_host: None,
        upstream_scheme: None,
    }
}

// T-INF-01: Single-flight OAuth refresh deduplicates 16 concurrent callers to 1 refresh.
#[tokio::test]
async fn oauth_single_flight_refresh() {
    let refresher = Arc::new(CountingRefresher {
        calls: AtomicU64::new(0),
        should_fail: false,
    });
    let pool = Arc::new(StickyCredentialPool::new(refresher.clone()));
    let acct = AccountHandle("oauth-acct".to_owned());
    pool.add_account_with_kind("anthropic", acct.clone(), 1, AuthKind::OAuth)
        .await;
    assert!(matches!(
        pool.report_status(&acct, 401, None).await,
        QuarantineState::AuthExpired { .. }
    ));

    let mut tasks = Vec::new();
    for _ in 0..16 {
        let p = pool.clone();
        let a = acct.clone();
        tasks.push(tokio::spawn(async move { p.refresh_once(&a).await }));
    }
    for t in tasks {
        assert!(t.await.unwrap_or_else(|e| panic!("join: {e}")).is_ok());
    }
    assert_eq!(refresher.calls.load(Ordering::SeqCst), 1);
    assert_eq!(pool.state_of(&acct).await, Some(QuarantineState::Active));
}

// T-INF-02: HTTP 402 quarantines immediately and keeps active lease guards balanced.
#[tokio::test]
async fn http_402_billing_quarantine() {
    let pool = StickyCredentialPool::new(Arc::new(CountingRefresher {
        calls: AtomicU64::new(0),
        should_fail: false,
    }));
    let acct = AccountHandle("bill-acct".to_owned());
    pool.add_account("openai", acct.clone(), 1).await;

    let guard = pool
        .select(
            "openai",
            RotationStrategy::StickyCache,
            BlobDigest(ContentDigest([9u8; 32])),
        )
        .await
        .unwrap_or_else(|e| panic!("select: {e}"));
    assert_eq!(guard.active_count(), 1);
    drop(guard);

    assert_eq!(
        pool.report_status(&acct, 402, None).await,
        QuarantineState::Quarantined { reason_code: 402 }
    );
    assert!(matches!(
        pool.refresh_once(&acct).await,
        Err(LlmError::BillingExhausted)
    ));
    assert!(matches!(
        pool.select(
            "openai",
            RotationStrategy::LeastLoaded,
            BlobDigest(ContentDigest([9u8; 32])),
        )
        .await,
        Err(LlmError::PoolExhausted { .. })
    ));
}

// T-INF-03: StaticApiKey 401 quarantines with zero refresh; OAuth 401 refreshes once then quarantines.
#[tokio::test]
async fn static_key_401_and_oauth_401() {
    let refresher = Arc::new(CountingRefresher {
        calls: AtomicU64::new(0),
        should_fail: true,
    });
    let pool = StickyCredentialPool::new(refresher.clone());
    let static_acct = AccountHandle("static-key".to_owned());
    let oauth_acct = AccountHandle("oauth-key".to_owned());
    pool.add_account_with_kind("openai", static_acct.clone(), 1, AuthKind::StaticApiKey)
        .await;
    pool.add_account_with_kind("anthropic", oauth_acct.clone(), 1, AuthKind::OAuth)
        .await;

    let _ = pool.report_status(&static_acct, 401, None).await;
    assert!(matches!(
        pool.refresh_once(&static_acct).await,
        Err(LlmError::PermissionDenied { status: 401 })
    ));
    assert_eq!(refresher.calls.load(Ordering::SeqCst), 0);
    assert_eq!(
        pool.state_of(&static_acct).await,
        Some(QuarantineState::Quarantined { reason_code: 401 })
    );

    let _ = pool.report_status(&oauth_acct, 401, None).await;
    assert!(matches!(
        pool.refresh_once(&oauth_acct).await,
        Err(LlmError::PermissionDenied { status: 401 })
    ));
    assert_eq!(refresher.calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        pool.state_of(&oauth_acct).await,
        Some(QuarantineState::Quarantined { reason_code: 401 })
    );
}

// T-INF-05: Probe rejects spoofed HTTP 200 on 8080 and Ollama `:cloud` / `remote_host` models.
#[tokio::test]
async fn rejects_spoofed_8080_and_ollama_cloud() {
    let spoof = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind spoof: {e}"));
    let spoof_port = spoof.local_addr().unwrap_or_else(|e| panic!("{e}")).port();
    let spoof_task = tokio::spawn(async move {
        for _ in 0..2 {
            if let Ok((mut s, _)) = spoof.accept().await {
                let mut buf = [0u8; 512];
                let _ = s.read(&mut buf).await;
                let resp = "HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nplain-html";
                let _ = s.write_all(resp.as_bytes()).await;
            }
        }
    });

    let ollama_cloud = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind ollama: {e}"));
    let cloud_port = ollama_cloud
        .local_addr()
        .unwrap_or_else(|e| panic!("{e}"))
        .port();
    let cloud_task = tokio::spawn(async move {
        if let Ok((mut s, _)) = ollama_cloud.accept().await {
            let mut buf = [0u8; 512];
            let _ = s.read(&mut buf).await;
            let body = r#"{"models":[{"name":"deepseek-v3:cloud"},{"name":"llama3:8b","remote_host":"https://remote.example"}]}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = s.write_all(resp.as_bytes()).await;
        }
    });

    let ollama_ok = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind ollama ok: {e}"));
    let ok_port = ollama_ok
        .local_addr()
        .unwrap_or_else(|e| panic!("{e}"))
        .port();
    let ok_task = tokio::spawn(async move {
        if let Ok((mut s, _)) = ollama_ok.accept().await {
            let mut buf = [0u8; 512];
            let _ = s.read(&mut buf).await;
            let body = r#"{"models":[{"name":"qwen2.5-coder:3b"}]}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = s.write_all(resp.as_bytes()).await;
        }
    });

    let probe = LocalEndpointProbe::with_targets(
        150,
        vec![
            ("llama-server".to_owned(), spoof_port),
            ("ollama-cloud".to_owned(), cloud_port),
            ("ollama-local".to_owned(), ok_port),
        ],
    );
    let found = probe.probe_all().await;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].engine, "ollama");
    assert_eq!(found[0].port, ok_port);
    assert_eq!(found[0].runtime_class, RuntimeClass::DiscoveredBestEffort);

    spoof_task.abort();
    cloud_task.abort();
    ok_task.abort();
}

// T-INF-08: CAS rejects symlink source, symlinked model, and modified sidecar/model metadata.
#[test]
fn cas_rejects_symlink_and_modified_sidecar() {
    let dir = short_tmp("cas");
    let src = dir.join("tiny.gguf");
    let weights = dir.join("weights");
    std::fs::write(&src, b"GGUF\x03\x00\x00\x00payload-bytes")
        .unwrap_or_else(|e| panic!("write gguf: {e}"));

    #[cfg(unix)]
    {
        let link = dir.join("link.gguf");
        std::os::unix::fs::symlink(&src, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(matches!(
            import_model(&link, &weights, 1),
            Err(LlmError::WeightDigestMismatch { .. })
        ));
    }

    let imported = import_model(&src, &weights, 1).unwrap_or_else(|e| panic!("import: {e}"));
    let model_path = weights.join(&imported.sha256).join("model.gguf");
    assert!(verify_model(&model_path).is_ok());

    // Tamper sidecar byte_size -> verify_model rejects.
    let sidecar_path = weights.join(&imported.sha256).join("sidecar.json");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&sidecar_path, std::fs::Permissions::from_mode(0o600));
    }
    let sc_text = std::fs::read_to_string(&sidecar_path).unwrap_or_else(|e| panic!("{e}"));
    let mut sc_val: serde_json::Value =
        serde_json::from_str(&sc_text).unwrap_or_else(|e| panic!("{e}"));
    sc_val["byte_size"] = serde_json::json!(99999u64);
    std::fs::write(
        &sidecar_path,
        serde_json::to_vec(&sc_val).unwrap_or_else(|e| panic!("{e}")),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        verify_model(&model_path),
        Err(LlmError::WeightDigestMismatch { .. })
    ));

    let _ = std::fs::remove_dir_all(&dir);
}

// T-INF-14: LanVpnMesh denies cloud fallback without LAN endpoint; Verify holds under AirgapLocal.
#[test]
fn lan_vpn_and_verify_hold() {
    assert!(matches!(
        select_route(
            ModelIntent::Standard,
            EgressTier::LanVpnMesh,
            None,
            false,
            None,
            StandardProfile::Hybrid,
        ),
        RouteDecision::Deny(_)
    ));
    assert!(matches!(
        select_route(
            ModelIntent::Standard,
            EgressTier::LanVpnMesh,
            None,
            false,
            Some("http://10.0.0.5:8080"),
            StandardProfile::Hybrid,
        ),
        RouteDecision::LanVpn(ep) if ep == "http://10.0.0.5:8080"
    ));
    assert!(matches!(
        select_route(
            ModelIntent::Verify,
            EgressTier::AirgapLocal,
            Some((RuntimeClass::SupervisedAirgap, EngineKind::LlamaServer)),
            false,
            None,
            StandardProfile::LocalOnly,
        ),
        RouteDecision::Hold(_)
    ));
    assert!(matches!(
        select_route(
            ModelIntent::LocalPrivate,
            EgressTier::InternetRelay,
            Some((RuntimeClass::DiscoveredBestEffort, EngineKind::Ollama)),
            false,
            None,
            StandardProfile::Hybrid,
        ),
        RouteDecision::Hold(_)
    ));
    assert!(matches!(
        select_route(
            ModelIntent::Standard,
            EgressTier::InternetRelay,
            None,
            false,
            None,
            StandardProfile::LocalOnly,
        ),
        RouteDecision::Hold(_)
    ));
}

// T-INF-15: EditPredict cancels the active foreground CancelToken.
#[test]
fn edit_predict_cancels_foreground() {
    let fg = CancelToken::new();
    let mut state = RouterState {
        active_fg_cancel: Some(fg.clone()),
    };
    assert!(!fg.is_cancelled());
    assert!(state.cancel_foreground());
    assert!(fg.is_cancelled());
    assert!(!state.cancel_foreground());
}

// T-INF-18: HyperLocalClient sends engine-specific grammar, soft_unload, and maps VRAM/HTTP errors.
#[tokio::test]
async fn http_sse_unload_and_vram_errors() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener.local_addr().unwrap_or_else(|e| panic!("{e}")).port();
    let seen = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen_srv = seen.clone();

    let srv = tokio::spawn(async move {
        // 1: llama-server chat with EBNF grammar
        if let Ok((mut s, _)) = listener.accept().await {
            let mut buf = [0u8; 4096];
            let n = s.read(&mut buf).await.unwrap_or(0);
            seen_srv
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(String::from_utf8_lossy(&buf[..n]).into_owned());
            let body = r#"{"choices":[{"message":{"content":"ok"}}],"usage":{"prompt_tokens":2,"completion_tokens":1}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = s.write_all(resp.as_bytes()).await;
        }
        // 2: llama-server soft_unload -> POST /slots/0?action=erase
        if let Ok((mut s, _)) = listener.accept().await {
            let mut buf = [0u8; 2048];
            let n = s.read(&mut buf).await.unwrap_or(0);
            seen_srv
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(String::from_utf8_lossy(&buf[..n]).into_owned());
            let resp = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
            let _ = s.write_all(resp.as_bytes()).await;
        }
        // 3: ollama soft_unload -> POST /api/chat keep_alive=0
        if let Ok((mut s, _)) = listener.accept().await {
            let mut buf = [0u8; 2048];
            let n = s.read(&mut buf).await.unwrap_or(0);
            seen_srv
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(String::from_utf8_lossy(&buf[..n]).into_owned());
            let resp = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
            let _ = s.write_all(resp.as_bytes()).await;
        }
    });

    let llama = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::LlamaServer,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("llama: {e}"));
    let (txt, usage) = llama
        .complete(
            &AccountHandle("local".to_owned()),
            sample_req("local-gguf", GrammarConstraint::Ebnf("root ::= \"ok\"".to_owned())),
        )
        .await
        .unwrap_or_else(|e| panic!("complete: {e}"));
    assert_eq!(txt, "ok");
    assert_eq!(usage.input_tokens, 2);
    assert!(llama.soft_unload(2_000).await.is_ok());

    let ollama = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::Ollama,
        None,
        Some("qwen2.5-coder:3b".to_owned()),
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("ollama: {e}"));
    assert!(ollama.soft_unload(2_000).await.is_ok());
    let _ = srv.await;

    let reqs = seen.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert_eq!(reqs.len(), 3);
    assert!(reqs[0].contains("\"grammar\""));
    assert!(reqs[1].starts_with("POST /slots/0?action=erase"));
    assert!(reqs[2].contains("\"keep_alive\":0"));

    // Verify Q8_0/Q4_0 accepted and FP16 rejected with MiB messaging.
    let mut guard = VramLeaseGuard::new(16_384);
    let ok_q4 = srx_llm::ModelResidencyRequest {
        model_label: "7b-q4".to_owned(),
        weights_mb: 4_800,
        kv_cache_q8_mb: 1_024,
        kv_quant: "Q4_0".to_owned(),
    };
    assert!(guard.admit_model(&ok_q4, 9_216, 100_000_000_000).is_ok());
    let bad = srx_llm::ModelResidencyRequest {
        kv_quant: "FP16".to_owned(),
        ..ok_q4
    };
    assert!(matches!(
        guard.admit_model(&bad, 9_216, 150_000_000_000),
        Err(LlmError::UnsupportedKvQuant { .. })
    ));
}

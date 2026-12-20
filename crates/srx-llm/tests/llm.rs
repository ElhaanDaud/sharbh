use async_trait::async_trait;
use srx_llm::{
    AccountHandle, AirgapLlmGate, BlobDigest, CacheRetention, CancelToken, CredentialPool,
    GrammarConstraint, GrammarValidator, LlmError, LlmRequest, LlmTransport, LlmUsage,
    LocalEndpointProbe, LoopbackProxyTransport, ModelCatalog, ModelIntent, ModelResidencyRequest,
    QuarantineState, RotationStrategy, StaticModelCatalog, StickyCredentialPool, StreamChunk,
    TokenRefresher, VramLeaseGuard,
};
use srx_proto::{ContentDigest, EgressTier, IdempotencyKey, SessionId};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::net::TcpListener;

struct CountingRefresher {
    calls: AtomicU64,
}

#[async_trait]
impl TokenRefresher for CountingRefresher {
    async fn refresh(&self, _account: &AccountHandle) -> Result<(), LlmError> {
        tokio::time::sleep(Duration::from_millis(20)).await;
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

struct StallTransport {
    stall_ms: u64,
}

#[async_trait]
impl LlmTransport for StallTransport {
    async fn complete(
        &self,
        _account: &AccountHandle,
        _req: LlmRequest,
    ) -> Result<(String, LlmUsage), LlmError> {
        Ok((
            "ok".to_owned(),
            LlmUsage {
                input_tokens: 1,
                cached_input_tokens: 0,
                output_tokens: 1,
                cache_miss_reason: None,
                estimated_usd_micros: 0,
            },
        ))
    }

    async fn stream(
        &self,
        _account: &AccountHandle,
        _req: LlmRequest,
        cancel: CancelToken,
    ) -> Result<(Vec<StreamChunk>, LlmUsage), LlmError> {
        if cancel.is_cancelled() {
            return Err(LlmError::StreamCancelled);
        }
        cancel.cancel();
        if cancel.is_cancelled() {
            return Err(LlmError::StreamCancelled);
        }
        Ok((
            Vec::new(),
            LlmUsage {
                input_tokens: 0,
                cached_input_tokens: 0,
                output_tokens: 0,
                cache_miss_reason: None,
                estimated_usd_micros: 0,
            },
        ))
    }

    async fn soft_unload(&self, _timeout_ms: u64) -> Result<(), LlmError> {
        tokio::time::sleep(Duration::from_millis(self.stall_ms)).await;
        Ok(())
    }
}

#[tokio::test]
async fn v_llm_01_single_flight_oauth_refresh() {
    let refresher = Arc::new(CountingRefresher {
        calls: AtomicU64::new(0),
    });
    let pool = Arc::new(StickyCredentialPool::new(refresher.clone()));
    let acct = AccountHandle("acct-1".to_owned());
    pool.add_account("anthropic", acct.clone(), 1).await;
    let state = pool.report_status(&acct, 401, None).await;
    assert!(matches!(state, QuarantineState::AuthExpired { .. }));

    let mut handles = Vec::new();
    for _ in 0..16 {
        let p = pool.clone();
        let a = acct.clone();
        handles.push(tokio::spawn(async move { p.refresh_once(&a).await }));
    }
    for h in handles {
        let res = h.await.unwrap_or_else(|e| panic!("join: {e}"));
        assert!(res.is_ok());
    }
    assert_eq!(refresher.calls.load(Ordering::SeqCst), 1);
    assert_eq!(pool.refresh_count(), 1);
    assert_eq!(pool.state_of(&acct).await, Some(QuarantineState::Active));
}

#[tokio::test]
async fn v_llm_02_and_03_rate_limit_cooldown_and_billing_quarantine() {
    let clock = Arc::new(AtomicU64::new(1_000_000_000));
    let clock_ref = clock.clone();
    let refresher = Arc::new(CountingRefresher {
        calls: AtomicU64::new(0),
    });
    let pool = StickyCredentialPool::with_clock(
        refresher,
        Arc::new(move || clock_ref.load(Ordering::SeqCst) as i64),
    );
    let a = AccountHandle("rate".to_owned());
    let b = AccountHandle("bill".to_owned());
    pool.add_account("openai", a.clone(), 1).await;
    pool.add_account("openai", b.clone(), 1).await;

    let s1 = pool.report_status(&a, 429, Some(500)).await;
    assert!(matches!(
        s1,
        QuarantineState::Cooldown { retry_count: 1, .. }
    ));

    let s2 = pool.report_status(&a, 529, Some(500)).await;
    assert!(matches!(
        s2,
        QuarantineState::Cooldown { retry_count: 2, .. }
    ));

    let s3 = pool.report_status(&a, 429, Some(500)).await;
    assert!(matches!(
        s3,
        QuarantineState::Quarantined { reason_code: 429 }
    ));

    let sb = pool.report_status(&b, 402, None).await;
    assert_eq!(sb, QuarantineState::Quarantined { reason_code: 402 });

    let err = pool
        .select(
            "openai",
            RotationStrategy::StickyCache,
            BlobDigest(ContentDigest([1u8; 32])),
        )
        .await;
    assert!(matches!(err, Err(LlmError::PoolExhausted { .. })));
    clock.store(9_000_000_000, Ordering::SeqCst);
}

#[tokio::test]
async fn v_llm_04_sticky_cache_pins_same_account() {
    let refresher = Arc::new(CountingRefresher {
        calls: AtomicU64::new(0),
    });
    let pool = StickyCredentialPool::new(refresher);
    let a1 = AccountHandle("a1".to_owned());
    let a2 = AccountHandle("a2".to_owned());
    pool.add_account("anthropic", a1.clone(), 1).await;
    pool.add_account("anthropic", a2, 1).await;

    let prefix = BlobDigest(ContentDigest([7u8; 32]));
    let first = pool
        .select("anthropic", RotationStrategy::StickyCache, prefix)
        .await
        .unwrap_or_else(|e| panic!("select: {e}"));
    for _ in 0..20 {
        let next = pool
            .select("anthropic", RotationStrategy::StickyCache, prefix)
            .await
            .unwrap_or_else(|e| panic!("select: {e}"));
        assert_eq!(next, first);
    }
}

#[tokio::test]
async fn v_llm_05_and_12_vram_unload_and_16gb_residency() {
    let mut guard = VramLeaseGuard::new(16_384);
    guard.soft_unload_timeout_ms = 50;
    let res = guard.revoke_lease(&StallTransport { stall_ms: 200 }).await;
    assert!(matches!(
        res,
        Err(LlmError::UnloadTimeout { timeout_ms: 50 })
    ));
    assert!(guard.was_force_killed());

    let ok_res = guard.revoke_lease(&StallTransport { stall_ms: 5 }).await;
    assert!(ok_res.is_ok());
    assert!(!guard.was_force_killed());

    // 14B Q4 (~9 GB + KV) exceeds usable headroom on 16 GB host (V-LLM-12).
    let too_big = ModelResidencyRequest {
        model_label: "14b-q4".to_owned(),
        weights_mb: 9_200,
        kv_cache_q8_mb: 2_048,
        kv_quant: "Q8_0".to_owned(),
    };
    assert!(matches!(
        guard.admit_model(&too_big, 100_000),
        Err(LlmError::InsufficientMemory { .. })
    ));

    let fits = ModelResidencyRequest {
        model_label: "7b-q4".to_owned(),
        weights_mb: 4_800,
        kv_cache_q8_mb: 1_024,
        kv_quant: "Q8_0".to_owned(),
    };
    assert!(guard.admit_model(&fits, 100_000).is_ok());
    // Hysteresis blocks immediate swap inside 30 s.
    assert!(matches!(
        guard.admit_model(&fits, 110_000),
        Err(LlmError::InsufficientMemory { .. })
    ));
    assert!(guard.admit_model(&fits, 135_000).is_ok());
}

#[test]
fn v_llm_07_08_grammar_and_airgap_gate() {
    let gate = AirgapLlmGate::new(EgressTier::AirgapLocal);
    assert!(matches!(
        gate.check_remote_allowed(false),
        Err(LlmError::AirgapBlocked)
    ));
    assert!(gate.check_remote_allowed(true).is_ok());
    assert_eq!(
        gate.route_intent(ModelIntent::Deep),
        ModelIntent::LocalPrivate
    );

    assert!(GrammarValidator::validate(&GrammarConstraint::JsonObject, r#"{"ok":true}"#).is_ok());
    assert!(matches!(
        GrammarValidator::validate(&GrammarConstraint::JsonObject, r#"{"ok":"#),
        Err(LlmError::GrammarRejected)
    ));

    let schema = r#"{"type":"object","required":["tool","args"]}"#;
    assert!(
        GrammarValidator::validate(
            &GrammarConstraint::JsonSchema(schema.to_owned()),
            r#"{"tool":"read","args":{}}"#
        )
        .is_ok()
    );
    assert!(matches!(
        GrammarValidator::validate(
            &GrammarConstraint::JsonSchema(schema.to_owned()),
            r#"{"tool":"read"}"#
        ),
        Err(LlmError::GrammarRejected)
    ));

    let catalog = StaticModelCatalog::new();
    assert_eq!(catalog.provider_count(), 38);
    assert_eq!(catalog.context_window("claude-sonnet-4"), Some(200_000));
    assert_eq!(
        catalog.catalog_digest(),
        StaticModelCatalog::new().catalog_digest()
    );
    assert!(LoopbackProxyTransport::new("8.8.8.8", 443).is_err());
    assert!(LoopbackProxyTransport::new("127.0.0.1", 8080).is_ok());
}

#[tokio::test]
async fn v_llm_11_and_13_stream_cancel_and_local_probe() {
    let transport = StallTransport { stall_ms: 0 };
    let req = LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([2u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([3u8; 32])),
        model_id: "claude-sonnet-4".to_owned(),
        intent: ModelIntent::Standard,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 64,
        messages_json: "[]".to_owned(),
    };
    let cancel = CancelToken::new();
    assert!(matches!(
        transport
            .stream(&AccountHandle("a".to_owned()), req, cancel)
            .await,
        Err(LlmError::StreamCancelled)
    ));

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("local_addr: {e}"))
        .port();
    let probe = LocalEndpointProbe::with_targets(150, vec![("mock-ollama".to_owned(), port)]);
    let found = probe.probe_all().await;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].engine, "mock-ollama");
    assert!(found[0].airgap_local_safe);
    assert!(found[0].latency_ms < 150);
}

#[tokio::test]
async fn loopback_http_hardening_grammar_and_pool_safety() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    assert!(LoopbackProxyTransport::new("127.0.0.1", 0).is_err());

    let req = LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([2u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([3u8; 32])),
        model_id: "local-gguf".to_owned(),
        intent: ModelIntent::LocalPrivate,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 32,
        messages_json: "[]".to_owned(),
    };

    let bad_acct = AccountHandle("a\r\nX-Injected: 1".to_owned());
    let dummy =
        LoopbackProxyTransport::new("127.0.0.1", 9).unwrap_or_else(|e| panic!("transport: {e}"));
    assert!(matches!(
        dummy.complete(&bad_acct, req.clone()).await,
        Err(LlmError::TransportFailed { .. })
    ));

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();
    let server = tokio::spawn(async move {
        let responses = [
            "HTTP/1.1 402 Payment Required\r\nContent-Length: 0\r\n\r\n",
            "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n",
            "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 2\r\nContent-Length: 0\r\n\r\n",
            "HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n",
            "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok",
        ];
        for resp in responses {
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 1024];
                let _ = sock.read(&mut buf).await;
                let _ = sock.write_all(resp.as_bytes()).await;
            }
        }
    });

    let client =
        LoopbackProxyTransport::new("127.0.0.1", port).unwrap_or_else(|e| panic!("client: {e}"));
    let acct = AccountHandle("acct-ok".to_owned());
    assert!(matches!(
        client.complete(&acct, req.clone()).await,
        Err(LlmError::BillingExhausted)
    ));
    assert!(matches!(
        client.complete(&acct, req.clone()).await,
        Err(LlmError::PermissionDenied { status: 401 })
    ));
    assert!(matches!(
        client.complete(&acct, req.clone()).await,
        Err(LlmError::RateLimited {
            retry_after_ms: 2_000
        })
    ));
    assert!(matches!(
        client.complete(&acct, req.clone()).await,
        Err(LlmError::TransportFailed { .. })
    ));
    let (ok_body, _) = client
        .complete(&acct, req)
        .await
        .unwrap_or_else(|e| panic!("expected 200 ok: {e}"));
    assert_eq!(ok_body, "ok");
    let _ = server.await;

    let refresher = Arc::new(CountingRefresher {
        calls: AtomicU64::new(0),
    });
    let pool = StickyCredentialPool::new(refresher);
    let h_max = AccountHandle("max-retry".to_owned());
    let h_402 = AccountHandle("bill-cap".to_owned());
    let h_403 = AccountHandle("forbidden".to_owned());
    pool.add_account("openai", h_max.clone(), 1).await;
    pool.add_account("openai", h_402.clone(), 1).await;
    pool.add_account("openai", h_403.clone(), 1).await;
    assert_eq!(
        pool.report_status(&h_max, 429, Some(u64::MAX)).await,
        QuarantineState::Quarantined { reason_code: 429 }
    );
    let _ = pool.report_status(&h_402, 402, None).await;
    let _ = pool.report_status(&h_403, 403, None).await;
    assert!(matches!(
        pool.refresh_once(&h_402).await,
        Err(LlmError::BillingExhausted)
    ));
    assert!(matches!(
        pool.refresh_once(&h_403).await,
        Err(LlmError::PermissionDenied { status: 403 })
    ));

    assert!(matches!(
        GrammarValidator::validate(&GrammarConstraint::JsonSchema("123".to_owned()), "{}"),
        Err(LlmError::GrammarRejected)
    ));
    assert!(matches!(
        GrammarValidator::validate(
            &GrammarConstraint::JsonSchema(r#"{"required":[1]}"#.to_owned()),
            "{}"
        ),
        Err(LlmError::GrammarRejected)
    ));
    assert!(
        GrammarValidator::validate(
            &GrammarConstraint::JsonSchema(r#"{"type":"integer"}"#.to_owned()),
            "42"
        )
        .is_ok()
    );
    assert!(
        GrammarValidator::validate(
            &GrammarConstraint::JsonSchema(r#"{"type":"null"}"#.to_owned()),
            "null"
        )
        .is_ok()
    );
}

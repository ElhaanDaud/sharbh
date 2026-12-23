#![forbid(unsafe_code)]

//! Integration tests for `srx-llm` mesh offload, `PersonalMeshSupervised`,
//! strict OpenAI schema fields, static grammar table, W3C `traceparent`, and `CMP-18`.

use hyper::header::{HeaderMap, HeaderValue};
use srx_llm::{
    AirgapLlmGate, BlobDigest, CacheRetention, EngineKind, GrammarConstraint, GrammarTier,
    GrammarValidator, HyperLocalClient, LlmError, LlmRequest, ModelIntent, RouteDecision,
    RuntimeClass, WorkerInferReq, WorkerRequest, decode_worker_request, derive_child_traceparent,
    donor_preemption_hold, encode_worker_request, engine_grammar_capability, select_route,
    strip_untrusted_policy_attributes, strip_untrusted_policy_headers,
    validate_engine_grammar_output,
};
use srx_proto::{
    ContentDigest, EgressTier, HOLD_EXIT_CODE, HoldReason, IdempotencyKey, MeshPrivateScope,
    SessionId, StandardProfile, StreamSeqTracker,
};

fn sample_schema_req(trace_ctx: Option<[u8; 24]>) -> LlmRequest {
    LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([2u8; 16]),
        prefix_hash: BlobDigest(ContentDigest::compute(b"prefix")),
        model_id: "qwen3-30b".to_owned(),
        intent: ModelIntent::Standard,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::JsonSchema(
            r#"{"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"]}"#
                .to_owned(),
        ),
        max_output_tokens: 128,
        messages_json: r#"[{"role":"user","content":"hi"}]"#.to_owned(),
        declassification_receipt_b64: None,
        upstream_host: None,
        upstream_scheme: None,
        upstream_path: None,
        wire_protocol: None,
        trace_ctx,
    }
}

#[test]
fn local_private_requires_opt_in_personal_fleet_and_blocks_airgap() {
    let lan_gate = AirgapLlmGate::new(EgressTier::LanVpnMesh);
    assert!(matches!(
        lan_gate.check_remote_allowed(
            ModelIntent::LocalPrivate,
            Some(RuntimeClass::PersonalMeshSupervised),
            MeshPrivateScope::LocalOnly,
        ),
        Err(LlmError::AirgapBlocked)
    ));
    assert!(
        lan_gate
            .check_remote_allowed(
                ModelIntent::LocalPrivate,
                Some(RuntimeClass::PersonalMeshSupervised),
                MeshPrivateScope::PersonalFleet,
            )
            .is_ok()
    );
    assert!(matches!(
        lan_gate.check_remote_allowed(
            ModelIntent::LocalPrivate,
            Some(RuntimeClass::DiscoveredBestEffort),
            MeshPrivateScope::PersonalFleet,
        ),
        Err(LlmError::AirgapBlocked)
    ));

    let airgap_gate = AirgapLlmGate::new(EgressTier::AirgapLocal);
    assert!(matches!(
        airgap_gate.check_remote_allowed(
            ModelIntent::LocalPrivate,
            Some(RuntimeClass::PersonalMeshSupervised),
            MeshPrivateScope::PersonalFleet,
        ),
        Err(LlmError::AirgapBlocked)
    ));

    // select_route enforces the same opt-in gate.
    assert!(matches!(
        select_route(
            ModelIntent::LocalPrivate,
            EgressTier::LanVpnMesh,
            Some((
                RuntimeClass::PersonalMeshSupervised,
                EngineKind::LlamaServer
            )),
            false,
            None,
            StandardProfile::LocalOnly,
            MeshPrivateScope::LocalOnly,
        ),
        RouteDecision::Hold(_)
    ));
    assert_eq!(
        select_route(
            ModelIntent::LocalPrivate,
            EgressTier::LanVpnMesh,
            Some((
                RuntimeClass::PersonalMeshSupervised,
                EngineKind::LlamaServer
            )),
            false,
            None,
            StandardProfile::LocalOnly,
            MeshPrivateScope::PersonalFleet,
        ),
        RouteDecision::Local(
            RuntimeClass::PersonalMeshSupervised,
            EngineKind::LlamaServer
        )
    );
    assert_eq!(
        select_route(
            ModelIntent::LocalPrivate,
            EgressTier::LanVpnMesh,
            None,
            false,
            Some("peer-desktop"),
            StandardProfile::LocalOnly,
            MeshPrivateScope::PersonalFleet,
        ),
        RouteDecision::LanVpn("peer-desktop".to_owned())
    );
}

#[test]
fn donor_preemption_emits_typed_availability_hold_exit_75() {
    assert_eq!(HOLD_EXIT_CODE, 75);
    let (decision, prompt) = donor_preemption_hold("qwen2.5-coder-7b");
    assert_eq!(
        decision,
        RouteDecision::AvailabilityHold {
            reason: HoldReason::DonorPreempted
        }
    );
    assert_eq!(
        prompt,
        "[Retry on mesh] [Run on local qwen2.5-coder-7b] [Cancel]"
    );
}

#[test]
fn http_json_schema_emits_name_and_strict_true_in_both_arms() -> Result<(), String> {
    let req = sample_schema_req(None);
    for kind in [EngineKind::LlamaServer, EngineKind::Vllm, EngineKind::Proxy] {
        let client = HyperLocalClient::new(
            "http://127.0.0.1:8080".to_owned(),
            kind,
            None,
            None,
            None,
            0,
        )
        .map_err(|e| e.to_string())?;
        let body = client
            .build_chat_body_bytes(&req, false)
            .map_err(|e| e.to_string())?;
        let val: serde_json::Value = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
        let js = val
            .pointer("/response_format/json_schema")
            .ok_or_else(|| format!("missing json_schema for {kind:?}"))?;
        assert_eq!(
            js.get("name").and_then(|v| v.as_str()),
            Some("srx_structured_output"),
            "wrong schema name for {kind:?}"
        );
        assert_eq!(
            js.get("strict").and_then(|v| v.as_bool()),
            Some(true),
            "missing strict=true for {kind:?}"
        );
    }
    Ok(())
}

#[test]
fn static_grammar_capability_table_covers_all_12_engines() {
    let constrained = [
        EngineKind::LlamaServer,
        EngineKind::Vllm,
        EngineKind::Sglang,
        EngineKind::MistralRs,
        EngineKind::LmStudio,
        EngineKind::DockerModelRunner,
        EngineKind::Ktransformers,
    ];
    let post_validated = [
        EngineKind::Ollama,
        EngineKind::MlxLm,
        EngineKind::Omlx,
        EngineKind::VllmMlx,
        EngineKind::Proxy,
    ];
    assert_eq!(constrained.len() + post_validated.len(), 12);
    for k in constrained {
        assert_eq!(
            engine_grammar_capability(k),
            GrammarTier::JsonSchemaConstrained
        );
    }
    for k in post_validated {
        assert_eq!(
            engine_grammar_capability(k),
            GrammarTier::JsonSchemaPostValidated
        );
    }

    let constraint = GrammarConstraint::JsonSchema(
        r#"{"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"]}"#.to_owned(),
    );
    assert!(
        validate_engine_grammar_output(EngineKind::MlxLm, &constraint, r#"{"ok":true}"#).is_ok()
    );
    assert!(matches!(
        validate_engine_grammar_output(EngineKind::MlxLm, &constraint, r#"{"bad":1}"#),
        Err(LlmError::GrammarRejected)
    ));
    assert!(GrammarValidator::validate(&constraint, r#"{"ok":true}"#).is_ok());
}

#[test]
fn trace_ctx_round_trips_via_ext_tlv_and_derives_child_traceparent() -> Result<(), String> {
    let trace_ctx = [
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
        0x10, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x00, 0x11,
    ];
    let infer = WorkerInferReq {
        req_id: 42,
        model_label: "qwen3".to_owned(),
        prompt: "hello".to_owned(),
        max_tokens: 16,
        grammar: GrammarConstraint::None,
        intent: ModelIntent::Quick,
        cache_retention: CacheRetention::Default,
        trace_ctx: Some(trace_ctx),
    };
    let wire = encode_worker_request(42, 0, &WorkerRequest::Infer { req: infer })
        .map_err(|e| e.to_string())?;
    let mut seq = StreamSeqTracker::new();
    let (decoded_id, decoded_req) =
        decode_worker_request(&wire, &mut seq).map_err(|e| e.to_string())?;
    assert_eq!(decoded_id, 42);
    match decoded_req {
        WorkerRequest::Infer { req } => assert_eq!(req.trace_ctx, Some(trace_ctx)),
        other => return Err(format!("unexpected decoded variant: {other:?}")),
    }

    let tp = derive_child_traceparent(trace_ctx, 7);
    let parts: Vec<&str> = tp.split('-').collect();
    assert_eq!(parts.len(), 4);
    assert_eq!(parts[0], "00");
    assert_eq!(parts[1], "0102030405060708090a0b0c0d0e0f10");
    assert_eq!(parts[2].len(), 16);
    assert_ne!(parts[2], "aabbccddeeff0011");
    assert_eq!(parts[3], "01");
    Ok(())
}

#[test]
fn cmp_18_strips_untrusted_policy_applied_headers_and_attributes() {
    let mut headers = HeaderMap::new();
    headers.insert("x-srx-policy-applied", HeaderValue::from_static("true"));
    headers.insert("content-type", HeaderValue::from_static("application/json"));
    strip_untrusted_policy_headers(&mut headers);
    assert!(headers.get("x-srx-policy-applied").is_none());
    assert!(headers.get("content-type").is_some());

    let mut attrs = serde_json::Map::new();
    attrs.insert("srx.policy_applied".to_owned(), serde_json::json!(true));
    attrs.insert("srx.peer".to_owned(), serde_json::json!("p1"));
    strip_untrusted_policy_attributes(&mut attrs);
    assert!(!attrs.contains_key("srx.policy_applied"));
    assert!(attrs.contains_key("srx.peer"));
}

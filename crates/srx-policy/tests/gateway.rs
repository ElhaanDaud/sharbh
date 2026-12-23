use ed25519_dalek::SigningKey;
use srx_policy::gateway::{
    GatewayAttestationError, MAX_ROUTE_ATTESTATION_HEADER_BYTES, encode_route_attestation_header,
    evaluate_pack_job_admission, format_attestation_ext_jcs, sign_route_attestation,
    verify_route_attestation_header,
};
use srx_proto::{GatewayMode, RouteAttestationPayload};
use std::collections::{BTreeMap, BTreeSet};

fn key_hex(sk: &SigningKey) -> String {
    sk.verifying_key()
        .to_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn golden_payload() -> RouteAttestationPayload {
    RouteAttestationPayload {
        request_id: "req_0194".to_owned(),
        upstream_provider: "together".to_owned(),
        model_id: "deepseek-ai/DeepSeek-V3".to_owned(),
        zdr_contract_id: "dpa-2026-01".to_owned(),
        cache_hit_tokens: 4096,
        cost_micros: 1850,
    }
}

#[test]
fn gateway_attestation_roundtrip_and_tamper_guards() {
    let sk = SigningKey::from_bytes(&[0x11u8; 32]);
    let mut trusted = BTreeMap::new();
    trusted.insert("gw-1".to_owned(), key_hex(&sk));

    let payload = golden_payload();
    let att = sign_route_attestation(&payload, "gw-1", &sk)
        .unwrap_or_else(|e| panic!("sign failed: {e}"));
    let hdr = encode_route_attestation_header(&att).unwrap_or_else(|e| panic!("encode: {e}"));

    let ok = verify_route_attestation_header(&hdr, &trusted, &BTreeSet::new(), Some("req_0194"))
        .unwrap_or_else(|e| panic!("verify failed: {e}"));
    assert_eq!(ok.payload, payload);

    let ext = format_attestation_ext_jcs(&ok);
    assert!(ext.contains("route_attestation_key_id"));
    assert!(ext.contains("dpa-2026-01"));

    // Request ID mismatch rejected.
    assert!(matches!(
        verify_route_attestation_header(&hdr, &trusted, &BTreeSet::new(), Some("req_other")),
        Err(GatewayAttestationError::RequestIdMismatch { .. })
    ));

    // Revoked key rejected.
    let mut revoked = BTreeSet::new();
    revoked.insert("gw-1".to_owned());
    assert!(matches!(
        verify_route_attestation_header(&hdr, &trusted, &revoked, None),
        Err(GatewayAttestationError::KeyRevoked { .. })
    ));

    // Unknown key rejected.
    assert!(matches!(
        verify_route_attestation_header(&hdr, &BTreeMap::new(), &BTreeSet::new(), None),
        Err(GatewayAttestationError::UnknownKey { .. })
    ));

    // Tampered payload rejected.
    let mut tampered = ok;
    tampered.payload.cost_micros = 999_999;
    let tampered_hdr =
        encode_route_attestation_header(&tampered).unwrap_or_else(|e| panic!("encode: {e}"));
    assert!(matches!(
        verify_route_attestation_header(&tampered_hdr, &trusted, &BTreeSet::new(), None),
        Err(GatewayAttestationError::SignatureInvalid)
    ));

    // BiDi / control chars rejected.
    let mut bidi = golden_payload();
    bidi.upstream_provider = "together\u{202E}evil".to_owned();
    assert!(matches!(
        sign_route_attestation(&bidi, "gw-1", &sk),
        Err(GatewayAttestationError::UnsafeField { .. })
    ));

    // Oversized header rejected.
    let big = "A".repeat(MAX_ROUTE_ATTESTATION_HEADER_BYTES + 4);
    assert!(matches!(
        verify_route_attestation_header(&big, &trusted, &BTreeSet::new(), None),
        Err(GatewayAttestationError::HeaderTooLarge { .. })
    ));
}

#[test]
fn gateway_pack_admission_enforces_bulk_and_stream_caps() {
    assert!(evaluate_pack_job_admission(GatewayMode::Metered, true, 10).is_ok());
    assert!(evaluate_pack_job_admission(GatewayMode::Pack, false, 0).is_ok());
    assert!(evaluate_pack_job_admission(GatewayMode::Pack, false, 1).is_ok());
    assert!(matches!(
        evaluate_pack_job_admission(GatewayMode::Pack, true, 0),
        Err(GatewayAttestationError::PackBulkFanoutDenied)
    ));
    assert!(matches!(
        evaluate_pack_job_admission(GatewayMode::Pack, false, 2),
        Err(GatewayAttestationError::PackStreamLimitExceeded { active: 2, max: 2 })
    ));
}

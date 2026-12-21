use ed25519_dalek::{Signer, SigningKey};
use proptest::prelude::*;
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EvidenceTier, Oid, ProtoVersion,
    RepoHashAlgo, Sha384Digest, Verdict, VerificationEnvelope, VerificationStatus, VerifyLane,
};
use srx_verify::{
    CacheKey, DsseSignature, FailureAttribution, MAX_BUNDLE_JSON_BYTES, NonceReplayStore,
    OfflineProofBundle, SHARBH_VERIFY_PREDICATE_V1, SupplyChainError, TrustRoot, TrustRootSigner,
    VerifyReport, decode_base64_strict, dsse_pae, encode_base64, export_offline_proof_bundle,
    export_offline_proof_bundle_json, verify_offline_proof_bundle,
    verify_offline_proof_bundle_json,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

fn test_secret_matcher() -> &'static LinearSecretMatcher {
    static MATCHER: OnceLock<LinearSecretMatcher> = OnceLock::new();
    MATCHER.get_or_init(LinearSecretMatcher::new)
}

fn contains_forbidden_metadata_prefix(val: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "sk-",
        "ghp_",
        "AKIA",
        "BEGIN PRIVATE KEY",
        "BEGIN OPENSSH PRIVATE KEY",
    ];
    PREFIXES.iter().any(|p| val.contains(p))
}

fn make_report(metadata: BTreeMap<String, String>) -> VerifyReport {
    VerifyReport {
        envelope: VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: [1u8; 16],
            change_id: ChangeId([2u8; 16]),
            tree_oid: Oid {
                algo: RepoHashAlgo::Sha256,
                bytes: [3u8; 32],
            },
            pre_tree_sha384: Sha384Digest([5u8; 48]),
            post_tree_sha384: Sha384Digest([5u8; 48]),
            bucket: Bucket::Deterministic,
            tier: EvidenceTier::BoundedProof,
            status: VerificationStatus::Verified,
            verdict: Verdict::Pass,
            verifier_id: "srx-verify".to_owned(),
            tool_version: "0.1.0-alpha.2".to_owned(),
            eval_utc: "2026-12-21T00:00:00Z".to_owned(),
            duration_ms: 1,
            evidence_digest: ContentDigest([4u8; 32]),
            read_only_verified: true,
            summary: "test".to_owned(),
        },
        lane: VerifyLane::Lane0,
        assurance_rank: AssuranceRank::ScopedExecutedClean,
        disposition: Disposition::ShipEligible,
        attribution: FailureAttribution::NotApplicable,
        cache_key: CacheKey {
            tree_sha384: Sha384Digest([5u8; 48]),
            tool_id: "srx-verify".to_owned(),
            tool_version: "0.1.0-alpha.2".to_owned(),
            rule_pack_sha256: [4u8; 32],
            lane_config_sha256: [6u8; 32],
        },
        recorded_ns: 100,
        replay_tokens: Vec::new(),
        findings: Vec::new(),
        metadata,
    }
}

fn make_signer(seed: u8, key_id: &str, principal: &str) -> (SigningKey, TrustRootSigner) {
    let sk = SigningKey::from_bytes(&[seed; 32]);
    let entry = TrustRootSigner {
        key_id: key_id.to_owned(),
        principal_nfc: principal.to_owned(),
        public_key_bytes: sk.verifying_key().to_bytes().to_vec(),
    };
    (sk, entry)
}

fn make_trust_root(version: u64, quorum_m: u16, signers: Vec<TrustRootSigner>) -> TrustRoot {
    TrustRoot {
        version,
        not_before_ns: 10,
        expires_ns: 1_000,
        quorum_m,
        signers,
        revoked_key_ids: BTreeSet::new(),
    }
}

proptest! {
    #[test]
    fn base64_strict_round_trip(bytes in proptest::collection::vec(any::<u8>(), 0..=4_096)) {
        let encoded = encode_base64(&bytes);
        let decoded = decode_base64_strict(&encoded)
            .map_err(|e| TestCaseError::fail(format!("decode failed: {e}")))?;
        prop_assert_eq!(decoded, bytes.clone());

        if !encoded.is_empty() {
            let with_ws = format!(" {encoded}");
            prop_assert!(matches!(
                decode_base64_strict(&with_ws),
                Err(SupplyChainError::SignatureInvalid(_))
            ));
        }

        // Flipping trailing unused padding bits must fail strict canonical decoding.
        if encoded.ends_with("==") {
            let mut raw = encoded.into_bytes();
            let idx = raw.len() - 3;
            let ch = raw[idx];
            // Change 'A' (0) -> 'B' (1) or flip low bit inside standard alphabet index.
            let alt = match ch {
                b'A' => b'B',
                b'Q' => b'R',
                b'g' => b'h',
                b'w' => b'x',
                _ => b'B',
            };
            raw[idx] = alt;
            let tampered = String::from_utf8(raw)
                .map_err(|e| TestCaseError::fail(format!("utf8: {e}")))?;
            prop_assert!(matches!(
                decode_base64_strict(&tampered),
                Err(SupplyChainError::SignatureInvalid(_))
            ));
        } else if encoded.ends_with('=') {
            let mut raw = encoded.into_bytes();
            let idx = raw.len() - 2;
            let ch = raw[idx];
            let alt = if matches!(ch, b'A' | b'E' | b'I' | b'M' | b'Q' | b'U' | b'Y' | b'c' | b'g' | b'k' | b'o' | b's' | b'w' | b'0' | b'4' | b'8') {
                ch + 1
            } else {
                b'B'
            };
            raw[idx] = alt;
            let tampered = String::from_utf8(raw)
                .map_err(|e| TestCaseError::fail(format!("utf8: {e}")))?;
            prop_assert!(matches!(
                decode_base64_strict(&tampered),
                Err(SupplyChainError::SignatureInvalid(_))
            ));
        }
    }

    #[test]
    fn dsse_pae_prefix_and_collision_resistance(
        type_a in "[a-zA-Z0-9/+._ -]{0,64}",
        body_a in proptest::collection::vec(any::<u8>(), 0..=128),
        type_b in "[a-zA-Z0-9/+._ -]{0,64}",
        body_b in proptest::collection::vec(any::<u8>(), 0..=128),
    ) {
        let pae_a = dsse_pae(&type_a, &body_a);
        let pae_b = dsse_pae(&type_b, &body_b);
        prop_assert!(pae_a.starts_with(b"DSSEv1 "));
        if (type_a.as_str(), body_a.as_slice()) != (type_b.as_str(), body_b.as_slice()) {
            prop_assert_ne!(pae_a, pae_b);
        } else {
            prop_assert_eq!(pae_a, pae_b);
        }
    }

    #[test]
    fn offline_bundle_round_trip_and_single_byte_tamper_proptest(
        artifact_sha256 in any::<[u8; 32]>(),
        nonce in "[a-zA-Z0-9_-]{8,32}",
        meta_val in "[a-zA-Z0-9._-]{0,32}",
        flip_idx in 0usize..256usize,
    ) {
        let matcher = test_secret_matcher();
        prop_assume!(
            !contains_forbidden_metadata_prefix(&meta_val)
                && !matches!(matcher.scan(nonce.as_bytes()), ScrubStatus::SecretFound { .. })
                && !matches!(matcher.scan(meta_val.as_bytes()), ScrubStatus::SecretFound { .. })
        );
        let mut meta = BTreeMap::new();
        meta.insert("lane_label".to_owned(), meta_val);
        let report = make_report(meta);
        let (sk, entry) = make_signer(11, "k1", "ci-bot");
        let root = make_trust_root(1, 1, vec![entry]);

        let json = export_offline_proof_bundle_json(
            &report,
            "srx-artifact.tar.zst",
            artifact_sha256,
            &nonce,
            root,
            &[("k1", &sk)],
        )
        .map_err(|e| TestCaseError::fail(format!("export failed: {e}")))?;

        let mut replay = NonceReplayStore::new(16);
        let rec = verify_offline_proof_bundle_json(
            &json,
            artifact_sha256,
            1,
            500,
            true,
            false,
            &mut replay,
        )
        .map_err(|e| TestCaseError::fail(format!("verify failed: {e}")))?;
        prop_assert_eq!(rec.artifact_sha256, artifact_sha256);
        prop_assert_eq!(rec.predicate_type, SHARBH_VERIFY_PREDICATE_V1);
        prop_assert_eq!(rec.signer_identity, "ci-bot");
        prop_assert!(rec.offline_verified);

        let mut tampered: OfflineProofBundle = serde_json::from_slice(&json)
            .map_err(|e| TestCaseError::fail(format!("parse bundle: {e}")))?;
        let mut payload = decode_base64_strict(&tampered.envelope.payload)
            .map_err(|e| TestCaseError::fail(format!("decode payload: {e}")))?;
        let idx = flip_idx % payload.len();
        payload[idx] ^= 0x01;
        tampered.envelope.payload = encode_base64(&payload);

        let mut fresh_replay = NonceReplayStore::new(16);
        prop_assert!(matches!(
            verify_offline_proof_bundle(
                &tampered,
                artifact_sha256,
                1,
                500,
                true,
                false,
                &mut fresh_replay
            ),
            Err(SupplyChainError::SignatureInvalid(_))
        ));
    }
}

#[test]
fn v_test_22_whitespace_mutation_after_signing_rejected() {
    let report = make_report(BTreeMap::new());
    let (sk, entry) = make_signer(1, "k1", "alice");
    let root = make_trust_root(1, 1, vec![entry]);
    let artifact = [0xabu8; 32];
    let bundle = export_offline_proof_bundle(
        &report,
        "sharbh-bin",
        artifact,
        "nonce-ws-1",
        root,
        &[("k1", &sk)],
    )
    .unwrap_or_else(|e| panic!("export: {e}"));

    let mut mutated = bundle.clone();
    let mut payload =
        decode_base64_strict(&mutated.envelope.payload).unwrap_or_else(|e| panic!("decode: {e}"));
    // Append a trailing ASCII space: JSON remains semantically identical!
    payload.push(b' ');
    mutated.envelope.payload = encode_base64(&payload);

    let mut replay = NonceReplayStore::new(16);
    assert!(matches!(
        verify_offline_proof_bundle(&mutated, artifact, 1, 500, true, false, &mut replay),
        Err(SupplyChainError::SignatureInvalid(_))
    ));
    // Rejected bundle must NOT consume the replay nonce.
    assert!(!replay.contains("nonce-ws-1"));
    assert!(
        verify_offline_proof_bundle(&bundle, artifact, 1, 500, true, false, &mut replay).is_ok()
    );
}

#[test]
fn v_test_22_replay_nonce_rejected_and_unauthenticated_cannot_poison() {
    let report = make_report(BTreeMap::new());
    let (sk, entry) = make_signer(2, "k1", "alice");
    let root = make_trust_root(1, 1, vec![entry]);
    let artifact = [0xcdu8; 32];
    let bundle = export_offline_proof_bundle(
        &report,
        "sharbh-bin",
        artifact,
        "nonce-replay-1",
        root,
        &[("k1", &sk)],
    )
    .unwrap_or_else(|e| panic!("export: {e}"));

    let mut replay = NonceReplayStore::new(16);
    let mut forged = bundle.clone();
    forged.envelope.signatures[0].sig = encode_base64(&[0u8; 64]);
    assert!(matches!(
        verify_offline_proof_bundle(&forged, artifact, 1, 500, true, false, &mut replay),
        Err(SupplyChainError::SignatureInvalid(_))
    ));
    assert!(replay.is_empty());

    assert!(
        verify_offline_proof_bundle(&bundle, artifact, 1, 500, true, false, &mut replay).is_ok()
    );
    assert!(matches!(
        verify_offline_proof_bundle(&bundle, artifact, 1, 500, true, false, &mut replay),
        Err(SupplyChainError::ReplayDetected(_))
    ));
}

#[test]
fn v_inv_14_airgap_forbids_online_tlog_and_non_offline_bundles() {
    let report = make_report(BTreeMap::new());
    let (sk, entry) = make_signer(3, "k1", "alice");
    let root = make_trust_root(1, 1, vec![entry]);
    let artifact = [0x11u8; 32];
    let bundle = export_offline_proof_bundle(
        &report,
        "sharbh-bin",
        artifact,
        "nonce-airgap-1",
        root,
        &[("k1", &sk)],
    )
    .unwrap_or_else(|e| panic!("export: {e}"));

    let mut replay = NonceReplayStore::new(16);
    assert!(matches!(
        verify_offline_proof_bundle(&bundle, artifact, 1, 500, true, true, &mut replay),
        Err(SupplyChainError::NetworkForbiddenInAirgap)
    ));

    let mut online_bundle = bundle;
    online_bundle.offline_only = false;
    assert!(matches!(
        verify_offline_proof_bundle(&online_bundle, artifact, 1, 500, true, false, &mut replay),
        Err(SupplyChainError::NetworkForbiddenInAirgap)
    ));
}

#[test]
fn v_inv_15_trust_root_quorum_sod_rollback_expiry_and_revocation() {
    let report = make_report(BTreeMap::new());
    let artifact = [0x22u8; 32];
    let (sk1, e1) = make_signer(4, "k1", "alice");
    let (sk2, e2) = make_signer(5, "k2", "bob");
    let root = make_trust_root(3, 2, vec![e1.clone(), e2.clone()]);

    let bundle = export_offline_proof_bundle(
        &report,
        "sharbh-bin",
        artifact,
        "nonce-quorum-1",
        root,
        &[("k1", &sk1), ("k2", &sk2)],
    )
    .unwrap_or_else(|e| panic!("export 2-of-2: {e}"));

    let mut replay = NonceReplayStore::new(16);
    let rec = verify_offline_proof_bundle(&bundle, artifact, 2, 500, true, false, &mut replay)
        .unwrap_or_else(|e| panic!("verify 2-of-2: {e}"));
    assert_eq!(rec.signer_identity, "alice,bob");
    assert_eq!(rec.trust_root_version, 3);

    // Rollback rejected.
    let mut r1 = NonceReplayStore::new(16);
    assert!(matches!(
        verify_offline_proof_bundle(&bundle, artifact, 4, 500, true, false, &mut r1),
        Err(SupplyChainError::RollbackDetected { seen: 4, got: 3 })
    ));

    // Expired timestamp rejected.
    assert!(matches!(
        verify_offline_proof_bundle(&bundle, artifact, 3, 2_000, true, false, &mut r1),
        Err(SupplyChainError::ExpiredTrustRoot(_))
    ));

    // Revoked signer rejected.
    let mut revoked_bundle = bundle.clone();
    revoked_bundle
        .trust_root
        .revoked_key_ids
        .insert("k2".to_owned());
    assert!(matches!(
        verify_offline_proof_bundle(&revoked_bundle, artifact, 3, 500, true, false, &mut r1),
        Err(SupplyChainError::RevokedSigner(id)) if id == "k2"
    ));

    // 1 valid + 1 forged signature in same envelope must fail closed.
    let mut mixed_bundle = bundle;
    mixed_bundle.envelope.signatures[1] = DsseSignature {
        keyid: "k2".to_owned(),
        sig: encode_base64(&[0x55u8; 64]),
    };
    assert!(matches!(
        verify_offline_proof_bundle(&mixed_bundle, artifact, 3, 500, true, false, &mut r1),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    // Same principal across two distinct keys fails SoD.
    let (sk2_dup, e2_dup) = make_signer(6, "k2", "alice");
    let sod_root = make_trust_root(3, 2, vec![e1, e2_dup]);
    let sod_bundle = export_offline_proof_bundle(
        &report,
        "sharbh-bin",
        artifact,
        "nonce-sod-1",
        sod_root,
        &[("k1", &sk1), ("k2", &sk2_dup)],
    )
    .unwrap_or_else(|e| panic!("export sod: {e}"));
    assert!(matches!(
        verify_offline_proof_bundle(&sod_bundle, artifact, 3, 500, true, false, &mut r1),
        Err(SupplyChainError::SodViolation(_))
    ));

    // Artifact SHA-256 mismatch rejected.
    assert!(matches!(
        verify_offline_proof_bundle(&sod_bundle, [0x99u8; 32], 3, 500, true, false, &mut r1),
        Err(SupplyChainError::SodViolation(_))
    ));
    let good_single_root = make_trust_root(1, 1, vec![e2]);
    let good_single = export_offline_proof_bundle(
        &report,
        "sharbh-bin",
        artifact,
        "nonce-mismatch-1",
        good_single_root,
        &[("k2", &sk2)],
    )
    .unwrap_or_else(|e| panic!("export single: {e}"));
    assert!(matches!(
        verify_offline_proof_bundle(&good_single, [0x99u8; 32], 1, 500, true, false, &mut r1),
        Err(SupplyChainError::SignatureInvalid(_))
    ));
}

#[test]
fn v_inv_21_zero_raw_prompts_and_secrets_in_exported_bundle() {
    let (sk, entry) = make_signer(8, "k1", "alice");
    let root = make_trust_root(1, 1, vec![entry]);
    let artifact = [0x33u8; 32];

    for (k, v) in [
        ("raw_prompt", "user secret instruction"),
        ("system_prompt", "internal prompt"),
        ("note", "token=sk-proj-secret123456"),
    ] {
        let mut meta = BTreeMap::new();
        meta.insert(k.to_owned(), v.to_owned());
        let report = make_report(meta);
        assert!(matches!(
            export_offline_proof_bundle(
                &report,
                "sharbh-bin",
                artifact,
                "nonce-hygiene-1",
                root.clone(),
                &[("k1", &sk)],
            ),
            Err(SupplyChainError::SignatureInvalid(_))
        ));
    }

    // Even if signed directly bypassing export helper, verify_offline_proof_bundle rejects it.
    let raw_stmt = serde_json::json!({
        "_type": "https://in-toto.io/Statement/v1",
        "subject": [{
            "name": "sharbh-bin",
            "digest": { "sha256": "33".repeat(32) }
        }],
        "predicateType": SHARBH_VERIFY_PREDICATE_V1,
        "predicate": {
            "change_id_hex": "02".repeat(16),
            "tree_oid_hex": "03".repeat(32),
            "lane": "Lane0",
            "disposition": "ShipEligible",
            "eval_utc": "2026-12-21T00:00:00Z",
            "replay_nonce": "nonce-bypass-1",
            "findings_count": 0,
            "metadata": { "raw_prompt": "leaked" }
        }
    });
    let payload_bytes = serde_json::to_vec(&raw_stmt).unwrap_or_else(|e| panic!("json: {e}"));
    let pae = dsse_pae("application/vnd.in-toto+json", &payload_bytes);
    let sig = sk.sign(&pae);
    let crafted = OfflineProofBundle {
        schema_version: 1,
        trust_root: root,
        envelope: srx_verify::DsseEnvelope {
            payload_type: "application/vnd.in-toto+json".to_owned(),
            payload: encode_base64(&payload_bytes),
            signatures: vec![DsseSignature {
                keyid: "k1".to_owned(),
                sig: encode_base64(&sig.to_bytes()),
            }],
        },
        offline_only: true,
    };
    let mut replay = NonceReplayStore::new(16);
    assert!(matches!(
        verify_offline_proof_bundle(&crafted, artifact, 1, 500, true, false, &mut replay),
        Err(SupplyChainError::SignatureInvalid(_))
    ));
}

#[test]
fn cli_self_test_exercises_dsse_intoto() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_srx-verify"))
        .arg("--self-test")
        .output()
        .unwrap_or_else(|e| panic!("run srx-verify --self-test: {e}"));
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("srx-verify self-test OK"));
    assert!(stdout.contains("dsse_intoto=pass"));
}

#[test]
fn offline_bundle_rejects_oversized_json_and_linear_matcher_secrets() {
    let oversized = vec![b' '; MAX_BUNDLE_JSON_BYTES + 1];
    let mut replay = NonceReplayStore::new(4);
    assert!(matches!(
        verify_offline_proof_bundle_json(&oversized, [0u8; 32], 0, 500, true, false, &mut replay),
        Err(SupplyChainError::SignatureInvalid(_))
    ));

    let (sk, entry) = make_signer(9, "k1", "alice");
    let root = make_trust_root(1, 1, vec![entry]);
    for val in [
        "token=github_pat_abcdefghijklmnopqrstuv",
        "token=xoxb-1234567890-abcdefghij",
        "token=gho_1234567890abcdefghij",
    ] {
        let mut meta = BTreeMap::new();
        meta.insert("note".to_owned(), val.to_owned());
        let report = make_report(meta);
        assert!(matches!(
            export_offline_proof_bundle(
                &report,
                "sharbh-bin",
                [0x44u8; 32],
                "nonce-secret-1",
                root.clone(),
                &[("k1", &sk)],
            ),
            Err(SupplyChainError::SignatureInvalid(_))
        ));
    }
}

#[test]
fn v_inv_21_rejects_short_secret_prefix_sk_in_metadata() {
    let (sk, entry) = make_signer(12, "k1", "ci-bot");
    let root = make_trust_root(1, 1, vec![entry]);
    let mut meta = BTreeMap::new();
    meta.insert("lane_label".to_owned(), "sk-".to_owned());
    let report = make_report(meta);
    assert!(matches!(
        export_offline_proof_bundle_json(
            &report,
            "srx-artifact.tar.zst",
            [0u8; 32],
            "nonce-sk-prefix",
            root,
            &[("k1", &sk)],
        ),
        Err(SupplyChainError::SignatureInvalid(_))
    ));
}

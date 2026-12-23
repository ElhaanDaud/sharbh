#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hardening tests for cryptographic biometric assertions, single-use receipts,
//! offline/TV plan dispatch guard, push-box replay/expiry, stylus validation, and echo bounds.

use ed25519_dalek::{Signer, SigningKey};
use ring::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair};
use srx_mobile::{
    ApprovalDecision, ApprovalReceipt, ApprovalVerifier, BiometricAssertion, EncryptedPushBox,
    HardwareSig, MAX_PREDICTIVE_CONFIRMED_BYTES, MAX_PREDICTIVE_SPECULATIVE_BYTES,
    MAX_STYLUS_POINTS_PER_STROKE, MobileApprovalCard, MobileError, PairingGuard,
    PredictiveTerminalState, PushBoxDecryptor, PushEventKind, StylusPoint, StylusQueue,
    StylusStroke, SurfaceKind, approval_receipt_digest, biometric_assertion_digest,
};
use srx_proto::{ContentDigest, SessionId, Sha256Digest};

#[allow(clippy::too_many_arguments)]
fn seal_test_push_box(
    box_id: [u8; 16],
    device_id: [u8; 16],
    sender: &SigningKey,
    aead_key: &[u8; 32],
    nonce: [u8; 12],
    expires_ns: i64,
    kind: PushEventKind,
    payload: &[u8],
) -> Result<EncryptedPushBox, Box<dyn std::error::Error>> {
    let mut pb = EncryptedPushBox {
        version: 1,
        box_id,
        device_id,
        sender_node_id: sender.verifying_key().to_bytes(),
        sender_ephemeral_x25519: [0u8; 32],
        nonce,
        expires_ns,
        ciphertext: Vec::new(),
        ed25519_sig: [0u8; 64],
    };
    let mut aad = Vec::with_capacity(1 + 16 + 32 + 16 + 8);
    aad.push(pb.version);
    aad.extend_from_slice(&pb.box_id);
    aad.extend_from_slice(&pb.sender_node_id);
    aad.extend_from_slice(&pb.device_id);
    aad.extend_from_slice(&pb.expires_ns.to_le_bytes());

    let mut in_out = Vec::with_capacity(1 + payload.len());
    in_out.push(kind as u8);
    in_out.extend_from_slice(payload);

    let unbound =
        UnboundKey::new(&CHACHA20_POLY1305, aead_key).map_err(|_| "invalid test AEAD key")?;
    let key = LessSafeKey::new(unbound);
    key.seal_in_place_append_tag(
        Nonce::assume_unique_for_key(nonce),
        Aad::from(&aad),
        &mut in_out,
    )
    .map_err(|_| "AEAD seal failed")?;
    pb.ciphertext = in_out;

    let mut msg = aad;
    msg.extend_from_slice(&pb.ciphertext);
    pb.ed25519_sig = sender.sign(&msg).to_bytes();
    Ok(pb)
}

#[test]
fn biometric_assertion_verified_ed25519_and_p256_and_action_digest_binding()
-> Result<(), Box<dyn std::error::Error>> {
    let guard = PairingGuard::new();
    let now_ns = 1_000_000i64;
    let action = [0x44u8; 32];
    let other_action = [0x55u8; 32];
    let card = MobileApprovalCard {
        request_id: [1u8; 16],
        scope_summary: "Push release tag".to_owned(),
        impacted_files: 1,
        impacted_symbols: 1,
        prompt_options: vec!["Approve".to_owned(), "Deny".to_owned()],
        risk_badge: "Non-Reversible".to_owned(),
        reversible: false,
    };

    // Ed25519 assertion succeeds on matching digest and rejects mismatch.
    let ed_sk = SigningKey::from_bytes(&[19u8; 32]);
    let ed_pk = ed_sk.verifying_key().to_bytes();
    let mut ed_assertion = BiometricAssertion {
        device_id: [7u8; 16],
        action_digest: action,
        expires_ns: now_ns + 5_000,
        signature: HardwareSig::Ed25519([0u8; 64]),
    };
    ed_assertion.signature = HardwareSig::Ed25519(
        ed_sk
            .sign(&biometric_assertion_digest(&ed_assertion))
            .to_bytes(),
    );
    ApprovalVerifier::authorize_action_verified(
        &guard,
        &card,
        action,
        Some(&ed_assertion),
        Some(&ed_pk),
        true,
        false,
        now_ns,
    )?;
    assert_eq!(
        ApprovalVerifier::authorize_action_verified(
            &guard,
            &card,
            other_action,
            Some(&ed_assertion),
            Some(&ed_pk),
            true,
            false,
            now_ns,
        ),
        Err(MobileError::InvalidSignature)
    );

    // P-256 assertion verifies cleanly via ring.
    let rng = SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng)
        .map_err(|_| "generate p256")?;
    let kp = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, pkcs8.as_ref(), &rng)
        .map_err(|_| "parse p256")?;
    let mut p256_assertion = BiometricAssertion {
        device_id: [8u8; 16],
        action_digest: action,
        expires_ns: now_ns + 5_000,
        signature: HardwareSig::EcdsaP256Der(Vec::new()),
    };
    let sig = kp
        .sign(&rng, &biometric_assertion_digest(&p256_assertion))
        .map_err(|_| "sign p256")?;
    p256_assertion.signature = HardwareSig::EcdsaP256Der(sig.as_ref().to_vec());
    ApprovalVerifier::verify_biometric_assertion(
        &guard,
        &p256_assertion,
        action,
        kp.public_key().as_ref(),
        now_ns,
    )?;
    Ok(())
}

#[test]
fn approval_receipt_single_use_replay_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let mut guard = PairingGuard::new();
    let sk = SigningKey::from_bytes(&[23u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let mut receipt = ApprovalReceipt {
        receipt_id: [1u8; 16],
        host_node_id: [2u8; 32],
        device_id: [3u8; 16],
        session_id: SessionId([4u8; 16]),
        request_id: [5u8; 16],
        challenge_nonce: [6u8; 32],
        card_display_digest: Sha256Digest([7u8; 32]),
        action_digest: ContentDigest([8u8; 32]),
        decision: ApprovalDecision::ApproveOnce,
        expires_ns: 9_000_000,
        signature: HardwareSig::Ed25519([0u8; 64]),
    };
    receipt.signature =
        HardwareSig::Ed25519(sk.sign(&approval_receipt_digest(&receipt)).to_bytes());

    ApprovalVerifier::verify_receipt_once(&mut guard, &receipt, &pk, 1_000)?;
    assert_eq!(
        ApprovalVerifier::verify_receipt_once(&mut guard, &receipt, &pk, 1_001),
        Err(MobileError::NonceReplayed)
    );
    Ok(())
}

#[test]
fn ver_surf_61_offline_and_tv_plan_dispatch_blocked() {
    assert_eq!(
        ApprovalVerifier::guard_plan_dispatch(true, SurfaceKind::TvKiosk, true),
        Err(MobileError::TvRemoteConfirmRejected)
    );
    assert_eq!(
        ApprovalVerifier::guard_plan_dispatch(false, SurfaceKind::Mobile, true),
        Err(MobileError::OfflineApprovalRequiresLiveNonce)
    );
    assert_eq!(
        ApprovalVerifier::guard_plan_dispatch(true, SurfaceKind::Mobile, false),
        Err(MobileError::BiometricRequired)
    );
    assert!(ApprovalVerifier::guard_plan_dispatch(true, SurfaceKind::Mobile, true).is_ok());
}

#[test]
fn push_box_decrypt_verified_enforces_sender_device_expiry_and_replay()
-> Result<(), Box<dyn std::error::Error>> {
    let sender = SigningKey::from_bytes(&[31u8; 32]);
    let sender_pk = sender.verifying_key().to_bytes();
    let other_sender = [99u8; 32];
    let device_id = [12u8; 16];
    let other_device = [13u8; 16];
    let aead_key = [42u8; 32];
    let pb = seal_test_push_box(
        [1u8; 16],
        device_id,
        &sender,
        &aead_key,
        [2u8; 12],
        5_000,
        PushEventKind::Permission,
        b"approve?",
    )?;

    let mut dec = PushBoxDecryptor::new();
    // Wrong sender, wrong device, expired clock all fail closed.
    assert_eq!(
        dec.decrypt_verified(&pb, &aead_key, &other_sender, device_id, 1_000),
        Err(MobileError::InvalidSignature)
    );
    assert_eq!(
        dec.decrypt_verified(&pb, &aead_key, &sender_pk, other_device, 1_000),
        Err(MobileError::InvalidSignature)
    );
    assert_eq!(
        dec.decrypt_verified(&pb, &aead_key, &sender_pk, device_id, 5_000),
        Err(MobileError::PairingExpired)
    );

    // Valid decrypt succeeds once, replay fails closed.
    let (kind, body) = dec.decrypt_verified(&pb, &aead_key, &sender_pk, device_id, 1_000)?;
    assert_eq!(kind, PushEventKind::Permission);
    assert_eq!(body, b"approve?");
    assert_eq!(
        dec.decrypt_verified(&pb, &aead_key, &sender_pk, device_id, 1_001),
        Err(MobileError::NonceReplayed)
    );
    Ok(())
}

#[test]
fn stylus_validation_rejects_nan_and_oversized_and_predictive_terminal_bounds()
-> Result<(), Box<dyn std::error::Error>> {
    let mut sq = StylusQueue::new();
    let bad_nan = StylusStroke {
        stroke_id: 1,
        doc_ref: "doc".to_owned(),
        points: vec![StylusPoint {
            x_px: f32::NAN,
            y_px: 0.0,
            pressure: 0.5,
            tilt_x_deg: 0.0,
            tilt_y_deg: 0.0,
            timestamp_ns: 1,
        }],
    };
    assert!(sq.push_validated(bad_nan).is_err());

    let oversized = StylusStroke {
        stroke_id: 2,
        doc_ref: "doc".to_owned(),
        points: vec![
            StylusPoint {
                x_px: 1.0,
                y_px: 2.0,
                pressure: 0.5,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                timestamp_ns: 1,
            };
            MAX_STYLUS_POINTS_PER_STROKE + 1
        ],
    };
    assert!(sq.push_validated(oversized).is_err());

    let valid = StylusStroke {
        stroke_id: 3,
        doc_ref: "doc".to_owned(),
        points: vec![StylusPoint {
            x_px: 1.0,
            y_px: 2.0,
            pressure: 0.5,
            tilt_x_deg: 0.0,
            tilt_y_deg: 0.0,
            timestamp_ns: 1,
        }],
    };
    assert!(sq.push_validated(valid)?);

    // Predictive terminal caps speculative and confirmed buffers on UTF-8 boundaries.
    let mut term = PredictiveTerminalState::default();
    let big_spec = "a".repeat(MAX_PREDICTIVE_SPECULATIVE_BYTES + 100);
    term.push_speculative(&big_spec);
    assert_eq!(term.speculative.len(), MAX_PREDICTIVE_SPECULATIVE_BYTES);

    let big_conf = "é".repeat(MAX_PREDICTIVE_CONFIRMED_BYTES);
    let _ = term.reconcile_daemon_echo(&big_conf);
    assert!(term.confirmed.len() <= MAX_PREDICTIVE_CONFIRMED_BYTES);
    assert!(term.speculative.is_empty());
    Ok(())
}

#[test]
fn pairing_ttl_zero_ids_hints_and_card_controls_rejected() -> Result<(), Box<dyn std::error::Error>>
{
    use srx_mobile::{MAX_APPROVAL_TTL_NS, PairingTicket, PeerRole, pairing_ticket_signing_bytes};

    let mut guard = PairingGuard::new();
    let now_ns = 1_000_000i64;
    let host = SigningKey::from_bytes(&[71u8; 32]);

    // Pairing hints reject whitespace, backslash, BiDi, and %00/%25/%5c.
    for bad_hint in [
        "wss://relay host/a",
        "wss://relay\\a",
        "wss://relay\u{200B}host/a",
        "wss://relay/a%00b",
        "wss://relay/a%25b",
        "wss://relay/a%5cb",
    ] {
        let mut ticket = PairingTicket {
            ticket_id: [1u8; 16],
            host_node_id: host.verifying_key().to_bytes(),
            intended_surface: SurfaceKind::Mobile,
            max_role: PeerRole::Operator,
            lan_hint: Some(bad_hint.to_owned()),
            relay_hint: None,
            nonce: [7u8; 32],
            expires_ns: now_ns + 10_000,
            host_sig: [0u8; 64],
        };
        ticket.host_sig = host.sign(&pairing_ticket_signing_bytes(&ticket)).to_bytes();
        assert_eq!(
            guard.accept_ticket(&ticket, now_ns),
            Err(MobileError::SecretBlocked),
            "expected SecretBlocked for {bad_hint}"
        );
    }

    // check_and_mark_receipt_until enforces MAX_APPROVAL_TTL_NS.
    assert_eq!(
        guard.check_and_mark_receipt_until(
            [1u8; 16],
            [2u8; 32],
            now_ns + MAX_APPROVAL_TTL_NS + 1,
            now_ns,
        ),
        Err(MobileError::PairingExpired)
    );
    assert_eq!(
        guard.check_and_mark_receipt_until([1u8; 16], [2u8; 32], now_ns, now_ns),
        Err(MobileError::PairingExpired)
    );

    // validate_card rejects zero request_id and control/BiDi chars.
    let zero_id_card = MobileApprovalCard {
        request_id: [0u8; 16],
        scope_summary: "Push".to_owned(),
        impacted_files: 1,
        impacted_symbols: 1,
        prompt_options: vec!["Approve".to_owned()],
        risk_badge: "High".to_owned(),
        reversible: false,
    };
    assert_eq!(
        ApprovalVerifier::validate_card(&zero_id_card),
        Err(MobileError::BlastRadiusMissing)
    );
    let bidi_card = MobileApprovalCard {
        request_id: [1u8; 16],
        scope_summary: "Push\u{202E}main".to_owned(),
        ..zero_id_card
    };
    assert!(ApprovalVerifier::validate_card(&bidi_card).is_err());

    // verify_receipt rejects zero IDs/challenge and excessive TTL.
    let sk = SigningKey::from_bytes(&[73u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let mut receipt = ApprovalReceipt {
        receipt_id: [0u8; 16],
        host_node_id: [2u8; 32],
        device_id: [3u8; 16],
        session_id: SessionId([4u8; 16]),
        request_id: [5u8; 16],
        challenge_nonce: [6u8; 32],
        card_display_digest: Sha256Digest([7u8; 32]),
        action_digest: ContentDigest([8u8; 32]),
        decision: ApprovalDecision::ApproveOnce,
        expires_ns: now_ns + 5_000,
        signature: HardwareSig::Ed25519([0u8; 64]),
    };
    receipt.signature =
        HardwareSig::Ed25519(sk.sign(&approval_receipt_digest(&receipt)).to_bytes());
    assert_eq!(
        ApprovalVerifier::verify_receipt(&guard, &receipt, &pk, now_ns),
        Err(MobileError::InvalidSignature)
    );
    receipt.receipt_id = [1u8; 16];
    receipt.expires_ns = now_ns + MAX_APPROVAL_TTL_NS + 1;
    receipt.signature =
        HardwareSig::Ed25519(sk.sign(&approval_receipt_digest(&receipt)).to_bytes());
    assert_eq!(
        ApprovalVerifier::verify_receipt(&guard, &receipt, &pk, now_ns),
        Err(MobileError::PairingExpired)
    );

    // verify_biometric_assertion rejects zero device_id, zero digest, and excessive TTL.
    let mut assertion = BiometricAssertion {
        device_id: [0u8; 16],
        action_digest: [9u8; 32],
        expires_ns: now_ns + 5_000,
        signature: HardwareSig::Ed25519([1u8; 64]),
    };
    assert_eq!(
        ApprovalVerifier::verify_biometric_assertion(&guard, &assertion, [9u8; 32], &pk, now_ns),
        Err(MobileError::InvalidSignature)
    );
    assertion.device_id = [3u8; 16];
    assert_eq!(
        ApprovalVerifier::verify_biometric_assertion(&guard, &assertion, [0u8; 32], &pk, now_ns),
        Err(MobileError::InvalidSignature)
    );
    assertion.expires_ns = now_ns + MAX_APPROVAL_TTL_NS + 1;
    assert_eq!(
        ApprovalVerifier::verify_biometric_assertion(&guard, &assertion, [9u8; 32], &pk, now_ns),
        Err(MobileError::PairingExpired)
    );
    Ok(())
}

#[test]
fn draft_store_push_box_stylus_tv_and_strict_serde_hardening()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_mobile::{
        MAX_ENCRYPTED_DRAFT_STORE_BYTES, MAX_STYLUS_DOC_REF_BYTES, OfflineDraftQueue,
        StaticX25519Key, TvFocusController, TvResolution, TvSafeArea,
    };
    use srx_proto::IdempotencyKey;

    // Draft store rejects zero key and oversize blob, and detects conflicting idempotency key reuse.
    let mut drafts = OfflineDraftQueue::new();
    assert_eq!(
        drafts.seal_encrypted_drafts(&[0u8; 32]),
        Err(MobileError::InvalidSignature)
    );
    assert_eq!(
        drafts.open_encrypted_drafts(&[0u8; 64], &[0u8; 32]),
        Err(MobileError::InvalidSignature)
    );
    assert!(
        drafts
            .open_encrypted_drafts(&vec![0u8; MAX_ENCRYPTED_DRAFT_STORE_BYTES + 1], &[1u8; 32])
            .is_err()
    );
    let key = IdempotencyKey([5u8; 16]);
    assert_eq!(drafts.enqueue(key, "alpha", false)?, 1);
    assert_eq!(drafts.enqueue(key, "alpha", false)?, 1);
    assert_eq!(
        drafts.enqueue(key, "beta", false),
        Err(MobileError::NonceReplayed)
    );

    // PushBoxDecryptor rejects zero AEAD key, zero box_id, and zero nonce.
    let sender = SigningKey::from_bytes(&[81u8; 32]);
    let sender_pk = sender.verifying_key().to_bytes();
    let mut dec = PushBoxDecryptor::new();
    let pb = seal_test_push_box(
        [1u8; 16],
        [2u8; 16],
        &sender,
        &[3u8; 32],
        [4u8; 12],
        5_000,
        PushEventKind::Turn,
        b"hi",
    )?;
    assert_eq!(
        dec.decrypt(&pb, &[0u8; 32]),
        Err(MobileError::InvalidSignature)
    );
    let mut zero_box = pb.clone();
    zero_box.box_id = [0u8; 16];
    assert_eq!(
        dec.decrypt(&zero_box, &[3u8; 32]),
        Err(MobileError::InvalidSignature)
    );
    let mut zero_nonce = pb;
    zero_nonce.nonce = [0u8; 12];
    assert_eq!(
        dec.decrypt(&zero_nonce, &[3u8; 32]),
        Err(MobileError::InvalidSignature)
    );
    let dev_x = StaticX25519Key::from_secret_bytes([9u8; 32]);
    let v2_zero_id = EncryptedPushBox {
        version: 2,
        box_id: [0u8; 16],
        device_id: [2u8; 16],
        sender_node_id: sender_pk,
        sender_ephemeral_x25519: [7u8; 32],
        nonce: [4u8; 12],
        expires_ns: 5_000,
        ciphertext: Vec::new(),
        ed25519_sig: [0u8; 64],
    };
    assert_eq!(
        dec.decrypt_x25519(&v2_zero_id, &dev_x, &sender_pk, [2u8; 16], 1_000),
        Err(MobileError::InvalidSignature)
    );

    // StylusQueue validates doc_ref bounds, traversal, BiDi, non-empty points, pressure, and timestamp.
    let mut sq = StylusQueue::new();
    let ok_pt = StylusPoint {
        x_px: 1.0,
        y_px: 2.0,
        pressure: 0.5,
        tilt_x_deg: 0.0,
        tilt_y_deg: 0.0,
        timestamp_ns: 1,
    };
    assert!(!sq.push(StylusStroke {
        stroke_id: 1,
        doc_ref: "doc".to_owned(),
        points: Vec::new(),
    }));
    for bad in [
        StylusStroke {
            stroke_id: 2,
            doc_ref: "d".repeat(MAX_STYLUS_DOC_REF_BYTES + 1),
            points: vec![ok_pt.clone()],
        },
        StylusStroke {
            stroke_id: 3,
            doc_ref: "../secret".to_owned(),
            points: vec![ok_pt.clone()],
        },
        StylusStroke {
            stroke_id: 4,
            doc_ref: "doc\u{200B}1".to_owned(),
            points: vec![ok_pt.clone()],
        },
        StylusStroke {
            stroke_id: 5,
            doc_ref: "doc".to_owned(),
            points: Vec::new(),
        },
        StylusStroke {
            stroke_id: 6,
            doc_ref: "doc".to_owned(),
            points: vec![StylusPoint {
                pressure: 1.5,
                ..ok_pt.clone()
            }],
        },
        StylusStroke {
            stroke_id: 7,
            doc_ref: "doc".to_owned(),
            points: vec![StylusPoint {
                timestamp_ns: -1,
                ..ok_pt
            }],
        },
    ] {
        assert!(sq.push_validated(bad).is_err());
    }

    // TvFocusController clamps overscan to 5..=25%.
    let tv_high = TvFocusController::new(
        TvSafeArea {
            resolution: TvResolution::P1080,
            overscan_margin_pct: 99,
        },
        2,
        2,
    );
    assert_eq!(tv_high.safe_area.overscan_margin_pct, 25);

    // Strict serde rejects unknown JSON fields.
    let bad_card = br#"{"request_id":[1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"scope_summary":"s","impacted_files":1,"impacted_symbols":1,"prompt_options":["ok"],"risk_badge":"Low","reversible":true,"extra":42}"#;
    assert!(serde_json::from_slice::<MobileApprovalCard>(bad_card).is_err());
    Ok(())
}

#[test]
fn pairing_receipt_and_push_box_reject_zero_ids_excessive_grant_ttl_and_bidi_scope()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_mobile::{
        MAX_SESSION_GRANT_TTL_SECS, PairingTicket, PeerRole, pairing_ticket_signing_bytes,
    };

    let mut guard = PairingGuard::new();
    assert_eq!(
        guard.check_and_mark_receipt([0u8; 16], [1u8; 32]),
        Err(MobileError::InvalidSignature)
    );
    assert_eq!(
        guard.check_and_mark_receipt([1u8; 16], [0u8; 32]),
        Err(MobileError::InvalidSignature)
    );
    guard.revoke_device([0u8; 16]);
    assert!(!guard.is_revoked(&[0u8; 16]));

    let sk = SigningKey::from_bytes(&[41u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let mut zero_ticket = PairingTicket {
        ticket_id: [0u8; 16],
        host_node_id: pk,
        relay_hint: None,
        lan_hint: None,
        nonce: [3u8; 32],
        expires_ns: 50_000,
        max_role: PeerRole::Observer,
        intended_surface: SurfaceKind::Mobile,
        host_sig: [0u8; 64],
    };
    zero_ticket.host_sig = sk
        .sign(&pairing_ticket_signing_bytes(&zero_ticket))
        .to_bytes();
    assert_eq!(
        guard.accept_ticket(&zero_ticket, 1_000),
        Err(MobileError::InvalidSignature)
    );

    let card = MobileApprovalCard {
        request_id: [9u8; 16],
        scope_summary: "Run check".to_owned(),
        impacted_files: 1,
        impacted_symbols: 1,
        prompt_options: vec!["Allow".to_owned(), "Deny".to_owned()],
        risk_badge: "Low".to_owned(),
        reversible: true,
    };
    let make_receipt = |decision: ApprovalDecision| {
        let mut r = ApprovalReceipt {
            receipt_id: [2u8; 16],
            host_node_id: pk,
            device_id: [4u8; 16],
            session_id: SessionId([5u8; 16]),
            request_id: card.request_id,
            challenge_nonce: [6u8; 32],
            card_display_digest: Sha256Digest([7u8; 32]),
            action_digest: ContentDigest([8u8; 32]),
            decision,
            expires_ns: 50_000,
            signature: HardwareSig::Ed25519([0u8; 64]),
        };
        r.signature = HardwareSig::Ed25519(sk.sign(&approval_receipt_digest(&r)).to_bytes());
        r
    };

    // Zero expected host_node_id rejected.
    let ok_r = make_receipt(ApprovalDecision::ApproveOnce);
    assert_eq!(
        ApprovalVerifier::authorize_receipt_verified(
            &mut guard,
            &card,
            &ok_r,
            &pk,
            &[0u8; 32],
            SessionId([5u8; 16]),
            Sha256Digest([7u8; 32]),
            ContentDigest([8u8; 32]),
            &[6u8; 32],
            true,
            false,
            1_000,
        ),
        Err(MobileError::InvalidSignature)
    );
    // Excessive grant TTL and BiDi grant_scope rejected.
    let bad_ttl_r = make_receipt(ApprovalDecision::AllowForSession {
        grant_scope: "cargo check".to_owned(),
        ttl_s: MAX_SESSION_GRANT_TTL_SECS + 1,
    });
    assert_eq!(
        ApprovalVerifier::authorize_receipt_verified(
            &mut guard,
            &card,
            &bad_ttl_r,
            &pk,
            &pk,
            SessionId([5u8; 16]),
            Sha256Digest([7u8; 32]),
            ContentDigest([8u8; 32]),
            &[6u8; 32],
            true,
            false,
            1_000,
        ),
        Err(MobileError::BlastRadiusMissing)
    );
    let bidi_r = make_receipt(ApprovalDecision::AllowForSession {
        grant_scope: "cargo\u{202E}check".to_owned(),
        ttl_s: 60,
    });
    assert!(matches!(
        ApprovalVerifier::authorize_receipt_verified(
            &mut guard,
            &card,
            &bidi_r,
            &pk,
            &pk,
            SessionId([5u8; 16]),
            Sha256Digest([7u8; 32]),
            ContentDigest([8u8; 32]),
            &[6u8; 32],
            true,
            false,
            1_000,
        ),
        Err(MobileError::Codec(_))
    ));

    // Zero device_id in v1 push box and zero box_id in apply_signed_clear rejected.
    let aead_key = [44u8; 32];
    let bad_pb = seal_test_push_box(
        [1u8; 16],
        [0u8; 16],
        &sk,
        &aead_key,
        [2u8; 12],
        50_000,
        PushEventKind::Permission,
        b"hi",
    )?;
    let mut dec = PushBoxDecryptor::new();
    assert_eq!(
        dec.decrypt(&bad_pb, &aead_key),
        Err(MobileError::InvalidSignature)
    );
    assert_eq!(
        dec.apply_signed_clear([0u8; 16], &pk, &pk, 50_000, &[1u8; 64], 1_000),
        Err(MobileError::InvalidSignature)
    );
    Ok(())
}

#[test]
fn draft_queue_rejects_zero_idempotency_key_and_replayed_store_import()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_mobile::OfflineDraftQueue;
    use srx_proto::IdempotencyKey;

    let mut drafts = OfflineDraftQueue::new();
    assert_eq!(
        drafts.enqueue(IdempotencyKey([0u8; 16]), "hello", false),
        Err(MobileError::InvalidSignature)
    );
    let key_material = [77u8; 32];
    let k = IdempotencyKey([9u8; 16]);
    drafts.enqueue(k, "hello", false)?;
    let sealed = drafts.seal_encrypted_drafts(&key_material)?;
    let replayed = drafts.replay_once();
    assert_eq!(replayed.len(), 1);
    assert_eq!(
        drafts.open_encrypted_drafts(&sealed, &key_material),
        Err(MobileError::NonceReplayed)
    );
    Ok(())
}

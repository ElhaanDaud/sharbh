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

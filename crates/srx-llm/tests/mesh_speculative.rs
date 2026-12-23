#![forbid(unsafe_code)]

//! Phase 1.5 distributed speculative decoding and stateless token-frontier failover tests
//! (`ADR-0022`, `2211.17192v2`).

use srx_llm::{
    SpeculativeAdmission, SpeculativeGateConfig, SpeculativeRejectReason, build_frontier_replay,
    check_speculative_admission, verify_draft_tokens_bps,
};
use srx_proto::{EgressTier, HoldReason, TokenFrontierSnapshot};

#[test]
fn admission_enforces_airgap_tokenizer_digest_and_rtt_break_even() {
    let tok_a = [0x42u8; 32];
    let mut tok_b = tok_a;
    tok_b[31] ^= 0x01;
    let cfg = SpeculativeGateConfig::default();

    // AirgapLocal fails closed immediately.
    assert_eq!(
        check_speculative_admission(EgressTier::AirgapLocal, &tok_a, &tok_a, 1, &cfg),
        SpeculativeAdmission::Reject {
            reason: SpeculativeRejectReason::AirgapForbidden
        }
    );

    // 1-bit tokenizer mismatch fails closed.
    assert_eq!(
        check_speculative_admission(EgressTier::LanVpnMesh, &tok_a, &tok_b, 1, &cfg),
        SpeculativeAdmission::Reject {
            reason: SpeculativeRejectReason::TokenizerMismatch
        }
    );

    // Zero config fields fail closed as InvalidConfig.
    let bad = SpeculativeGateConfig {
        draft_tok_per_s: 0,
        ..cfg
    };
    assert_eq!(
        check_speculative_admission(EgressTier::LanVpnMesh, &tok_a, &tok_a, 2, &bad),
        SpeculativeAdmission::Reject {
            reason: SpeculativeRejectReason::InvalidConfig
        }
    );

    // Fast LAN (2 ms) admits with positive speedup (> 1.0x = 10_000 bps).
    match check_speculative_admission(EgressTier::LanVpnMesh, &tok_a, &tok_a, 2, &cfg) {
        SpeculativeAdmission::Admit {
            expected_speedup_bps,
            draft_len,
        } => {
            assert!(expected_speedup_bps > 10_000);
            assert_eq!(draft_len, cfg.max_draft_len);
        }
        other => panic!("expected Admit on 2 ms LAN, got {other:?}"),
    }

    // High-RTT WAN (200 ms) fails break-even check.
    assert_eq!(
        check_speculative_admission(EgressTier::LanVpnMesh, &tok_a, &tok_a, 200, &cfg),
        SpeculativeAdmission::Reject {
            reason: SpeculativeRejectReason::RttExceedsBreakEven
        }
    );
}

#[test]
fn verifier_applies_exact_integer_bps_rejection_sampling() -> Result<(), String> {
    // All accepted when target >= draft.
    let (acc, bonus) = verify_draft_tokens_bps(
        &[10, 11, 12],
        &[4_000, 5_000, 6_000],
        &[5_000, 5_000, 7_000],
        Some(99),
        &[9_999, 9_999, 9_999],
    )?;
    assert_eq!(acc, 3);
    assert_eq!(bonus, Some(99));

    // Mid-batch reject when u * q > p * 10_000 on index 1.
    let (acc, bonus) = verify_draft_tokens_bps(
        &[10, 11, 12],
        &[8_000, 8_000, 8_000],
        &[4_000, 4_000, 8_000],
        Some(77),
        &[5_000, 5_001, 0],
    )?;
    assert_eq!(acc, 1);
    assert_eq!(bonus, Some(77));

    // Zero draft probability accepts when target > 0.
    let (acc, _) = verify_draft_tokens_bps(&[5], &[0], &[100], None, &[9_000])?;
    assert_eq!(acc, 1);

    // Mismatched lengths or bps > 10_000 reject cleanly.
    assert!(verify_draft_tokens_bps(&[1, 2], &[100], &[100], None, &[0]).is_err());
    assert!(verify_draft_tokens_bps(&[1], &[10_001], &[100], None, &[0]).is_err());
    Ok(())
}

#[test]
fn token_frontier_replay_checks_tokenizer_and_context_cap() -> Result<(), HoldReason> {
    let tok = [0xAAu8; 32];
    let other_tok = [0xBBu8; 32];
    let snap = TokenFrontierSnapshot {
        session_id: [0x01u8; 16],
        tokenizer_sha256: tok,
        prompt_tokens: vec![1, 2, 3],
        emitted_tokens: vec![4, 5],
    };

    assert_eq!(build_frontier_replay(&snap, &tok, 5)?, vec![1, 2, 3, 4, 5]);
    assert_eq!(
        build_frontier_replay(&snap, &other_tok, 16),
        Err(HoldReason::PolicyDenied)
    );
    assert_eq!(
        build_frontier_replay(&snap, &tok, 4),
        Err(HoldReason::TransferCapExceeded)
    );
    Ok(())
}

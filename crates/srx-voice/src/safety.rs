//! `P-03` voice safety gate and Cedar Invariant 4 `ActionRisk` barrier.
//!
//! Voice transcripts never set `human_approved = true`. Speaker-ID and voiceprint
//! authentication are permanently banned. Actions with `ActionRisk >= ExternalMutation`
//! require an explicit, unexpired, digest-bound [`ApprovalReceipt`].

use crate::{MAX_TRANSCRIPT_BYTES, VoiceError};
use srx_proto::{ActionRisk, ApprovalDecision, ApprovalReceipt, ContentDigest, HardwareSig};

const MAX_GRANT_SCOPE_BYTES: usize = 128;
const MAX_SESSION_GRANT_TTL_S: u32 = 86_400;

fn is_valid_hardware_sig(sig: &HardwareSig) -> bool {
    match sig {
        HardwareSig::Ed25519(bytes) => *bytes != [0u8; 64],
        HardwareSig::EcdsaP256Der(der) => {
            (8..=72).contains(&der.len())
                && der[0] == 0x30
                && usize::from(der[1]) + 2 == der.len()
                && der[2..].iter().any(|&b| b != 0)
        }
    }
}

/// Unconfirmed transcript draft produced by offline speech recognition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceTranscriptDraft {
    pub text: String,
    pub confidence_bps: u16,
    pub model_id: &'static str,
    pub human_approved: bool,
}

impl VoiceTranscriptDraft {
    /// Creates an unconfirmed draft (`human_approved = false` unconditionally).
    pub fn from_transcript(text: String, confidence_bps: u16, model_id: &'static str) -> Self {
        Self {
            text,
            confidence_bps: confidence_bps.min(10_000),
            model_id,
            human_approved: false,
        }
    }
}

/// Decision returned by [`evaluate_voice_action_barrier`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceActionVerdict {
    /// Safe for preview staging only; never auto-confirms execution.
    StageDraftOnly,
    /// Authorized by an explicit human hardware/UI [`ApprovalReceipt`].
    ApprovedWithReceipt { receipt_id: [u8; 16] },
}

/// Enforces `P-03` voice authority limits and `Cedar` Invariant 4.
pub fn evaluate_voice_action_barrier(
    draft: &VoiceTranscriptDraft,
    risk: ActionRisk,
    approval: Option<&ApprovalReceipt>,
    expected_action_digest: ContentDigest,
    now_ns: i64,
    speaker_id_requested: bool,
) -> Result<VoiceActionVerdict, VoiceError> {
    if speaker_id_requested {
        return Err(VoiceError::SpeakerIdBanned);
    }
    if draft.human_approved {
        return Err(VoiceError::ApprovalReceiptRequired);
    }
    if draft.text.len() > MAX_TRANSCRIPT_BYTES {
        return Err(VoiceError::InvalidInput {
            detail: format!(
                "voice transcript byte length {} exceeds {MAX_TRANSCRIPT_BYTES}",
                draft.text.len()
            ),
        });
    }
    if draft
        .text
        .chars()
        .any(|c| (c.is_control() && c != '\n' && c != '\t') || crate::is_invisible_format(c))
    {
        return Err(VoiceError::InvalidInput {
            detail: "voice transcript contains disallowed control characters".to_owned(),
        });
    }
    if expected_action_digest.0 == [0u8; 32] {
        return Err(VoiceError::ApprovalReceiptInvalid);
    }
    if risk < ActionRisk::ExternalMutation {
        return Ok(VoiceActionVerdict::StageDraftOnly);
    }
    let Some(receipt) = approval else {
        return Err(VoiceError::ApprovalReceiptRequired);
    };
    if receipt.receipt_id == [0u8; 16]
        || receipt.device_id == [0u8; 16]
        || receipt.session_id.0 == [0u8; 16]
        || receipt.request_id == [0u8; 16]
        || receipt.challenge_nonce == [0u8; 32]
        || receipt.card_display_digest.0 == [0u8; 32]
        || receipt.expires_ns <= now_ns
        || receipt.action_digest != expected_action_digest
        || !is_valid_hardware_sig(&receipt.signature)
    {
        return Err(VoiceError::ApprovalReceiptInvalid);
    }
    match &receipt.decision {
        ApprovalDecision::ApproveOnce => Ok(VoiceActionVerdict::ApprovedWithReceipt {
            receipt_id: receipt.receipt_id,
        }),
        ApprovalDecision::AllowForSession { grant_scope, ttl_s }
            if !grant_scope.trim().is_empty()
                && grant_scope.trim().len() == grant_scope.len()
                && grant_scope.len() <= MAX_GRANT_SCOPE_BYTES
                && !grant_scope
                    .chars()
                    .any(|c| c.is_control() || crate::is_invisible_format(c))
                && *ttl_s > 0
                && *ttl_s <= MAX_SESSION_GRANT_TTL_S =>
        {
            Ok(VoiceActionVerdict::ApprovedWithReceipt {
                receipt_id: receipt.receipt_id,
            })
        }
        _ => Err(VoiceError::ApprovalReceiptInvalid),
    }
}

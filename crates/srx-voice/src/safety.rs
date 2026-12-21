//! `P-03` voice safety gate and Cedar Invariant 4 `ActionRisk` barrier.
//!
//! Voice transcripts never set `human_approved = true`. Speaker-ID and voiceprint
//! authentication are permanently banned. Actions with `ActionRisk >= ExternalMutation`
//! require an explicit, unexpired, digest-bound [`ApprovalReceipt`].

use crate::{MAX_TRANSCRIPT_BYTES, VoiceError};
use srx_proto::{ActionRisk, ApprovalDecision, ApprovalReceipt, ContentDigest};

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
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(VoiceError::InvalidInput {
            detail: "voice transcript contains disallowed control characters".to_owned(),
        });
    }
    if risk < ActionRisk::ExternalMutation {
        return Ok(VoiceActionVerdict::StageDraftOnly);
    }
    let Some(receipt) = approval else {
        return Err(VoiceError::ApprovalReceiptRequired);
    };
    if receipt.receipt_id == [0u8; 16]
        || receipt.expires_ns <= now_ns
        || receipt.action_digest != expected_action_digest
    {
        return Err(VoiceError::ApprovalReceiptInvalid);
    }
    match receipt.decision {
        ApprovalDecision::ApproveOnce | ApprovalDecision::AllowForSession { .. } => {
            Ok(VoiceActionVerdict::ApprovedWithReceipt {
                receipt_id: receipt.receipt_id,
            })
        }
        _ => Err(VoiceError::ApprovalReceiptInvalid),
    }
}

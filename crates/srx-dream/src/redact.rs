//! Prompt-digest isolation and secret scrubbing guards for `srx-dream`.

use crate::budget::{DreamError, MAX_SCORE_MILLI};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{Sha256Digest, Sha384Digest};
use std::collections::BTreeMap;

/// Maximum byte length allowed for `candidate_id`.
pub const MAX_CANDIDATE_ID_BYTES: usize = 128;
/// Maximum byte length allowed for `diff_summary`.
pub const MAX_DIFF_SUMMARY_BYTES: usize = 2_048;
/// Maximum number of metadata entries attached to a [`CandidateProposal`].
pub const MAX_METADATA_ENTRIES: usize = 32;

/// Metadata keys forbidden from carrying raw prompts or secrets across the boundary.
pub const FORBIDDEN_PROMPT_KEYS: &[&str] = &[
    "raw_prompt",
    "prompt",
    "system_prompt",
    "user_prompt",
    "messages",
    "transcript",
    "api_key",
    "secret",
    "password",
    "token",
    "bearer",
];

/// Candidate proposal emitted by a `CandidateProposer` using hashed prompt provenance only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateProposal {
    pub candidate_id: String,
    pub round: u32,
    pub tree_sha384: Sha384Digest,
    pub diff_summary: String,
    pub prompt_sha256: Sha256Digest,
    pub tokens_consumed: u64,
    pub wall_ms: u64,
    pub score_milli: u32,
    pub metadata: BTreeMap<String, String>,
}

/// Computes the domain-separated SHA-256 digest of a raw prompt so plaintext never persists.
pub fn compute_prompt_digest(raw_prompt: &str) -> Sha256Digest {
    let mut hasher = Sha256::new();
    hasher.update(b"srx.dream.prompt/v1\0");
    hasher.update(raw_prompt.as_bytes());
    let out = hasher.finalize();
    let mut digest = [0u8; 32];
    digest.copy_from_slice(&out);
    Sha256Digest(digest)
}

/// Verifies a candidate proposal contains zero raw prompt keys, secrets, or invalid bounds.
pub fn sanitize_proposal_for_admission(proposal: &CandidateProposal) -> Result<(), DreamError> {
    if proposal.candidate_id.trim().is_empty()
        || proposal.candidate_id.len() > MAX_CANDIDATE_ID_BYTES
        || proposal.candidate_id.chars().any(char::is_control)
    {
        return Err(DreamError::PromptOrSecretLeakDetected(
            "candidate_id failed bounds or control-char check".to_owned(),
        ));
    }
    if proposal.diff_summary.len() > MAX_DIFF_SUMMARY_BYTES
        || proposal.diff_summary.chars().any(char::is_control)
    {
        return Err(DreamError::PromptOrSecretLeakDetected(
            "diff_summary failed bounds or control-char check".to_owned(),
        ));
    }
    if proposal.score_milli > MAX_SCORE_MILLI {
        return Err(DreamError::InvalidBudget(format!(
            "score_milli={} exceeds {MAX_SCORE_MILLI}",
            proposal.score_milli
        )));
    }
    if proposal.metadata.len() > MAX_METADATA_ENTRIES {
        return Err(DreamError::PromptOrSecretLeakDetected(format!(
            "metadata count {} exceeds {MAX_METADATA_ENTRIES}",
            proposal.metadata.len()
        )));
    }

    let matcher = LinearSecretMatcher::new();
    check_no_secret(&matcher, "candidate_id", &proposal.candidate_id)?;
    check_no_secret(&matcher, "diff_summary", &proposal.diff_summary)?;

    for (key, value) in &proposal.metadata {
        let lower_key = key.trim().to_ascii_lowercase();
        if FORBIDDEN_PROMPT_KEYS
            .iter()
            .any(|banned| lower_key == *banned || lower_key.contains(banned))
        {
            return Err(DreamError::PromptOrSecretLeakDetected(format!(
                "forbidden metadata key '{key}'"
            )));
        }
        check_no_secret(&matcher, "metadata.key", key)?;
        check_no_secret(&matcher, "metadata.value", value)?;
    }

    Ok(())
}

fn check_no_secret(
    matcher: &LinearSecretMatcher,
    field: &str,
    value: &str,
) -> Result<(), DreamError> {
    if matches!(
        matcher.scan(value.as_bytes()),
        ScrubStatus::SecretFound { .. }
    ) {
        return Err(DreamError::PromptOrSecretLeakDetected(format!(
            "secret detected in {field}"
        )));
    }
    Ok(())
}

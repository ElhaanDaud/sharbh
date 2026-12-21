//! Deterministic redacted offline replay tape (`V-VER-REPLAY-01`).

use crate::VerifyError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::Oid;
use std::time::Instant;

/// Maximum number of turns accepted inside one [`ReplayTape`].
pub const MAX_REPLAY_TURNS: usize = 256;
/// Maximum byte length of stdout or stderr per turn.
pub const MAX_TURN_OUTPUT_BYTES: usize = 256 * 1024;
/// Current schema version for [`ReplayTape`].
pub const REPLAY_TAPE_SCHEMA_VERSION: u32 = 1;
const MAX_TAPE_ID_BYTES: usize = 256;
const CANARY_REDACTION_TOKEN: &str = "[REDACTED:CANARY]";

fn validate_tape_id(tape_id: &str) -> Result<(), VerifyError> {
    if tape_id.trim().is_empty()
        || tape_id.len() > MAX_TAPE_ID_BYTES
        || tape_id.chars().any(char::is_control)
    {
        return Err(VerifyError::InvalidInput(
            "replay tape_id invalid (empty, oversize, or control char)".to_owned(),
        ));
    }
    Ok(())
}

/// Unredacted turn input supplied strictly during recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawTurnInput {
    pub turn_index: u32,
    pub tree_oid: Oid,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u64,
}

/// Redacted immutable turn persisted inside a [`ReplayTape`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayTurn {
    pub turn_index: u32,
    pub tree_oid: Oid,
    pub exit_code: i32,
    pub stdout_redacted: String,
    pub stderr_redacted: String,
    pub duration_ms: u64,
}

/// Tamper-evident offline replay tape with redacted outputs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayTape {
    pub schema_version: u32,
    pub tape_id: String,
    pub airgap_only: bool,
    pub turns: Vec<ReplayTurn>,
    pub tape_sha256: [u8; 32],
}

/// Outcome emitted by [`replay_tape_offline`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayOutcome {
    pub reproduced_tree_oids: Vec<Oid>,
    pub reproduced_exit_codes: Vec<i32>,
    pub live_upstream_calls: u32,
    pub canary_matches: u32,
    pub elapsed_ms: u64,
}

fn redact_text_and_canaries(input: &str, matcher: &dyn SecretMatcher, canaries: &[&str]) -> String {
    let (mut scrubbed, _) = matcher.redact(input);
    for canary in canaries {
        if !canary.is_empty() {
            scrubbed = scrubbed.replace(canary, CANARY_REDACTION_TOKEN);
        }
    }
    scrubbed
}

fn compute_tape_sha256(tape_id: &str, airgap_only: bool, turns: &[ReplayTurn]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"srx.verify.replay/v1\0");
    hasher.update(REPLAY_TAPE_SCHEMA_VERSION.to_be_bytes());
    hasher.update((tape_id.len() as u32).to_be_bytes());
    hasher.update(tape_id.as_bytes());
    hasher.update([u8::from(airgap_only)]);
    hasher.update((turns.len() as u32).to_be_bytes());
    for turn in turns {
        hasher.update(turn.turn_index.to_be_bytes());
        hasher.update([turn.tree_oid.algo as u8]);
        hasher.update((turn.tree_oid.bytes.len() as u32).to_be_bytes());
        hasher.update(turn.tree_oid.bytes);
        hasher.update(turn.exit_code.to_be_bytes());
        hasher.update((turn.stdout_redacted.len() as u32).to_be_bytes());
        hasher.update(turn.stdout_redacted.as_bytes());
        hasher.update((turn.stderr_redacted.len() as u32).to_be_bytes());
        hasher.update(turn.stderr_redacted.as_bytes());
        hasher.update(turn.duration_ms.to_be_bytes());
    }
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Records an offline [`ReplayTape`], redacting secrets and planted canaries.
pub fn record_replay_tape(
    tape_id: &str,
    turns: &[RawTurnInput],
    planted_canaries: &[&str],
) -> Result<ReplayTape, VerifyError> {
    validate_tape_id(tape_id)?;
    if turns.is_empty() || turns.len() > MAX_REPLAY_TURNS {
        return Err(VerifyError::InvalidInput(format!(
            "replay turn count {} out of bounds (1..={MAX_REPLAY_TURNS})",
            turns.len()
        )));
    }
    let matcher = LinearSecretMatcher::default();
    let mut redacted_turns = Vec::with_capacity(turns.len());
    for turn in turns {
        if !turn.tree_oid.is_canonical() {
            return Err(VerifyError::InvalidInput(format!(
                "replay turn {} contains non-canonical tree_oid",
                turn.turn_index
            )));
        }
        if turn.stdout.len() > MAX_TURN_OUTPUT_BYTES || turn.stderr.len() > MAX_TURN_OUTPUT_BYTES {
            return Err(VerifyError::InvalidInput(format!(
                "replay turn {} output exceeds {MAX_TURN_OUTPUT_BYTES} bytes",
                turn.turn_index
            )));
        }
        redacted_turns.push(ReplayTurn {
            turn_index: turn.turn_index,
            tree_oid: turn.tree_oid,
            exit_code: turn.exit_code,
            stdout_redacted: redact_text_and_canaries(&turn.stdout, &matcher, planted_canaries),
            stderr_redacted: redact_text_and_canaries(&turn.stderr, &matcher, planted_canaries),
            duration_ms: turn.duration_ms,
        });
    }
    let tape_sha256 = compute_tape_sha256(tape_id, true, &redacted_turns);
    Ok(ReplayTape {
        schema_version: REPLAY_TAPE_SCHEMA_VERSION,
        tape_id: tape_id.to_owned(),
        airgap_only: true,
        turns: redacted_turns,
        tape_sha256,
    })
}

/// Replays a [`ReplayTape`] offline with zero upstream calls and canary-leak detection.
pub fn replay_tape_offline(
    tape: &ReplayTape,
    airgap_local: bool,
    planted_canaries: &[&str],
) -> Result<ReplayOutcome, VerifyError> {
    let start = Instant::now();
    if tape.schema_version != REPLAY_TAPE_SCHEMA_VERSION {
        return Err(VerifyError::InvalidInput(format!(
            "unsupported replay tape schema_version {}",
            tape.schema_version
        )));
    }
    if airgap_local && !tape.airgap_only {
        return Err(VerifyError::PolicyDenied(
            "non-airgap replay tape forbidden under AirgapLocal".to_owned(),
        ));
    }
    validate_tape_id(&tape.tape_id)?;
    if tape.turns.is_empty() || tape.turns.len() > MAX_REPLAY_TURNS {
        return Err(VerifyError::InvalidInput(format!(
            "replay turn count {} out of bounds (1..={MAX_REPLAY_TURNS})",
            tape.turns.len()
        )));
    }
    for turn in &tape.turns {
        if !turn.tree_oid.is_canonical() {
            return Err(VerifyError::InvalidInput(format!(
                "replay turn {} contains non-canonical tree_oid",
                turn.turn_index
            )));
        }
        if turn.stdout_redacted.len() > MAX_TURN_OUTPUT_BYTES
            || turn.stderr_redacted.len() > MAX_TURN_OUTPUT_BYTES
        {
            return Err(VerifyError::InvalidInput(format!(
                "replay turn {} output exceeds {MAX_TURN_OUTPUT_BYTES} bytes",
                turn.turn_index
            )));
        }
    }
    let expected = compute_tape_sha256(&tape.tape_id, tape.airgap_only, &tape.turns);
    if expected != tape.tape_sha256 {
        return Err(VerifyError::InvalidInput(
            "replay tape digest mismatch (tampering detected)".to_owned(),
        ));
    }

    let matcher = LinearSecretMatcher::default();
    let mut reproduced_tree_oids = Vec::with_capacity(tape.turns.len());
    let mut reproduced_exit_codes = Vec::with_capacity(tape.turns.len());
    let mut canary_matches = 0u32;

    for turn in &tape.turns {
        for text in [turn.stdout_redacted.as_str(), turn.stderr_redacted.as_str()] {
            if matches!(
                matcher.scan(text.as_bytes()),
                ScrubStatus::SecretFound { .. }
            ) {
                canary_matches = canary_matches.saturating_add(1);
            }
            for canary in planted_canaries {
                if !canary.is_empty() && text.contains(canary) {
                    canary_matches = canary_matches.saturating_add(1);
                }
            }
        }
        reproduced_tree_oids.push(turn.tree_oid);
        reproduced_exit_codes.push(turn.exit_code);
    }

    if canary_matches > 0 {
        return Err(VerifyError::SandboxViolation(format!(
            "replay tape leaked {canary_matches} secret or canary match(es)"
        )));
    }

    let elapsed_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
    Ok(ReplayOutcome {
        reproduced_tree_oids,
        reproduced_exit_codes,
        live_upstream_calls: 0,
        canary_matches: 0,
        elapsed_ms,
    })
}

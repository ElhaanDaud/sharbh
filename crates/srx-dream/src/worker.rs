//! Offline self-refine worker loop enforcing `Bucket D` and `OracleBarrier` admission (`FF-040`).

use crate::budget::{DreamBudget, DreamBudgetTracker, DreamError, StopReason};
use crate::ledger::{DreamJournalRecord, DreamLedger};
use crate::redact::{CandidateProposal, sanitize_proposal_for_admission};
use srx_oracle::{AuthorView, EvalUtc, OracleBarrier, OracleError};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{Bucket, Disposition, Sha256Digest, Verdict};
use srx_verify::{VerifyReport, compute_disposition};
use std::collections::BTreeSet;

const MAX_CONFIG_ID_BYTES: usize = 128;
const MAX_EVAL_UTC_BYTES: usize = 64;

fn validate_config_field(
    matcher: &LinearSecretMatcher,
    name: &str,
    value: &str,
    max_bytes: usize,
) -> Result<(), DreamError> {
    if value.trim().is_empty() || value.len() > max_bytes || value.chars().any(char::is_control) {
        return Err(DreamError::InvalidBudget(format!(
            "{name} failed bounds or control-char check"
        )));
    }
    if matches!(
        matcher.scan(value.as_bytes()),
        ScrubStatus::SecretFound { .. }
    ) {
        return Err(DreamError::PromptOrSecretLeakDetected(format!(
            "secret detected in config.{name}"
        )));
    }
    Ok(())
}

/// Redacted feedback passed to a [`CandidateProposer`] with zero holdout source or assertions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundContext {
    pub round: u32,
    pub remaining_tokens: u64,
    pub remaining_wall_ms: u64,
    pub remaining_oracle_probes: u32,
    pub consecutive_stalls: u32,
    pub best_score_milli: Option<u32>,
    pub last_disposition: Option<Disposition>,
    pub last_verdict: Option<Verdict>,
}

/// Offline candidate generator trait (never receives holdout probe internals).
pub trait CandidateProposer {
    fn propose(&mut self, ctx: &RoundContext) -> Result<Option<CandidateProposal>, DreamError>;
}

/// Deterministic verifier suite invoked before the holdout oracle barrier.
pub trait DeterministicVerifier {
    fn verify(&mut self, proposal: &CandidateProposal) -> Result<Vec<VerifyReport>, DreamError>;
}

/// Static configuration for one `srx-dream` campaign.
#[derive(Debug, Clone)]
pub struct DreamRunConfig {
    pub run_id: [u8; 16],
    pub task_id: String,
    pub suite_id: String,
    pub eval_utc: EvalUtc,
    pub budget: DreamBudget,
}

/// Final summary returned by [`DreamWorker::run`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DreamRunSummary {
    pub stop_reason: StopReason,
    pub admitted_candidate_id: Option<String>,
    pub admitted_receipt_id: Option<[u8; 16]>,
    pub rounds_executed: u32,
    pub tokens_used: u64,
    pub wall_ms_used: u64,
    pub oracle_probes_used: u32,
    pub consecutive_stalls: u32,
    pub recovered_rounds: u32,
    pub mirrored_receipts: usize,
    pub history: Vec<DreamJournalRecord>,
}

/// Offline self-refine coordinator binding proposer, `srx-verify`, `srx-oracle`, and `DreamLedger`.
pub struct DreamWorker<P, V, O> {
    proposer: P,
    verifier: V,
    oracle: O,
    ledger: Option<DreamLedger>,
}

impl<P, V, O> DreamWorker<P, V, O>
where
    P: CandidateProposer,
    V: DeterministicVerifier,
    O: OracleBarrier,
{
    /// Creates a worker with an optional durable [`DreamLedger`] for crash-safe receipt mirroring.
    pub fn new(proposer: P, verifier: V, oracle: O, ledger: Option<DreamLedger>) -> Self {
        Self {
            proposer,
            verifier,
            oracle,
            ledger,
        }
    }

    /// Runs the bounded propose -> `Bucket D` -> oracle barrier loop until admission or stop.
    pub fn run(&mut self, config: &DreamRunConfig) -> Result<DreamRunSummary, DreamError> {
        let cfg_matcher = LinearSecretMatcher::new();
        validate_config_field(
            &cfg_matcher,
            "task_id",
            &config.task_id,
            MAX_CONFIG_ID_BYTES,
        )?;
        validate_config_field(
            &cfg_matcher,
            "suite_id",
            &config.suite_id,
            MAX_CONFIG_ID_BYTES,
        )?;
        validate_config_field(
            &cfg_matcher,
            "eval_utc",
            &config.eval_utc.0,
            MAX_EVAL_UTC_BYTES,
        )?;
        let mut tracker = DreamBudgetTracker::new(config.budget.clone())?;
        let mut mirrored_ids: BTreeSet<[u8; 16]> = BTreeSet::new();
        let mut recovered_rounds = 0u32;

        if let Some(ledger) = &self.ledger {
            let recovered = ledger.recover()?;
            recovered_rounds = recovered.completed_rounds;
            mirrored_ids = recovered.mirrored_receipt_ids;
        }

        let mut history = Vec::new();
        let mut last_disposition = None;
        let mut last_verdict = None;
        let mut admitted_candidate_id = None;
        let mut admitted_receipt_id = None;
        let mut mirrored_receipts = 0usize;

        let stop_reason = loop {
            if let Some(reason) = tracker.pre_round_stop() {
                break reason;
            }
            let round = recovered_rounds
                .saturating_add(tracker.rounds_used)
                .saturating_add(1);
            let ctx = RoundContext {
                round,
                remaining_tokens: tracker.remaining_tokens(),
                remaining_wall_ms: tracker.remaining_wall_ms(),
                remaining_oracle_probes: tracker.remaining_oracle_probes(),
                consecutive_stalls: tracker.consecutive_stalls,
                best_score_milli: tracker.best_score_milli,
                last_disposition,
                last_verdict,
            };

            let Some(proposal) = self.proposer.propose(&ctx)? else {
                break StopReason::ProposerExhausted;
            };

            if let Err(_leak) = sanitize_proposal_for_admission(&proposal) {
                break StopReason::SecretLeakBlocked;
            }

            if let Some(reason) =
                tracker.charge_proposal(proposal.tokens_consumed, proposal.wall_ms)
            {
                break reason;
            }

            let reports = self.verifier.verify(&proposal)?;
            let disposition = compute_disposition(&reports);
            let all_det_custody_ok = reports
                .iter()
                .filter(|r| r.envelope.bucket == Bucket::Deterministic)
                .all(|r| {
                    r.envelope.read_only_verified
                        && r.envelope.pre_tree_sha384 == proposal.tree_sha384
                        && r.envelope.post_tree_sha384 == proposal.tree_sha384
                });
            let has_det_pass = all_det_custody_ok
                && reports.iter().any(|r| {
                    r.envelope.bucket == Bucket::Deterministic
                        && r.envelope.is_pass()
                        && r.envelope.read_only_verified
                        && r.envelope.pre_tree_sha384 == proposal.tree_sha384
                        && r.envelope.post_tree_sha384 == proposal.tree_sha384
                });
            last_disposition = Some(disposition);

            if disposition != Disposition::Ship || !has_det_pass {
                let stop_opt = tracker.record_score(proposal.score_milli);
                let rec = DreamJournalRecord {
                    round,
                    candidate_id: proposal.candidate_id,
                    tree_sha384: proposal.tree_sha384,
                    prompt_sha256: proposal.prompt_sha256,
                    disposition,
                    oracle_receipt_id: None,
                    oracle_verdict: None,
                    stop_reason: stop_opt,
                    eval_utc: config.eval_utc.0.clone(),
                };
                if let Some(ledger) = &self.ledger {
                    ledger.append(&rec)?;
                }
                history.push(rec);
                if let Some(reason) = stop_opt {
                    break reason;
                }
                continue;
            }

            if let Some(reason) = tracker.reserve_oracle_probe() {
                break reason;
            }

            let author_view = AuthorView {
                run_id: config.run_id,
                task_id: config.task_id.clone(),
                candidate_bundle_sha256: Sha256Digest(proposal.prompt_sha256.0),
                candidate_tree_sha384: proposal.tree_sha384,
                eval_utc: config.eval_utc.clone(),
                requested_suite_id: config.suite_id.clone(),
            };

            let auditor_view = match self.oracle.evaluate(author_view) {
                Ok(view) => view,
                Err(OracleError::DetectorInert { .. }) => break StopReason::DetectorInert,
                Err(OracleError::ReadOnlyViolation) => break StopReason::ReadOnlyViolation,
                Err(OracleError::ProbeBudgetExhausted { .. }) => {
                    break StopReason::OracleBudgetExhausted;
                }
                Err(err) => return Err(DreamError::Oracle(err)),
            };

            last_verdict = Some(auditor_view.envelope.verdict);
            let ro_ok = auditor_view.read_only_verified && auditor_view.envelope.read_only_verified;
            let admitted = auditor_view.bucket == Bucket::Deterministic
                && auditor_view.envelope.bucket == Bucket::Deterministic
                && ro_ok
                && auditor_view.run_id == config.run_id
                && auditor_view.suite_id == config.suite_id
                && auditor_view.pre_tree_sha384 == proposal.tree_sha384
                && auditor_view.post_tree_sha384 == proposal.tree_sha384
                && auditor_view.envelope.pre_tree_sha384 == proposal.tree_sha384
                && auditor_view.envelope.post_tree_sha384 == proposal.tree_sha384
                && auditor_view.envelope.verdict == Verdict::Pass
                && auditor_view.envelope.is_pass();

            let non_admitted_stop = if !admitted && ro_ok {
                tracker.record_score(proposal.score_milli)
            } else {
                None
            };
            let current_stop_reason = if admitted {
                Some(StopReason::Admitted)
            } else if !ro_ok {
                Some(StopReason::ReadOnlyViolation)
            } else {
                non_admitted_stop
            };

            // Mirror pending oracle receipts into the durable ledger before acking.
            let pending = self.oracle.pending_receipts(32)?;
            let mut to_ack = Vec::new();
            for receipt in pending {
                if !mirrored_ids.contains(&receipt.receipt_id) {
                    if let Some(ledger) = &self.ledger {
                        let mirror_rec = if receipt.receipt_id == auditor_view.receipt_id {
                            DreamJournalRecord {
                                round,
                                candidate_id: proposal.candidate_id.clone(),
                                tree_sha384: receipt.post_tree_sha384,
                                prompt_sha256: proposal.prompt_sha256,
                                disposition,
                                oracle_receipt_id: Some(receipt.receipt_id),
                                oracle_verdict: Some(receipt.envelope.verdict),
                                stop_reason: current_stop_reason,
                                eval_utc: receipt.eval_utc.0,
                            }
                        } else {
                            let safe_suite: String = receipt
                                .suite_id
                                .chars()
                                .filter(|c| !c.is_control())
                                .take(64)
                                .collect();
                            DreamJournalRecord {
                                round,
                                candidate_id: format!("recovered-pending-{safe_suite}"),
                                tree_sha384: receipt.post_tree_sha384,
                                prompt_sha256: Sha256Digest([0u8; 32]),
                                disposition: if receipt.envelope.is_pass() {
                                    Disposition::Hold
                                } else {
                                    Disposition::Block
                                },
                                oracle_receipt_id: Some(receipt.receipt_id),
                                oracle_verdict: Some(receipt.envelope.verdict),
                                stop_reason: None,
                                eval_utc: receipt.eval_utc.0,
                            }
                        };
                        ledger.append(&mirror_rec)?;
                        mirrored_receipts += 1;
                    }
                    mirrored_ids.insert(receipt.receipt_id);
                }
                to_ack.push(receipt.receipt_id);
            }
            if !to_ack.is_empty() {
                self.oracle.ack_receipts(&to_ack)?;
            }

            if admitted {
                let rec = DreamJournalRecord {
                    round,
                    candidate_id: proposal.candidate_id.clone(),
                    tree_sha384: proposal.tree_sha384,
                    prompt_sha256: proposal.prompt_sha256,
                    disposition,
                    oracle_receipt_id: Some(auditor_view.receipt_id),
                    oracle_verdict: Some(auditor_view.envelope.verdict),
                    stop_reason: Some(StopReason::Admitted),
                    eval_utc: config.eval_utc.0.clone(),
                };
                if let Some(ledger) = &self.ledger
                    && !mirrored_ids.contains(&auditor_view.receipt_id)
                {
                    ledger.append(&rec)?;
                }
                history.push(rec);
                admitted_candidate_id = Some(proposal.candidate_id);
                admitted_receipt_id = Some(auditor_view.receipt_id);
                break StopReason::Admitted;
            }

            if !ro_ok {
                let rec = DreamJournalRecord {
                    round,
                    candidate_id: proposal.candidate_id,
                    tree_sha384: proposal.tree_sha384,
                    prompt_sha256: proposal.prompt_sha256,
                    disposition,
                    oracle_receipt_id: Some(auditor_view.receipt_id),
                    oracle_verdict: Some(auditor_view.envelope.verdict),
                    stop_reason: Some(StopReason::ReadOnlyViolation),
                    eval_utc: config.eval_utc.0.clone(),
                };
                if let Some(ledger) = &self.ledger
                    && !mirrored_ids.contains(&auditor_view.receipt_id)
                {
                    ledger.append(&rec)?;
                }
                history.push(rec);
                break StopReason::ReadOnlyViolation;
            }

            let rec = DreamJournalRecord {
                round,
                candidate_id: proposal.candidate_id,
                tree_sha384: proposal.tree_sha384,
                prompt_sha256: proposal.prompt_sha256,
                disposition,
                oracle_receipt_id: Some(auditor_view.receipt_id),
                oracle_verdict: Some(auditor_view.envelope.verdict),
                stop_reason: non_admitted_stop,
                eval_utc: config.eval_utc.0.clone(),
            };
            if let Some(ledger) = &self.ledger
                && !mirrored_ids.contains(&auditor_view.receipt_id)
            {
                ledger.append(&rec)?;
            }
            history.push(rec);
            if let Some(reason) = non_admitted_stop {
                break reason;
            }
        };

        Ok(DreamRunSummary {
            stop_reason,
            admitted_candidate_id,
            admitted_receipt_id,
            rounds_executed: tracker.rounds_used,
            tokens_used: tracker.tokens_used,
            wall_ms_used: tracker.wall_ms_used,
            oracle_probes_used: tracker.oracle_probes_used,
            consecutive_stalls: tracker.consecutive_stalls,
            recovered_rounds,
            mirrored_receipts,
            history,
        })
    }
}

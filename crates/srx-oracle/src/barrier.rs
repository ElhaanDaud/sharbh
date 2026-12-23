//! Isolated local `OracleBarrier` coordinator enforcing custody, budgets, and RO checks.

use crate::{
    AuditorView, AuthorView, HoldoutProbe, OracleBarrier, OracleError, OracleReceipt, OracleStore,
    types::is_valid_identifier, walk_tree_custody,
};
use srx_proto::{Bucket, EvidenceTier, UnknownReason, Verdict, VerificationStatus};
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

fn ct_eq_48(a: &[u8; 48], b: &[u8; 48]) -> bool {
    let mut diff = 0u8;
    for i in 0..48 {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

/// Local single-process holdout oracle barrier enforcing `specs/pty.md` §1.2 and §3.5–3.6.
pub struct LocalOracleBarrier<P: HoldoutProbe> {
    target_root: PathBuf,
    store: Arc<OracleStore>,
    probe: P,
}

impl<P: HoldoutProbe> LocalOracleBarrier<P> {
    /// Creates a barrier bound to `target_root`, an owned [`OracleStore`], and a [`HoldoutProbe`].
    pub fn new(target_root: PathBuf, store: Arc<OracleStore>, probe: P) -> Self {
        Self {
            target_root,
            store,
            probe,
        }
    }
}

impl<P: HoldoutProbe> OracleBarrier for LocalOracleBarrier<P> {
    fn evaluate(&self, view: AuthorView) -> Result<AuditorView, OracleError> {
        let now_ns = view.eval_utc.parse_rfc3339_utc_ns().ok_or_else(|| {
            OracleError::IsolationCheckFailed {
                reason: "eval_utc must be a valid RFC 3339 UTC timestamp ending in Z".to_owned(),
            }
        })?;
        if !is_valid_identifier(&view.task_id) || !is_valid_identifier(&view.requested_suite_id) {
            return Err(OracleError::BarrierSchemaViolation);
        }

        // 1. Two-halves liveness self-test before grading any candidate.
        let liveness = self.probe.run_liveness()?;
        if !is_valid_identifier(&liveness.detector_id)
            || !is_valid_identifier(&liveness.detector_version)
        {
            return Err(OracleError::BarrierSchemaViolation);
        }
        self.store.record_liveness(&liveness, now_ns)?;
        if !liveness.clean_control_ok || !liveness.planted_positive_ok {
            return Err(OracleError::DetectorInert {
                detector_id: liveness.detector_id,
            });
        }

        // 2. O_RDONLY | O_NOFOLLOW pre-run SHA-384 custody walk.
        let (pre_sha, _) = walk_tree_custody(&self.target_root)?;
        if !ct_eq_48(&pre_sha.0, &view.candidate_tree_sha384.0) {
            return Err(OracleError::IsolationCheckFailed {
                reason: "candidate_tree_sha384 does not match pre-run tree custody".to_owned(),
            });
        }

        // 3. Pre-execution budget decrement committed before probe runs.
        let receipt_id = *Uuid::now_v7().as_bytes();
        let (_, remaining) =
            self.store
                .reserve_probe(receipt_id, &view, pre_sha, Bucket::Deterministic, now_ns)?;

        // 4. Execute holdout probe against target tree.
        let mut outcome = match self.probe.run_probe(&self.target_root, &view) {
            Ok(outcome) => outcome,
            Err(err) => {
                let safe_detail = crate::sanitize_oracle_text(&err.to_string(), 256);
                let _ = self.store.fail_probe(
                    receipt_id,
                    &view.eval_utc.0,
                    "OracleProbeError",
                    &safe_detail,
                    now_ns,
                );
                return Err(err);
            }
        };

        // 5. Post-run custody check verifying read-only integrity.
        let (post_sha, _) = match walk_tree_custody(&self.target_root) {
            Ok(res) => res,
            Err(err) => {
                let safe_detail = crate::sanitize_oracle_text(&err.to_string(), 256);
                let _ = self.store.fail_probe(
                    receipt_id,
                    &view.eval_utc.0,
                    "OraclePostCustodyError",
                    &safe_detail,
                    now_ns,
                );
                return Err(err);
            }
        };
        outcome.envelope.summary = crate::sanitize_oracle_text(&outcome.envelope.summary, 256);
        outcome.envelope.bucket = outcome.bucket;
        if outcome.bucket == Bucket::NonDeterministic {
            outcome.envelope.tier = outcome.envelope.tier.min(EvidenceTier::Heuristic);
        }
        outcome.envelope.verdict = outcome.envelope.status.to_verdict();
        outcome.envelope.pre_tree_sha384 = pre_sha;
        outcome.envelope.post_tree_sha384 = post_sha;
        outcome.envelope.eval_utc = view.eval_utc.0;

        if !ct_eq_48(&post_sha.0, &pre_sha.0) {
            outcome.envelope.read_only_verified = false;
            outcome.envelope.status = VerificationStatus::Unknown {
                reason: UnknownReason::TreeMutated,
            };
            outcome.envelope.verdict = Verdict::Unknown {
                reason: UnknownReason::TreeMutated,
            };
            self.store
                .complete_probe(receipt_id, post_sha, false, &outcome.envelope, now_ns)?;
            return Err(OracleError::ReadOnlyViolation);
        }

        outcome.envelope.read_only_verified = true;
        self.store
            .complete_probe(receipt_id, post_sha, true, &outcome.envelope, now_ns)?;

        Ok(AuditorView {
            run_id: view.run_id,
            receipt_id,
            suite_id: view.requested_suite_id,
            bucket: outcome.bucket,
            envelope: outcome.envelope,
            read_only_verified: true,
            probes_remaining: remaining,
            pre_tree_sha384: pre_sha,
            post_tree_sha384: post_sha,
        })
    }

    fn pending_receipts(&self, limit: usize) -> Result<Vec<OracleReceipt>, OracleError> {
        self.store.pending_receipts(limit)
    }

    fn ack_receipts(&self, receipt_ids: &[[u8; 16]]) -> Result<(), OracleError> {
        self.store.ack_receipts(receipt_ids)
    }
}

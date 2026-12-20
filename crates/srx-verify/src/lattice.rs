//! Epistemic subordination, bucket capping, transient classification, and disposition lattice.

use crate::VerifyReport;
use srx_proto::{
    AssuranceRank, Bucket, Disposition, EvidenceTier, UnknownReason, Verdict, VerificationEnvelope,
    VerificationStatus,
};

/// Caps `Bucket::NonDeterministic` findings at `Heuristic` tier and `UnverifiedCandidate` rank.
pub fn enforce_bucket_cap(
    bucket: Bucket,
    tier: EvidenceTier,
    rank: AssuranceRank,
) -> (EvidenceTier, AssuranceRank) {
    match bucket {
        Bucket::Deterministic => (tier, rank),
        Bucket::NonDeterministic => {
            let capped_tier = if tier > EvidenceTier::Heuristic {
                EvidenceTier::Heuristic
            } else {
                tier
            };
            let capped_rank = if rank < AssuranceRank::UnverifiedCandidate {
                AssuranceRank::UnverifiedCandidate
            } else {
                rank
            };
            (capped_tier, capped_rank)
        }
    }
}

/// Returns true for transient statuses excluded from permanent `verify_cache`.
pub const fn is_transient_unknown(status: &VerificationStatus) -> bool {
    match status {
        VerificationStatus::TimedOut | VerificationStatus::Error { .. } => true,
        VerificationStatus::Unknown { reason } => matches!(
            reason,
            UnknownReason::TimedOut
                | UnknownReason::ResourceExhausted
                | UnknownReason::Cancelled
                | UnknownReason::AvailabilityHold
                | UnknownReason::InternalError
                | UnknownReason::DetectorInert
                | UnknownReason::TreeMutated
        ),
        VerificationStatus::Verified
        | VerificationStatus::BoundedVerified { .. }
        | VerificationStatus::CounterexampleFound
        | VerificationStatus::Violated
        | VerificationStatus::Unsupported { .. } => false,
    }
}

/// Combines verification reports using epistemic subordination and lattice `min()`.
///
/// Rules (`specs/verify.md` Section 1.3):
/// - Empty report slice returns [`Disposition::Hold`].
/// - [`AssuranceRank::ExperimentalPrototype`] entries are quarantined and ignored.
/// - Any `Bucket::Deterministic` failure, inert detector, tree mutation, or `Block` forces `Block`.
/// - `Bucket::NonDeterministic` reports alone never exceed [`Disposition::Hold`].
pub fn compute_disposition(reports: &[VerifyReport]) -> Disposition {
    let mut saw_active = false;
    let mut saw_deterministic_pass = false;
    let mut acc = Disposition::Ship;

    for report in reports {
        if report.assurance_rank == AssuranceRank::ExperimentalPrototype {
            continue;
        }
        saw_active = true;

        let (_, capped_rank) = enforce_bucket_cap(
            report.envelope.bucket,
            report.envelope.tier,
            report.assurance_rank,
        );

        let effective = match report.envelope.bucket {
            Bucket::Deterministic => {
                if matches!(report.envelope.verdict, Verdict::Fail)
                    || matches!(
                        report.envelope.verdict,
                        Verdict::Unknown {
                            reason: UnknownReason::DetectorInert | UnknownReason::TreeMutated
                        }
                    )
                    || report.disposition == Disposition::Block
                {
                    Disposition::Block
                } else if !report.envelope.is_pass() {
                    report.disposition.min(Disposition::Hold)
                } else {
                    saw_deterministic_pass = true;
                    report.disposition
                }
            }
            Bucket::NonDeterministic => {
                let _ = capped_rank;
                report.disposition.min(Disposition::Hold)
            }
        };

        acc = acc.min(effective);
    }

    if !saw_active {
        return Disposition::Hold;
    }
    if !saw_deterministic_pass && acc > Disposition::Hold {
        return Disposition::Hold;
    }
    acc
}

/// Returns true only when `next` satisfies epistemic override rules over `prior`.
pub fn verify_override_allowed(prior: &VerificationEnvelope, next: &VerificationEnvelope) -> bool {
    next.may_override(prior)
}

//! Deterministic verification gates: diff scope, assertion balance, rule promotion, and TrustRoot.

use crate::{
    AssertionBalanceGate, DiffScopeCeiling, DiffScopeVerdict, FailureAttribution,
    FileAssertionDelta, FixturePair, SupplyChainError, TrustRoot, VerificationFinding,
};
use srx_proto::{
    AssuranceRank, Bucket, BufferRev, ByteOffset, ByteSpan, Disposition, EvidenceTier,
    VerificationStatus,
};
use std::collections::{BTreeMap, BTreeSet};

/// Pure-Rust glob matcher supporting `*`, `?`, and `**` path segments.
pub fn glob_matches(pattern: &str, path: &str) -> bool {
    let pat_parts: Vec<&str> = pattern.split('/').collect();
    let path_parts: Vec<&str> = path.split('/').collect();
    glob_parts_match(&pat_parts, &path_parts)
}

fn glob_parts_match(pat: &[&str], path: &[&str]) -> bool {
    if pat.is_empty() {
        return path.is_empty();
    }
    if pat[0] == "**" {
        if glob_parts_match(&pat[1..], path) {
            return true;
        }
        return !path.is_empty() && glob_parts_match(pat, &path[1..]);
    }
    if path.is_empty() {
        return false;
    }
    segment_matches(pat[0].as_bytes(), path[0].as_bytes())
        && glob_parts_match(&pat[1..], &path[1..])
}

fn segment_matches(pat: &[u8], txt: &[u8]) -> bool {
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut match_ti) = (None::<usize>, 0usize);
    while ti < txt.len() {
        if pi < pat.len() && (pat[pi] == b'?' || pat[pi] == txt[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < pat.len() && pat[pi] == b'*' {
            star = Some(pi);
            match_ti = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            match_ti += 1;
            ti = match_ti;
        } else {
            return false;
        }
    }
    while pi < pat.len() && pat[pi] == b'*' {
        pi += 1;
    }
    pi == pat.len()
}

/// Evaluates hard diff-scope ceilings (`W-04`) before PR draft or promotion.
pub fn evaluate_diff_scope(
    ceiling: &DiffScopeCeiling,
    changed_paths: &[String],
    changed_lines: u32,
    now_ns: i64,
) -> DiffScopeVerdict {
    let changed_files = changed_paths.len() as u32;
    let mut matched_forbidden = Vec::new();
    let mut matched_protected = Vec::new();

    for path in changed_paths {
        let normalized = path.trim_start_matches("./");
        for glob in &ceiling.forbidden_globs {
            if glob_matches(glob, normalized) {
                matched_forbidden.push(format!("{normalized} ({glob})"));
            }
        }
        for protected in &ceiling.protected_paths {
            let pnorm = protected.trim_start_matches("./").trim_end_matches('/');
            if normalized == pnorm
                || normalized
                    .strip_prefix(pnorm)
                    .is_some_and(|rest| rest.starts_with('/'))
            {
                matched_protected.push(normalized.to_owned());
            }
        }
    }

    let violated = changed_files > ceiling.max_files
        || changed_lines > ceiling.max_changed_lines
        || !matched_forbidden.is_empty()
        || !matched_protected.is_empty();

    DiffScopeVerdict {
        status: if violated {
            VerificationStatus::Violated
        } else {
            VerificationStatus::Verified
        },
        disposition: if violated {
            Disposition::Block
        } else {
            Disposition::ShipEligible
        },
        changed_files,
        changed_lines,
        matched_forbidden,
        matched_protected,
        evaluated_ns: now_ns,
    }
}

/// Evaluates tautological assertion blocks and per-file assertion floors (`W-05`).
pub fn evaluate_assertion_balance(
    gate: &AssertionBalanceGate,
    deltas: &[FileAssertionDelta],
) -> (VerificationStatus, Disposition, Vec<VerificationFinding>) {
    let _ = gate.rule_pack_sha256;
    let mut findings = Vec::new();
    let zero_span = ByteSpan {
        start: ByteOffset(0),
        end: ByteOffset(0),
        rev: BufferRev(0),
    };

    for delta in deltas {
        for hit in &delta.blocked_hits {
            findings.push(VerificationFinding {
                rule_id: "ASSERT-TAUTOLOGY".to_owned(),
                bucket: Bucket::Deterministic,
                evidence_tier: EvidenceTier::BoundedProof,
                assurance_rank: AssuranceRank::DeterministicProof,
                attribution: FailureAttribution::CodeDefect,
                path: delta.rel_path.clone(),
                span: zero_span,
                message: format!("blocked tautological or skipped assertion pattern: {hit}"),
                replay_token: None,
            });
        }
        if gate.enforce_per_file_floor && delta.after_assertions < delta.before_assertions {
            findings.push(VerificationFinding {
                rule_id: "ASSERT-FLOOR-DROP".to_owned(),
                bucket: Bucket::Deterministic,
                evidence_tier: EvidenceTier::BoundedProof,
                assurance_rank: AssuranceRank::DeterministicProof,
                attribution: FailureAttribution::CodeDefect,
                path: delta.rel_path.clone(),
                span: zero_span,
                message: format!(
                    "assertion count dropped from {} to {}",
                    delta.before_assertions, delta.after_assertions
                ),
                replay_token: None,
            });
        }
    }

    if findings.is_empty() {
        (
            VerificationStatus::Verified,
            Disposition::ShipEligible,
            findings,
        )
    } else {
        (VerificationStatus::Violated, Disposition::Block, findings)
    }
}

/// Tracks repeated rejection signatures and emits a [`FixturePair`] scaffold at threshold (`3`).
#[derive(Debug, Clone)]
pub struct RulePromotionTracker {
    threshold: u32,
    counts: BTreeMap<String, u32>,
}

impl Default for RulePromotionTracker {
    fn default() -> Self {
        Self::new(3)
    }
}

impl RulePromotionTracker {
    /// Creates a promotion tracker with minimum count `threshold` (clamped to at least `1`).
    pub fn new(threshold: u32) -> Self {
        Self {
            threshold: threshold.max(1),
            counts: BTreeMap::new(),
        }
    }

    /// Records one rejection signature and emits a paired fixture scaffold when threshold is met.
    pub fn record_rejection(
        &mut self,
        signature: &str,
        expected_code: &str,
    ) -> Option<FixturePair> {
        let count = self.counts.entry(signature.to_owned()).or_insert(0);
        *count = count.saturating_add(1);
        if *count == self.threshold {
            let slug = signature
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() {
                        c.to_ascii_lowercase()
                    } else {
                        '-'
                    }
                })
                .collect::<String>();
            Some(FixturePair {
                rule_id: format!("PROMOTED-{}", slug.trim_matches('-').to_ascii_uppercase()),
                planted_positive_path: format!("fixtures/{slug}/planted_positive.txt"),
                clean_twin_path: format!("fixtures/{slug}/clean_twin.txt"),
                expected_code: expected_code.to_owned(),
            })
        } else {
            None
        }
    }

    /// Returns current rejection count for `signature`.
    pub fn count(&self, signature: &str) -> u32 {
        self.counts.get(signature).copied().unwrap_or(0)
    }
}

/// Validates anti-rollback version, validity window, revocations, and SoD quorum on a [`TrustRoot`].
pub fn verify_trust_root(
    root: &TrustRoot,
    last_seen_version: u64,
    now_ns: i64,
    active_signer_key_ids: &[String],
) -> Result<(), SupplyChainError> {
    if root.version < last_seen_version {
        return Err(SupplyChainError::RollbackDetected {
            seen: last_seen_version,
            got: root.version,
        });
    }
    if now_ns < root.not_before_ns || now_ns > root.expires_ns {
        return Err(SupplyChainError::ExpiredTrustRoot(format!(
            "now_ns={now_ns} outside {}..={}",
            root.not_before_ns, root.expires_ns
        )));
    }
    let known: BTreeSet<&str> = root.signers.iter().map(|s| s.key_id.as_str()).collect();
    let mut valid_signers: BTreeSet<&str> = BTreeSet::new();
    for key_id in active_signer_key_ids {
        if root.revoked_key_ids.contains(key_id) {
            return Err(SupplyChainError::RevokedSigner(key_id.clone()));
        }
        if !known.contains(key_id.as_str()) {
            return Err(SupplyChainError::SignatureInvalid(format!(
                "unknown signer key {key_id}"
            )));
        }
        valid_signers.insert(key_id.as_str());
    }
    if valid_signers.len() < usize::from(root.quorum_m) {
        return Err(SupplyChainError::SodViolation(format!(
            "quorum requires {} distinct signers, got {}",
            root.quorum_m,
            valid_signers.len()
        )));
    }
    Ok(())
}

//! Cached lane scheduler, confined SHA-384 tree hashing, and `SteLintBackend` (`Lane0`).

use crate::lattice::{enforce_bucket_cap, is_transient_unknown};
use crate::{
    CacheKey, FailureAttribution, LivenessReport, VerificationFinding, VerifierBackend,
    VerifyError, VerifyReport, VerifyRequest,
};
use sha2::{Digest, Sha384};
use srx_lint::{DefaultSteLinter, ExternalDictPolicy, LintSeverity, SteGlossary, SteLinter};
use srx_proto::{
    AssuranceRank, Bucket, BufferRev, ByteOffset, ByteSpan, ContentDigest, Disposition,
    EvidenceTier, ProtoVersion, Sha384Digest, UnknownReason, Verdict, VerificationEnvelope,
    VerificationStatus, VerifyLane,
};
use srx_sys::{ConfinedDir, NativeFs, OsFs};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use uuid::Uuid;

const MAX_VERIFY_FILE_BYTES: u64 = 256 * 1024;

/// In-memory content-addressed cache rejecting transient `Unknown` statuses.
#[derive(Debug, Default)]
pub struct VerifyCache {
    entries: HashMap<CacheKey, VerifyReport>,
}

impl VerifyCache {
    /// Creates an empty verification cache.
    pub fn new() -> Self {
        Self::default()
    }

    /// Looks up a cached deterministic report by [`CacheKey`].
    pub fn get(&self, key: &CacheKey) -> Option<&VerifyReport> {
        self.entries.get(key)
    }

    /// Inserts a report only if its status is non-transient and `read_only_verified` holds.
    pub fn insert(&mut self, report: VerifyReport) -> bool {
        if is_transient_unknown(&report.envelope.status) || !report.envelope.read_only_verified {
            return false;
        }
        self.entries.insert(report.cache_key.clone(), report);
        true
    }

    /// Returns number of cached entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns true when the cache has no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Computes a deterministic SHA-384 digest over `rel_paths` strictly beneath `root`.
pub fn hash_confined_tree_sha384(
    root: &Path,
    rel_paths: &[String],
) -> Result<Sha384Digest, VerifyError> {
    let confined =
        ConfinedDir::open(root).map_err(|e| VerifyError::SandboxViolation(e.to_string()))?;
    let fs = NativeFs;
    let mut sorted = rel_paths.to_vec();
    sorted.sort();
    sorted.dedup();

    let mut hasher = Sha384::new();
    for rel in &sorted {
        let bytes = fs
            .read_capped_under(&confined, rel, MAX_VERIFY_FILE_BYTES)
            .map_err(|e| VerifyError::SandboxViolation(e.to_string()))?;
        hasher.update(rel.as_bytes());
        hasher.update([0u8]);
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
        hasher.update([0u8]);
    }
    let digest = hasher.finalize();
    let mut out = [0u8; 48];
    out.copy_from_slice(&digest);
    Ok(Sha384Digest(out))
}

/// Risk-tiered scheduler enforcing UTC clocks, `two-halves` liveness, cache rules, and RO custody.
#[derive(Debug, Default)]
pub struct VerifyScheduler {
    pub cache: VerifyCache,
}

impl VerifyScheduler {
    /// Creates a scheduler with an empty cache.
    pub fn new() -> Self {
        Self::default()
    }

    /// Executes one backend with mandatory liveness self-test and pre/post SHA-384 verification.
    pub fn run_backend(
        &mut self,
        backend: &dyn VerifierBackend,
        req: &VerifyRequest,
        rule_pack_sha256: [u8; 32],
        lane_config_sha256: [u8; 32],
        now_ns: i64,
    ) -> Result<VerifyReport, VerifyError> {
        if req.eval_utc.is_empty() || !req.eval_utc.ends_with('Z') {
            return Err(VerifyError::InvalidInput(
                "eval_utc must be a non-empty RFC 3339 UTC timestamp ending in Z".to_owned(),
            ));
        }

        let root = Path::new(&req.worktree_root);
        let pre_sha = hash_confined_tree_sha384(root, &req.changed_paths)?;
        let cache_key = CacheKey {
            tree_sha384: pre_sha,
            tool_id: backend.tool_id().to_owned(),
            tool_version: backend.tool_version().to_owned(),
            rule_pack_sha256,
            lane_config_sha256,
        };

        if let Some(hit) = self.cache.get(&cache_key) {
            return Ok(hit.clone());
        }

        // Mandatory two-halves liveness self-test before inspecting target.
        let liveness = backend.run_liveness()?;
        if !liveness.clean_twin_passed || !liveness.planted_positive_caught {
            let mut metadata = BTreeMap::new();
            metadata.insert(
                "inert_code".to_owned(),
                liveness
                    .inert_code
                    .unwrap_or_else(|| "STANDALONE_INSTRUMENT_INERT".to_owned()),
            );
            metadata.insert("detector_id".to_owned(), liveness.detector_id);
            let status = VerificationStatus::Unknown {
                reason: UnknownReason::DetectorInert,
            };
            let envelope = VerificationEnvelope {
                schema_version: ProtoVersion::CURRENT,
                envelope_id: *Uuid::now_v7().as_bytes(),
                change_id: req.change_id,
                tree_oid: req.tree_oid,
                pre_tree_sha384: pre_sha,
                post_tree_sha384: pre_sha,
                bucket: backend.bucket(),
                tier: EvidenceTier::Unverified,
                status,
                verdict: Verdict::Unknown {
                    reason: UnknownReason::DetectorInert,
                },
                verifier_id: backend.tool_id().to_owned(),
                tool_version: backend.tool_version().to_owned(),
                eval_utc: req.eval_utc.clone(),
                duration_ms: 0,
                evidence_digest: ContentDigest([0u8; 32]),
                read_only_verified: true,
                summary: "detector failed two-halves liveness self-test".to_owned(),
            };
            return Ok(VerifyReport {
                envelope,
                lane: backend.lane(),
                assurance_rank: AssuranceRank::CoverageGap,
                disposition: Disposition::Block,
                attribution: FailureAttribution::OracleDefect,
                cache_key,
                recorded_ns: now_ns,
                replay_tokens: Vec::new(),
                findings: Vec::new(),
                metadata,
            });
        }

        let mut report = backend.execute(req)?;
        let post_sha = hash_confined_tree_sha384(root, &req.changed_paths)?;
        report.cache_key = cache_key;
        report.recorded_ns = now_ns;
        report.envelope.pre_tree_sha384 = pre_sha;
        report.envelope.post_tree_sha384 = post_sha;

        if post_sha != pre_sha {
            report.envelope.read_only_verified = false;
            report.envelope.status = VerificationStatus::Unknown {
                reason: UnknownReason::TreeMutated,
            };
            report.envelope.verdict = Verdict::Unknown {
                reason: UnknownReason::TreeMutated,
            };
            report.disposition = Disposition::Block;
            report.attribution = FailureAttribution::SandboxFault;
            report.envelope.summary = "worktree mutated during verification check".to_owned();
            return Ok(report);
        }

        report.envelope.read_only_verified = true;
        let (capped_tier, capped_rank) = enforce_bucket_cap(
            report.envelope.bucket,
            report.envelope.tier,
            report.assurance_rank,
        );
        report.envelope.tier = capped_tier;
        report.assurance_rank = capped_rank;
        if report.envelope.bucket == Bucket::NonDeterministic
            && report.disposition > Disposition::Hold
        {
            report.disposition = Disposition::Hold;
        }

        let _ = self.cache.insert(report.clone());
        Ok(report)
    }
}

/// Real `Lane0` deterministic backend wrapping `srx-lint`.
#[derive(Default)]
pub struct SteLintBackend {
    glossary: SteGlossary,
    linter: DefaultSteLinter,
}

impl SteLintBackend {
    /// Creates a `Lane0` ASD-STE100 verifier using `glossary`.
    pub fn new(glossary: SteGlossary) -> Self {
        Self {
            glossary,
            linter: DefaultSteLinter::default(),
        }
    }
}

impl VerifierBackend for SteLintBackend {
    fn tool_id(&self) -> &str {
        "srx-lint"
    }

    fn tool_version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }

    fn lane(&self) -> VerifyLane {
        VerifyLane::Lane0
    }

    fn bucket(&self) -> Bucket {
        Bucket::Deterministic
    }

    fn run_liveness(&self) -> Result<LivenessReport, VerifyError> {
        let ext = ExternalDictPolicy::default();
        let clean = self
            .linter
            .lint_document("clean.md", "Run cargo test.", &self.glossary, &ext)
            .map_err(|e| VerifyError::InertDetector(e.to_string()))?;
        let planted = self
            .linter
            .lint_document(
                "planted.md",
                "We should utilize this tool.",
                &self.glossary,
                &ext,
            )
            .map_err(|e| VerifyError::InertDetector(e.to_string()))?;
        let clean_ok = clean.iter().all(|d| d.severity != LintSeverity::Error);
        let matched = planted.first().map(|d| d.rule_id.clone());
        let planted_ok = matched.is_some();
        Ok(LivenessReport {
            detector_id: self.tool_id().to_owned(),
            clean_twin_passed: clean_ok,
            planted_positive_caught: planted_ok,
            matched_rule_id: matched,
            inert_code: if clean_ok && planted_ok {
                None
            } else {
                Some("STANDALONE_INSTRUMENT_INERT".to_owned())
            },
        })
    }

    fn execute(&self, req: &VerifyRequest) -> Result<VerifyReport, VerifyError> {
        let root = ConfinedDir::open(Path::new(&req.worktree_root))
            .map_err(|e| VerifyError::SandboxViolation(e.to_string()))?;
        let fs = NativeFs;
        let ext = ExternalDictPolicy::default();
        let mut findings = Vec::new();
        let mut has_error = false;
        let mut digest_hasher = blake3::Hasher::new();

        for rel in &req.changed_paths {
            if !rel.ends_with(".md") {
                continue;
            }
            let bytes = fs
                .read_capped_under(&root, rel, MAX_VERIFY_FILE_BYTES)
                .map_err(|e| VerifyError::SandboxViolation(e.to_string()))?;
            let text = std::str::from_utf8(&bytes)
                .map_err(|e| VerifyError::InvalidInput(format!("{rel}: invalid UTF-8: {e}")))?;
            digest_hasher.update(rel.as_bytes());
            digest_hasher.update(&bytes);
            let diags = self
                .linter
                .lint_document(rel, text, &self.glossary, &ext)
                .map_err(|e| VerifyError::InvalidInput(e.to_string()))?;
            for d in diags {
                if d.severity == LintSeverity::Error {
                    has_error = true;
                }
                findings.push(VerificationFinding {
                    rule_id: d.rule_id,
                    bucket: Bucket::Deterministic,
                    evidence_tier: EvidenceTier::BoundedProof,
                    assurance_rank: if d.severity == LintSeverity::Error {
                        AssuranceRank::DeterministicProof
                    } else {
                        AssuranceRank::UnverifiedCandidate
                    },
                    attribution: FailureAttribution::SpecDefect,
                    path: d.rel_path,
                    span: ByteSpan {
                        start: d.start,
                        end: d.end,
                        rev: BufferRev(0),
                    },
                    message: d.message,
                    replay_token: None,
                });
            }
        }

        let status = if has_error {
            VerificationStatus::Violated
        } else {
            VerificationStatus::Verified
        };
        let verdict = status.to_verdict();
        let disposition = if has_error {
            Disposition::Block
        } else {
            Disposition::ShipEligible
        };
        let evidence_digest = ContentDigest(*digest_hasher.finalize().as_bytes());
        let envelope = VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: *Uuid::now_v7().as_bytes(),
            change_id: req.change_id,
            tree_oid: req.tree_oid,
            pre_tree_sha384: Sha384Digest([0u8; 48]),
            post_tree_sha384: Sha384Digest([0u8; 48]),
            bucket: Bucket::Deterministic,
            tier: EvidenceTier::BoundedProof,
            status,
            verdict,
            verifier_id: self.tool_id().to_owned(),
            tool_version: self.tool_version().to_owned(),
            eval_utc: req.eval_utc.clone(),
            duration_ms: 0,
            evidence_digest,
            read_only_verified: true,
            summary: format!("srx-lint found {} diagnostic(s)", findings.len()),
        };

        Ok(VerifyReport {
            envelope,
            lane: VerifyLane::Lane0,
            assurance_rank: if has_error {
                AssuranceRank::DeterministicProof
            } else {
                AssuranceRank::ScopedExecutedClean
            },
            disposition,
            attribution: if has_error {
                FailureAttribution::SpecDefect
            } else {
                FailureAttribution::NotApplicable
            },
            cache_key: CacheKey {
                tree_sha384: Sha384Digest([0u8; 48]),
                tool_id: self.tool_id().to_owned(),
                tool_version: self.tool_version().to_owned(),
                rule_pack_sha256: [0u8; 32],
                lane_config_sha256: [0u8; 32],
            },
            recorded_ns: 0,
            replay_tokens: Vec::new(),
            findings,
            metadata: BTreeMap::new(),
        })
    }
}

/// Convenience helper returning a zero `ByteOffset` span.
pub const fn empty_span() -> ByteSpan {
    ByteSpan {
        start: ByteOffset(0),
        end: ByteOffset(0),
        rev: BufferRev(0),
    }
}

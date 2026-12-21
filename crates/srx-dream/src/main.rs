#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-dream` offline self-refine worker CLI supporting `--self-test`, `--version`, and `--help`.

use srx_dream::{
    CandidateProposal, CandidateProposer, DeterministicVerifier, DreamBudget, DreamError,
    DreamLedger, DreamRunConfig, DreamWorker, RoundContext, StopReason, compute_prompt_digest,
};
use srx_oracle::{
    AuthorView, EvalUtc, HoldoutProbe, LocalOracleBarrier, OracleError, OracleStore, ProbeLiveness,
    ProbeRunOutcome, walk_tree_custody,
};
use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EvidenceTier, Oid, ProtoVersion,
    RepoHashAlgo, Sha384Digest, Verdict, VerificationEnvelope, VerificationStatus, VerifyLane,
};
use srx_verify::{CacheKey, FailureAttribution, VerifyReport};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn print_help() {
    println!("srx-dream - Offline self-refine worker for Sharbh");
    println!();
    println!("USAGE:");
    println!("  srx-dream --self-test");
    println!("  srx-dream --help");
    println!("  srx-dream --version");
}

struct SelfTestProposer {
    tree_sha384: Sha384Digest,
    sent: bool,
}

impl CandidateProposer for SelfTestProposer {
    fn propose(&mut self, ctx: &RoundContext) -> Result<Option<CandidateProposal>, DreamError> {
        if self.sent {
            return Ok(None);
        }
        self.sent = true;
        Ok(Some(CandidateProposal {
            candidate_id: "self-test-cand-1".to_owned(),
            round: ctx.round,
            tree_sha384: self.tree_sha384,
            diff_summary: "deterministic self-test candidate".to_owned(),
            prompt_sha256: compute_prompt_digest("private raw prompt omitted from receipts"),
            tokens_consumed: 256,
            wall_ms: 15,
            score_milli: 900,
            metadata: BTreeMap::new(),
        }))
    }
}

struct SelfTestVerifier;

impl DeterministicVerifier for SelfTestVerifier {
    fn verify(&mut self, proposal: &CandidateProposal) -> Result<Vec<VerifyReport>, DreamError> {
        let tree_oid = Oid::from_slice(RepoHashAlgo::Sha256, &[2u8; 32])
            .ok_or_else(|| DreamError::Verifier("invalid tree_oid".to_owned()))?;
        let envelope = VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: *Uuid::now_v7().as_bytes(),
            change_id: ChangeId([1u8; 16]),
            tree_oid,
            pre_tree_sha384: proposal.tree_sha384,
            post_tree_sha384: proposal.tree_sha384,
            bucket: Bucket::Deterministic,
            tier: EvidenceTier::DynamicTest,
            status: VerificationStatus::Verified,
            verdict: Verdict::Pass,
            verifier_id: "srx-dream-self-test".to_owned(),
            tool_version: env!("CARGO_PKG_VERSION").to_owned(),
            eval_utc: "2026-12-21T12:00:00Z".to_owned(),
            duration_ms: 5,
            evidence_digest: ContentDigest([3u8; 32]),
            read_only_verified: true,
            summary: "Bucket D pass".to_owned(),
        };
        Ok(vec![VerifyReport {
            envelope,
            lane: VerifyLane::Lane0,
            assurance_rank: AssuranceRank::ScopedExecutedClean,
            disposition: Disposition::Ship,
            attribution: FailureAttribution::NotApplicable,
            cache_key: CacheKey {
                tree_sha384: proposal.tree_sha384,
                tool_id: "srx-dream-self-test".to_owned(),
                tool_version: env!("CARGO_PKG_VERSION").to_owned(),
                rule_pack_sha256: [4u8; 32],
                lane_config_sha256: [5u8; 32],
            },
            recorded_ns: 1_766_318_400_000_000_000,
            replay_tokens: Vec::new(),
            findings: Vec::new(),
            metadata: BTreeMap::new(),
        }])
    }
}

struct SelfTestOracleProbe;

impl HoldoutProbe for SelfTestOracleProbe {
    fn run_liveness(&self) -> Result<ProbeLiveness, OracleError> {
        Ok(ProbeLiveness {
            detector_id: "dream-self-test-probe".to_owned(),
            detector_version: env!("CARGO_PKG_VERSION").to_owned(),
            clean_control_ok: true,
            planted_positive_ok: true,
        })
    }

    fn run_probe(
        &self,
        _target_root: &Path,
        view: &AuthorView,
    ) -> Result<ProbeRunOutcome, OracleError> {
        let tree_oid = Oid::from_slice(RepoHashAlgo::Sha256, &[2u8; 32]).ok_or_else(|| {
            OracleError::IsolationCheckFailed {
                reason: "invalid tree_oid".to_owned(),
            }
        })?;
        Ok(ProbeRunOutcome {
            bucket: Bucket::Deterministic,
            envelope: VerificationEnvelope {
                schema_version: ProtoVersion::CURRENT,
                envelope_id: *Uuid::now_v7().as_bytes(),
                change_id: ChangeId([1u8; 16]),
                tree_oid,
                pre_tree_sha384: view.candidate_tree_sha384,
                post_tree_sha384: view.candidate_tree_sha384,
                bucket: Bucket::Deterministic,
                tier: EvidenceTier::DynamicTest,
                status: VerificationStatus::Verified,
                verdict: Verdict::Pass,
                verifier_id: "dream-self-test-probe".to_owned(),
                tool_version: env!("CARGO_PKG_VERSION").to_owned(),
                eval_utc: view.eval_utc.0.clone(),
                duration_ms: 2,
                evidence_digest: ContentDigest([6u8; 32]),
                read_only_verified: true,
                summary: "holdout passed".to_owned(),
            },
        })
    }
}

fn run_self_test() -> Result<(), String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-dream-self-test-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir(&dir).map_err(|e| format!("mkdir self-test dir: {e}"))?;
    let tree = dir.join("workspace");
    fs::create_dir(&tree).map_err(|e| format!("mkdir workspace: {e}"))?;
    fs::write(tree.join("lib.rs"), "pub fn ok() -> bool { true }\n")
        .map_err(|e| format!("write lib.rs: {e}"))?;

    let result = (|| -> Result<(), String> {
        let (tree_sha, _) = walk_tree_custody(&tree).map_err(|e| e.to_string())?;
        let now_ns = 1_766_318_400_000_000_000i64;
        let store = Arc::new(
            OracleStore::open(&dir.join("srx-oracle.db"), now_ns).map_err(|e| e.to_string())?,
        );
        store
            .register_budget("dream-suite", [7u8; 16], [8u8; 32], 4, now_ns)
            .map_err(|e| e.to_string())?;
        let barrier =
            LocalOracleBarrier::new(tree.clone(), Arc::clone(&store), SelfTestOracleProbe);
        let ledger_path = dir.join("dream.jsonl");
        let ledger = DreamLedger::open(&ledger_path).map_err(|e| e.to_string())?;

        let mut worker = DreamWorker::new(
            SelfTestProposer {
                tree_sha384: tree_sha,
                sent: false,
            },
            SelfTestVerifier,
            barrier,
            Some(ledger),
        );
        let summary = worker
            .run(&DreamRunConfig {
                run_id: [9u8; 16],
                task_id: "self-test".to_owned(),
                suite_id: "dream-suite".to_owned(),
                eval_utc: EvalUtc("2026-12-21T12:00:00Z".to_owned()),
                budget: DreamBudget::default(),
            })
            .map_err(|e| e.to_string())?;
        if summary.stop_reason != StopReason::Admitted {
            return Err(format!("unexpected stop reason: {:?}", summary.stop_reason));
        }

        let ledger_text =
            fs::read_to_string(&ledger_path).map_err(|e| format!("read ledger: {e}"))?;
        if ledger_text.contains("private raw prompt") {
            return Err("raw prompt leaked into dream ledger".to_owned());
        }
        let recovered = DreamLedger::open(&ledger_path)
            .map_err(|e| e.to_string())?
            .recover()
            .map_err(|e| e.to_string())?;
        if recovered.last_admitted_candidate.as_deref() != Some("self-test-cand-1") {
            return Err("ledger recovery lost admitted candidate".to_owned());
        }

        println!("srx-dream self-test: airgap=pass bucket_d=pass oracle=pass ledger=pass");
        Ok(())
    })();

    let _ = fs::remove_dir_all(&dir);
    result
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match refs.as_slice() {
        ["--self-test"] => match run_self_test() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("srx-dream self-test failed: {err}");
                ExitCode::FAILURE
            }
        },
        ["--version" | "-V"] => {
            println!("srx-dream {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        [] | ["--help" | "-h"] => {
            print_help();
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("invalid arguments: {}", refs.join(" "));
            print_help();
            ExitCode::FAILURE
        }
    }
}

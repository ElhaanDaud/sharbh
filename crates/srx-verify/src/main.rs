#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-verify` disposable worker CLI supporting `--help`, `--version`, and `--self-test`.

use ed25519_dalek::SigningKey;
use srx_lint::SteGlossary;
use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EvidenceTier, Oid, ProtoVersion,
    RepoHashAlgo, Sha384Digest, Verdict, VerificationEnvelope, VerificationStatus, VerifyLane,
};
use srx_verify::{
    AssertionBalanceGate, CacheKey, DiffScopeCeiling, FailureAttribution, FileAssertionDelta,
    NonceReplayStore, SteLintBackend, SupplyChainError, TrustRoot, TrustRootSigner,
    VerifierBackend, VerifyReport, decode_base64_strict, encode_base64, evaluate_assertion_balance,
    evaluate_diff_scope, export_offline_proof_bundle, verify_offline_proof_bundle,
};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::process::ExitCode;

fn run_dsse_self_test() -> Result<(), String> {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let pk = sk.verifying_key().to_bytes().to_vec();
    let trust_root = TrustRoot {
        version: 1,
        not_before_ns: 0,
        expires_ns: 1_000,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: "self-test-k1".to_owned(),
            principal_nfc: "self-test-ci".to_owned(),
            public_key_bytes: pk,
        }],
        revoked_key_ids: BTreeSet::new(),
    };
    let report = VerifyReport {
        envelope: VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: [1u8; 16],
            change_id: ChangeId([2u8; 16]),
            tree_oid: Oid {
                algo: RepoHashAlgo::Sha256,
                bytes: [3u8; 32],
            },
            pre_tree_sha384: Sha384Digest([0u8; 48]),
            post_tree_sha384: Sha384Digest([0u8; 48]),
            bucket: Bucket::Deterministic,
            tier: EvidenceTier::BoundedProof,
            status: VerificationStatus::Verified,
            verdict: Verdict::Pass,
            verifier_id: "srx-verify".to_owned(),
            tool_version: env!("CARGO_PKG_VERSION").to_owned(),
            eval_utc: "2026-12-21T00:00:00Z".to_owned(),
            duration_ms: 1,
            evidence_digest: ContentDigest([0u8; 32]),
            read_only_verified: true,
            summary: "self-test".to_owned(),
        },
        lane: VerifyLane::Lane0,
        assurance_rank: AssuranceRank::ScopedExecutedClean,
        disposition: Disposition::ShipEligible,
        attribution: FailureAttribution::NotApplicable,
        cache_key: CacheKey {
            tree_sha384: Sha384Digest([0u8; 48]),
            tool_id: "srx-verify".to_owned(),
            tool_version: env!("CARGO_PKG_VERSION").to_owned(),
            rule_pack_sha256: [0u8; 32],
            lane_config_sha256: [0u8; 32],
        },
        recorded_ns: 100,
        replay_tokens: Vec::new(),
        findings: Vec::new(),
        metadata: BTreeMap::new(),
    };
    let artifact_sha256 = [9u8; 32];
    let bundle = export_offline_proof_bundle(
        &report,
        "srx-verify-self-test",
        artifact_sha256,
        "self-test-nonce-1",
        trust_root,
        &[("self-test-k1", &sk)],
    )
    .map_err(|e| format!("dsse export failed: {e}"))?;

    let mut replay = NonceReplayStore::new(16);
    verify_offline_proof_bundle(&bundle, artifact_sha256, 1, 500, true, false, &mut replay)
        .map_err(|e| format!("dsse verify failed: {e}"))?;

    let mut mutated = bundle;
    let mut payload_bytes = decode_base64_strict(&mutated.envelope.payload)
        .map_err(|e| format!("dsse decode failed: {e}"))?;
    payload_bytes.push(b' ');
    mutated.envelope.payload = encode_base64(&payload_bytes);
    if !matches!(
        verify_offline_proof_bundle(&mutated, artifact_sha256, 1, 500, true, false, &mut replay),
        Err(SupplyChainError::SignatureInvalid(_))
    ) {
        return Err("dsse whitespace-mutation check did not fail closed".to_owned());
    }
    Ok(())
}

fn run_self_test() -> Result<String, String> {
    let backend = SteLintBackend::new(SteGlossary::default());
    let liveness = backend.run_liveness().map_err(|e| e.to_string())?;
    if !liveness.clean_twin_passed || !liveness.planted_positive_caught {
        return Err("srx-lint two-halves liveness self-test failed".to_owned());
    }

    let ceiling = DiffScopeCeiling {
        max_files: 5,
        max_changed_lines: 100,
        forbidden_globs: vec!["**/*.env".to_owned()],
        protected_paths: vec![".git/config".to_owned()],
    };
    let verdict = evaluate_diff_scope(&ceiling, &["src/lib.rs".to_owned()], 12, 0);
    if verdict.disposition != Disposition::ShipEligible {
        return Err("diff scope self-test failed".to_owned());
    }

    let gate = AssertionBalanceGate {
        rule_pack_sha256: [0u8; 32],
        blocked_patterns: vec!["assert!(true)".to_owned()],
        enforce_per_file_floor: true,
    };
    let (_, disp, findings) = evaluate_assertion_balance(
        &gate,
        &[FileAssertionDelta {
            rel_path: "tests/sample.rs".to_owned(),
            before_assertions: 4,
            after_assertions: 4,
            blocked_hits: Vec::new(),
        }],
    );
    if disp != Disposition::ShipEligible || !findings.is_empty() {
        return Err("assertion balance self-test failed".to_owned());
    }

    run_dsse_self_test()?;
    Ok(
        "srx-verify self-test OK: liveness=pass diff_scope=pass assertion_balance=pass dsse_intoto=pass"
            .to_owned(),
    )
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match arg_refs.as_slice() {
        [] | ["--help" | "-h"] => {
            println!("srx-verify - Risk-tiered verification worker for Sharbh");
            println!();
            println!("USAGE:");
            println!("  srx-verify --self-test");
            println!("  srx-verify --help");
            println!("  srx-verify --version");
            ExitCode::SUCCESS
        }
        ["--version" | "-V"] => {
            println!("srx-verify {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        ["--self-test"] => match run_self_test() {
            Ok(line) => {
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ERROR: {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("ERROR: invalid arguments: {}", args.join(" "));
            ExitCode::FAILURE
        }
    }
}

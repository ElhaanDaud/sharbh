#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-verify` disposable worker CLI supporting `--help`, `--version`, and `--self-test`.

use ed25519_dalek::SigningKey;
use srx_lint::SteGlossary;
use srx_policy::CedarPolicyEngine;
use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EvidenceTier, IdempotencyKey, Oid,
    ProtoVersion, RepoHashAlgo, Sha384Digest, TrustRank, Verdict, VerificationEnvelope,
    VerificationStatus, VerifyLane,
};
use srx_sys::ConfinedDir;
use srx_verify::{
    AdeBenchSample, AdebenchMemorySample, AdemarkBudget, AdemarkSample, AdvisoryCache,
    AdvisoryStore, AiBlameSpan, AssertionBalanceGate, CacheKey, CallGraphEvidence,
    DiffScopeCeiling, FailureAttribution, FileAssertionDelta, HunkSnapshot, MigrationCheck,
    MiriBoundarySample, MutationReport, NonCargoComponent, NonceReplayStore, RawTurnInput,
    ReachabilityGap, ReachabilityState, SqliteVerifyCache, SteLintBackend, SupplyChainError,
    SuppressionActor, SuppressionEvent, TrustRoot, TrustRootSigner, VerifierBackend, VerifyError,
    VerifyReport, audit_spdx_expression, audit_symbol_table, check_deferred_ratchet,
    compute_file_assertion_delta, decode_base64_strict, encode_base64, evaluate_ade_bench,
    evaluate_adebench_memory, evaluate_ademark, evaluate_assertion_balance, evaluate_diff_scope,
    evaluate_migration_sql, evaluate_miri_boundary, evaluate_mutation_report,
    evaluate_new_code_gate, evaluate_sca_reachability, evaluate_suppression_event,
    export_offline_proof_bundle, generate_cyclonedx_16_sbom_json, ingest_incident_alert,
    ingest_sarif_bytes, normalized_code_token_hash, parse_deferred_register, record_replay_tape,
    replay_tape_offline, scan_secrets_lane0, sign_suppression_event, validate_lean4_proof_source,
    verify_offline_proof_bundle,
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

fn run_appsec_self_test() -> Result<(), String> {
    let cwd = env::current_dir().map_err(|e| format!("current_dir failed: {e}"))?;
    let root = ConfinedDir::open(&cwd).map_err(|e| format!("confined root failed: {e}"))?;
    let sarif = br#"{"version":"2.1.0","runs":[{"results":[
        {"ruleId":"R1","level":"error","message":{"text":"leak ghp_secret123456"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/lib.rs"},"region":{"startLine":1,"endLine":1}}}],"partialFingerprints":{"p":"abc"}},
        {"ruleId":"R1","level":"error","message":{"text":"dup"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/lib.rs"},"region":{"startLine":1,"endLine":1}}}],"partialFingerprints":{"p":"abc"}}
    ]}]}"#;
    let parsed = ingest_sarif_bytes(sarif, &root, false).map_err(|e| format!("sarif: {e}"))?;
    if parsed.findings.len() != 1
        || parsed.deduplicated_count != 1
        || parsed.assurance_cap != AssuranceRank::UnverifiedCandidate
        || parsed.findings[0].message.contains("ghp_")
    {
        return Err("sarif self-test failed".to_owned());
    }
    let alert = ingest_incident_alert(
        br#"{"alert_id":"a1","source":"webhook","severity":"high","summary":"k=sk-proj-123"}"#,
    )
    .map_err(|e| format!("incident alert: {e}"))?;
    if alert.trust_rank != TrustRank::UntrustedExternal
        || alert.summary_redacted.contains("sk-proj-")
    {
        return Err("incident alert self-test failed".to_owned());
    }

    let reach = evaluate_sca_reachability(&CallGraphEvidence {
        scip_edges_present: false,
        lsp_evicted: false,
        has_macro_or_ffi_call_site: false,
        direct_call_path_found: false,
        package_name: "demo".to_owned(),
        symbol: "fn".to_owned(),
    });
    if reach.state
        != (ReachabilityState::DynamicUnknown {
            gap: ReachabilityGap::IncompleteCallGraph,
        })
        || reach.disposition != Disposition::Hold
    {
        return Err("sca reachability self-test failed".to_owned());
    }

    let store = AdvisoryStore::open_in_memory([1u8; 32], 100, &[])
        .map_err(|e| format!("advisory open: {e}"))?;
    let mut cache = AdvisoryCache::new();
    let stale = store
        .evaluate_packages(&mut cache, Sha384Digest([0u8; 48]), &[], 500, 100)
        .map_err(|e| format!("advisory eval: {e}"))?;
    if stale.disposition != Disposition::Hold
        || stale.detail_code.as_deref() != Some("StaleAdvisoryDb")
    {
        return Err("advisory staleness self-test failed".to_owned());
    }

    let oid = Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [4u8; 32],
    };
    let span = AiBlameSpan {
        path: "src/lib.rs".to_owned(),
        start_line: 1,
        end_line: 1,
        change_id: ChangeId([5u8; 16]),
        normalized_token_hash: normalized_code_token_hash("let x = 1;"),
        assurance_rank: AssuranceRank::UnverifiedCandidate,
    };
    let gate = evaluate_new_code_gate(
        Some(&oid),
        Some(&oid),
        &[span],
        &[HunkSnapshot {
            path: "src/lib.rs".to_owned(),
            start_line: 42,
            end_line: 42,
            source_text: "let   x=1;".to_owned(),
        }],
    );
    if gate.tracked_ai_hunks != 1 {
        return Err("new code quality gate self-test failed".to_owned());
    }

    let sk = SigningKey::from_bytes(&[11u8; 32]);
    let trust_root = TrustRoot {
        version: 1,
        not_before_ns: 0,
        expires_ns: 1_000,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: "k1".to_owned(),
            principal_nfc: "alice".to_owned(),
            public_key_bytes: sk.verifying_key().to_bytes().to_vec(),
        }],
        revoked_key_ids: BTreeSet::new(),
    };
    let mut waiver = SuppressionEvent {
        waiver_id: "w1".to_owned(),
        rule_id: "R1".to_owned(),
        path_glob: "src/*.rs".to_owned(),
        target_digest: [0u8; 32],
        repo_hash_algo: RepoHashAlgo::Sha256,
        commit_oid_hex: None,
        actor: SuppressionActor::Agent,
        signer_key_id: "k1".to_owned(),
        expires_ns: 900,
        reason: "self-test".to_owned(),
        signature: [0u8; 64],
    };
    sign_suppression_event(&mut waiver, &sk);
    let cedar = CedarPolicyEngine::new(sk.verifying_key().to_bytes())
        .map_err(|e| format!("cedar init: {e}"))?;
    if evaluate_suppression_event(&waiver, 500, &trust_root, 1, &cedar).suppressed {
        return Err("agent self-suppression must be denied".to_owned());
    }

    let secret = scan_secrets_lane0("src/lib.rs", "tok=ghp_abc123");
    if secret.disposition != Disposition::Block || secret.redacted_preview.contains("ghp_") {
        return Err("secret lane0 self-test failed".to_owned());
    }

    let tape = record_replay_tape(
        "self-test-tape",
        &[RawTurnInput {
            turn_index: 0,
            tree_oid: oid,
            exit_code: 0,
            stdout: "ok CANARY-SELFTEST".to_owned(),
            stderr: String::new(),
            duration_ms: 1,
        }],
        &["CANARY-SELFTEST"],
    )
    .map_err(|e| format!("record tape: {e}"))?;
    let outcome = replay_tape_offline(&tape, true, &["CANARY-SELFTEST"])
        .map_err(|e| format!("replay tape: {e}"))?;
    if outcome.live_upstream_calls != 0 || outcome.canary_matches != 0 {
        return Err("replay tape self-test failed".to_owned());
    }
    Ok(())
}

fn run_sbom_self_test() -> Result<(), String> {
    let comp = NonCargoComponent {
        name: "sqlite-vec".to_owned(),
        version: "0.1.6".to_owned(),
        spdx_license: "MIT".to_owned(),
        artifact_sha256: [7u8; 32],
        origin: "https://github.com/asg017/sqlite-vec".to_owned(),
        forbidden_symbols_checked: true,
    };
    let json = generate_cyclonedx_16_sbom_json(env!("CARGO_PKG_VERSION"), &[comp])
        .map_err(|e| format!("sbom export failed: {e}"))?;
    if !String::from_utf8_lossy(&json).contains(r#""specVersion":"1.6""#) {
        return Err("sbom self-test missing specVersion 1.6".to_owned());
    }
    if !matches!(
        audit_spdx_expression("evil-lib", "GPL-3.0-only"),
        Err(SupplyChainError::ForbiddenLicense(_))
    ) {
        return Err("sbom spdx self-test did not block GPL-3.0-only".to_owned());
    }
    if !matches!(
        audit_symbol_table("00000000 T _espeak_Initialize\n"),
        Err(SupplyChainError::ForbiddenLicense(_))
    ) {
        return Err("sbom symbol audit self-test did not block _espeak_Initialize".to_owned());
    }
    Ok(())
}

fn run_lanes_self_test() -> Result<(), String> {
    let cache =
        SqliteVerifyCache::open_in_memory().map_err(|e| format!("sqlite verify_cache: {e}"))?;
    if cache.count().map_err(|e| e.to_string())? != 0 {
        return Err("sqlite verify_cache not initially empty".to_owned());
    }
    let delta = compute_file_assertion_delta("t.rs", "assert!(a);", "assert!(true);", &[]);
    if delta.blocked_hits.is_empty() {
        return Err("assertion anti-cheat self-test failed".to_owned());
    }
    let (_, mut_disp, mut_rank) = evaluate_mutation_report(&MutationReport {
        change_id: ChangeId([1u8; 16]),
        tree_oid: Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [2u8; 32],
        },
        total_mutants: 2,
        killed_mutants: 1,
        survived_mutants: 1,
        survived_ids: vec!["m1".to_owned()],
        assurance_rank: AssuranceRank::ScopedExecutedClean,
        recorded_ns: 1,
    });
    if mut_disp != Disposition::Hold || mut_rank != AssuranceRank::UnverifiedCandidate {
        return Err("mutation gate self-test failed".to_owned());
    }
    let mig = evaluate_migration_sql(
        &MigrationCheck {
            idempotency_key: IdempotencyKey([1u8; 16]),
            change_id: ChangeId([1u8; 16]),
            base_digest: ContentDigest([0u8; 32]),
            candidate_digest: ContentDigest([1u8; 32]),
            migration_paths: vec!["001.sql".to_owned()],
            allow_destructive_drop: false,
        },
        &[("001.sql".to_owned(), "DROP TABLE users;".to_owned())],
        "2026-12-21T00:00:00Z",
        1,
    );
    if mig.disposition != Disposition::Block {
        return Err("migration gate self-test failed".to_owned());
    }
    let (_, lean_verdict, _, _) =
        validate_lean4_proof_source("Proof.lean", "theorem t : True := by sorry");
    if lean_verdict != Verdict::Fail {
        return Err("lean4 anti-cheat self-test failed".to_owned());
    }
    let entries = parse_deferred_register("| DEF-1 | specs/verify.md |  | open |\n");
    let (_, ratchet_disp, open) = check_deferred_ratchet(0, &entries, false);
    if open != 1 || ratchet_disp != Disposition::Block {
        return Err("deferred ratchet self-test failed".to_owned());
    }
    Ok(())
}

fn run_benchmarks_self_test() -> Result<(), String> {
    let oid = Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [8u8; 32],
    };
    let good_ademark = AdemarkSample {
        change_id: ChangeId([1u8; 16]),
        tree_oid: oid,
        tree_sha384: Sha384Digest([0u8; 48]),
        eval_utc: "2026-12-21T00:00:00Z".to_owned(),
        duration_ms: 12,
        cold_start_ms: 90,
        srxd_idle_rss_mib: 32,
        tui_idle_rss_mib: Some(18),
        ui_idle_rss_mib: Some(180),
        hello_tax_tokens: 640,
        max_stub_tokens: 80,
        net_tokens_per_task: 2_500,
        typing_lag_p95_ms: 8,
        network_cut_30s_recovered: true,
        bare_cli_baseline_ok: true,
        branding_uses_ademark: false,
        recorded_ns: 1,
    };
    let budget = AdemarkBudget::default();
    let ademark_ok =
        evaluate_ademark(&good_ademark, &budget).map_err(|e| format!("ademark ok: {e}"))?;
    if ademark_ok.disposition != Disposition::ShipEligible {
        return Err("ademark clean sample did not pass".to_owned());
    }
    let mut bad_ademark = good_ademark;
    bad_ademark.hello_tax_tokens = 1_000;
    let ademark_fail =
        evaluate_ademark(&bad_ademark, &budget).map_err(|e| format!("ademark fail: {e}"))?;
    if ademark_fail.disposition != Disposition::Block {
        return Err("ademark hello-tax breach did not block".to_owned());
    }

    let good_ade_bench = AdeBenchSample {
        change_id: ChangeId([2u8; 16]),
        tree_oid: oid,
        tree_sha384: Sha384Digest([0u8; 48]),
        eval_utc: "2026-12-21T00:00:00Z".to_owned(),
        duration_ms: 25,
        total_tickets: 10,
        passed_tickets: 10,
        failed_dbt_tests: 0,
        min_pass_rate_bps: 9_000,
        short_lived_proxy_creds_only: true,
        dbt_manifest_sha256: [3u8; 32],
        recorded_ns: 2,
    };
    let ab_ok = evaluate_ade_bench(&good_ade_bench).map_err(|e| format!("ade-bench ok: {e}"))?;
    if ab_ok.disposition != Disposition::ShipEligible {
        return Err("ade-bench clean sample did not pass".to_owned());
    }
    let mut bad_ade_bench = good_ade_bench;
    bad_ade_bench.short_lived_proxy_creds_only = false;
    let ab_fail = evaluate_ade_bench(&bad_ade_bench).map_err(|e| format!("ade-bench fail: {e}"))?;
    if ab_fail.disposition != Disposition::Block {
        return Err("ade-bench static-creds sample did not block".to_owned());
    }

    let good_mem = AdebenchMemorySample {
        change_id: ChangeId([3u8; 16]),
        tree_oid: oid,
        tree_sha384: Sha384Digest([0u8; 48]),
        eval_utc: "2026-12-21T00:00:00Z".to_owned(),
        duration_ms: 15,
        lane: VerifyLane::Lane1,
        door_pts: 24,
        updates_pts: 9,
        time_pts: 9,
        abstention_pts: 10,
        min_total_pts: 50,
        used_llm_judge: false,
        recorded_ns: 3,
    };
    let mem_ok = evaluate_adebench_memory(&good_mem).map_err(|e| format!("adebench ok: {e}"))?;
    if mem_ok.disposition != Disposition::ShipEligible {
        return Err("adebench clean sample did not pass".to_owned());
    }
    let mut bad_mem = good_mem;
    bad_mem.used_llm_judge = true;
    let mem_fail = evaluate_adebench_memory(&bad_mem).map_err(|e| format!("adebench fail: {e}"))?;
    if mem_fail.disposition != Disposition::Block {
        return Err("adebench llm-judge sample did not block".to_owned());
    }
    Ok(())
}

fn run_miri_self_test() -> Result<(), String> {
    let oid = Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [9u8; 32],
    };
    let clean = MiriBoundarySample {
        change_id: ChangeId([4u8; 16]),
        tree_oid: oid,
        tree_sha384: Sha384Digest([0u8; 48]),
        eval_utc: "2026-12-21T00:00:00Z".to_owned(),
        duration_ms: 30,
        crate_name: "srx-mobile".to_owned(),
        stacked_borrows_exit_code: 0,
        stacked_borrows_stderr: String::new(),
        tree_borrows_advisory_warnings: vec!["advisory: retag".to_owned()],
        recorded_ns: 4,
    };
    let clean_report = evaluate_miri_boundary(&clean).map_err(|e| format!("miri clean: {e}"))?;
    if clean_report.disposition != Disposition::ShipEligible {
        return Err("miri clean sample did not pass".to_owned());
    }
    let mut ub = clean;
    ub.stacked_borrows_exit_code = 1;
    ub.stacked_borrows_stderr = "error: Undefined Behavior: Stacked Borrows".to_owned();
    let ub_report = evaluate_miri_boundary(&ub).map_err(|e| format!("miri ub: {e}"))?;
    if ub_report.disposition != Disposition::Block
        || ub_report.envelope.status != VerificationStatus::Violated
    {
        return Err("miri Stacked Borrows UB did not block".to_owned());
    }
    let mut non_leaf = ub;
    non_leaf.crate_name = "srx-kernel".to_owned();
    if !matches!(
        evaluate_miri_boundary(&non_leaf),
        Err(VerifyError::InvalidInput(_))
    ) {
        return Err("miri non-leaf crate was not rejected".to_owned());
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
    run_appsec_self_test()?;
    run_sbom_self_test()?;
    run_lanes_self_test()?;
    run_benchmarks_self_test()?;
    run_miri_self_test()?;
    Ok(
        "srx-verify self-test OK: liveness=pass diff_scope=pass assertion_balance=pass dsse_intoto=pass appsec=pass sbom_symbols=pass lanes=pass benchmarks=pass miri=pass"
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

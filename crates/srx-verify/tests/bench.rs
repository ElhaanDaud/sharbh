use srx_proto::{
    AssuranceRank, Bucket, ChangeId, Disposition, EvidenceTier, Oid, RepoHashAlgo, Sha384Digest,
    Verdict, VerificationStatus, VerifyLane,
};
use srx_verify::{
    ADEBENCH_MAX_TOTAL_PTS, AdeBenchSample, AdebenchMemorySample, AdemarkBudget, AdemarkSample,
    BenchSuite, FailureAttribution, MiriBoundarySample, SqliteVerifyCache, VerifyError,
    evaluate_ade_bench, evaluate_adebench_memory, evaluate_ademark, evaluate_miri_boundary,
};

fn sample_oid(seed: u8) -> Oid {
    Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [seed; 32],
    }
}

fn clean_ademark() -> AdemarkSample {
    AdemarkSample {
        change_id: ChangeId([1u8; 16]),
        tree_oid: sample_oid(1),
        tree_sha384: Sha384Digest([2u8; 48]),
        eval_utc: "2026-12-21T07:00:00Z".to_owned(),
        duration_ms: 42,
        cold_start_ms: 110,
        srxd_idle_rss_mib: 38,
        tui_idle_rss_mib: Some(22),
        ui_idle_rss_mib: Some(210),
        hello_tax_tokens: 720,
        max_stub_tokens: 90,
        net_tokens_per_task: 3_200,
        typing_lag_p95_ms: 11,
        network_cut_30s_recovered: true,
        bare_cli_baseline_ok: true,
        branding_uses_ademark: false,
        recorded_ns: 1_000,
    }
}

#[test]
fn ademark_passes_clean_sample_and_is_deterministic() {
    let _ = BenchSuite::Ademark;
    let sample = clean_ademark();
    let budget = AdemarkBudget::default();

    let first = evaluate_ademark(&sample, &budget).unwrap_or_else(|e| panic!("first: {e}"));
    let second = evaluate_ademark(&sample, &budget).unwrap_or_else(|e| panic!("second: {e}"));

    assert_eq!(first.envelope.bucket, Bucket::Deterministic);
    assert_eq!(first.envelope.tier, EvidenceTier::DynamicTest);
    assert_eq!(first.lane, VerifyLane::Lane2);
    assert_eq!(first.envelope.status, VerificationStatus::Verified);
    assert_eq!(first.envelope.verdict, Verdict::Pass);
    assert_eq!(first.disposition, Disposition::ShipEligible);
    assert_eq!(first.assurance_rank, AssuranceRank::ScopedExecutedClean);
    assert_eq!(first.attribution, FailureAttribution::NotApplicable);
    assert_eq!(first.envelope.envelope_id, second.envelope.envelope_id);
    assert_eq!(
        first.envelope.evidence_digest,
        second.envelope.evidence_digest
    );
    assert_eq!(
        first.envelope.pre_tree_sha384,
        first.envelope.post_tree_sha384
    );
    assert!(first.envelope.read_only_verified);
}

#[test]
fn ademark_blocks_hello_tax_stub_branding_rss_latency_and_net_cut() {
    let mut sample = clean_ademark();
    sample.branding_uses_ademark = true;
    sample.hello_tax_tokens = 1_000;
    sample.max_stub_tokens = 101;
    sample.cold_start_ms = 150;
    sample.srxd_idle_rss_mib = 50;
    sample.tui_idle_rss_mib = Some(30);
    sample.ui_idle_rss_mib = Some(251);
    sample.typing_lag_p95_ms = 17;
    sample.network_cut_30s_recovered = false;
    sample.bare_cli_baseline_ok = false;
    sample.net_tokens_per_task = 5_000;

    let budget = AdemarkBudget {
        max_net_tokens_per_task: Some(4_000),
        ..AdemarkBudget::default()
    };
    let report = evaluate_ademark(&sample, &budget).unwrap_or_else(|e| panic!("eval: {e}"));

    assert_eq!(report.envelope.status, VerificationStatus::Violated);
    assert_eq!(report.envelope.tier, EvidenceTier::DynamicTest);
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.evidence_tier == EvidenceTier::DynamicTest)
    );
    assert_eq!(report.envelope.verdict, Verdict::Fail);
    assert_eq!(report.disposition, Disposition::Block);
    assert_eq!(report.attribution, FailureAttribution::PolicyDenied);
    let ids: Vec<&str> = report.findings.iter().map(|f| f.rule_id.as_str()).collect();
    for expected in [
        "ADEMARK-BRANDING-PROHIBITED",
        "ADEMARK-HELLO-TAX",
        "ADEMARK-STUB-BUDGET",
        "ADEMARK-COLD-START",
        "ADEMARK-RSS-SRXD",
        "ADEMARK-RSS-TUI",
        "ADEMARK-RSS-UI",
        "ADEMARK-TYPING-LAG",
        "ADEMARK-NET-CUT",
        "ADEMARK-BASELINE",
        "ADEMARK-NET-TOKENS",
    ] {
        assert!(
            ids.contains(&expected),
            "missing rule {expected} in {ids:?}"
        );
    }
}

#[test]
fn ade_bench_validates_creds_dbt_tests_pass_rate_and_bounds() {
    let _ = BenchSuite::AdeBench;
    let base = AdeBenchSample {
        change_id: ChangeId([2u8; 16]),
        tree_oid: sample_oid(2),
        tree_sha384: Sha384Digest([3u8; 48]),
        eval_utc: "2026-12-21T07:01:00Z".to_owned(),
        duration_ms: 88,
        total_tickets: 20,
        passed_tickets: 18,
        failed_dbt_tests: 0,
        min_pass_rate_bps: 9_000,
        short_lived_proxy_creds_only: true,
        dbt_manifest_sha256: [4u8; 32],
        recorded_ns: 2_000,
    };

    let ok = evaluate_ade_bench(&base).unwrap_or_else(|e| panic!("ok: {e}"));
    assert_eq!(ok.envelope.bucket, Bucket::Deterministic);
    assert_eq!(ok.envelope.tier, EvidenceTier::DynamicTest);
    assert_eq!(ok.lane, VerifyLane::Lane2);
    assert_eq!(ok.disposition, Disposition::ShipEligible);

    let mut bad = base.clone();
    bad.short_lived_proxy_creds_only = false;
    bad.failed_dbt_tests = 2;
    bad.passed_tickets = 10;
    let fail = evaluate_ade_bench(&bad).unwrap_or_else(|e| panic!("fail: {e}"));
    assert_eq!(fail.envelope.tier, EvidenceTier::DynamicTest);
    assert!(
        fail.findings
            .iter()
            .all(|f| f.evidence_tier == EvidenceTier::DynamicTest)
    );
    assert_eq!(fail.disposition, Disposition::Block);
    assert_eq!(fail.attribution, FailureAttribution::PolicyDenied);
    assert_eq!(fail.findings.len(), 3);

    let mut zero_tickets = base.clone();
    zero_tickets.total_tickets = 0;
    zero_tickets.passed_tickets = 0;
    assert!(matches!(
        evaluate_ade_bench(&zero_tickets),
        Err(VerifyError::InvalidInput(_))
    ));

    let mut too_many_passed = base.clone();
    too_many_passed.passed_tickets = 21;
    assert!(matches!(
        evaluate_ade_bench(&too_many_passed),
        Err(VerifyError::InvalidInput(_))
    ));

    let mut bad_bps = base;
    bad_bps.min_pass_rate_bps = 10_001;
    assert!(matches!(
        evaluate_ade_bench(&bad_bps),
        Err(VerifyError::InvalidInput(_))
    ));
}

#[test]
fn adebench_memory_bans_llm_judge_and_enforces_55pt_bounds() {
    let _ = BenchSuite::AdebenchMemory;
    let base = AdebenchMemorySample {
        change_id: ChangeId([3u8; 16]),
        tree_oid: sample_oid(3),
        tree_sha384: Sha384Digest([4u8; 48]),
        eval_utc: "2026-12-21T07:02:00Z".to_owned(),
        duration_ms: 55,
        lane: VerifyLane::Lane1,
        door_pts: 25,
        updates_pts: 10,
        time_pts: 10,
        abstention_pts: 10,
        min_total_pts: 50,
        used_llm_judge: false,
        recorded_ns: 3_000,
    };

    let ok = evaluate_adebench_memory(&base).unwrap_or_else(|e| panic!("ok: {e}"));
    assert_eq!(ok.envelope.tier, EvidenceTier::DynamicTest);
    assert_eq!(ok.disposition, Disposition::ShipEligible);
    assert_eq!(ok.metadata.get("total_pts").map(String::as_str), Some("55"));
    assert_eq!(
        ok.metadata.get("max_pts").map(String::as_str),
        Some(ADEBENCH_MAX_TOTAL_PTS.to_string().as_str())
    );

    let mut judge_fail = base.clone();
    judge_fail.used_llm_judge = true;
    let j = evaluate_adebench_memory(&judge_fail).unwrap_or_else(|e| panic!("judge: {e}"));
    assert_eq!(j.envelope.tier, EvidenceTier::DynamicTest);
    assert!(
        j.findings
            .iter()
            .all(|f| f.evidence_tier == EvidenceTier::DynamicTest)
    );
    assert_eq!(j.disposition, Disposition::Block);
    assert_eq!(j.attribution, FailureAttribution::OracleDefect);

    let mut low_score = base.clone();
    low_score.door_pts = 10;
    let l = evaluate_adebench_memory(&low_score).unwrap_or_else(|e| panic!("low: {e}"));
    assert_eq!(l.envelope.tier, EvidenceTier::DynamicTest);
    assert!(
        l.findings
            .iter()
            .all(|f| f.evidence_tier == EvidenceTier::DynamicTest)
    );
    assert_eq!(l.disposition, Disposition::Block);
    assert_eq!(l.findings[0].rule_id, "ADEBENCH-SCORE-BELOW-MIN");

    let mut lane0 = base.clone();
    lane0.lane = VerifyLane::Lane0;
    assert!(matches!(
        evaluate_adebench_memory(&lane0),
        Err(VerifyError::InvalidInput(_))
    ));

    let mut over_door = base;
    over_door.door_pts = 26;
    assert!(matches!(
        evaluate_adebench_memory(&over_door),
        Err(VerifyError::InvalidInput(_))
    ));
}

#[test]
fn miri_boundary_enforces_stacked_borrows_and_allows_tree_borrows_advisory() {
    let _ = BenchSuite::MiriBoundary;
    let clean = MiriBoundarySample {
        change_id: ChangeId([4u8; 16]),
        tree_oid: sample_oid(4),
        tree_sha384: Sha384Digest([5u8; 48]),
        eval_utc: "2026-12-21T07:03:00Z".to_owned(),
        duration_ms: 120,
        crate_name: "srx-mobile".to_owned(),
        stacked_borrows_exit_code: 0,
        stacked_borrows_stderr: String::new(),
        tree_borrows_advisory_warnings: vec!["Tree Borrows advisory: shared ref".to_owned()],
        recorded_ns: 4_000,
    };

    let pass = evaluate_miri_boundary(&clean).unwrap_or_else(|e| panic!("clean: {e}"));
    assert_eq!(pass.envelope.bucket, Bucket::Deterministic);
    assert_eq!(pass.envelope.tier, EvidenceTier::BoundedProof);
    assert_eq!(pass.lane, VerifyLane::Lane1);
    assert_eq!(pass.assurance_rank, AssuranceRank::DeterministicProof);
    assert_eq!(pass.disposition, Disposition::ShipEligible);
    assert_eq!(
        pass.metadata
            .get("tree_borrows_advisory_count")
            .map(String::as_str),
        Some("1")
    );

    let mut ub = clean.clone();
    ub.stacked_borrows_exit_code = 1;
    ub.stacked_borrows_stderr = "Preparing a sysroot for Miri (target: x86_64-unknown-linux-gnu)... done\nerror: Undefined Behavior: trying to retag from <1234> for SharedReadOnly permission"
        .to_owned();
    let fail = evaluate_miri_boundary(&ub).unwrap_or_else(|e| panic!("ub: {e}"));
    assert_eq!(fail.envelope.status, VerificationStatus::Violated);
    assert_eq!(fail.envelope.tier, EvidenceTier::BoundedProof);
    assert_eq!(fail.findings[0].evidence_tier, EvidenceTier::BoundedProof);
    assert_eq!(fail.assurance_rank, AssuranceRank::DeterministicProof);
    assert_eq!(fail.disposition, Disposition::Block);
    assert_eq!(fail.findings[0].rule_id, "MIRI-STACKED-BORROWS-UB");
    assert!(fail.findings[0].message.contains("Undefined Behavior:"));
    assert!(!fail.findings[0].message.contains("Preparing a sysroot"));

    let mut non_leaf = clean;
    non_leaf.crate_name = "srx-kernel".to_owned();
    assert!(matches!(
        evaluate_miri_boundary(&non_leaf),
        Err(VerifyError::InvalidInput(_))
    ));
}

#[test]
fn sqlite_verify_cache_accepts_benchmark_and_miri_reports() {
    let cache = SqliteVerifyCache::open_in_memory().unwrap_or_else(|e| panic!("cache: {e}"));
    let ademark = evaluate_ademark(&clean_ademark(), &AdemarkBudget::default())
        .unwrap_or_else(|e| panic!("ademark: {e}"));
    let miri = evaluate_miri_boundary(&MiriBoundarySample {
        change_id: ChangeId([5u8; 16]),
        tree_oid: sample_oid(5),
        tree_sha384: Sha384Digest([6u8; 48]),
        eval_utc: "2026-12-21T07:04:00Z".to_owned(),
        duration_ms: 90,
        crate_name: "srx-sandbox-sys".to_owned(),
        stacked_borrows_exit_code: 0,
        stacked_borrows_stderr: String::new(),
        tree_borrows_advisory_warnings: Vec::new(),
        recorded_ns: 5_000,
    })
    .unwrap_or_else(|e| panic!("miri: {e}"));

    assert!(cache.insert(&ademark, 10).unwrap_or(false));
    assert!(cache.insert(&miri, 11).unwrap_or(false));
    assert_eq!(cache.count().unwrap_or(0), 2);
}

#[test]
fn unsafe_safety_comment_auditor_and_tree_borrows_extractor() {
    use srx_verify::{audit_unsafe_leaf_safety_comments, extract_tree_borrows_advisories};

    let clean = audit_unsafe_leaf_safety_comments(
        "srx-proto-sys",
        &[
            (
                "src/a.rs",
                "// SAFETY: pointer is valid.\n#[allow(unsafe_code)]\nunsafe { }\n",
            ),
            (
                "src/b.rs",
                "/// # Safety\n/// Caller supplies valid non-null ptr.\npub unsafe extern \"C\" fn f() {}\n",
            ),
            (
                "src/c.rs",
                "let s = \"unsafe { not real }\";\n#[cfg(test)]\nmod tests { unsafe { } }\n",
            ),
        ],
    );
    assert_eq!(clean.crates_checked, 1);
    assert_eq!(clean.unsafe_sites_checked, 2);
    assert!(
        clean.findings.is_empty(),
        "unexpected findings: {:?}",
        clean.findings
    );

    let missing = audit_unsafe_leaf_safety_comments(
        "srx-sandbox-sys",
        &[("src/bad.rs", "fn f() {\n    unsafe { }\n}\n")],
    );
    assert_eq!(missing.findings.len(), 1);
    assert_eq!(missing.findings[0].rule_id, "UNSAFE-MISSING-SAFETY-COMMENT");

    let forbidden = audit_unsafe_leaf_safety_comments(
        "srx-kernel",
        &[("src/bad.rs", "// SAFETY: still forbidden\nunsafe { }\n")],
    );
    assert_eq!(forbidden.findings.len(), 1);
    assert_eq!(forbidden.findings[0].rule_id, "UNSAFE-FORBIDDEN-CRATE");

    let advisories = extract_tree_borrows_advisories(
        "ok\nwarning: Tree Borrows retag note\nerror: Undefined Behavior: invalid tag\nnoise\n",
    );
    assert_eq!(advisories.len(), 2);
}

#[test]
fn miri_cli_evaluates_stacked_borrows_and_audits_leaf_crates() {
    use std::path::PathBuf;
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-verify");

    let ok_out = Command::new(bin)
        .args([
            "miri",
            "--crate",
            "srx-proto-sys",
            "--exit-code",
            "0",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-verify: {e}"));
    assert!(
        ok_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let ok_json = String::from_utf8_lossy(&ok_out.stdout);
    let ok_report: srx_verify::VerifyReport =
        serde_json::from_str(&ok_json).unwrap_or_else(|e| panic!("parse ok json: {e}: {ok_json}"));
    assert_eq!(ok_report.envelope.tier, EvidenceTier::BoundedProof);
    assert_eq!(ok_report.envelope.verdict, Verdict::Pass);
    assert_eq!(ok_report.disposition, Disposition::ShipEligible);

    let ub_path = std::env::temp_dir().join(format!("srx-miri-ub-{}.log", std::process::id()));
    std::fs::write(
        &ub_path,
        "error: Undefined Behavior: Stacked Borrows violation\n",
    )
    .unwrap_or_else(|e| panic!("write ub log: {e}"));
    let ub_out = Command::new(bin)
        .args([
            "miri",
            "--crate",
            "srx-proto-sys",
            "--exit-code",
            "1",
            "--stderr",
            ub_path.to_str().unwrap_or(""),
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-verify ub: {e}"));
    let _ = std::fs::remove_file(&ub_path);
    assert!(!ub_out.status.success());
    let ub_json = String::from_utf8_lossy(&ub_out.stdout);
    assert!(ub_json.contains("MIRI-STACKED-BORROWS-UB"));

    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .unwrap_or_else(|| panic!("workspace root missing"))
        .to_path_buf();
    let audit_out = Command::new(bin)
        .args([
            "miri",
            "--audit-safety",
            "--workspace",
            workspace.to_str().unwrap_or("."),
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-verify audit: {e}"));
    let audit_json = String::from_utf8_lossy(&audit_out.stdout);
    assert!(
        audit_out.status.success(),
        "audit failed: stdout={audit_json} stderr={}",
        String::from_utf8_lossy(&audit_out.stderr)
    );
    let audit_report: srx_verify::UnsafeSafetyAuditReport = serde_json::from_str(&audit_json)
        .unwrap_or_else(|e| panic!("parse audit json: {e}: {audit_json}"));
    assert_eq!(
        audit_report.crates_checked,
        srx_verify::ALLOWED_UNSAFE_LEAF_CRATES.len()
    );
    assert!(
        audit_report.findings.is_empty(),
        "unexpected findings: {:?}",
        audit_report.findings
    );
}

#[test]
fn bench_cli_evaluates_ademark_ade_bench_and_adebench_reports() {
    use std::process::Command;

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!(
        "srx-verify-bench-cli-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&tmp).unwrap_or_else(|e| panic!("mkdir tmp: {e}"));

    let bin = env!("CARGO_BIN_EXE_srx-verify");
    let cache_db = tmp.join("verify.db");

    // ADEMark clean + custom budget + failing fixture.
    let ademark_ok_path = tmp.join("ademark_ok.json");
    let ademark_bad_path = tmp.join("ademark_bad.json");
    let budget_path = tmp.join("budget.json");
    let mut ademark_ok = clean_ademark();
    ademark_ok.net_tokens_per_task = 3_500;
    let mut ademark_bad = clean_ademark();
    ademark_bad.branding_uses_ademark = true;
    let budget = AdemarkBudget {
        max_net_tokens_per_task: Some(4_000),
        ..AdemarkBudget::default()
    };
    std::fs::write(
        &ademark_ok_path,
        serde_json::to_vec(&ademark_ok).unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("write ademark_ok: {e}"));
    std::fs::write(
        &ademark_bad_path,
        serde_json::to_vec(&ademark_bad).unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("write ademark_bad: {e}"));
    std::fs::write(
        &budget_path,
        serde_json::to_vec(&budget).unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("write budget: {e}"));

    let am_out = Command::new(bin)
        .args(["bench", "--ademark-json"])
        .arg(&ademark_ok_path)
        .arg("--budget-json")
        .arg(&budget_path)
        .arg("--cache-db")
        .arg(&cache_db)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn ademark ok: {e}"));
    assert!(
        am_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&am_out.stderr)
    );
    let am_rep: srx_verify::VerifyReport =
        serde_json::from_slice(&am_out.stdout).unwrap_or_else(|e| panic!("parse am ok: {e}"));
    assert_eq!(am_rep.envelope.bucket, Bucket::Deterministic);
    assert_eq!(am_rep.envelope.verdict, Verdict::Pass);
    assert_eq!(am_rep.disposition, Disposition::ShipEligible);

    let ro_cache =
        SqliteVerifyCache::open_read_only(&cache_db).unwrap_or_else(|e| panic!("open cache: {e}"));
    let stats = ro_cache
        .stats()
        .unwrap_or_else(|e| panic!("cache stats: {e}"));
    assert!(stats.entries >= 1);

    let am_fail = Command::new(bin)
        .args(["bench", "--ademark-json"])
        .arg(&ademark_bad_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn ademark bad: {e}"));
    assert!(!am_fail.status.success());
    let am_bad_rep: srx_verify::VerifyReport =
        serde_json::from_slice(&am_fail.stdout).unwrap_or_else(|e| panic!("parse am bad: {e}"));
    assert_eq!(am_bad_rep.disposition, Disposition::Block);

    // ADE-bench clean + failing fixture.
    let ab_ok_path = tmp.join("ade_bench_ok.json");
    let ab_bad_path = tmp.join("ade_bench_bad.json");
    let ab_ok = AdeBenchSample {
        change_id: ChangeId([2u8; 16]),
        tree_oid: sample_oid(2),
        tree_sha384: Sha384Digest([3u8; 48]),
        eval_utc: "2026-12-21T07:05:00Z".to_owned(),
        duration_ms: 80,
        total_tickets: 10,
        passed_tickets: 10,
        failed_dbt_tests: 0,
        min_pass_rate_bps: 9_000,
        short_lived_proxy_creds_only: true,
        dbt_manifest_sha256: [4u8; 32],
        recorded_ns: 2_000,
    };
    let mut ab_bad = ab_ok.clone();
    ab_bad.short_lived_proxy_creds_only = false;
    std::fs::write(&ab_ok_path, serde_json::to_vec(&ab_ok).unwrap_or_default())
        .unwrap_or_else(|e| panic!("write ab_ok: {e}"));
    std::fs::write(
        &ab_bad_path,
        serde_json::to_vec(&ab_bad).unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("write ab_bad: {e}"));

    let ab_out = Command::new(bin)
        .args(["bench", "--ade-bench-json"])
        .arg(&ab_ok_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn ab ok: {e}"));
    assert!(
        ab_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ab_out.stderr)
    );
    let ab_rep: srx_verify::VerifyReport =
        serde_json::from_slice(&ab_out.stdout).unwrap_or_else(|e| panic!("parse ab ok: {e}"));
    assert_eq!(ab_rep.disposition, Disposition::ShipEligible);

    let ab_fail = Command::new(bin)
        .args(["bench", "--ade-bench-json"])
        .arg(&ab_bad_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn ab bad: {e}"));
    assert!(!ab_fail.status.success());
    let ab_bad_rep: srx_verify::VerifyReport =
        serde_json::from_slice(&ab_fail.stdout).unwrap_or_else(|e| panic!("parse ab bad: {e}"));
    assert_eq!(ab_bad_rep.disposition, Disposition::Block);

    // adebench clean + failing fixture.
    let mem_ok_path = tmp.join("adebench_ok.json");
    let mem_bad_path = tmp.join("adebench_bad.json");
    let mem_ok = AdebenchMemorySample {
        change_id: ChangeId([3u8; 16]),
        tree_oid: sample_oid(3),
        tree_sha384: Sha384Digest([4u8; 48]),
        eval_utc: "2026-12-21T07:10:00Z".to_owned(),
        duration_ms: 55,
        lane: VerifyLane::Lane1,
        door_pts: 25,
        updates_pts: 10,
        time_pts: 10,
        abstention_pts: 10,
        min_total_pts: 50,
        used_llm_judge: false,
        recorded_ns: 3_000,
    };
    let mut mem_bad = mem_ok.clone();
    mem_bad.used_llm_judge = true;
    std::fs::write(
        &mem_ok_path,
        serde_json::to_vec(&mem_ok).unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("write mem_ok: {e}"));
    std::fs::write(
        &mem_bad_path,
        serde_json::to_vec(&mem_bad).unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("write mem_bad: {e}"));

    let mem_out = Command::new(bin)
        .args(["bench", "--adebench-json"])
        .arg(&mem_ok_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn mem ok: {e}"));
    assert!(
        mem_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&mem_out.stderr)
    );
    let mem_rep: srx_verify::VerifyReport =
        serde_json::from_slice(&mem_out.stdout).unwrap_or_else(|e| panic!("parse mem ok: {e}"));
    assert_eq!(mem_rep.disposition, Disposition::ShipEligible);

    let mem_fail = Command::new(bin)
        .args(["bench", "--adebench-json"])
        .arg(&mem_bad_path)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("spawn mem bad: {e}"));
    assert!(!mem_fail.status.success());
    let mem_bad_rep: srx_verify::VerifyReport =
        serde_json::from_slice(&mem_fail.stdout).unwrap_or_else(|e| panic!("parse mem bad: {e}"));
    assert_eq!(mem_bad_rep.disposition, Disposition::Block);

    // Invalid flag combinations fail closed.
    let bad_budget = Command::new(bin)
        .args(["bench", "--ade-bench-json"])
        .arg(&ab_ok_path)
        .arg("--budget-json")
        .arg(&budget_path)
        .output()
        .unwrap_or_else(|e| panic!("spawn bad budget: {e}"));
    assert!(!bad_budget.status.success());

    let dual_mode = Command::new(bin)
        .args(["bench", "--ademark-json"])
        .arg(&ademark_ok_path)
        .arg("--adebench-json")
        .arg(&mem_ok_path)
        .output()
        .unwrap_or_else(|e| panic!("spawn dual mode: {e}"));
    assert!(!dual_mode.status.success());

    let _ = std::fs::remove_dir_all(&tmp);
}

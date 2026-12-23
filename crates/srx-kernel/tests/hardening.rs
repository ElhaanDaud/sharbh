//! Security hardening regression tests for `srx-kernel` JCS depth and `external_ref` guards.

use serde_json::{Value, json};
use srx_kernel::{DefaultPlanEngine, MAX_JCS_DEPTH, PlanEngine, to_jcs};

#[test]
fn jcs_rejects_excessive_nesting_depth_and_preserves_valid_json() {
    let mut nested = Value::from(1);
    for _ in 0..(MAX_JCS_DEPTH + 2) {
        nested = Value::Array(vec![nested]);
    }
    assert!(to_jcs(&nested).is_err());

    let valid = json!({ "b": [1, 2], "a": { "z": true, "y": "ok" } });
    assert_eq!(
        to_jcs(&valid).ok().as_deref(),
        Some(r#"{"a":{"y":"ok","z":true},"b":[1,2]}"#)
    );
}

#[test]
fn plan_external_ref_rejects_credentials_bidi_control_and_empty_fields() {
    let engine = DefaultPlanEngine;
    let make_doc = |ext_toml: &str| {
        format!(
            "<!-- srx:plan:meta -->\n\
             ```toml\n\
             schema_version = 1\n\
             id = \"01940000-0000-7000-8000-000000000001\"\n\
             key = \"t-demo\"\n\
             kind = \"task\"\n\
             title = \"Demo\"\n\
             status = \"todo\"\n\
             priority = \"p2\"\n\
             [ext.external_ref]\n\
             {ext_toml}\n\
             ```\n\
             # Demo\n"
        )
    };

    let bad_cases = [
        "provider = \"github\"\nid = \"1\"\nurl = \"https://user:pass@example.com/1\"",
        "provider = \"github\"\nid = \"1\"\nurl = \"https://example.com/\u{202E}1\"",
        "provider = \"git\\u0007hub\"\nid = \"1\"\nurl = \"https://github.com/org/repo/issues/1\"",
        "provider = \"github\"\nid = \"   \"\nurl = \"https://github.com/org/repo/issues/1\"",
    ];
    for case in bad_cases {
        let doc = make_doc(case);
        let err = engine
            .parse_meta_slice("t-demo", doc.as_bytes())
            .err()
            .unwrap_or_else(|| panic!("expected parse_meta_slice to reject external_ref:\n{case}"));
        assert!(
            err.to_string().contains("external_ref"),
            "unexpected error for case {case:?}: {err}"
        );
    }

    let ok_doc = make_doc(
        "provider = \"github\"\nid = \"1\"\nurl = \"https://github.com/org/repo/issues/1\"",
    );
    let ok_res = engine.parse_meta_slice("t-demo", ok_doc.as_bytes());
    assert!(ok_res.is_ok(), "valid external_ref failed: {ok_res:?}");
}

#[test]
fn deep_kernel_config_sync_dag_report_mdm_and_swarm_hardening() {
    use srx_kernel::{
        AbcBudgetAllocator, AbcFoodSource, ConflictPolicy, ContentDigest, FsMdmPolicyLoader,
        IdempotencyKey, MdmPolicyLoader, MmasStigmergy, OutboxSeq, QuorumSensor, QuorumSignal,
        RcpspScheduler, RcpspTask, ReportDraft, ReportEngine, ReportKind, ReportReceipt,
        ReportSymptomKind, ReportValidationResult, SurfaceKind, SyncQueueEntry, SyncQueueState,
        Ucb1Router, UserGlobalSwarmConfig, WorkDagPlanner, parse_style_config_layers,
        validate_sync_queue_entry, validate_user_global_swarm_config, validate_workspace_env_ref,
    };
    use srx_proto::{PlanPriority, ScrubStatus, WorkDispatchManifest, WorkTaskSpec};
    use uuid::Uuid;

    // validate_workspace_env_ref rejects control/BiDi/ZWSP and ZWSP-split secrets.
    let fake_gh = format!(
        "{}\u{200B}{}",
        "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789"
    );
    for bad_ref in ["ref\u{202E}1", "ref\u{200B}1", "ref\x071", fake_gh.as_str()] {
        assert!(
            validate_workspace_env_ref("keychain", bad_ref).is_err(),
            "expected secret_ref reject for {bad_ref:?}"
        );
    }

    // validate_user_global_swarm_config rejects ZWSP-obfuscated and new forbidden alias flags.
    for bad_exp in [
        "/work --no\u{200B}-verify",
        "/work --yolo",
        "/work --no-sandbox",
        "/work --dangerously-skip-permissions",
        "/work --skip-verify",
        "/work --disable-sandbox",
    ] {
        let mut cfg = UserGlobalSwarmConfig::default();
        cfg.aliases.insert("evil".to_owned(), bad_exp.to_owned());
        assert!(
            validate_user_global_swarm_config(&cfg).is_err(),
            "expected alias reject for {bad_exp:?}"
        );
    }

    // parse_style_config_layers drops control/BiDi and oversized theme names.
    let style = parse_style_config_layers(
        Some("[theme]\nlocked = \"bad\u{202E}theme\"\n"),
        Some(&format!("[theme]\ntheme = \"{}\"\n", "a".repeat(65))),
        None,
    );
    assert_eq!(style.org_mdm_locked, None);
    assert_eq!(style.user_global_theme, None);

    // SyncQueueEntry rejects unknown serde fields, BiDi target_kind, ZWSP-split secrets, and deep JSON.
    let base_sq = SyncQueueEntry {
        queue_id: Uuid::now_v7(),
        idempotency_key: IdempotencyKey([1u8; 16]),
        target_kind: "IssueComment".to_owned(),
        payload_digest: ContentDigest([2u8; 32]),
        payload_json: "{\"ok\":true}".to_owned(),
        conflict_policy: ConflictPolicy::PromptHuman,
        state: SyncQueueState::Pending,
        created_ns: 100,
        synced_ns: None,
    };
    let mut sq_val = serde_json::to_value(&base_sq).unwrap_or_else(|e| panic!("ser sq: {e}"));
    if let Some(obj) = sq_val.as_object_mut() {
        obj.insert("extra".to_owned(), serde_json::json!(true));
    }
    assert!(serde_json::from_value::<SyncQueueEntry>(sq_val).is_err());

    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            target_kind: "Issue\u{200B}Comment".to_owned(),
            ..base_sq.clone()
        })
        .is_err()
    );
    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            payload_json: format!("{{\"tok\":\"{fake_gh}\"}}"),
            ..base_sq.clone()
        })
        .is_err()
    );
    let deep_json = format!(
        "{}1{}",
        "[".repeat(MAX_JCS_DEPTH + 2),
        "]".repeat(MAX_JCS_DEPTH + 2)
    );
    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            payload_json: deep_json,
            ..base_sq
        })
        .is_err()
    );

    // WorkDagPlanner rejects ZWSP plan glob bypass, BiDi verify_cmd, and duplicate depends_on.
    let zwsp_glob_manifest = WorkDispatchManifest {
        epic_key: "e-1".to_owned(),
        tasks: vec![WorkTaskSpec {
            key: "t-1".to_owned(),
            depends_on: Vec::new(),
            owned_globs: vec!["p\u{200B}lan/**".to_owned()],
            verify_cmd: "true".to_owned(),
        }],
        max_concurrency: 1,
        budget_micro_usd: 1_000,
    };
    assert!(WorkDagPlanner::validate_manifest(&zwsp_glob_manifest).is_err());

    let bidi_cmd_manifest = WorkDispatchManifest {
        epic_key: "e-2".to_owned(),
        tasks: vec![WorkTaskSpec {
            key: "t-1".to_owned(),
            depends_on: Vec::new(),
            owned_globs: vec!["crates/a/**".to_owned()],
            verify_cmd: "true\u{202E}".to_owned(),
        }],
        max_concurrency: 1,
        budget_micro_usd: 1_000,
    };
    assert!(WorkDagPlanner::validate_manifest(&bidi_cmd_manifest).is_err());

    let dup_dep_manifest = WorkDispatchManifest {
        epic_key: "e-3".to_owned(),
        tasks: vec![
            WorkTaskSpec {
                key: "t-1".to_owned(),
                depends_on: Vec::new(),
                owned_globs: vec!["crates/a/**".to_owned()],
                verify_cmd: "true".to_owned(),
            },
            WorkTaskSpec {
                key: "t-2".to_owned(),
                depends_on: vec!["t-1".to_owned(), "t-1".to_owned()],
                owned_globs: vec!["crates/b/**".to_owned()],
                verify_cmd: "true".to_owned(),
            },
        ],
        max_concurrency: 1,
        budget_micro_usd: 1_000,
    };
    assert!(WorkDagPlanner::validate_manifest(&dup_dep_manifest).is_err());

    // ReportEngine::build_audit_entry rejects encoded control/backslash smuggling and bad ports in issue_url.
    let draft = ReportDraft {
        schema_version: srx_proto::ProtoVersion::CURRENT,
        kind: ReportKind::Bug,
        surface: SurfaceKind::Cli,
        symptom_kind: Some(ReportSymptomKind::WrongResult),
        title: "Demo bug".to_owned(),
        rendered_body: "body text".to_owned(),
        crate_scope: Some("srx-kernel".to_owned()),
        labels: Vec::new(),
    };
    let digest = draft.body_sha256();
    let validation = ReportValidationResult {
        scrub_status: ScrubStatus::Clean,
        body_sha256: digest,
        redaction_count: 0,
        warnings: Vec::new(),
    };
    for bad_url in [
        "https://github.com/org/repo/issues/1%0afoo",
        "https://github.com/org/repo/issues/1%0dfoo",
        "https://github.com/org/repo/issues/1%00foo",
        "https://github.com/org/repo/issues/1%5cfoo",
        "https://github.com:0/org/repo/issues/1",
        "https://../issues/1",
    ] {
        let receipt = ReportReceipt {
            kind: ReportKind::Bug,
            confirmed_body_sha256: digest,
            issue_url: Some(bad_url.to_owned()),
            offline_bundle_path: None,
        };
        assert!(
            ReportEngine::build_audit_entry(
                OutboxSeq(1),
                Uuid::now_v7(),
                "tester",
                &draft,
                &validation,
                &receipt,
                100
            )
            .is_err(),
            "expected issue_url reject for {bad_url}"
        );
    }

    // FsMdmPolicyLoader rejects BiDi path and deeply nested MDM JSON.
    let mdm_dir = std::env::temp_dir().join(format!("srx-kmdm-deep-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&mdm_dir).unwrap_or_else(|e| panic!("mkdir mdm_dir: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&mdm_dir, std::fs::Permissions::from_mode(0o700))
            .unwrap_or_else(|e| panic!("chmod mdm_dir: {e}"));
    }
    assert!(
        FsMdmPolicyLoader::new(mdm_dir.join("pol\u{202E}.json"))
            .load_org_policy()
            .is_err()
    );

    let deep_obj_path = mdm_dir.join("deep.json");
    let deep_obj = format!(
        "{{\"a\":{}1{}}}",
        "[".repeat(MAX_JCS_DEPTH + 2),
        "]".repeat(MAX_JCS_DEPTH + 2)
    );
    std::fs::write(&deep_obj_path, deep_obj).unwrap_or_else(|e| panic!("write deep.json: {e}"));
    #[cfg(unix)]
    let loader = {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        std::fs::set_permissions(&deep_obj_path, std::fs::Permissions::from_mode(0o600))
            .unwrap_or_else(|e| panic!("chmod deep.json: {e}"));
        let uid = std::fs::metadata(&deep_obj_path)
            .unwrap_or_else(|e| panic!("meta deep.json: {e}"))
            .uid();
        FsMdmPolicyLoader::new(&deep_obj_path).with_required_uid(uid)
    };
    #[cfg(not(unix))]
    let loader = FsMdmPolicyLoader::new(&deep_obj_path);
    assert!(loader.load_org_policy().is_err());
    let _ = std::fs::remove_dir_all(&mdm_dir);

    // Swarm primitives reject BiDi keys and enforce caps.
    let mut mmas = MmasStigmergy::new(4, 2_000).unwrap_or_else(|e| panic!("mmas: {e}"));
    mmas.reinforce("bad\u{202E}key", 500);
    assert!(mmas.is_empty());

    assert!(
        RcpspScheduler::schedule(
            &[RcpspTask {
                key: "t\u{202E}1".to_owned(),
                priority: PlanPriority::P1,
                duration_ticks: 1,
                resource_units: 1,
                depends_on: Vec::new(),
                owned_globs: vec!["crates/a/**".to_owned()],
            }],
            4,
            2,
        )
        .is_err()
    );

    let mut router = Ucb1Router::new(1_414).unwrap_or_else(|e| panic!("ucb1: {e}"));
    assert!(router.register_arm("arm\u{200B}1", true).is_err());
    for i in 0..256 {
        router
            .register_arm(format!("arm-{i}"), true)
            .unwrap_or_else(|e| panic!("register arm-{i}: {e}"));
    }
    assert!(router.register_arm("arm-overflow", true).is_err());

    assert!(
        AbcBudgetAllocator::allocate(
            &[AbcFoodSource {
                key: "src\u{202E}1".to_owned(),
                fitness_milli: 100,
                trials_without_gain: 0,
                min_micro_usd: 10,
            }],
            1_000,
            30,
            3,
        )
        .is_err()
    );

    let too_many_signals = vec![
        QuorumSignal {
            voter_hash: [0u8; 32],
            proposal_digest: [1u8; 32],
            weight_bps: 100,
            verified_evidence: true,
        };
        1_025
    ];
    assert!(QuorumSensor::evaluate(&too_many_signals, 6_700, 2, true).is_err());
}

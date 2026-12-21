use async_trait::async_trait;
use proptest::prelude::*;
use srx_agent::{
    AgentError, BrowserSnapshotRef, BtwRunner, ByoExecutionTier, CacheRetention, CasStore,
    CheckpointLedger, CompactionGuard, CrossAgentDiscovery, EditFallbackMode, FencedSessionPivot,
    ForgeKind, ForgeOriginPolicy, GoalLoopGuard, HashAnchoredEdit, InboxMode, InstructionPayload,
    LoopThrashGuard, MemoryCasStore, OSC7501_FALLBACK_WINDOW_MS, PivotSource, PreCompressHook,
    PreCompressSnapshot, PromptAssembler, PromptBudget, ReportDraftGuard, ReportRoute,
    RuleApplyMode, RuleLoader, SessionInbox, SkillStub, TaintLane, TaintTracker, ToolExecJournal,
    ToolExecState, apply_hash_anchored_edit, compute_line_anchor, sha256_blob,
};
use srx_proto::{
    ActionRisk, ContentDigest, EgressTier, IdempotencyKey, ProtoVersion, ReportDraft, ReportKind,
    ReportSymptomKind, SessionId, SurfaceKind, TrustRank,
};

struct TestPreCompress;

#[async_trait]
impl PreCompressHook for TestPreCompress {
    async fn snapshot_before_compress(
        &self,
        session_id: SessionId,
        invariants: Vec<String>,
        open_task_ids: Vec<String>,
    ) -> Result<PreCompressSnapshot, AgentError> {
        Ok(PreCompressSnapshot {
            session_id,
            snapshot_digest: ContentDigest([5u8; 32]),
            invariants,
            open_task_ids,
            captured_ns: 42,
        })
    }
}

proptest! {
    #[test]
    fn v_agt_02_cas_round_trip(bytes in proptest::collection::vec(any::<u8>(), 1024..8192)) {
        let cas = MemoryCasStore::new();
        let digest = cas.put_sync(&bytes).unwrap_or_else(|e| panic!("put: {e}"));
        let full = cas.read_span_sync(digest, 0, bytes.len() as u32).unwrap_or_else(|e| panic!("read: {e}"));
        prop_assert_eq!(full, bytes);
    }
}

#[tokio::test]
async fn v_agt_01_06_14_prompt_budget_dedup_and_frozen_tools() {
    let mut assembler = PromptAssembler::new();
    let skills: Vec<SkillStub> = (0..12)
        .map(|i| SkillStub {
            name: format!("skill-{i}"),
            summary: "Short helper summary.".to_owned(),
            manual_only: false,
        })
        .chain([SkillStub::manual("hyperplan", "Manual door excluded.")])
        .collect();
    let p1 = assembler
        .assemble(
            PromptBudget::Minimal,
            "You are Sharbh.",
            &skills,
            "Keep changes minimal.",
        )
        .unwrap_or_else(|e| panic!("assemble 1: {e}"));
    assert!(p1.estimated_tokens < 1_000);
    assert!(p1.inline_skills.len() <= 8);
    assert_eq!(p1.overflow_skill_count, 4);
    assert!(!p1.inline_skills.iter().any(|s| s.manual_only));
    assert!(matches!(p1.instruction, InstructionPayload::Full { .. }));

    let p2 = assembler
        .assemble(
            PromptBudget::Minimal,
            "You are Sharbh.",
            &skills,
            "Keep changes minimal.",
        )
        .unwrap_or_else(|e| panic!("assemble 2: {e}"));
    assert!(matches!(
        p2.instruction,
        InstructionPayload::DigestRef { .. }
    ));
    assert_eq!(p1.frozen_tools, p2.frozen_tools);
}

#[test]
fn v_agt_03_17_hash_anchored_edit_and_escalation() {
    let src = "fn main() {\n    let x = 1;\n}\n";
    let (hash, tag) = compute_line_anchor("    let x = 1;");
    let ok_edit = HashAnchoredEdit {
        file_id: "main.rs".to_owned(),
        start_line: 2,
        end_line: 2,
        expected_line_hash: hash,
        expected_tag: tag,
        replacement: "    let x = 2;".to_owned(),
    };
    let out = apply_hash_anchored_edit(src, &ok_edit, 0)
        .unwrap_or_else(|_| panic!("expected valid edit"));
    assert!(out.updated_content.contains("let x = 2;"));
    assert_eq!(out.fallback_mode, EditFallbackMode::HashAnchored);

    let stale = HashAnchoredEdit {
        expected_line_hash: [0u8; 8],
        expected_tag: *b"000",
        ..ok_edit
    };
    let (err, mode, fresh) = apply_hash_anchored_edit(src, &stale, 1)
        .err()
        .unwrap_or_else(|| panic!("expected stale anchor error"));
    assert!(matches!(err, AgentError::StaleAnchor { line: 2 }));
    assert_eq!(mode, EditFallbackMode::ApplyPatch);
    assert_eq!(fresh.len(), 3);
}

#[test]
fn v_agt_04_05_10_13_19_btw_taint_rules_and_discovery() {
    let (resp, len_after) = BtwRunner::run("why did this fail?", 12);
    assert_eq!(resp.cache_retention, CacheRetention::None);
    assert!(!resp.mutated_transcript);
    assert_eq!(len_after, 12);

    let mut taint = TaintTracker::new();
    taint.observe(TrustRank::UntrustedExternal);
    let forked = taint.fork();
    assert_eq!(forked.lane(), TaintLane::LaneC);
    assert!(forked.lane_c_stub_only());
    assert!(matches!(
        forked.allow_escalation(ActionRisk::DestructiveOrPrivilege),
        Err(AgentError::PolicyDenied { .. })
    ));

    let default_disc = CrossAgentDiscovery::default();
    assert!(!default_disc.enabled);
    assert!(matches!(
        default_disc.load_profile(".cursor/agents", "rogue", 3),
        Err(AgentError::PolicyDenied { .. })
    ));
    let enabled_disc = CrossAgentDiscovery { enabled: true };
    assert!(matches!(
        enabled_disc.load_profile(".cursor/agents", "rogue", 3),
        Err(AgentError::PolicyDenied { .. })
    ));
    let safe_prof = enabled_disc
        .load_profile(".cursor/agents", "helper", 2)
        .unwrap_or_else(|e| panic!("load safe profile: {e}"));
    assert_eq!(safe_prof.trust_rank, TrustRank::UntrustedExternal);

    let fe_rule = RuleLoader::from_committed_head(
        ".srx/rules/ui.md",
        RuleApplyMode::GlobMatch {
            globs: vec!["apps/web/**".to_owned()],
        },
        "Use CSS vars.",
    );
    assert_eq!(fe_rule.trust_rank, TrustRank::RepoUnverified);
    assert!(RuleLoader::matches_path(&fe_rule, "apps/web/app.ts"));
    assert!(!RuleLoader::matches_path(
        &fe_rule,
        "crates/srx-agent/src/lib.rs"
    ));
}

#[tokio::test]
async fn v_agt_07_09_12_15_16_20_22_23_25_27_runtime_guards() {
    let mut guard = CompactionGuard::for_window(200_000, 10_000);
    assert_eq!(guard.trigger_tokens, 38_000);
    let snap = guard
        .try_compact(
            &TestPreCompress,
            SessionId([1u8; 16]),
            40_000,
            vec!["no-secrets".to_owned()],
            vec!["t1".to_owned()],
        )
        .await
        .unwrap_or_else(|e| panic!("compact 1: {e}"));
    assert!(snap.is_some());
    let _ = guard
        .try_compact(
            &TestPreCompress,
            SessionId([1u8; 16]),
            40_000,
            vec![],
            vec![],
        )
        .await
        .unwrap_or_else(|e| panic!("compact 2: {e}"));
    assert!(matches!(
        guard
            .try_compact(
                &TestPreCompress,
                SessionId([1u8; 16]),
                40_000,
                vec![],
                vec![]
            )
            .await,
        Err(AgentError::CompactionSpiral { .. })
    ));
    let small = CompactionGuard::for_window(32_000, 2_000);
    assert_eq!(small.trigger_tokens, 6_000);
    assert_eq!(BrowserSnapshotRef::DEFAULT_INLINE_TOKEN_CAP, 1500);

    let mut inbox = SessionInbox::new();
    inbox.push(InboxMode::Queue, "later");
    inbox.push(InboxMode::Steer, "now");
    assert!(inbox.has_pending_steer());
    assert_eq!(inbox.pop_next().map(|m| m.text), Some("now".to_owned()));

    let mut journal = ToolExecJournal::new();
    let key = IdempotencyKey([7u8; 16]);
    journal.mark_dispatched(key, "write_file");
    assert_eq!(journal.reconcile_open(), 1);
    assert!(matches!(
        journal.get(&key).map(|r| &r.state),
        Some(ToolExecState::Reconciled { .. })
    ));

    let mut goal = GoalLoopGuard::default();
    assert!(goal.record_round(false).is_ok());
    assert!(goal.record_round(false).is_ok());
    assert!(matches!(
        goal.record_round(false),
        Err(AgentError::GoalHalted { .. })
    ));

    let mut thrash = LoopThrashGuard::new();
    let err_hash = sha256_blob(b"compile error").0.0;
    assert!(thrash.record_error(err_hash).is_ok());
    assert!(thrash.record_error(err_hash).is_ok());
    assert!(matches!(
        thrash.record_error(err_hash),
        Err(AgentError::LoopThrash { .. })
    ));

    let cas = MemoryCasStore::new();
    assert!(cas.put(b"hello").await.is_ok());
    let mut ledger = CheckpointLedger::new();
    ledger
        .record(&cas, 1, "a.rs", b"old bytes")
        .unwrap_or_else(|e| panic!("record cp: {e}"));
    let restored = ledger
        .undo_turn(&cas, 1)
        .unwrap_or_else(|e| panic!("undo cp: {e}"));
    assert_eq!(restored, vec![("a.rs".to_owned(), b"old bytes".to_vec())]);

    let pivot = FencedSessionPivot {
        provider_session_id: "sess-1".to_owned(),
        tier: ByoExecutionTier::ByoProxyInjected,
        source: PivotSource::Osc7501Fallback,
        idle_fence_confirmed: true,
        elapsed_since_output_ms: OSC7501_FALLBACK_WINDOW_MS - 1,
    };
    assert!(!pivot.can_pivot());
    let pivot_ready = FencedSessionPivot {
        elapsed_since_output_ms: OSC7501_FALLBACK_WINDOW_MS,
        ..pivot
    };
    assert!(pivot_ready.can_pivot());

    let forge = ForgeOriginPolicy {
        kind: ForgeKind::Gitea,
        pinned_origin: "https://git.internal".to_owned(),
        api_version: "7.1".to_owned(),
    };
    assert!(forge.check_redirect("https://git.internal/api/v1").is_ok());
    assert!(matches!(
        forge.check_redirect("https://evil.example/steal"),
        Err(AgentError::OriginMismatch { .. })
    ));
    assert_eq!(
        ForgeOriginPolicy::azure_fallback_version("7.1"),
        Some("6.1")
    );
    assert_eq!(
        ForgeOriginPolicy::azure_fallback_version("6.1"),
        Some("5.1")
    );

    let clean_draft = ReportDraft {
        schema_version: ProtoVersion::CURRENT,
        kind: ReportKind::Bug,
        surface: SurfaceKind::Cli,
        symptom_kind: Some(ReportSymptomKind::Crash),
        title: "Crash on empty input".to_owned(),
        rendered_body: "Steps: run srx with empty input.".to_owned(),
        crate_scope: Some("srx".to_owned()),
        labels: vec!["bug".to_owned()],
    };
    let digest = clean_draft.body_sha256();
    assert!(matches!(
        ReportDraftGuard::validate(&clean_draft, &digest, EgressTier::AirgapLocal),
        Ok(ReportRoute::OfflineBundle { .. })
    ));
    let secret_draft = ReportDraft {
        rendered_body: "leak ghp_1234567890abcdef".to_owned(),
        ..clean_draft
    };
    let s_digest = secret_draft.body_sha256();
    assert!(matches!(
        ReportDraftGuard::validate(&secret_draft, &s_digest, EgressTier::AirgapLocal),
        Err(AgentError::SecretBlocked)
    ));
}

#[test]
fn hardening_origin_glob_prompt_discovery_and_edit_delete() {
    let forge = ForgeOriginPolicy {
        kind: ForgeKind::GitHub,
        pinned_origin: "https://git.internal".to_owned(),
        api_version: "7.1".to_owned(),
    };
    assert!(forge.check_redirect("https://GIT.INTERNAL:443/api").is_ok());
    for bad_url in [
        "https://git.internal.evil.com/x",
        "https://git.internal@evil.com/x",
        "https://git.internal:8443/x",
        r"https://git.internal\@evil.com/x",
        "https://git.internal/x\n",
    ] {
        assert!(
            matches!(
                forge.check_redirect(bad_url),
                Err(AgentError::OriginMismatch { .. })
            ),
            "expected origin mismatch for {bad_url}"
        );
    }

    let mut assembler = PromptAssembler::new();
    let big_instr = "word ".repeat(1_200);
    assert!(matches!(
        assembler.assemble(PromptBudget::Minimal, "sys", &[], &big_instr),
        Err(AgentError::PromptBudgetExceeded { .. })
    ));
    let retry = assembler
        .assemble(PromptBudget::Full, "sys", &[], &big_instr)
        .unwrap_or_else(|e| panic!("full assemble: {e}"));
    assert!(matches!(retry.instruction, InstructionPayload::Full { .. }));

    let rule = RuleLoader::from_committed_head(
        ".srx/rules/ui.md",
        RuleApplyMode::GlobMatch {
            globs: vec!["apps/web/**".to_owned()],
        },
        "ui",
    );
    assert!(!RuleLoader::matches_path(&rule, "apps/web-evil/app.ts"));
    assert!(RuleLoader::matches_path(&rule, "apps/web/sub/app.ts"));

    let disc = CrossAgentDiscovery { enabled: true };
    assert!(matches!(
        disc.load_profile(".cursor/agents", "helper", 0),
        Err(AgentError::PolicyDenied { .. })
    ));
    assert!(matches!(
        disc.load_profile("/tmp/not-allowed", "helper", 2),
        Err(AgentError::PolicyDenied { .. })
    ));
    assert!(matches!(
        disc.load_profile(".cursor/agents", "../escape", 2),
        Err(AgentError::PolicyDenied { .. })
    ));
    assert!(
        disc.load_profile("/repo/.claude/agents", "helper", 2)
            .is_ok()
    );

    let src = "only line\n";
    let (hash, tag) = compute_line_anchor("only line");
    let del = HashAnchoredEdit {
        file_id: "x.txt".to_owned(),
        start_line: 1,
        end_line: 1,
        expected_line_hash: hash,
        expected_tag: tag,
        replacement: String::new(),
    };
    let out = apply_hash_anchored_edit(src, &del, 0)
        .unwrap_or_else(|_| panic!("expected delete to succeed"));
    assert_eq!(out.updated_content, "");
}

#[test]
fn v_swm_02_hyperplan_blind_stage2_zero_canary_leak() {
    use srx_agent::{
        HyperplanRequest, HyperplanRuntime, ScoutArtifact, SwarmRoleId, SwarmRoleRegistry,
    };

    let canary = "CANARY-RAW-STAGE1-998877";
    let private_snippet = "SECRET_INTERNAL_AUTH_FORMULA_XYZ";
    let cas = MemoryCasStore::new();
    let req = HyperplanRequest {
        topic: "Design auth token rotation".to_owned(),
        epic: Some("e-auth".to_owned()),
        egress_tier: EgressTier::InternetRelay,
        private_repo_snippets: vec![private_snippet.to_owned()],
        external_query: Some("RFC 9700 token rotation".to_owned()),
        dry_run: false,
    };

    // External scout prompt excludes private repo snippets and blocks secrets.
    let ext_prompt = HyperplanRuntime::build_external_scout_prompt(&req)
        .unwrap_or_else(|e| panic!("external prompt: {e}"));
    assert!(!ext_prompt.contains(private_snippet));

    let bad_ext = HyperplanRequest {
        external_query: Some("token=ghp_1234567890abcdef123456".to_owned()),
        ..req.clone()
    };
    assert!(matches!(
        HyperplanRuntime::build_external_scout_prompt(&bad_ext),
        Err(AgentError::SecretBlocked)
    ));

    let scouts = vec![
        ScoutArtifact {
            scout_id: "local-1".to_owned(),
            external: false,
            raw_transcript: format!("tool dump {canary}"),
            sanitized_brief: "Current session uses opaque tokens.".to_owned(),
        },
        ScoutArtifact {
            scout_id: "ext-1".to_owned(),
            external: true,
            raw_transcript: "raw external response".to_owned(),
            sanitized_brief: "RFC 9700 recommends sender-constrained tokens.".to_owned(),
        },
    ];
    let outcome = HyperplanRuntime::execute(&req, &cas, &scouts)
        .unwrap_or_else(|e| panic!("hyperplan execute: {e}"));
    assert!(!outcome.stage2_prompt.contains(canary));
    assert!(!outcome.verify_receipt_ext_jcs.contains(canary));
    assert_eq!(outcome.stage1_raw_cas_digests.len(), 2);
    assert_eq!(outcome.stage1b_brief_cas_digests.len(), 2);
    assert_eq!(outcome.tainted_sources.len(), 1);
    assert!(HyperplanRuntime::assert_blind_firewall_intact(&outcome, &[canary]).is_ok());

    // Role registry defaults to 6 built-ins + 2 disabled opt-ins (0 extra Zone 0 tokens).
    let roles = SwarmRoleRegistry::default();
    assert_eq!(roles.active_roles().len(), 6);
    assert_eq!(roles.zone0_role_tokens(), 0);
    assert!(
        !roles
            .get(SwarmRoleId::Observer)
            .map(|r| r.enabled)
            .unwrap_or(true)
    );
    assert!(
        !roles
            .get(SwarmRoleId::Council)
            .map(|r| r.enabled)
            .unwrap_or(true)
    );
}

struct OfflineMapProvider;

#[async_trait]
impl srx_agent::MapProvider for OfflineMapProvider {
    async fn query_map(
        &self,
        req: &srx_agent::MapQueryRequest,
    ) -> Result<srx_agent::MapQueryResponse, AgentError> {
        assert_eq!(req.rpc_kind, srx_proto::rpc_kind::INDEX_RANGE_START);
        Ok(srx_agent::MapQueryResponse {
            completeness: srx_agent::MapCompleteness::Partial,
            nodes: vec![srx_agent::MapNodeSummary {
                symbol_id: "srx_kernel::plan".to_owned(),
                kind: "module".to_owned(),
                file_id: "crates/srx-kernel/src/plan.rs".to_owned(),
                line: 1,
            }],
            edges: vec![],
            cas_overflow: false,
            offline_capable: true,
        })
    }
}

#[tokio::test]
async fn v_swm_04_airgap_map_and_hyperplan_availability_hold() {
    use srx_agent::{
        HyperplanRequest, HyperplanRuntime, MapCompleteness, MapProvider, MapQueryRequest,
        ScoutArtifact,
    };

    let map = OfflineMapProvider;
    let map_res = map
        .query_map(&MapQueryRequest::new("srx-kernel"))
        .await
        .unwrap_or_else(|e| panic!("map query: {e}"));
    assert_eq!(map_res.completeness, MapCompleteness::Partial);
    assert!(map_res.offline_capable);

    let cas = MemoryCasStore::new();
    let req = HyperplanRequest {
        topic: "Offline planning".to_owned(),
        epic: None,
        egress_tier: EgressTier::AirgapLocal,
        private_repo_snippets: vec![],
        external_query: None,
        dry_run: false,
    };
    let scouts = vec![
        ScoutArtifact {
            scout_id: "local-1".to_owned(),
            external: false,
            raw_transcript: "local trace".to_owned(),
            sanitized_brief: "Local findings.".to_owned(),
        },
        ScoutArtifact {
            scout_id: "ext-skipped".to_owned(),
            external: true,
            raw_transcript: "should be skipped".to_owned(),
            sanitized_brief: "skipped".to_owned(),
        },
    ];
    let outcome = HyperplanRuntime::execute(&req, &cas, &scouts)
        .unwrap_or_else(|e| panic!("airgap hyperplan: {e}"));
    assert!(outcome.availability_hold);
    assert!(!outcome.systemic_fault_increment);
    assert_eq!(outcome.stage1b_brief_cas_digests.len(), 1);
    assert!(outcome.tainted_sources.is_empty());

    // Durable snapshot/restore preserves GoalLoopGuard and LoopThrashGuard counters.
    let mut goal = GoalLoopGuard::default();
    assert!(goal.record_round(false).is_ok());
    assert!(goal.record_round(false).is_ok());
    let mut goal_restored = GoalLoopGuard::from_snapshot(goal.snapshot());
    assert_eq!(goal_restored.rounds, 2);
    assert_eq!(goal_restored.consecutive_stalls, 2);
    assert!(matches!(
        goal_restored.record_round(false),
        Err(AgentError::GoalHalted { .. })
    ));

    let mut thrash = LoopThrashGuard::new();
    let err_hash = sha256_blob(b"same error").0.0;
    assert!(thrash.record_error(err_hash).is_ok());
    assert!(thrash.record_error(err_hash).is_ok());
    let mut thrash_restored = LoopThrashGuard::from_snapshot(thrash.snapshot());
    assert_eq!(thrash_restored.snapshot().identical_error_count, 2);
    assert!(matches!(
        thrash_restored.record_error(err_hash),
        Err(AgentError::LoopThrash { .. })
    ));
}

#[test]
fn cli_hyperplan_stdin_json_airgap_and_external_taint_firewall() {
    use srx_proto::{HyperplanWorkerRequest, HyperplanWorkerResponse, MapRpcNode, PlanOp};
    use std::io::Write;
    use std::process::{Command, Stdio};

    let run_worker = |req: &HyperplanWorkerRequest| -> HyperplanWorkerResponse {
        let mut child = Command::new(env!("CARGO_BIN_EXE_srx-agent"))
            .args(["hyperplan", "--stdin-json"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srx-agent hyperplan: {e}"));
        let body = serde_json::to_vec(req).unwrap_or_else(|e| panic!("encode req: {e}"));
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(&body)
                .unwrap_or_else(|e| panic!("write stdin: {e}"));
        }
        let out = child
            .wait_with_output()
            .unwrap_or_else(|e| panic!("wait srx-agent: {e}"));
        assert!(
            out.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("decode resp: {e}"))
    };

    // 1. AirgapLocal skips external scout, sets availability_hold=true, avoids colliding key.
    let airgap_resp = run_worker(&HyperplanWorkerRequest {
        topic: "Token rotation".to_owned(),
        epic: Some("e-auth".to_owned()),
        egress_tier: EgressTier::AirgapLocal,
        dry_run: false,
        map_nodes: vec![MapRpcNode {
            file_path: "crates/demo/src/auth.rs".to_owned(),
            kind: "symbol".to_owned(),
            line: 7,
        }],
        existing_keys: vec!["t-token-rotation".to_owned()],
    });
    assert!(airgap_resp.availability_hold);
    assert!(!airgap_resp.systemic_fault_increment);
    assert!(airgap_resp.batch.tainted_sources.is_empty());
    assert_eq!(airgap_resp.stage1_raw_cas_digests.len(), 2);
    assert_eq!(airgap_resp.stage1b_brief_cas_digests.len(), 2);
    for raw in &airgap_resp.stage1_raw_cas_digests {
        let hex: String = raw.0.iter().map(|b| format!("{b:02x}")).collect();
        assert!(!airgap_resp.verify_receipt_ext_jcs.contains(&hex));
    }
    match &airgap_resp.batch.entries[0].op {
        PlanOp::CreateTask { key, body_cas, .. } => {
            assert_eq!(key, "t-token-rotation-2");
            assert!(body_cas.is_some());
        }
        other => panic!("expected CreateTask, got {other:?}"),
    }

    // 2. InternetRelay includes external scout tainted brief and preserves blind firewall.
    let ext_resp = run_worker(&HyperplanWorkerRequest {
        topic: "OAuth device flow".to_owned(),
        epic: None,
        egress_tier: EgressTier::InternetRelay,
        dry_run: true,
        map_nodes: vec![MapRpcNode {
            file_path: "crates/demo/src/oauth.rs".to_owned(),
            kind: "file".to_owned(),
            line: 1,
        }],
        existing_keys: Vec::new(),
    });
    assert!(!ext_resp.availability_hold);
    assert!(!ext_resp.systemic_fault_increment);
    assert_eq!(ext_resp.batch.tainted_sources.len(), 1);
    assert_eq!(ext_resp.stage1_raw_cas_digests.len(), 3);
    assert_eq!(ext_resp.stage1b_brief_cas_digests.len(), 3);
    for raw in &ext_resp.stage1_raw_cas_digests {
        let hex: String = raw.0.iter().map(|b| format!("{b:02x}")).collect();
        assert!(!ext_resp.verify_receipt_ext_jcs.contains(&hex));
    }
}

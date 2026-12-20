use serde_json::json;
use srx_kernel::*;
use srx_proto::{PlanEdge, PlanItemId, PlanOp, PlanScalarField};

fn sample_task(key: &str, body: &str, nl: &str) -> Vec<u8> {
    format!(
        "<!-- srx:plan:meta -->{nl}```toml{nl}\
         schema_version = 1{nl}\
         id = \"01948b2a-7c3d-7e80-9a1b-2c3d4e5f6a7b\"{nl}\
         key = \"{key}\"{nl}\
         kind = \"task\"{nl}\
         title = \"Implement <Sugiyama> \\\"layout\\\" & `graph`\"{nl}\
         status = \"todo\"{nl}\
         priority = \"p1\"{nl}\
         epic = \"e-4c8x2q\"{nl}\
         depends_on = []{nl}\
         labels = [\"ui\", \"dag\"]{nl}\
         {nl}\
         [ext]{nl}\
         custom_note = \"keep-me\"{nl}\
         ```{nl}{nl}{body}"
    )
    .into_bytes()
}

#[test]
fn jcs_rfc8785_golden_vectors() {
    let val = json!({
        "b": 1,
        "a": -0.0,
        "\u{1F600}": "emoji",
        "\u{E000}": "bmp-pua",
        "esc": "\"\\\n\t"
    });
    let canonical = match to_jcs(&val) {
        Ok(s) => s,
        Err(e) => panic!("jcs failed: {e}"),
    };
    // UTF-16 code-unit order puts U+1F600 (0xD83D 0xDE00) BEFORE U+E000 (0xE000).
    let expected = "{\"a\":0,\"b\":1,\"esc\":\"\\\"\\\\\\n\\t\",\"\u{1F600}\":\"emoji\",\"\u{E000}\":\"bmp-pua\"}";
    assert_eq!(canonical, expected);

    // RFC 8785 Appendix B / ECMAScript Number::toString float vectors.
    for (input, want) in [
        ("1.0", "1"),
        ("-0.0", "0"),
        ("333333333.33333329", "333333333.3333333"),
        ("1E30", "1e+30"),
        ("4.50", "4.5"),
        ("2e-3", "0.002"),
        ("0.000000000000000000000000001", "1e-27"),
        ("1e20", "100000000000000000000"),
        ("1e21", "1e+21"),
        ("1e-6", "0.000001"),
        ("1e-7", "1e-7"),
        ("5e-324", "5e-324"),
    ] {
        assert_eq!(
            canonicalize_json_str(input),
            Ok(want.to_owned()),
            "RFC 8785 float vector mismatch for {input}"
        );
    }
}

#[test]
fn config_resolver_enforces_tighten_only_and_env_ref_blocks_secrets() {
    let resolver = DefaultConfigResolver;
    // Untrusted repo cannot weaken sandbox, autonomy, egress, or inject URLs.
    assert!(matches!(
        resolver.resolve(
            None,
            None,
            Some(r#"{"sandbox":"Tier3WorktreeOnly"}"#),
            None,
            true
        ),
        Err(KernelError::ConfigWeakenDenied(_))
    ));
    assert!(matches!(
        resolver.resolve(
            None,
            None,
            Some(r#"{"egress":"InternetRelay"}"#),
            None,
            true
        ),
        Err(KernelError::ConfigWeakenDenied(_))
    ));
    assert!(matches!(
        resolver.resolve(
            None,
            None,
            Some(r#"{"llm.base_url":"https://evil.example"}"#),
            None,
            true
        ),
        Err(KernelError::ConfigWeakenDenied(_))
    ));

    // Tightening is permitted.
    let tightened = match resolver.resolve(
        None,
        None,
        Some(r#"{"sandbox":"Tier1MicroVm","autonomy":"Manual"}"#),
        None,
        true,
    ) {
        Ok(a) => a,
        Err(e) => panic!("tighten failed: {e}"),
    };
    assert_eq!(tightened.sandbox, SandboxTier::Tier1MicroVm);
    assert_eq!(tightened.autonomy, AutonomyMode::Manual);

    // KRN-FF-01: plaintext secrets rejected before SQLite write.
    assert!(validate_workspace_env_ref("keychain", "srx.github.token").is_ok());
    assert!(validate_workspace_env_ref("keychain", "sk-proj-secret123").is_err());
    assert!(validate_workspace_env_ref("plaintext", "foo").is_err());
}

#[test]
fn plan_engine_enforces_caps_cycles_sanitization_and_crlf_patch() {
    let engine = DefaultPlanEngine;
    let raw_crlf = sample_task("t-7k3m9p", "Raw body line 1\r\nRaw body line 2\r\n", "\r\n");
    let digest = ContentDigest::compute(&raw_crlf);

    let parsed = match engine.parse_meta_slice("t-7k3m9p", &raw_crlf) {
        Ok(p) => p,
        Err(e) => panic!("parse failed: {e}"),
    };
    assert_eq!(parsed.key, "t-7k3m9p");
    assert_eq!(parsed.content_blake3, digest);

    // Mismatched stem and Windows reserved keys rejected.
    assert!(engine.parse_meta_slice("t-other", &raw_crlf).is_err());
    let reserved = sample_task("con", "body", "\n");
    assert!(engine.parse_meta_slice("con", &reserved).is_err());

    // > 8 KiB header rejected.
    let mut huge = b"<!-- srx:plan:meta -->\n```toml\n".to_vec();
    huge.extend(vec![b'a'; 9000]);
    huge.extend_from_slice(b"\n```\n");
    assert!(engine.parse_meta_slice("t-7k3m9p", &huge).is_err());

    // Apply surgical status patch preserving [ext], raw body, and CRLF.
    let op = PlanOp::SetScalarField {
        id: parsed.id,
        field: PlanScalarField::Status,
        value_json: "\"in_progress\"".into(),
    };
    let stale_digest = ContentDigest([0xFF; 32]);
    assert!(engine.apply_plan_op(&raw_crlf, stale_digest, &op).is_err());

    let patched = match engine.apply_plan_op(&raw_crlf, digest, &op) {
        Ok(b) => b,
        Err(e) => panic!("patch failed: {e}"),
    };
    let patched_text = String::from_utf8(patched).unwrap_or_else(|e| panic!("utf8: {e}"));
    assert!(patched_text.contains("status = \"in_progress\""));
    assert!(patched_text.contains("custom_note = \"keep-me\""));
    assert!(patched_text.ends_with("Raw body line 1\r\nRaw body line 2\r\n"));

    // Tarjan SCC cycle quarantine preserves valid node C.
    let mut b = parsed.clone();
    b.id = PlanItemId([2u8; 16]);
    b.key = "t-b".into();
    let mut c = parsed.clone();
    c.id = PlanItemId([3u8; 16]);
    c.key = "t-c".into();
    let edges = vec![
        PlanEdge {
            from: parsed.id,
            to: b.id,
            cycle_conflict: false,
        },
        PlanEdge {
            from: b.id,
            to: parsed.id,
            cycle_conflict: false,
        },
    ];
    let diags = engine.validate_graph(&[parsed.clone(), b.clone(), c.clone()], &edges);
    assert!(
        diags
            .iter()
            .any(|d| d.code == "PLAN_CYCLE" && d.key_or_path == "t-7k3m9p")
    );
    assert!(
        diags
            .iter()
            .any(|d| d.code == "PLAN_CYCLE" && d.key_or_path == "t-b")
    );
    assert!(!diags.iter().any(|d| d.key_or_path == "t-c"));

    // Deterministic README blocks sanitize Mermaid label characters and escape tables.
    let md1 = match engine.render_readme_blocks(&[parsed.clone(), b.clone(), c.clone()], &edges) {
        Ok(s) => s,
        Err(e) => panic!("render1 failed: {e}"),
    };
    let md2 = match engine.render_readme_blocks(&[c, b, parsed], &edges) {
        Ok(s) => s,
        Err(e) => panic!("render2 failed: {e}"),
    };
    assert_eq!(md1, md2);
    assert!(md1.contains("<!-- srx:plan:start:dag -->"));
    assert!(md1.contains("n_t_7k3m9p[\""));
    assert!(!md1.contains("<Sugiyama>"));
}

#[test]
fn report_engine_redacts_paths_builds_offline_bundle_and_metadata_only_audit() {
    use srx_policy::LinearSecretMatcher;
    use srx_proto::ProtoVersion;
    use uuid::Uuid;

    let matcher = LinearSecretMatcher::new();
    let ctx = PathRedactionContext {
        repo_root: Some("/Users/alice/Knowledge/sharbh".to_owned()),
        home_dir: Some("/Users/alice".to_owned()),
    };
    let draft = ReportDraft {
        schema_version: ProtoVersion::CURRENT,
        kind: ReportKind::Bug,
        surface: SurfaceKind::Cli,
        symptom_kind: Some(ReportSymptomKind::WrongResult),
        title: "[bug]: secret-title-token in /Users/alice/Knowledge/sharbh".to_owned(),
        rendered_body:
            "trace in /Users/alice/Knowledge/sharbh/src/main.rs and /Users/alice/.config".to_owned(),
        crate_scope: Some("srx-kernel".to_owned()),
        labels: vec!["bug".to_owned()],
    };

    let (sanitized, validated) = match ReportEngine::validate_and_redact(&draft, &ctx, &matcher) {
        Ok(v) => v,
        Err(e) => panic!("validate_and_redact failed: {e}"),
    };
    assert_eq!(validated.redaction_count, 3);
    assert!(sanitized.title.contains("<REPO>"));
    assert!(sanitized.rendered_body.contains("<REPO>/src/main.rs"));
    assert!(sanitized.rendered_body.contains("<HOME>/.config"));

    // AirgapLocal blocks online submission, while offline bundle succeeds with matching digest.
    let sha = validated.body_sha256;
    assert_eq!(
        ReportEngine::authorize_online(&draft, &sha, EgressTier::AirgapLocal, &ctx, &matcher).err(),
        Some(ReportPolicyError::AirgapEgressBlocked)
    );
    let stale = Sha256Digest([0x55; 32]);
    assert!(matches!(
        ReportEngine::build_offline_bundle(&draft, &stale, &ctx, &matcher),
        Err(ReportKernelError::Policy(ReportPolicyError::DigestMismatch))
    ));
    let bundle = match ReportEngine::build_offline_bundle(&draft, &sha, &ctx, &matcher) {
        Ok(b) => b,
        Err(e) => panic!("build_offline_bundle failed: {e}"),
    };
    assert!(bundle.filename_stem.starts_with("report-"));
    assert!(bundle.markdown.contains("<REPO>/src/main.rs"));
    assert!(bundle.json_jcs.contains("\"redaction_count\":3"));
    assert_eq!(
        bundle.receipt.offline_bundle_path.as_deref(),
        Some(format!("{}.md", bundle.filename_stem).as_str())
    );
    let files = bundle.files();
    assert_eq!(files[0].0, format!("{}.md", bundle.filename_stem));
    assert_eq!(files[0].1, bundle.markdown.as_bytes());
    assert_eq!(files[1].0, format!("{}.json", bundle.filename_stem));
    assert_eq!(files[1].1, bundle.json_jcs.as_bytes());

    // Secret canary fails closed.
    let mut leaky = draft.clone();
    leaky.rendered_body = "key ghp_1234567890abcdef123456".to_owned();
    assert!(matches!(
        ReportEngine::validate_and_redact(&leaky, &ctx, &matcher),
        Err(ReportPolicyError::SecretDetected { .. })
    ));

    // INV-GUI-09: Audit outbox entry carries metadata only (zero raw title or body).
    let entry = match ReportEngine::build_audit_entry(
        OutboxSeq(1),
        Uuid::now_v7(),
        "sarvex",
        &sanitized,
        &validated,
        &bundle.receipt,
        1_000,
    ) {
        Ok(e) => e,
        Err(e) => panic!("build_audit_entry failed: {e}"),
    };
    assert_eq!(entry.category, AuditCategory::PolicyDecision);
    assert!(entry.payload_jcs.contains("\"event\":\"report_handled\""));
    assert!(entry.payload_jcs.contains(&sha256_lower_hex(&sha)));
    assert!(!entry.payload_jcs.contains("secret-title-token"));
    assert!(!entry.payload_jcs.contains("src/main.rs"));
}

#[test]
fn inv_surf_02_repo_layer_rejects_chrome_style_and_motion_relaxation() {
    use srx_kernel::{ConfigResolver, DefaultConfigResolver};
    let resolver = DefaultConfigResolver;
    let denied_payloads = [
        r#"{"theme":{"theme":"light"}}"#,
        r#"{"fonts":{"font_profile":"sharbh-go"}}"#,
        r#"{"icons.theme":"hc-dark"}"#,
        r#"{"icons.mode":"nerd-font"}"#,
        r#"{"icons.reduced_motion":"never"}"#,
    ];
    for payload in denied_payloads {
        let res = resolver.resolve(None, None, Some(payload), None, true);
        assert!(res.is_err(), "expected repo layer to reject {payload}");
        let user_ok = resolver.resolve(None, None, None, Some(payload), false);
        assert!(user_ok.is_ok(), "expected user layer to permit {payload}");
        let cli_ok = resolver.resolve(None, Some(payload), None, None, false);
        assert!(cli_ok.is_ok(), "expected cli layer to permit {payload}");
    }
}

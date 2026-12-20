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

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

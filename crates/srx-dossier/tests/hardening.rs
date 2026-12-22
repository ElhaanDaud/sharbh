#![forbid(unsafe_code)]
#![forbid(rust_2018_idioms)]

use srx_dossier::discover::{parse_sources_md, validate_alias_relative_link, validate_topic_slug};
use srx_dossier::json::{JsonValue, MAX_JSON_DEPTH};
use srx_dossier::refresh::{
    validate_github_endpoint, validate_github_repo_slug, validate_http_header_value,
};
use std::path::Path;

#[test]
fn json_parser_enforces_depth_control_chars_and_finite_numbers() {
    let deep = format!(
        "{}{}",
        "[".repeat(MAX_JSON_DEPTH + 16),
        "]".repeat(MAX_JSON_DEPTH + 16)
    );
    assert!(JsonValue::parse(&deep).is_err());

    assert!(JsonValue::parse("\"a\nb\"").is_err());
    assert!(JsonValue::parse("1e9999").is_err());

    let ok = JsonValue::parse(r#"{"pos":42,"neg":-5}"#)
        .unwrap_or_else(|e| panic!("valid JSON failed: {e}"));
    assert_eq!(ok.get_u64("pos"), Some(42));
    assert_eq!(ok.get_u64("neg"), None);
}

#[test]
fn refresh_validators_block_flag_injection_traversal_and_crlf() {
    assert!(validate_github_repo_slug("SharbhDev/sharbh").is_ok());
    for bad in [
        "",
        "no-slash",
        "-owner/repo",
        "owner/-repo",
        "owner/repo/extra",
        "../etc",
        "owner/re\u{202E}po",
        "owner/repo?x=1",
    ] {
        assert!(
            validate_github_repo_slug(bad).is_err(),
            "repo slug must reject: {bad:?}"
        );
    }

    assert!(validate_github_endpoint("repos/SharbhDev/sharbh").is_ok());
    for bad in [
        "",
        "-K/etc/passwd",
        "/repos/a/b",
        "repos/../secret",
        "repos/a\\b",
        "repos/a#b",
        "repos/a\u{202E}b",
    ] {
        assert!(
            validate_github_endpoint(bad).is_err(),
            "endpoint must reject: {bad:?}"
        );
    }

    assert!(validate_http_header_value("ghp_abc123", "token").is_ok());
    for bad in [
        "",
        "tok\r\nX-Evil: 1",
        "tok\nX-Evil: 1",
        "tok\"bad",
        "tok\\bad",
        "tok\u{202E}x",
    ] {
        assert!(
            validate_http_header_value(bad, "token").is_err(),
            "header value must reject: {bad:?}"
        );
    }
}

#[test]
fn discover_validators_and_sources_md_block_repo_escape() {
    assert!(validate_topic_slug("rust-cli_2").is_ok());
    for bad in ["", "-bad", "a/b", "a..b", "a b", "a\u{202E}b"] {
        assert!(
            validate_topic_slug(bad).is_err(),
            "topic must reject: {bad:?}"
        );
    }

    assert!(validate_alias_relative_link("./cursor/README.md").is_ok());
    assert!(validate_alias_relative_link("../design/README.md").is_ok());
    for bad in [
        "",
        "/etc/passwd",
        "../../../../etc/passwd",
        "a\\b",
        "a\u{202E}b",
    ] {
        assert!(
            validate_alias_relative_link(bad).is_err(),
            "alias link must reject: {bad:?}"
        );
    }

    let md = "\
## Alias Matrix
| Repo | Target |
| :--- | :--- |
| `evil/repo` | [escape](../../../../etc/passwd) |
";
    let parsed = parse_sources_md(Path::new("/tmp"), md)
        .unwrap_or_else(|e| panic!("parse_sources_md failed: {e}"));
    assert_eq!(parsed.broken_links.len(), 1);
    assert!(parsed.broken_links[0].contains("invalid alias target"));
}

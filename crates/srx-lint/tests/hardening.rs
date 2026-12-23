#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Security hardening tests for `srx-lint` dictionary custody, SARIF sanitization, and CLI output.

use srx_lint::{
    LintError, LintSeverity, MAX_DOCUMENT_BYTES, MAX_GLOSSARY_BYTES, SteDiagnostic,
    discover_markdown_files, parse_glossary_toml, parse_lint_dict_config_toml,
    read_bounded_regular_file, to_sarif_json,
};
use srx_proto::ByteOffset;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

fn unique_dir(label: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("srx-lint-hard-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

#[test]
fn dict_rejects_control_bidi_paths_sensitive_dirs_oversize_and_zero_digest()
-> Result<(), Box<dyn std::error::Error>> {
    // Forbidden control and bidi characters in file and directory paths.
    assert!(matches!(
        read_bounded_regular_file(Path::new("doc\u{202E}.md"), MAX_DOCUMENT_BYTES),
        Err(LintError::UntrustedDictPath(_))
    ));
    assert!(matches!(
        discover_markdown_files(Path::new("dir\x07")),
        Err(LintError::UntrustedDictPath(_))
    ));

    // discover_markdown_files skips .ssh, .aws, and .gnupg.
    let dir = unique_dir("sensitive");
    for sub in [".ssh", ".aws", ".gnupg", "docs"] {
        fs::create_dir_all(dir.join(sub))?;
    }
    fs::write(dir.join(".ssh/note.md"), "Run tests.\n")?;
    fs::write(dir.join(".aws/note.md"), "Run tests.\n")?;
    fs::write(dir.join(".gnupg/note.md"), "Run tests.\n")?;
    fs::write(dir.join("docs/ok.md"), "Run tests.\n")?;
    let found = discover_markdown_files(&dir)?;
    assert_eq!(found, vec![dir.join("docs/ok.md")]);
    let _ = fs::remove_dir_all(&dir);

    // Oversized glossary rejected before parsing.
    let huge_glossary = "a".repeat((MAX_GLOSSARY_BYTES as usize) + 1);
    assert!(matches!(
        parse_glossary_toml(&huge_glossary),
        Err(LintError::GlossaryParseError(_))
    ));

    // C1 control character (\u{009B}) inside glossary term rejected.
    let c1_glossary = "schema_version = 1\ntechnical_names = [\"bad\\u009bterm\"]\n";
    assert!(matches!(
        parse_glossary_toml(c1_glossary),
        Err(LintError::GlossaryParseError(_))
    ));

    // parse_lint_dict_config_toml hardening.
    assert!(parse_lint_dict_config_toml(&huge_glossary).is_err());
    assert!(parse_lint_dict_config_toml("[lint]\nasd_dict_path = \"../secret.toml\"\n").is_err());
    assert!(parse_lint_dict_config_toml("[lint]\nasd_dict_path = \"a\\u202eb.toml\"\n").is_err());
    let zero_hex = "0".repeat(64);
    assert!(
        parse_lint_dict_config_toml(&format!("[lint]\nasd_dict_sha256 = \"{zero_hex}\"\n"))
            .is_err()
    );
    Ok(())
}

#[test]
fn sarif_sanitizes_uri_controls_bidi_and_backslashes() -> Result<(), Box<dyn std::error::Error>> {
    let diag = SteDiagnostic {
        rule_id: "STE-01".to_owned(),
        severity: LintSeverity::Error,
        rel_path: "docs\\guide\x1b\u{202E}.md".to_owned(),
        start: ByteOffset(0),
        end: ByteOffset(3),
        excerpt: "bad".to_owned(),
        message: "Use short words.".to_owned(),
        suggestion: None,
    };
    let json_text = to_sarif_json(&[diag])?;
    let val: serde_json::Value = serde_json::from_str(&json_text)?;
    let uri = val["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["artifactLocation"]
        ["uri"]
        .as_str()
        .unwrap_or("");
    assert_eq!(uri, "docs/guide.md");
    Ok(())
}

#[test]
fn cli_rejects_bad_stdin_name_zero_digest_and_sanitizes_plain_output()
-> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx-lint");

    // Bidi or oversized --stdin-name rejected with exit 2.
    let too_long = "a".repeat(257);
    for bad in [
        vec!["--stdin", "--stdin-name", "bad\u{202E}.md"],
        vec!["--stdin", "--stdin-name", &too_long],
        vec![
            "--asd-dict-path",
            "dict.toml",
            "--asd-dict-sha256",
            "0000000000000000000000000000000000000000000000000000000000000000",
            "a.md",
        ],
    ] {
        let out = Command::new(bin).args(&bad).output()?;
        assert_eq!(out.status.code(), Some(2), "expected exit 2 for {bad:?}");
    }

    // Filenames containing ANSI/Bidi characters fail closed with exit 2 and no escape leak.
    let dir = unique_dir("ansi");
    let tricky = dir.join("doc\x1b[31m\u{202E}.md");
    #[cfg(unix)]
    fs::write(&tricky, "We utilize it.\n")?;
    let out = Command::new(bin).arg(&tricky).output()?;
    assert_eq!(out.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&out.stdout).contains('\x1b'));
    assert!(!String::from_utf8_lossy(&out.stdout).contains('\u{202E}'));
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn deep_lint_invisible_chars_sarif_ansi_repo_cap_and_stderr_hardening()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_lint::{DictAuditCode, resolve_policy_with_repo_toml};

    // ZWSP and BOM rejected in paths and glossary terms.
    assert!(matches!(
        read_bounded_regular_file(Path::new("doc\u{200B}.md"), MAX_DOCUMENT_BYTES),
        Err(LintError::UntrustedDictPath(_))
    ));
    assert!(matches!(
        read_bounded_regular_file(Path::new("doc\u{FEFF}.md"), MAX_DOCUMENT_BYTES),
        Err(LintError::UntrustedDictPath(_))
    ));
    for bad_toml in [
        "schema_version = 1\ntechnical_names = [\"bad\\u200bterm\"]\n",
        "schema_version = 1\ntechnical_names = [\"bad\\ufeffterm\"]\n",
    ] {
        assert!(matches!(
            parse_glossary_toml(bad_toml),
            Err(LintError::GlossaryParseError(_))
        ));
    }

    // discover_markdown_files skips .kube, .docker, and BiDi-named files without failing.
    let dir = unique_dir("deep-discover");
    for sub in [".kube", ".docker", "docs"] {
        fs::create_dir_all(dir.join(sub))?;
    }
    fs::write(dir.join(".kube/note.md"), "Run tests.\n")?;
    fs::write(dir.join(".docker/note.md"), "Run tests.\n")?;
    fs::write(dir.join("docs/ok.md"), "Run tests.\n")?;
    fs::write(dir.join("docs/ev\u{202E}il.md"), "Run tests.\n")?;
    let found = discover_markdown_files(&dir)?;
    assert_eq!(found, vec![dir.join("docs/ok.md")]);
    let _ = fs::remove_dir_all(&dir);

    // Oversized repo TOML fails closed with UntrustedDictPath audit event.
    let huge_repo = "a".repeat((MAX_GLOSSARY_BYTES as usize) + 1);
    let res_huge = resolve_policy_with_repo_toml(None, None, None, None, &huge_repo);
    assert!(res_huge.policy.dict_path.is_none());
    assert!(
        res_huge
            .audit_events
            .iter()
            .any(|e| e.code == DictAuditCode::UntrustedDictPath)
    );

    // BiDi/control chars sanitized in DictAuditEvent.rejected_path.
    let res_bidi = resolve_policy_with_repo_toml(
        None,
        None,
        None,
        None,
        "[lint]\nasd_dict_path = \"bad\\u202e\\u0007.toml\"\n",
    );
    let rej = res_bidi
        .audit_events
        .first()
        .and_then(|e| e.rejected_path.as_deref())
        .unwrap_or("");
    assert!(!rej.contains('\u{202E}'));
    assert!(!rej.contains('\x07'));

    // to_sarif_json strips ANSI CSI and ZWSP from uri, ruleId, snippet, and message.
    let diag = SteDiagnostic {
        rule_id: "STE\x1b[31m\u{200B}-01".to_owned(),
        severity: LintSeverity::Error,
        rel_path: "docs/\x1b[31mguide\u{200B}.md".to_owned(),
        start: ByteOffset(0),
        end: ByteOffset(3),
        excerpt: "b\x1b[31m\u{200B}ad".to_owned(),
        message: "Use\x1b[32m short\u{200B} words.".to_owned(),
        suggestion: None,
    };
    let val: serde_json::Value = serde_json::from_str(&to_sarif_json(&[diag])?)?;
    let res = &val["runs"][0]["results"][0];
    assert_eq!(res["ruleId"].as_str(), Some("STE-01"));
    assert_eq!(
        res["locations"][0]["physicalLocation"]["artifactLocation"]["uri"].as_str(),
        Some("docs/guide.md")
    );
    assert_eq!(
        res["locations"][0]["physicalLocation"]["region"]["snippet"]["text"].as_str(),
        Some("bad")
    );
    assert_eq!(res["message"]["text"].as_str(), Some("Use short words."));

    // CLI rejects traversal and ZWSP --stdin-name and sanitizes both stdout and stderr.
    let bin = env!("CARGO_BIN_EXE_srx-lint");
    for bad in [
        vec!["--stdin", "--stdin-name", "../evil.md"],
        vec!["--stdin", "--stdin-name", "bad\u{200B}.md"],
    ] {
        let out = Command::new(bin).args(&bad).output()?;
        assert_eq!(out.status.code(), Some(2), "expected exit 2 for {bad:?}");
        assert!(!String::from_utf8_lossy(&out.stderr).contains('\u{200B}'));
    }

    let err_dir = unique_dir("deep-stderr");
    let tricky = err_dir.join("doc\x1b[31m\u{202E}.md");
    #[cfg(unix)]
    fs::write(&tricky, "We utilize it.\n")?;
    let out = Command::new(bin).arg(&tricky).output()?;
    assert_eq!(out.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&out.stdout).contains('\x1b'));
    assert!(!String::from_utf8_lossy(&out.stdout).contains('\u{202E}'));
    assert!(!String::from_utf8_lossy(&out.stderr).contains('\x1b'));
    assert!(!String::from_utf8_lossy(&out.stderr).contains('\u{202E}'));
    let _ = fs::remove_dir_all(&err_dir);
    Ok(())
}

use sha2::{Digest, Sha256};
use srx_lint::{
    DefaultSteLinter, DictSourceOrigin, ExternalDictPolicy, LintError, SteGlossary, SteLinter,
};
use std::collections::BTreeSet;

#[test]
fn v_test_04_detects_all_four_ste_violations_with_exact_offsets()
-> Result<(), Box<dyn std::error::Error>> {
    let linter = DefaultSteLinter::default();
    let prose = "We don't utilize the daemon while compiling this long descriptive sentence that keeps adding extra words until it reaches well beyond the strict twenty-five word limit here.";
    let diags = linter.lint_document(
        "doc.md",
        prose,
        &SteGlossary::default(),
        &ExternalDictPolicy::default(),
    )?;

    let rule_ids: BTreeSet<&str> = diags.iter().map(|d| d.rule_id.as_str()).collect();
    assert!(
        rule_ids.contains("STE-001"),
        "missing contraction diagnostic"
    );
    assert!(
        rule_ids.contains("STE-002"),
        "missing filler verb diagnostic"
    );
    assert!(
        rule_ids.contains("STE-003"),
        "missing progressive -ing diagnostic"
    );
    assert!(
        rule_ids.contains("STE-004"),
        "missing sentence length diagnostic"
    );

    for d in &diags {
        let slice = &prose[d.start.0 as usize..d.end.0 as usize];
        assert_eq!(slice.trim(), d.excerpt.trim());
    }
    Ok(())
}

#[test]
fn clean_twin_and_code_fences_and_technical_names_pass() -> Result<(), Box<dyn std::error::Error>> {
    let linter = DefaultSteLinter::default();
    let mut glossary = SteGlossary::default();
    glossary.technical_names.insert("Compiling".to_owned());

    let clean =
        "Run the daemon. Compiling finishes fast.\n\n```rust\nlet x = \"don't utilize\";\n```\n";
    let diags =
        linter.lint_document("clean.md", clean, &glossary, &ExternalDictPolicy::default())?;
    assert!(diags.is_empty(), "unexpected diagnostics: {diags:?}");
    Ok(())
}

#[test]
fn v_test_05_rejects_untrusted_origin_dict_path() {
    let linter = DefaultSteLinter::default();
    let policy = ExternalDictPolicy {
        dict_path: Some("/tmp/evil.dict".into()),
        expected_sha256: None,
        source_origin: DictSourceOrigin::None,
    };
    let err = linter.lint_document("a.md", "Run tests.", &SteGlossary::default(), &policy);
    assert!(matches!(err, Err(LintError::UntrustedDictPath(_))));
}

#[cfg(unix)]
#[test]
fn v_test_06_rejects_symlink_and_digest_mismatch() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("srx-lint-dict-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let dict_file = dir.join("asd.dict");
    let link_file = dir.join("asd-link.dict");
    std::fs::write(&dict_file, b"sample-user-dict")?;
    std::os::unix::fs::symlink(&dict_file, &link_file)?;

    let linter = DefaultSteLinter::default();
    let sym_err = linter.lint_document(
        "a.md",
        "Run tests.",
        &SteGlossary::default(),
        &ExternalDictPolicy {
            dict_path: Some(link_file),
            expected_sha256: None,
            source_origin: DictSourceOrigin::CliFlag,
        },
    );
    assert!(matches!(sym_err, Err(LintError::UntrustedDictPath(_))));

    let bad_hash_err = linter.lint_document(
        "a.md",
        "Run tests.",
        &SteGlossary::default(),
        &ExternalDictPolicy {
            dict_path: Some(dict_file.clone()),
            expected_sha256: Some([0xAA; 32]),
            source_origin: DictSourceOrigin::CliFlag,
        },
    );
    assert!(matches!(bad_hash_err, Err(LintError::DictDigestMismatch)));

    let mut hasher = Sha256::new();
    hasher.update(b"sample-user-dict");
    let mut ok_hash = [0u8; 32];
    ok_hash.copy_from_slice(&hasher.finalize());
    let ok = linter.lint_document(
        "a.md",
        "Run tests.",
        &SteGlossary::default(),
        &ExternalDictPolicy {
            dict_path: Some(dict_file),
            expected_sha256: Some(ok_hash),
            source_origin: DictSourceOrigin::UserGlobalConfig,
        },
    );
    assert!(ok.is_ok());

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn oversize_external_dictionary_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("srx-lint-big-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let big = dir.join("oversize.dict");
    let file = std::fs::File::create(&big)?;
    file.set_len(16 * 1024 * 1024 + 1)?;
    drop(file);

    let linter = DefaultSteLinter::default();
    let res = linter.lint_document(
        "a.md",
        "Run tests.",
        &SteGlossary::default(),
        &ExternalDictPolicy {
            dict_path: Some(big),
            expected_sha256: None,
            source_origin: DictSourceOrigin::CliFlag,
        },
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(matches!(res, Err(LintError::UntrustedDictPath(_))));
    Ok(())
}

#[test]
fn markdown_link_targets_are_masked_and_preserve_byte_offsets()
-> Result<(), Box<dyn std::error::Error>> {
    let linter = DefaultSteLinter::default();
    let line = "See [guide](../docs/using-stuff.md#section) and utilize the daemon.";
    let diags = linter.lint_document(
        "doc.md",
        line,
        &SteGlossary::default(),
        &ExternalDictPolicy::default(),
    )?;
    assert_eq!(diags.len(), 1, "unexpected diagnostics: {diags:?}");
    let d = &diags[0];
    assert_eq!(d.rule_id, "STE-002");
    assert_eq!(d.excerpt, "utilize");
    assert_eq!(&line[d.start.0 as usize..d.end.0 as usize], "utilize");
    Ok(())
}

//! Integration tests for `t-v02-editor-plan-ui` features in `srx-editor`.

use srx_editor::{
    FORMATTER_PRESET_COUNT, FORMATTER_PRESETS, FormatterError, JsonEditError, JsonFieldSchema,
    JsonValueKind, JsoncDocument, MAX_MARKDOWN_WYSIWYG_BYTES, MarkdownBlock, MarkdownError,
    NotebookCellKind, NotebookDocument, NotebookError, NotebookTrustGrant, TabularDelimiter,
    TestCaseNode, TestCaseStatus, TestExplorerModel, build_formatter_sandbox_plan,
    formatter_for_extension, lookup_formatter_preset, parse_lcov, parse_llvm_json_coverage,
    parse_safe_markdown, parse_tabular_window, sanitize_latex_expr,
};
use std::collections::BTreeSet;

#[test]
fn json_edit_preserves_comments_and_enforces_schema() {
    let raw = r#"{
  // Keep this top comment
  "editor": {
    /* inline block comment */
    "tabSize": 2, // trailing comment
    "theme": "sharbh",
  },
  "note": "https://example.com//not-a-comment",
}"#;
    let mut doc = JsoncDocument::parse(raw).unwrap_or_else(|e| panic!("parse failed: {e}"));
    let schema = JsonFieldSchema {
        expected_kind: JsonValueKind::Number,
        min_int: Some(1),
        max_int: Some(8),
        max_str_len: None,
    };
    let err = doc.set_path(&["editor", "tabSize"], "16", Some(&schema));
    assert!(matches!(err, Err(JsonEditError::SchemaViolation { .. })));

    let err_type = doc.set_path(&["editor", "tabSize"], "\"four\"", Some(&schema));
    assert!(matches!(
        err_type,
        Err(JsonEditError::SchemaViolation { .. })
    ));

    doc.set_path(&["editor", "tabSize"], "4", Some(&schema))
        .unwrap_or_else(|e| panic!("set_path failed: {e}"));
    let updated = doc.as_str();
    assert!(updated.contains("// Keep this top comment"));
    assert!(updated.contains("/* inline block comment */"));
    assert!(updated.contains("// trailing comment"));
    assert!(updated.contains("\"https://example.com//not-a-comment\""));
    let parsed = doc
        .to_value()
        .unwrap_or_else(|e| panic!("to_value failed: {e}"));
    assert_eq!(parsed["editor"]["tabSize"], 4);
    assert_eq!(parsed["editor"]["theme"], "sharbh");
}

#[test]
fn tabular_window_neutralizes_formulas_and_bounds_rows() {
    let csv = "name,formula,quoted\n\
alice,=CMD|' /C calc'!A0,\"hello, \"\"world\"\"\"\n\
bob,+SUM(1,2),plain\n\
carol, -1+1,ok\n\
dave,@IMPORTXML(\"x\"),ok\n";
    let win = parse_tabular_window(csv, TabularDelimiter::Csv, 0, 2)
        .unwrap_or_else(|e| panic!("csv parse failed: {e}"));
    assert_eq!(win.headers.len(), 3);
    assert_eq!(win.rows.len(), 2);
    assert_eq!(win.total_rows_scanned, 4);
    assert!(win.rows[0][1].formula_neutralized);
    assert!(win.rows[0][1].display.starts_with("'=CMD"));
    assert_eq!(win.rows[0][2].display, "hello, \"world\"");
    assert!(win.rows[1][1].formula_neutralized);
    assert!(win.rows[1][1].display.starts_with("'+SUM"));

    let tsv = "k\tv\n1\t=1+1\n";
    let tsv_win = parse_tabular_window(tsv, TabularDelimiter::Tsv, 0, 10)
        .unwrap_or_else(|e| panic!("tsv parse failed: {e}"));
    assert!(tsv_win.rows[0][1].formula_neutralized);
}

#[test]
fn formatter_presets_have_26_unique_entries_and_block_untrusted_plugins() {
    assert_eq!(FORMATTER_PRESET_COUNT, 26);
    assert_eq!(FORMATTER_PRESETS.len(), 26);
    let ids: BTreeSet<&str> = FORMATTER_PRESETS.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), 26);
    assert_eq!(formatter_for_extension("rs").map(|p| p.id), Some("rustfmt"));
    assert!(lookup_formatter_preset("biome").is_some());

    let blocked = build_formatter_sandbox_plan("prettier", 128, true, false);
    assert!(matches!(
        blocked,
        Err(FormatterError::UntrustedRepoPluginsBlocked {
            preset_id: "prettier"
        })
    ));

    let allowed = build_formatter_sandbox_plan("prettier", 128, true, true)
        .unwrap_or_else(|e| panic!("trusted plan failed: {e}"));
    assert_eq!(allowed.policy.sandbox_tier, 2);
    assert!(allowed.policy.zero_network);
    assert!(allowed.policy.read_only_repo);

    let too_big = build_formatter_sandbox_plan("rustfmt", 5 * 1024 * 1024, false, false);
    assert!(matches!(too_big, Err(FormatterError::StdinTooLarge { .. })));
}

#[test]
fn markdown_enforces_raw_fallback_html_strip_and_latex_safety() {
    let md = "# Title\n\nHello <script>alert(1)</script> world [x](javascript:alert(1))\n\n$$E = mc^2$$\n\nInline $a + b$ ok.\n";
    let parsed = parse_safe_markdown(md);
    assert!(!parsed.fell_back_to_raw);
    assert!(parsed.stripped_html_count >= 1);
    assert_eq!(parsed.inline_math_count, 1);
    assert!(
        parsed
            .blocks
            .iter()
            .any(|b| matches!(b, MarkdownBlock::MathBlock(m) if m == "E = mc^2"))
    );
    let rendered = format!("{:?}", parsed.blocks);
    assert!(!rendered.contains("alert(1)"));
    assert!(!rendered.contains("javascript:"));

    assert!(matches!(
        sanitize_latex_expr("\\write18{rm -rf /}"),
        Err(MarkdownError::BlockedTexCommand { .. })
    ));
    assert!(matches!(
        sanitize_latex_expr("\\input{/etc/passwd}"),
        Err(MarkdownError::BlockedTexCommand { .. })
    ));
    let deep = "{".repeat(40) + &"}".repeat(40);
    assert!(matches!(
        sanitize_latex_expr(&deep),
        Err(MarkdownError::LatexNestingExceeded)
    ));

    let huge = "a".repeat(MAX_MARKDOWN_WYSIWYG_BYTES + 1);
    let fallback = parse_safe_markdown(&huge);
    assert!(fallback.fell_back_to_raw);
    assert!(matches!(
        fallback.blocks.first(),
        Some(MarkdownBlock::RawFallback { .. })
    ));
}

#[test]
fn notebook_opens_read_only_sanitizes_outputs_and_gates_kernel_spawn() {
    let ipynb = r#"{
  "nbformat": 4,
  "metadata": { "kernelspec": { "name": "python3" } },
  "cells": [
    {
      "id": "c1",
      "cell_type": "code",
      "source": ["print('hi')"],
      "outputs": [
        { "data": { "text/html": ["<script>evil()</script><b>ok</b>\u001b[31mred\u001b[0m"] } }
      ]
    }
  ]
}"#;
    let doc = NotebookDocument::parse_ipynb(ipynb).unwrap_or_else(|e| panic!("ipynb failed: {e}"));
    assert!(doc.read_only);
    assert_eq!(doc.cells.len(), 1);
    assert_eq!(doc.cells[0].kind, NotebookCellKind::Code);
    let out = &doc.cells[0].outputs[0];
    assert!(out.html_stripped);
    assert!(out.ansi_stripped);
    assert!(!out.text.contains("evil()"));
    assert!(!out.text.contains("\x1b["));

    assert!(matches!(
        doc.authorize_kernel_spawn(None, 100),
        Err(NotebookError::TrustRequired)
    ));

    let bad_grant = NotebookTrustGrant {
        notebook_blake3: [0xAA; 32],
        granted_by: "sarvex".to_owned(),
        issued_at_ns: 10,
        expires_at_ns: 200,
    };
    assert!(matches!(
        doc.authorize_kernel_spawn(Some(&bad_grant), 100),
        Err(NotebookError::TrustDigestMismatch)
    ));

    let valid_grant = NotebookTrustGrant {
        notebook_blake3: doc.content_blake3,
        granted_by: "sarvex".to_owned(),
        issued_at_ns: 10,
        expires_at_ns: 200,
    };
    assert!(matches!(
        doc.authorize_kernel_spawn(Some(&valid_grant), 200),
        Err(NotebookError::TrustExpired)
    ));
    let plan = doc
        .authorize_kernel_spawn(Some(&valid_grant), 100)
        .unwrap_or_else(|e| panic!("authorized spawn failed: {e}"));
    assert_eq!(plan.kernel_name, "python3");
    assert_eq!(plan.sandbox_tier, 2);
    assert!(plan.zero_network);
}

#[test]
fn test_explorer_parses_lcov_and_llvm_json_prefix_tree() {
    let lcov = "\
SF:crates/srx-editor/src/lib.rs
LF:10
LH:8
end_of_record
SF:crates/srx-editor/src/json_edit.rs
DA:1,2
DA:2,0
end_of_record
";
    let summaries = parse_lcov(lcov).unwrap_or_else(|e| panic!("lcov failed: {e}"));
    assert_eq!(summaries.len(), 2);

    let llvm = r#"{
  "data": [{
    "files": [{
      "filename": "crates/srx-ui/src/shell.rs",
      "summary": { "lines": { "count": 20, "covered": 15 } }
    }]
  }]
}"#;
    let llvm_summaries =
        parse_llvm_json_coverage(llvm).unwrap_or_else(|e| panic!("llvm failed: {e}"));
    assert_eq!(llvm_summaries.len(), 1);

    let mut all = summaries;
    all.extend(llvm_summaries);
    let mut explorer = TestExplorerModel::new();
    explorer.set_coverage(&all);
    assert_eq!(
        explorer.coverage.coverage_pct_bps("crates/srx-editor"),
        Some(7500)
    );
    assert_eq!(
        explorer.coverage.coverage_pct_bps("crates/srx-ui"),
        Some(7500)
    );
    assert_eq!(explorer.coverage.coverage_pct_bps("crates"), Some(7500));

    explorer.upsert_case(TestCaseNode {
        id: "t2".to_owned(),
        suite: "editor".to_owned(),
        name: "beta".to_owned(),
        file_path: "crates/srx-editor/tests/v02.rs".to_owned(),
        line: 10,
        status: TestCaseStatus::Failed,
        duration_ms: 4,
    });
    explorer.upsert_case(TestCaseNode {
        id: "t1".to_owned(),
        suite: "editor".to_owned(),
        name: "alpha".to_owned(),
        file_path: "crates/srx-editor/tests/v02.rs".to_owned(),
        line: 1,
        status: TestCaseStatus::Passed,
        duration_ms: 2,
    });
    assert_eq!(
        explorer.filter(Some(TestCaseStatus::Passed), "alpha").len(),
        1
    );
    assert_eq!(explorer.rerun_ids_for_failed(), vec!["t2".to_owned()]);
}

#[test]
fn markdown_hardening_closes_latex_first_match_scheme_and_style_bypasses() {
    // First-match bypasses and newly blocked TeX primitives fail closed.
    for expr in [
        r"\defined \def\x{evil}",
        r"\inputx \input{/etc/passwd}",
        r"\directlua{os.execute('id')}",
        r"\luaexec{print(1)}",
        r"\write\foo{bar}",
        r"\expandafter\x",
    ] {
        assert!(
            matches!(
                sanitize_latex_expr(expr),
                Err(MarkdownError::BlockedTexCommand { .. })
            ),
            "expected BlockedTexCommand for {expr}"
        );
    }

    // Obfuscated and non-JS dangerous TeX URL schemes fail closed.
    for url_expr in [
        r"\url{ javascript:alert(1) }",
        r"\href{data:text/html,x}{click}",
        "\\url{java\tscript:alert(1)}",
        r"\href{vbscript:msgbox(1)}{x}",
        r"\url{file:///etc/passwd}",
    ] {
        assert!(
            matches!(
                sanitize_latex_expr(url_expr),
                Err(MarkdownError::BlockedTexUrl)
            ),
            "expected BlockedTexUrl for {url_expr:?}"
        );
    }

    // <style>, <iframe>, <svg>, and <script ... </script > inner bodies are dropped.
    let doc = parse_safe_markdown(
        "before <style>body{background:url(x)}</style> mid <svg><text>evil</text></svg> <script>alert(1)</script > after",
    );
    let rendered = format!("{:?}", doc.blocks);
    assert!(rendered.contains("before"));
    assert!(rendered.contains("mid"));
    assert!(rendered.contains("after"));
    assert!(!rendered.contains("background"));
    assert!(!rendered.contains("evil"));
    assert!(!rendered.contains("alert(1)"));

    // Dangerous schemes neutralized with obfuscated whitespace; prose words preserved.
    let links_doc = parse_safe_markdown(
        "[a](vbscript:msgbox(1)) [b](data:image/svg+xml,PHN2Zz4=) [c](file:///etc/passwd) [d](java\tscript:alert(1)) metadata:value profile:name",
    );
    let links_rendered = format!("{:?}", links_doc.blocks);
    assert!(!links_rendered.contains("vbscript:"));
    assert!(!links_rendered.contains("image/svg+xml"));
    assert!(!links_rendered.contains("file:///etc/passwd"));
    assert!(!links_rendered.contains("alert(1)"));
    assert!(links_rendered.contains("metadata:value"));
    assert!(links_rendered.contains("profile:name"));

    // Escaped closing \$ does not terminate inline math prematurely.
    let math_doc = parse_safe_markdown(r"price $a \$ b$ end");
    assert_eq!(math_doc.inline_math_count, 1);
    assert!(matches!(
        math_doc.blocks.first(),
        Some(MarkdownBlock::Paragraph(p)) if p.contains(r"$a \$ b$")
    ));
}

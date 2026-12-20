use srx_docgen::scan::scan_repo;
use srx_docgen::{check_all, sync_repo};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_repo(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-docgen-{name}-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).ok();
    dir
}

fn seed_minimal_repo(root: &Path) {
    for sub in [
        "design/tool-a",
        "specs",
        "adr",
        "features",
        "research",
        "scripts",
    ] {
        fs::create_dir_all(root.join(sub)).ok();
    }
    fs::write(root.join("VERSION"), "0.0.1\n").ok();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/srx-docgen\"]\n",
    )
    .ok();
    fs::write(
        root.join("design/roadmap.md"),
        "# Roadmap\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n## 3. Partition\n\n| Release | Checkpoint | Count | Crates | Scope |\n| :--- | :--- | ---: | :--- | :--- |\n| **`v0.1.0`** | `0C` | 25 | `a` | All |\n| **`v0.2.0`** | `D` | 9 | `b` | All |\n| **`v0.3.0`** | `E` | 2 | `c` | All |\n| **`v0.4.0`** | `F` | 8 | `d` | All |\n\n## 4. Next\n",
    )
    .ok();
    fs::write(
        root.join("design/tool-a/README.md"),
        "# Tool A\n\n* **Sharbh Verdict:** **Supersede**\n",
    )
    .ok();
    fs::write(
        root.join("specs/proto.md"),
        "# Proto\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Normative\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    fs::write(
        root.join("adr/ui.md"),
        "# ADR-0001: UI\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Accepted\n* **Scope:** Desktop\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    fs::write(
        root.join("features/editor.md"),
        "# Editor\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    fs::write(
        root.join("features/matrix.md"),
        "# Matrix\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    fs::write(
        root.join("research/papers.json"),
        "[\n  {\"id\": \"2612.29125v1\"}\n]\n",
    )
    .ok();
    fs::write(
        root.join("research/agents.md"),
        "# Agents\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Verified\n* **Standard:** ASD-STE100 Issue 9\n",
    )
    .ok();
    fs::write(root.join("scripts/docs.sh"), "#!/usr/bin/env bash\n").ok();
    fs::write(
        root.join("scripts/README.md"),
        "# Scripts\n\n* **Author:** Test\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n<!-- srx:sync:start:scripts_index_summary -->\nstale\n<!-- srx:sync:end:scripts_index_summary -->\n",
    )
    .ok();
    fs::write(
        root.join("README.md"),
        "# Sharbh\n\n<!-- srx:sync:start:readme_roadmap_summary -->\nstale\n<!-- srx:sync:end:readme_roadmap_summary -->\n",
    )
    .ok();
}

#[test]
fn sync_is_idempotent_and_clears_drift() {
    let dir = temp_repo("sync");
    seed_minimal_repo(&dir);

    let (_facts, before) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    assert!(before.iter().any(|v| v.code == "SYNC_DRIFT"));

    let (_facts, modified_first) = sync_repo(&dir).unwrap_or_else(|e| panic!("sync failed: {e}"));
    assert_eq!(modified_first.len(), 2);

    let (_facts, modified_second) = sync_repo(&dir).unwrap_or_else(|e| panic!("sync2 failed: {e}"));
    assert!(modified_second.is_empty());

    let (facts, after) = check_all(&dir).unwrap_or_else(|e| panic!("check2 failed: {e}"));
    assert!(after.is_empty(), "unexpected violations: {after:?}");
    assert_eq!(facts.roadmap.total, 44);
    assert_eq!(facts.dossiers.supersede, 1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_catches_all_violation_codes() {
    let dir = temp_repo("violations");
    seed_minimal_repo(&dir);
    let _ = sync_repo(&dir);

    // Missing dossier verdict.
    fs::create_dir_all(dir.join("design/bad-tool")).ok();
    fs::write(dir.join("design/bad-tool/README.md"), "# Bad Tool\n").ok();

    // Crate version drift.
    fs::create_dir_all(dir.join("crates/srx-bad")).ok();
    fs::write(
        dir.join("crates/srx-bad/Cargo.toml"),
        "[package]\nname = \"srx-bad\"\nversion = \"9.9.9\"\n",
    )
    .ok();

    // Header missing & stale.
    fs::write(
        dir.join("specs/bad.md"),
        "# Bad\n\n* **Version:** `9.9.9`\nFull Vision Induction (release slicing deferred)\n",
    )
    .ok();

    // Broken link, broken anchor, bad mermaid, bare arXiv, public jargon, forbidden style.
    fs::write(
        dir.join("README.md"),
        "# Sharbh\n\n\
         [Missing](./nope.md)\n\
         [BadAnchor](#does-not-exist)\n\
         Bare 2612.29125v1 here.\n\
         Internal egm goldfish jargon.\n\
         We utilize this and don't fail.\n\
         ```mermaid\n\
         sequenceDiagram\n\
         A[\"bad <tag>\"] --> B\n\
         ```\n",
    )
    .ok();

    let (_facts, violations) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    let codes: Vec<&str> = violations.iter().map(|v| v.code).collect();
    for expected in [
        "DOSSIER_VERDICT",
        "CRATE_VERSION_DRIFT",
        "HEADER_MISSING",
        "HEADER_STALE",
        "BROKEN_LINK",
        "BROKEN_ANCHOR",
        "BARE_ARXIV_ID",
        "PUBLIC_JARGON",
        "FORBIDDEN_STYLE",
        "MERMAID_INVALID",
    ] {
        assert!(
            codes.contains(&expected),
            "expected {expected} in {codes:?}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn live_workspace_scans_all_dossiers_cleanly() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .unwrap_or(&manifest_dir);
    let facts = scan_repo(root).unwrap_or_else(|e| panic!("scan failed: {e}"));
    assert!(
        facts.dossiers.missing_verdict_paths.is_empty(),
        "missing verdicts: {:?}",
        facts.dossiers.missing_verdict_paths
    );
    assert!(facts.dossiers.total >= 364);
    assert_eq!(facts.roadmap.total, 44);
    assert_eq!(facts.paper_count, 63);
}

#[test]
fn plan_files_skip_fenced_markers_and_header_version_sync() {
    let dir = temp_repo("plan-guard");
    seed_minimal_repo(&dir);
    fs::create_dir_all(dir.join("plan/tasks")).ok();
    let plan_doc = "# Task Example\n\n\
        * **Version:** `v0.2.0`\n\n\
        <!-- srx:plan:start:dag -->\n\
        ```mermaid\n\
        flowchart TD\n\
        A[\"Task\"] --> B[\"Done\"]\n\
        ```\n\
        <!-- srx:plan:end:dag -->\n\n\
        ```markdown\n\
        <!-- srx:sync:start:example_only -->\n\
        ignored inside fence\n\
        <!-- srx:sync:end:example_only -->\n\
        ```\n";
    fs::write(dir.join("plan/tasks/t-1a2b3c.md"), plan_doc).ok();

    let (_facts, _modified) = sync_repo(&dir).unwrap_or_else(|e| panic!("sync failed: {e}"));
    let after_text = fs::read_to_string(dir.join("plan/tasks/t-1a2b3c.md"))
        .unwrap_or_else(|e| panic!("read failed: {e}"));
    assert!(
        after_text.contains("* **Version:** `v0.2.0`"),
        "plan doc version must not be overwritten: {after_text}"
    );
    let (_facts, violations) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    assert!(
        violations.is_empty(),
        "unexpected violations: {violations:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn nested_fences_and_longer_close_and_plan_dir_are_handled() {
    let dir = temp_repo("fences");
    seed_minimal_repo(&dir);

    let nested_doc = "# Editor\n\n\
        * **Author:** Test\n\
        * **Version:** `0.0.1`\n\
        * **Status:** Active\n\
        * **Standard:** ASD-STE100 Issue 9\n\n\
        ````markdown\n\
        ```toml\n\
        title = \"example\"\n\
        ```\n\
        <!-- srx:sync:start:unknown_nested -->\n\
        ```mermaid\n\
        sequenceDiagram\n\
        A[\"bad <tag>\"] --> B\n\
        ```\n\
        ````\n\n\
        ```mermaid\n\
        flowchart LR\n\
        X[\"Ok\"] --> Y[\"Done\"]\n\
        ````\n";
    fs::write(dir.join("features/editor.md"), nested_doc).ok();

    fs::create_dir_all(dir.join("plan/tasks")).ok();
    fs::write(
        dir.join("plan/tasks/t-demo.md"),
        "# Task Demo\n\nMention <!-- srx:sync:start:unknown --> in plain text.\n",
    )
    .ok();

    let (_facts, modified) = sync_repo(&dir).unwrap_or_else(|e| panic!("sync failed: {e}"));
    assert!(
        !modified.iter().any(|p| p.contains("features/editor.md")),
        "nested fences must stay untouched: {modified:?}"
    );
    let after_editor = fs::read_to_string(dir.join("features/editor.md"))
        .unwrap_or_else(|e| panic!("read failed: {e}"));
    assert_eq!(after_editor, nested_doc);

    let (_facts, violations) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    assert!(
        violations.is_empty(),
        "unexpected violations: {violations:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

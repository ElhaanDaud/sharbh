use srx_track::extract::{
    collect_dossier_paths, extract_dossier_upstream_repo, is_valid_github_pair, linkify_bare_arxiv,
    scan_into_ledger,
};
use srx_track::json::JsonValue;
use srx_track::model::{
    ItemKind, ItemOrigin, ItemStatus, LEDGER_REL_PATH, Ledger, UNIFIED_REL_PATH,
};
use srx_track::poll::{PollOptions, classify_commit, poll_into_ledger};
use srx_track::{check_repo, render_repo, scan_repo, update_item_status};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct TempRepo {
    path: PathBuf,
}

impl TempRepo {
    fn new(name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let base =
            std::env::temp_dir().join(format!("srx-track-test-{name}-{}", std::process::id()));
        if base.exists() {
            fs::remove_dir_all(&base)?;
        }
        fs::create_dir_all(base.join("design"))?;
        fs::create_dir_all(base.join("features"))?;
        fs::write(base.join("VERSION"), "0.1.0-alpha.1\n")?;
        Ok(Self { path: base })
    }

    fn write(&self, rel: &str, content: &str) -> Result<(), Box<dyn std::error::Error>> {
        let p = self.path.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(p, content)?;
        Ok(())
    }
}

impl Drop for TempRepo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn json_round_trip_and_escapes() -> TestResult {
    let raw = r#"{
  "title": "Line \"one\"\nLine\ttwo \\ end \u2014 \uD83D\uDE80",
  "count": 42,
  "neg": -7,
  "ratio": 3.5,
  "flag": true,
  "empty": null,
  "list": [1, "a", {}]
}"#;
    let parsed = JsonValue::parse(raw)?;
    let title = parsed.get_str("title").ok_or("missing title")?;
    assert!(title.contains("\"one\""));
    assert!(title.contains('\n'));
    assert!(title.contains('\t'));
    assert!(title.contains('—'));
    assert!(title.contains('🚀'));
    assert_eq!(parsed.get_i64("count"), Some(42));
    assert_eq!(parsed.get_i64("neg"), Some(-7));
    assert_eq!(parsed.get_bool("flag"), Some(true));

    let serialized = parsed.to_pretty_string();
    let reparsed = JsonValue::parse(&serialized)?;
    assert_eq!(parsed, reparsed);
    assert!(JsonValue::parse("{invalid").is_err());
    Ok(())
}

#[test]
fn github_repo_validation_rejects_false_positives() {
    assert!(is_valid_github_pair("stablyai", "orca"));
    assert!(is_valid_github_pair("rokartur", "rscode"));
    assert!(is_valid_github_pair("anomalyco", "opencode"));
    assert!(is_valid_github_pair("ast-grep", "ast-grep"));

    assert!(!is_valid_github_pair(".gemini", "mcp.json"));
    assert!(!is_valid_github_pair("session", "new"));
    assert!(!is_valid_github_pair("refs", "sharbh"));
    assert!(!is_valid_github_pair("src", "main.rs"));
    assert!(!is_valid_github_pair("MIT", "Apache-2.0"));
    assert!(!is_valid_github_pair("crates", "srx-pty"));
    assert!(!is_valid_github_pair("Zed", "JetBrains"));

    let lines = [
        "# Orca (`stablyai/orca`)",
        "* **Source Repository:** Local checkout `/foo/orca/` (`git@github.com:stablyai/orca.git`)",
    ];
    assert_eq!(
        extract_dossier_upstream_repo(&lines).as_deref(),
        Some("stablyai/orca")
    );
    let false_lines = [
        "# Android Studio Gemini",
        "* **Source Entry:** `.gemini/mcp.json` (`session/new`)",
    ];
    assert_eq!(extract_dossier_upstream_repo(&false_lines), None);
}

#[test]
fn bare_arxiv_linkifier() {
    assert_eq!(
        linkify_bare_arxiv("See 2409.14252v1 for details."),
        "See [2409.14252v1](https://arxiv.org/abs/2409.14252v1) for details."
    );
    let already = "See [2409.14252v1](https://arxiv.org/abs/2409.14252v1) now.";
    assert_eq!(linkify_bare_arxiv(already), already);
}

#[test]
fn dossier_and_wishlist_extraction_and_idempotent_approval() -> TestResult {
    let repo = TempRepo::new("idempotent")?;
    repo.write(
        "dossiers/alpha/README.md",
        r#"# Alpha Tool (`acme/alpha`)

* **Category:** Track 1 — Terminals
* **Access & License:** **MIT**
* **Sharbh Verdict:** **Supersede**

## Core Concepts & Technical Mechanisms

* **Session handoff:** Survives daemon upgrades without killing PTYs.
* **Live tab previews:** Shows hover thumbnails for background builds.

## Architectural Trade-offs & Limitations

* **Electron footprint:** Uses 1.5 GB idle RAM on macOS.

## How Sharbh Surpasses or Uses This

### What Makes Alpha Effective Today
* Smooth keyboard navigation.

### How Sharbh Outperforms or Uses It
* Replaces Electron with pure-Rust `srx-pty`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Unbounded ambient permissions.
"#,
    )?;
    repo.write(
        "dossiers/proseonly/README.md",
        r#"# Prose Tool

* **Category:** Section 8B. Agent SDKs
* **Access & License:** **Apache-2.0**
* **Sharbh Verdict:** **Supersede**

## Core Concepts & Technical Mechanisms

Prose Tool provides typed multi-agent workflow graphs in Rust without external brokers.

## Architectural Trade-offs & Limitations

* **Duplicates kernel:** Overlaps `srx-kernel`.
"#,
    )?;
    repo.write(
        "features/matrix.md",
        r#"# Matrix

## 1. Master Cross-ADE Feature Matrix

### 1.1 GPU Terminal and Persistent Multiplexer

| Feature | Sharbh | Orca | Owner |
| :--- | :--- | :--- | :--- |
| Session handoff upgrades | `Native` | `Native` | `srx-pty` ([spec](./terminal.md)) |
"#,
    )?;
    repo.write(
        "features/wishlist.md",
        r#"# Wishlist

## 4. Categorized Internet Wishlist Matrix

### 4.1 AI Editors and IDEs

| Demand | Core User Pain | Source | Status | Sharbh Owner |
| :--- | :--- | :--- | :--- | :--- |
| Fast diff undo toast | Batch rejects lose work | S1 | `Partial (Upgrade)` | `srx-ui` |

## 5. Anti-Features Developers Reject

| Anti-Feature | Community Complaint | Source | Sharbh Refusal |
| :--- | :--- | :--- | :--- |
| Forced cloud login | Login wall blocks shell | S4 | Zero accounts |

## 6. Discovered Gaps

### 6.1 Net-New Gaps

| ID | Gap | Target Spec | Owner Crate | Design |
| :--- | :--- | :--- | :--- | :--- |
| `W-01` | Worktree bootstrap | `specs/collab.md` | `srx-vcs` | Copy manifest atomically |
"#,
    )?;

    // First scan bootstraps ledger.
    let (ledger, report, is_boot) = scan_repo(&repo.path)?;
    assert!(is_boot);
    assert_eq!(report.sources_scanned, 2);
    assert!(report.zero_feature_dossiers.is_empty());
    assert!(ledger.items.iter().any(|i| i.kind == ItemKind::AntiFeature));
    assert!(
        ledger
            .items
            .iter()
            .any(|i| i.kind == ItemKind::FeatureRequest && i.title.starts_with("W-01:"))
    );

    // Find a pending feature and approve it.
    let pending_id = ledger
        .items
        .iter()
        .find(|i| i.source_slug == "alpha" && i.status == ItemStatus::PendingApproval)
        .ok_or("expected a pending item for alpha")?
        .id
        .clone();
    update_item_status(
        &repo.path,
        std::slice::from_ref(&pending_id),
        ItemStatus::Approved,
        Some("srx-ui"),
        Some("features/terminal.md"),
        Some("Accepted for v0.2"),
        Some("sarvex"),
    )?;

    // Append a new bullet to alpha dossier and re-scan incrementally.
    let updated_dossier = fs::read_to_string(repo.path.join("dossiers/alpha/README.md"))?
        .replace(
            "* **Live tab previews:** Shows hover thumbnails for background builds.",
            "* **Live tab previews:** Shows hover thumbnails for background builds.\n* **Punycode safety card:** Warns on lookalike international URLs.",
        );
    repo.write("dossiers/alpha/README.md", &updated_dossier)?;

    let (ledger2, report2, is_boot2) = scan_repo(&repo.path)?;
    assert!(!is_boot2);
    assert_eq!(report2.new_features, 1);

    // Existing approval must be preserved.
    let approved_item = ledger2
        .items
        .iter()
        .find(|i| i.id == pending_id)
        .ok_or("approved item vanished")?;
    assert_eq!(approved_item.status, ItemStatus::Approved);
    assert_eq!(approved_item.approved_by.as_deref(), Some("sarvex"));

    // Newly discovered bullet must enter as pending-approval.
    let new_item = ledger2
        .items
        .iter()
        .find(|i| i.title.contains("Punycode safety card"))
        .ok_or("new bullet missing")?;
    assert_eq!(new_item.status, ItemStatus::PendingApproval);

    // Render and verify zero drift; then mutate and verify check catches drift.
    let md1 = render_repo(&repo.path)?;
    let md2 = render_repo(&repo.path)?;
    assert_eq!(md1, md2);
    let (_, v1) = check_repo(&repo.path)?;
    assert!(v1.is_empty(), "expected clean check, got {v1:?}");

    fs::write(repo.path.join(UNIFIED_REL_PATH), format!("{md1}\ndrift\n"))?;
    let (_, v2) = check_repo(&repo.path)?;
    assert!(v2.iter().any(|v| v.code == "MATRIX_DRIFT"));
    Ok(())
}

#[test]
fn offline_submodule_poll_detects_feat_and_fix_commits() -> TestResult {
    assert!(matches!(
        classify_commit("feat(pty): add kitty image peek"),
        Some((ItemKind::Feature, _))
    ));
    assert!(matches!(
        classify_commit("fix(mem): stop scrollback leak"),
        Some((ItemKind::PainPoint, _))
    ));
    assert!(classify_commit("chore(deps): bump tokio").is_none());

    let repo = TempRepo::new("subpoll")?;
    let sub = repo.path.join("orca");
    fs::create_dir_all(&sub)?;

    // Initialize a tiny git repo inside temp dir.
    let run_git = |args: &[&str]| -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new("git")
            .arg("-C")
            .arg(&sub)
            .args(args)
            .output()?;
        if !out.status.success() {
            return Err(format!(
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            )
            .into());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    };
    run_git(&["init"])?;
    run_git(&["config", "user.name", "Test"])?;
    run_git(&["config", "user.email", "test@example.com"])?;
    run_git(&["config", "commit.gpgsign", "false"])?;
    fs::write(sub.join("a.txt"), "v1\n")?;
    run_git(&["add", "a.txt"])?;
    run_git(&["commit", "-m", "chore: initial"])?;
    let sha1 = run_git(&["rev-parse", "HEAD"])?;

    repo.write(
        ".gitmodules",
        "[submodule \"orca\"]\n  path = orca\n  url = git@github.com:stablyai/orca.git\n",
    )?;
    repo.write(
        "dossiers/orca/README.md",
        "# Orca\n\n* **Category:** Track 2\n* **Access & License:** MIT\n* **Sharbh Verdict:** **Supersede**\n\n## Core Concepts & Technical Mechanisms\n\n* **Worktree isolation:** Isolates agents.\n",
    )?;

    let mut ledger = Ledger::new();
    scan_into_ledger(&repo.path, &mut ledger, true, "2026-12-20")?;
    let opts = PollOptions {
        offline: true,
        ..PollOptions::default()
    };
    // Record initial SHA.
    poll_into_ledger(&repo.path, &mut ledger, &opts, "2026-12-20")?;
    assert_eq!(
        ledger.sources[0].last_checked_ref.as_deref(),
        Some(sha1.as_str())
    );

    // Add feature and bugfix commits.
    fs::write(sub.join("a.txt"), "v2\n")?;
    run_git(&["add", "a.txt"])?;
    run_git(&["commit", "-m", "feat: add remote pane float"])?;
    fs::write(sub.join("a.txt"), "v3\n")?;
    run_git(&["add", "a.txt"])?;
    run_git(&["commit", "-m", "fix: resolve PTY crash on resize"])?;

    let report = poll_into_ledger(&repo.path, &mut ledger, &opts, "2026-12-20")?;
    assert_eq!(report.submodules_checked, 1);
    assert_eq!(report.new_features, 1);
    assert_eq!(report.new_pain_points, 1);
    assert!(ledger.items.iter().any(|i| {
        i.origin == ItemOrigin::SubmoduleCommit
            && i.status == ItemStatus::PendingApproval
            && i.title.contains("remote pane float")
    }));
    ledger.save_to_path(&repo.path.join(LEDGER_REL_PATH))?;
    Ok(())
}

#[test]
fn real_repo_dossier_coverage_smoke_test() -> TestResult {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .ok_or("could not resolve workspace root")?;
    let dossiers = collect_dossier_paths(&root.join("dossiers"))?;
    assert!(
        dossiers.len() >= 360,
        "expected >= 360 dossiers, got {}",
        dossiers.len()
    );

    let mut ledger = Ledger::new();
    let report = scan_into_ledger(root, &mut ledger, true, "2026-12-20")?;
    assert_eq!(report.sources_scanned, dossiers.len());
    assert_eq!(ledger.sources.len(), dossiers.len());
    assert!(
        report.zero_feature_dossiers.is_empty(),
        "zero-feature dossiers: {:?}",
        report.zero_feature_dossiers
    );
    Ok(())
}

#[test]
fn disqualified_dossier_features_enter_as_clean_room_pending_candidates() -> TestResult {
    let repo = TempRepo::new("disqualified-cleanroom")?;
    repo.write(
        "dossiers/copyleft-example/README.md",
        "# Copyleft Example\n\n* **Category:** Track 2\n* **Access & License:** AGPL-3.0\n* **Sharbh Verdict:** **Disqualified**\n\n## Core Concepts and Technical Mechanisms\n\n* **Hash-chained logs:** Records offline-verifiable context history for replay.\n",
    )?;
    let mut ledger = Ledger::new();
    let report = scan_into_ledger(&repo.path, &mut ledger, true, "2026-12-20")?;
    assert_eq!(report.new_features, 1);
    let feat = ledger
        .items
        .iter()
        .find(|i| i.source_slug == "copyleft-example" && i.kind == ItemKind::Feature)
        .ok_or("missing clean-room feature candidate")?;
    assert_eq!(feat.status, ItemStatus::PendingApproval);
    assert!(
        feat.decision_note
            .as_deref()
            .is_some_and(|n| n.contains("Clean-room concept candidate"))
    );
    Ok(())
}

#[test]
fn yaml_roundtrip_preserves_special_strings_and_nested_ledger() -> TestResult {
    use srx_track::json::JsonValue;
    use srx_track::yaml::{parse_yaml, to_yaml_pretty};

    let mut obj = JsonValue::empty_object();
    obj.set(
        "url",
        JsonValue::String("https://example.com/a:b".to_owned()),
    );
    obj.set(
        "colon_space",
        JsonValue::String("key: value # not comment".to_owned()),
    );
    obj.set(
        "quotes",
        JsonValue::String("say \"hi\" and 'bye'".to_owned()),
    );
    obj.set(
        "multiline",
        JsonValue::String("line1\nline2\tindented".to_owned()),
    );
    obj.set("bool_word", JsonValue::String("true".to_owned()));
    obj.set("num_word", JsonValue::String("0042".to_owned()));
    obj.set("empty_str", JsonValue::String(String::new()));
    obj.set("flag", JsonValue::Bool(false));
    obj.set("count", JsonValue::Int(42));
    obj.set("missing", JsonValue::Null);
    obj.set("empty_arr", JsonValue::Array(Vec::new()));
    obj.set("empty_obj", JsonValue::empty_object());

    let mut row = JsonValue::empty_object();
    row.set("id", JsonValue::String("FEAT-DEMO-001".to_owned()));
    row.set(
        "tags",
        JsonValue::Array(vec![
            JsonValue::String("a".to_owned()),
            JsonValue::String("b: c".to_owned()),
        ]),
    );
    obj.set("items", JsonValue::Array(vec![row]));

    let yaml = to_yaml_pretty(&obj);
    let parsed = parse_yaml(&yaml)?;
    assert_eq!(parsed, obj);

    let repo = TempRepo::new("yaml-ledger-rt")?;
    repo.write(
        "dossiers/demo-tool/README.md",
        "# Demo Tool\n\n* **Category:** Track 1\n* **Access & License:** MIT\n* **Sharbh Verdict:** **Supersede**\n\n## Core Concepts and Technical Mechanisms\n\n* **Quoted \"feature\":** Handles https://example.com/a:b cleanly.\n",
    )?;
    let mut ledger = Ledger::new();
    let _ = scan_into_ledger(&repo.path, &mut ledger, true, "2026-12-20")?;
    let ledger_path = repo.path.join(LEDGER_REL_PATH);
    ledger.save_to_path(&ledger_path)?;
    let reloaded = Ledger::load_from_path(&ledger_path)?;
    assert_eq!(reloaded.sources.len(), ledger.sources.len());
    assert_eq!(reloaded.items.len(), ledger.items.len());
    assert_eq!(reloaded.items[0].title, ledger.items[0].title);
    assert_eq!(reloaded.items[0].summary, ledger.items[0].summary);
    Ok(())
}

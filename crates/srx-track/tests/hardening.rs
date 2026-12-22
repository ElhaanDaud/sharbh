use srx_track::extract::{collect_dossier_paths, sanitize_cell};
use srx_track::json::JsonValue;
use srx_track::model::{
    ItemKind, ItemOrigin, ItemStatus, LEDGER_REL_PATH, Ledger, PollTier, SourceEntry, TrackedItem,
    UNIFIED_REL_PATH,
};
use srx_track::poll::{PollOptions, poll_into_ledger};
use srx_track::render::render_unified_markdown;
use srx_track::yaml::{parse_yaml, to_yaml_pretty};
use srx_track::{add_manual_item, render_repo, scan_repo, update_item_status};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct TempRepo {
    path: PathBuf,
}

impl TempRepo {
    fn new(name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let base =
            std::env::temp_dir().join(format!("srx-track-hardening-{name}-{}", std::process::id()));
        if base.exists() {
            fs::remove_dir_all(&base)?;
        }
        fs::create_dir_all(base.join("dossiers"))?;
        fs::create_dir_all(base.join("features"))?;
        fs::write(base.join("VERSION"), "0.0.1\n")?;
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
fn json_rejects_non_finite_dup_keys_depth_and_float_overflow() -> TestResult {
    assert!(JsonValue::parse("1e9999").is_err());
    assert!(JsonValue::parse(r#"{"a": 1, "a": 2}"#).is_err());

    let deep = format!("{}{}", "[".repeat(130), "]".repeat(130));
    assert!(JsonValue::parse(&deep).is_err());

    let obj = JsonValue::parse(r#"{"big_pos": 1e30, "big_neg": -1e30, "ok": 42.0}"#)?;
    assert_eq!(obj.get_i64("big_pos"), None);
    assert_eq!(obj.get_i64("big_neg"), None);
    assert_eq!(obj.get_u64("big_pos"), None);
    assert_eq!(obj.get_u64("big_neg"), None);
    assert_eq!(obj.get_i64("ok"), Some(42));
    assert_eq!(obj.get_u64("ok"), Some(42));
    Ok(())
}

#[test]
fn yaml_hardening_depth_dups_single_quotes_and_bidi() -> TestResult {
    // Deeply nested YAML fails gracefully without stack overflow.
    let mut deep = String::new();
    for i in 0..70 {
        deep.push_str(&"  ".repeat(i));
        deep.push_str("a:\n");
    }
    deep.push_str(&"  ".repeat(70));
    deep.push_str("leaf: 1\n");
    assert!(parse_yaml(&deep).is_err());

    // Duplicate mapping keys (top-level and inline sequence mapping).
    assert!(parse_yaml("a: 1\na: 2\n").is_err());
    assert!(parse_yaml("- a: 1\n  a: 2\n").is_err());

    // Single-quoted edge cases with comments and doubled apostrophes.
    let empty_sq = parse_yaml("k: '' # trailing comment\n")?;
    assert_eq!(empty_sq.get_str("k"), Some(""));
    let escaped_sq = parse_yaml("k: 'foo''' # comment\n")?;
    assert_eq!(escaped_sq.get_str("k"), Some("foo'"));

    // Malformed single-quoted scalars rejected.
    assert!(parse_yaml("k: '\n").is_err());
    assert!(parse_yaml("k: 'a' 'b'\n").is_err());

    // BiDi, NEL, LS, and PS round-trip safely through quoted YAML strings.
    let tricky = "a\u{202E}b\u{0085}c\u{2028}d\u{2029}e";
    let mut obj = JsonValue::empty_object();
    obj.set("text", JsonValue::String(tricky.to_owned()));
    let yaml = to_yaml_pretty(&obj);
    assert!(!yaml.contains('\u{202E}'));
    assert!(!yaml.contains('\u{0085}'));
    let reparsed = parse_yaml(&yaml)?;
    assert_eq!(reparsed.get_str("text"), Some(tricky));
    Ok(())
}

#[test]
fn ledger_schema_and_api_validation_guards() -> TestResult {
    let repo = TempRepo::new("ledger-guards")?;

    // Missing schema_version rejected.
    repo.write(LEDGER_REL_PATH, "sources: []\nitems: []\n")?;
    assert!(Ledger::load_from_path(&repo.path.join(LEDGER_REL_PATH)).is_err());

    // Truncating schema_version 0x1_0000_0001 rejected.
    repo.write(
        LEDGER_REL_PATH,
        "schema_version: 4294967297\nsources: []\nitems: []\n",
    )?;
    assert!(Ledger::load_from_path(&repo.path.join(LEDGER_REL_PATH)).is_err());

    // Non-array sources / items rejected.
    repo.write(
        LEDGER_REL_PATH,
        "schema_version: 1\nsources: bad\nitems: []\n",
    )?;
    assert!(Ledger::load_from_path(&repo.path.join(LEDGER_REL_PATH)).is_err());
    repo.write(
        LEDGER_REL_PATH,
        "schema_version: 1\nsources: []\nitems: bad\n",
    )?;
    assert!(Ledger::load_from_path(&repo.path.join(LEDGER_REL_PATH)).is_err());

    // Traversal slug, local_checkout, and invalid upstream_repo rejected.
    repo.write(
        LEDGER_REL_PATH,
        "schema_version: 1\nsources:\n  - slug: ../escape\nitems: []\n",
    )?;
    assert!(Ledger::load_from_path(&repo.path.join(LEDGER_REL_PATH)).is_err());
    repo.write(
        LEDGER_REL_PATH,
        "schema_version: 1\nsources:\n  - slug: ok\n    local_checkout: ../escape\nitems: []\n",
    )?;
    assert!(Ledger::load_from_path(&repo.path.join(LEDGER_REL_PATH)).is_err());
    repo.write(
        LEDGER_REL_PATH,
        "schema_version: 1\nsources:\n  - slug: ok\n    upstream_repo: https://evil/x/y\nitems: []\n",
    )?;
    assert!(Ledger::load_from_path(&repo.path.join(LEDGER_REL_PATH)).is_err());

    // Valid empty ledger for API checks.
    let mut ledger = Ledger::new();
    ledger.save_to_path(&repo.path.join(LEDGER_REL_PATH))?;

    // add_manual_item rejects traversal slug and empty sanitized title.
    assert!(
        add_manual_item(
            &repo.path,
            ItemKind::Feature,
            "../bad",
            "title",
            "summary",
            None,
            None,
            None
        )
        .is_err()
    );
    assert!(
        add_manual_item(
            &repo.path,
            ItemKind::Feature,
            "good-tool",
            "\u{202E}\u{0007}",
            "summary",
            None,
            None,
            None
        )
        .is_err()
    );

    let id = add_manual_item(
        &repo.path,
        ItemKind::Feature,
        "good-tool",
        "Safe feature",
        "Works safely",
        None,
        None,
        None,
    )?;

    // update_item_status is atomic: missing second ID must not mutate first ID.
    let err = update_item_status(
        &repo.path,
        &[id.clone(), "FEAT-MISSING-999".to_owned()],
        ItemStatus::Approved,
        None,
        None,
        None,
        Some("tester"),
    );
    assert!(err.is_err());
    let reloaded = Ledger::load_from_path(&repo.path.join(LEDGER_REL_PATH))?;
    let item = reloaded
        .items
        .iter()
        .find(|it| it.id == id)
        .ok_or("added item vanished")?;
    assert_eq!(item.status, ItemStatus::PendingApproval);
    Ok(())
}

#[test]
fn poll_rejects_malicious_ref_and_traversal_checkout() -> TestResult {
    let repo = TempRepo::new("poll-guards")?;
    let sub = repo.path.join("goodsub");
    fs::create_dir_all(&sub)?;
    let run_git = |args: &[&str]| -> Result<(), Box<dyn std::error::Error>> {
        let out = Command::new("git")
            .arg("-C")
            .arg(&sub)
            .args(args)
            .output()?;
        if !out.status.success() {
            return Err(format!("git failed: {}", String::from_utf8_lossy(&out.stderr)).into());
        }
        Ok(())
    };
    run_git(&["init"])?;
    run_git(&["config", "user.name", "Test"])?;
    run_git(&["config", "user.email", "test@example.com"])?;
    run_git(&["config", "commit.gpgsign", "false"])?;
    fs::write(sub.join("a.txt"), "v1\n")?;
    run_git(&["add", "a.txt"])?;
    run_git(&["commit", "-m", "feat: initial"])?;

    let mut ledger = Ledger::new();
    ledger.sources.push(SourceEntry {
        slug: "goodsub".to_owned(),
        name: "Good Sub".to_owned(),
        track: "Track 1".to_owned(),
        verdict: "Supersede".to_owned(),
        license: "MIT".to_owned(),
        dossier_path: "dossiers/goodsub/README.md".to_owned(),
        local_checkout: Some("goodsub".to_owned()),
        upstream_repo: None,
        poll_tier: PollTier::Tier1Submodule,
        last_checked_ref: Some("--output=/tmp/should-not-exist".to_owned()),
        last_release_tag: None,
        last_polled_at: None,
    });
    ledger.sources.push(SourceEntry {
        slug: "badsub".to_owned(),
        name: "Bad Sub".to_owned(),
        track: "Track 1".to_owned(),
        verdict: "Supersede".to_owned(),
        license: "MIT".to_owned(),
        dossier_path: "dossiers/badsub/README.md".to_owned(),
        local_checkout: Some("../escape".to_owned()),
        upstream_repo: None,
        poll_tier: PollTier::Tier1Submodule,
        last_checked_ref: None,
        last_release_tag: None,
        last_polled_at: None,
    });

    let opts = PollOptions {
        offline: true,
        dry_run: true,
        ..PollOptions::default()
    };
    let report = poll_into_ledger(&repo.path, &mut ledger, &opts, "2026-12-22")?;
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("invalid last_checked_ref"))
    );
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("unsafe local_checkout"))
    );
    Ok(())
}

#[test]
fn sanitize_cell_and_render_strip_bidi_and_controls() {
    let raw = "Hello\u{202E}World\u{0007}\nNext\tLine\u{0085}End";
    let cleaned = sanitize_cell(raw, 100);
    assert!(!cleaned.contains('\u{202E}'));
    assert!(!cleaned.contains('\u{0007}'));
    assert!(!cleaned.contains('\u{0085}'));
    assert_eq!(cleaned, "HelloWorld Next LineEnd");

    let mut ledger = Ledger::new();
    ledger.items.push(TrackedItem {
        id: "FEAT-DEMO-001`x".to_owned(),
        kind: ItemKind::Feature,
        source_slug: "demo".to_owned(),
        source_name: "Demo".to_owned(),
        verdict: "Super\u{202E}sede".to_owned(),
        domain: "Terminal and Multiplexer".to_owned(),
        title: "Bad\u{202E}Title\u{0007}".to_owned(),
        summary: "Bad\u{0085}Summary".to_owned(),
        origin: ItemOrigin::Manual,
        origin_ref: "manual".to_owned(),
        sharbh_owner: "srx-pty|evil".to_owned(),
        sharbh_spec: String::new(),
        status: ItemStatus::PendingApproval,
        priority: "high".to_owned(),
        first_seen: "2026-12-22".to_owned(),
        last_seen: "2026-12-22".to_owned(),
        approved_by: None,
        approved_at: None,
        decision_note: None,
        fingerprint: "0123456789abcdef".to_owned(),
    });
    let md = render_unified_markdown(&ledger, "0.0.1");
    assert!(!md.contains('\u{202E}'));
    assert!(!md.contains('\u{0007}'));
    assert!(!md.contains('\u{0085}'));
    assert!(md.contains("`FEAT-DEMO-001'x`"));
    assert!(md.contains("`srx-pty/evil`"));
}

#[cfg(unix)]
#[test]
fn symlink_rejections_and_atomic_write_leaves_no_tmp() -> TestResult {
    use std::os::unix::fs::symlink;

    let repo = TempRepo::new("symlinks")?;
    let secret = repo.path.join("outside-secret.txt");
    fs::write(&secret, "schema_version: 1\nsources: []\nitems: []\n")?;

    // Symlinked ledger rejected.
    let ledger_link = repo.path.join(LEDGER_REL_PATH);
    symlink(&secret, &ledger_link)?;
    assert!(Ledger::load_from_path(&ledger_link).is_err());
    let mut empty = Ledger::new();
    assert!(empty.save_to_path(&ledger_link).is_err());
    fs::remove_file(&ledger_link)?;

    // Symlinked dossier directory and symlinked README skipped.
    let real_dossier_dir = repo.path.join("real-dossier");
    fs::create_dir_all(&real_dossier_dir)?;
    fs::write(
        real_dossier_dir.join("README.md"),
        "# Real\n\n* **Sharbh Verdict:** **Supersede**\n",
    )?;
    symlink(&real_dossier_dir, repo.path.join("dossiers/linkdir"))?;
    let link_readme_dir = repo.path.join("dossiers/linkfile");
    fs::create_dir_all(&link_readme_dir)?;
    symlink(
        real_dossier_dir.join("README.md"),
        link_readme_dir.join("README.md"),
    )?;
    let paths = collect_dossier_paths(&repo.path.join("dossiers"))?;
    assert!(paths.is_empty());

    // Valid dossier + scan + atomic render leaves no .tmp files.
    repo.write(
        "dossiers/alpha/README.md",
        "# Alpha\n\n* **Category:** Track 1\n* **Access & License:** MIT\n* **Sharbh Verdict:** **Supersede**\n\n## Core Concepts\n\n* **Fast PTY:** Low latency.\n",
    )?;
    let _ = scan_repo(&repo.path)?;
    let _ = render_repo(&repo.path)?;
    let feat_entries: Vec<String> = fs::read_dir(repo.path.join("features"))?
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    assert!(!feat_entries.iter().any(|n| n.contains(".tmp.")));

    // Symlinked unified.md target rejected.
    let unified = repo.path.join(UNIFIED_REL_PATH);
    fs::remove_file(&unified)?;
    symlink(&secret, &unified)?;
    assert!(render_repo(&repo.path).is_err());

    // Symlinked local_checkout rejected by poll.
    let mut ledger = Ledger::new();
    ledger.sources.push(SourceEntry {
        slug: "linksub".to_owned(),
        name: "Link Sub".to_owned(),
        track: "Track 1".to_owned(),
        verdict: "Supersede".to_owned(),
        license: "MIT".to_owned(),
        dossier_path: "dossiers/linksub/README.md".to_owned(),
        local_checkout: Some("linksub".to_owned()),
        upstream_repo: None,
        poll_tier: PollTier::Tier1Submodule,
        last_checked_ref: None,
        last_release_tag: None,
        last_polled_at: None,
    });
    symlink(&real_dossier_dir, repo.path.join("linksub"))?;
    let opts = PollOptions {
        offline: true,
        dry_run: true,
        ..PollOptions::default()
    };
    let report = poll_into_ledger(&repo.path, &mut ledger, &opts, "2026-12-22")?;
    assert!(report.warnings.iter().any(|w| w.contains("symlinked")));
    Ok(())
}

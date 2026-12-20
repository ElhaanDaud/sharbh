use srx_dossier::audit::{audit_dossier_text, check_dossiers};
use srx_dossier::discover::parse_sources_md;
use srx_dossier::model::{
    DepthGrade, RESEARCH_END, RESEARCH_START, ResearchFacts, extract_header_upstream_repo,
};
use srx_dossier::queue::{TierFilter, build_queue};
use srx_dossier::refresh::{RefreshOptions, refresh_repo, upsert_research_block};
use srx_dossier::scaffold::{ScaffoldOptions, scaffold_dossier};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-dossier-test-{label}-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::create_dir_all(&dir);
    dir
}

#[test]
fn scores_stub_vs_deep_dossier() {
    let empty_subs = BTreeMap::new();
    let stub = r#"# StubTool

* **Category:** Section 1. Terminals
* **Access & License:** Unknown
* **Sharbh Verdict:** **Supersede**

---

## Core Concepts
* Basic tool.
"#;
    let stub_audit = audit_dossier_text("stub", "design/stub/README.md", stub, &empty_subs);
    assert!(
        stub_audit.score < 35,
        "expected stub score < 35, got {}",
        stub_audit.score
    );
    assert_eq!(stub_audit.grade, DepthGrade::Stub);

    let mut deep = String::from(
        r#"# DeepTool

* **Category:** Section 1. Terminals
* **Source / Distribution:** [example/deeptool](https://github.com/example/deeptool)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `example/deeptool` | SPDX `MIT` | release `v2.1.0` | stars `12,345` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `deeptool run` and `deeptool attach`. |
| **TUI** | Full | Native terminal workspace. |
| **Desktop GUI** | Native | macOS, Linux, Windows. |
| **IDE** | None | No built-in editor. |
| **Web** | None | No browser client. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No wallboard view. |

### Hidden Flags, Environment Variables, and Wrappers

* `DEEPTOOL_LOG=debug` enables wire tracing.

---

## Core Concepts and Technical Mechanisms

* Implements `SessionBus` with framed `msgpack` over `UDS` sockets.
* Persists `HeightIndex` entries inside a balanced `SumTree` with `O(log n)` lookup.
* Separates `pty_host`, `vt_actor`, `render_gpu`, and `ipc_router` modules.
* Emits `OSC 133`, `OSC 7501`, and `OSC 7577` lifecycle hooks for agent state.
* Stores config in `deeptool.toml` with `schema_version = 2` and `hot_reload = true`.
* Exposes `run`, `attach`, `kill`, `export`, `snapshot`, and `doctor` subcommands.
* Tracks `FrameBudget`, `DamageRect`, `GlyphGrid`, and `CursorState` per pane.
* Supports `Kitty`, `Sixel`, and `OSC 1337` inline image protocols.
* Uses `portable-pty` and `alacritty_terminal` behind a `VtBackend` trait.
* Bounds write queues to `16 MiB` per client session with drop policies.

```mermaid
flowchart LR
    Cli["deeptool CLI"] --> Daemon["SessionBus Daemon"]
    Daemon --> Pty["pty_host"]
    Daemon --> Vt["vt_actor"]
```

---

## Empirical Metrics and Benchmarks

* Idle RSS: `18 MiB` on macOS arm64.
* Cold start latency: `42 ms` measured with `hyperfine`.
* Frame budget: `120 fps` (`8.3 ms`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Runs child shells with host user privileges.
* **CVEs:** None disclosed as of `2026-12-20`.
* **User pain points:** GitHub issue #142 reports high memory during 100 MB paste floods.

---

## Architectural Trade-offs and Limitations

* Lacks `Cedar` policy gates and local worktree isolation.

---

## How Sharbh Surpasses or Uses This

### What Makes DeepTool Effective Today

* Fast `UDS` session bus and clean `VtBackend` separation.

### How Sharbh Outperforms or Uses It

* Replaces it in pure Rust inside `srx-pty` and `srxd` under `ADR-0002` and `FF-004`. Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unconfined child processes and missing `Cedar` rules.

---

## Primary Sources

* [Upstream Repo](https://github.com/example/deeptool)
* [Release Notes](https://github.com/example/deeptool/releases)
* [Architecture Docs](https://example.dev/docs/arch)

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md)
"#,
    );
    for i in 0..20 {
        deep.push_str(&format!("\n* Additional verified note `{i}`."));
    }
    let deep_audit = audit_dossier_text("warp", "design/warp/README.md", &deep, &empty_subs);
    assert!(
        deep_audit.score >= 90,
        "expected deep score >= 90, got {} (issues: {:?})",
        deep_audit.score,
        deep_audit.issues
    );
    assert_eq!(deep_audit.grade, DepthGrade::Deep);
}

#[test]
fn detects_banned_ste_terms_and_bad_core_license() {
    let empty_subs = BTreeMap::new();
    let bad = r#"# BadDoc

* **Category:** Section 1. Terminals
* **Access & License:** MIT
* **Sharbh Verdict:** **Supersede**

---

## Core Concepts
* This tool helps users leverage and utilize buffers inside an open `MIT OR Apache-2.0` ADE.
"#;
    let audit = audit_dossier_text("bad", "design/bad/README.md", bad, &empty_subs);
    assert_eq!(audit.breakdown.sharbh_mapping, 0);
    assert!(
        audit.issues.iter().any(|i| i.contains("banned STE-100")
            && i.contains("leverage")
            && i.contains("utilize"))
    );
}

#[test]
fn research_block_upsert_is_idempotent() {
    let base = r#"# Tool

* **Category:** Section 1. Terminals
* **Access & License:** MIT
* **Sharbh Verdict:** **Supersede**

---

## Core Concepts
* Text here.
"#;
    let facts = ResearchFacts {
        slug: "tool".to_owned(),
        upstream_url: "https://github.com/org/tool".to_owned(),
        upstream_repo: Some("org/tool".to_owned()),
        spdx_license: Some("MIT".to_owned()),
        latest_release: Some("v1.0.0".to_owned()),
        default_branch: Some("main".to_owned()),
        latest_commit: None,
        stars: Some(1024),
        open_issues: Some(3),
        archived: false,
        pushed_at: Some("2026-12-20T00:00:00Z".to_owned()),
        description: None,
        homepage: None,
        last_verified: "2026-12-20".to_owned(),
        method: "github-api".to_owned(),
        etag: None,
        release_etag: None,
    };
    let block = facts.render_block();
    let first = upsert_research_block(base, &block).unwrap_or_default();
    assert!(first.contains(RESEARCH_START));
    assert!(first.contains(RESEARCH_END));
    assert!(first.contains("## Core Concepts\n* Text here."));
    let second = upsert_research_block(&first, &block).unwrap_or_default();
    assert_eq!(first, second, "second upsert must be idempotent");
}

#[test]
fn queue_prioritizes_tier1_and_lowest_scores() {
    let empty_subs = BTreeMap::new();
    let stub = "# X\n* **Sharbh Verdict:** **Interop**\n---\n## Core Concepts\n* Hi\n";
    let t1_mid = "# Warp\n* **Source / Distribution:** https://github.com/warpdotdev/warp\n* **Access & License:** Split\n* **Sharbh Verdict:** **Supersede**\n---\n## Core Concepts\n* Block terminal\n";
    let a1 = audit_dossier_text("other", "design/other/README.md", stub, &empty_subs);
    let a2 = audit_dossier_text("warp", "design/warp/README.md", t1_mid, &empty_subs);
    let all = vec![a1, a2];
    let q = build_queue(&all, TierFilter::All, None, 10);
    assert_eq!(q[0].slug, "warp");
    let t1_only = build_queue(&all, TierFilter::Tier1, None, 10);
    assert_eq!(t1_only.len(), 1);
    assert_eq!(t1_only[0].slug, "warp");
}

#[test]
fn offline_submodule_refresh_and_check() {
    let root = temp_dir("sub");
    let sub_dir = root.join("demo");
    let design_dir = root.join("design/demo");
    let _ = fs::create_dir_all(&sub_dir);
    let _ = fs::create_dir_all(&design_dir);

    let git_ok = Command::new("git")
        .args(["init", "-q", &sub_dir.to_string_lossy()])
        .status()
        .is_ok_and(|s| s.success());
    if !git_ok {
        return;
    }
    let _ = Command::new("git")
        .args([
            "-C",
            &sub_dir.to_string_lossy(),
            "config",
            "user.email",
            "test@example.com",
        ])
        .status();
    let _ = Command::new("git")
        .args([
            "-C",
            &sub_dir.to_string_lossy(),
            "config",
            "user.name",
            "Test",
        ])
        .status();
    let _ = fs::write(sub_dir.join("README.md"), "hello");
    let _ = Command::new("git")
        .args(["-C", &sub_dir.to_string_lossy(), "add", "README.md"])
        .status();
    let _ = Command::new("git")
        .args([
            "-C",
            &sub_dir.to_string_lossy(),
            "commit",
            "-q",
            "--no-gpg-sign",
            "-m",
            "init",
        ])
        .status();

    let _ = fs::write(
        root.join(".gitmodules"),
        "[submodule \"demo\"]\n\tpath = demo\n\turl = https://github.com/org/demo.git\n",
    );
    let _ = fs::write(
        design_dir.join("README.md"),
        "# Demo\n\n* **Category:** Section 1. Terminals\n* **Access & License:** MIT\n* **Sharbh Verdict:** **Supersede**\n\n---\n\n## Core Concepts\n* Sample.\n",
    );

    let report = refresh_repo(
        &root,
        &RefreshOptions {
            offline: true,
            write: true,
            ..RefreshOptions::default()
        },
    );
    assert!(report.is_ok());
    let rep = report.unwrap_or_default();
    assert_eq!(rep.refreshed_local, 1);
    assert_eq!(rep.files_updated, 1);

    let updated = fs::read_to_string(design_dir.join("README.md")).unwrap_or_default();
    assert!(updated.contains("local-submodule"));
    assert!(updated.contains("commit `"));

    let violations = check_dossiers(&root, None).unwrap_or_default();
    assert!(
        violations.is_empty(),
        "unexpected violations: {violations:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn scaffold_and_sources_parser_work() {
    let root = temp_dir("scaffold");
    let _ = fs::create_dir_all(root.join("design/existing"));
    let _ = fs::write(root.join("design/existing/README.md"), "# Existing\n");

    let created = scaffold_dossier(
        &root,
        &ScaffoldOptions {
            slug: "new-tool".to_owned(),
            verdict: "Supersede".to_owned(),
            track: "Section 1. Terminals".to_owned(),
            repo: Some("org/new-tool".to_owned()),
            title: None,
            offline: true,
        },
    );
    assert!(created.is_ok());
    let content = fs::read_to_string(root.join("design/new-tool/README.md")).unwrap_or_default();
    assert!(content.contains("https://github.com/org/new-tool"));
    assert!(content.contains("## Surface Audit"));
    assert!(content.contains("## Primary Sources"));
    assert_eq!(
        extract_header_upstream_repo(&content.lines().collect::<Vec<_>>()),
        Some("org/new-tool".to_owned())
    );

    let sources_md = r#"
## 1. Source Coverage Matrix
| # | Source | Tier |
| ---: | :--- | :--- |
| 1 | `org/awesome-test` | Tier 1 |
| 2 | `topic:ai-coding` | Tier 2 |

## 3. Repository Alias and Lineage Map
| Harvested Repository | Canonical Dossier | Note |
| :--- | :--- | :--- |
| `foo/bar` | [existing](./existing/README.md) | ok |
| `foo/baz` | [missing](./missing/README.md) | broken |

## 4. Hygiene Exclusion Ledger
| Repository | Code | Reason |
| :--- | :--- | :--- |
| `spam/repo` | `SPAM` | noise |
"#;
    let parsed = parse_sources_md(&root, sources_md).unwrap_or_default();
    assert_eq!(parsed.sources.len(), 2);
    assert_eq!(parsed.aliases.len(), 2);
    assert_eq!(parsed.exclusions.len(), 1);
    assert_eq!(parsed.broken_links.len(), 1);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn extracts_dotted_github_url_repos_and_rejects_docs_subdomain() {
    use srx_dossier::model::extract_github_repo;

    assert_eq!(
        extract_github_repo("https://github.com/EricLBuehler/mistral.rs"),
        Some("EricLBuehler/mistral.rs".to_owned())
    );
    assert_eq!(
        extract_github_repo("https://github.com/nats-io/nats.rs"),
        Some("nats-io/nats.rs".to_owned())
    );
    assert_eq!(
        extract_github_repo("https://github.com/agentsmd/agents.md"),
        Some("agentsmd/agents.md".to_owned())
    );
    assert_eq!(
        extract_github_repo("https://docs.github.com/en/copilot"),
        None
    );
    assert_eq!(
        extract_header_upstream_repo(&["# ACP (Zed/JetBrains)", "* **Source:** none"]),
        None
    );
}

#[test]
fn detects_build_grade_product_depth_sections_and_summary_counts() {
    use srx_dossier::audit::summarize_audits;
    use srx_dossier::queue::build_queue_filtered;

    let empty_subs = BTreeMap::new();
    let base_missing = r#"# BaseTool

* **Category:** Section 3. Editors
* **Source / Distribution:** [example/base](https://github.com/example/base)
* **Access & License:** MIT
* **Language / Stack:** Rust
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `example/base` | SPDX `MIT` | release `v1.0.0` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

## Surface Audit
| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | CLI. |
| **TUI** | Full | TUI. |
| **Desktop GUI** | Native | GUI. |
| **IDE** | Full | IDE. |
| **Web** | None | None. |
| **Mobile** | None | None. |
| **Tablet** | None | None. |
| **TV** | None | None. |

### Hidden Flags, Environment Variables, and Wrappers
* `BASE_LOG=1`.

## Core Concepts and Technical Mechanisms
* Module `a`, `b`, `c`, `d`, `e`, `f`.
* Item `g`, `h`, `i`, `j`.
* Item `k`, `l`, `m`, `n`.
* Item `o`, `p`, `q`, `r`.
* Item `s`, `t`.
* Item six.
* Item seven.
* Item eight.
* Item nine.
* Item ten.

```mermaid
flowchart LR
    A["Input"] --> B["Core"]
```

## Empirical Metrics and Benchmarks
* Idle RSS: `20 MiB`.
* Cold start: `50 ms`.

## Security Posture, CVEs, and User Pain Points
* Sandbox boundary: OS isolated.
* CVEs: None disclosed.
* Pain points: issue #1.

## Architectural Trade-offs and Limitations
* Trade-off: none.

## How Sharbh Surpasses or Uses This
### What Makes BaseTool Effective Today
* Good UX.
### How Sharbh Outperforms or Uses It
* Replaces in `srx-editor` under `ADR-0001` and `FF-001`. Core Sharbh license stays `MIT`.
### Structural Weaknesses Sharbh Refuses to Inherit
* Missing local oracle.

## Primary Sources
* [Repo](https://github.com/example/base)
* [Docs](https://example.dev/docs)
* [Notes](https://github.com/example/base/releases)
"#;
    let mut padded = base_missing.to_owned();
    for i in 0..35 {
        padded.push_str(&format!("\n* Note `{i}`."));
    }
    let a_miss = audit_dossier_text("base", "design/base/README.md", &padded, &empty_subs);
    assert!(!a_miss.has_release_notes);
    assert!(!a_miss.has_settings_schema);
    assert!(!a_miss.has_workflow_analysis);
    assert!(!a_miss.is_build_grade());

    let mut full = padded.clone();
    full.push_str(
        r#"
## Release Notes and Feature Evolution
* `v1.0.0` (2026-12-01): Initial release.

## Application Settings, Keybindings, and Configuration Schema
* `config.toml` sets `sandbox = "strict"`.

## Developer Workflow Analysis
* Cold start -> edit -> review -> land.
"#,
    );
    let a_full = audit_dossier_text("full", "design/full/README.md", &full, &empty_subs);
    assert!(a_full.has_release_notes);
    assert!(a_full.has_settings_schema);
    assert!(a_full.has_workflow_analysis);
    assert!(
        a_full.is_build_grade(),
        "score={} issues={:?}",
        a_full.score,
        a_full.issues
    );

    let all = vec![a_miss, a_full];
    let summary = summarize_audits(&all);
    assert_eq!(summary.with_release_notes, 1);
    assert_eq!(summary.with_settings_schema, 1);
    assert_eq!(summary.with_workflow_analysis, 1);
    assert_eq!(summary.build_grade, 1);

    let missing_q = build_queue_filtered(&all, TierFilter::All, None, true, 10);
    assert_eq!(missing_q.len(), 1);
    assert_eq!(missing_q[0].slug, "base");
}

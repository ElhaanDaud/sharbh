use srx_dossier::audit::{
    CheckOptions, audit_dossier_text, check_dossiers, check_dossiers_with_check_options,
};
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
    let stub_audit = audit_dossier_text("stub", "dossiers/stub/README.md", stub, &empty_subs);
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
    let baseline_only = audit_dossier_text("warp", "dossiers/warp/README.md", &deep, &empty_subs);
    assert!(
        baseline_only.score <= 80,
        "expected baseline without frameworks <= 80, got {}",
        baseline_only.score
    );
    assert_eq!(baseline_only.breakdown.strategic_frameworks, 0);
    assert!(!baseline_only.is_strategic_grade());

    deep.push_str(
        r#"

## Release Notes and Feature Evolution
* `v2.1.0` (2026-12-01): Added `SessionBus` snapshot recovery.

## Application Settings, Keybindings, and Configuration Schema
* `deeptool.toml` sets `hot_reload = true`.

## Developer Workflow Analysis
* Launch -> edit -> attach -> snapshot.

## SWOT Analysis

| Quadrant | Assessment |
| :--- | :--- |
| **Strengths** | Fast `UDS` bus and clean `VtBackend` split. |
| **Weaknesses** | Host-privileged child shells. |
| **Opportunities** | Replace with `srx-pty` and `Cedar` gates. |
| **Threats** | High paste memory spikes (`#142`). |

## Competitive Positioning and TCO

| Dimension | DeepTool | Rival | Sharbh |
| :--- | :--- | :--- | :--- |
| **Pricing / Cost** | Free OSS | Commercial | `MIT` core |
| **Idle RSS** | `18 MiB` | `120 MiB` | `<15 MB` |
| **Offline** | Full | Partial | `AirgapLocal` |

## Jobs-to-be-Done, Personas, and Switching Costs

* **Persona (CLI Engineer):** Primary job is fast session detach and resume.
* **Switching cost:** Keybinding muscle memory creates migration friction.
* **Lock-in risk:** Low due to open `deeptool.toml` schema.

## STRIDE Threat Model

| Category | Vector | Control | Residual |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local client | Peer creds | Shared UID |
| **Tampering** | Config overwrite | Read-only mode | Host root |
| **Repudiation** | Untracked exec | Audit log | Manual gaps |
| **Information Disclosure** | Env leak | Proxy scrub | Custom format |
| **Denial of Service** | 100 MB paste flood | `16 MiB` queue cap | CPU spike |
| **Elevation of Privilege** | Unconfined shell | None | High |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- |
| **Daemon crash** | High | Low | Health check | Handover restart |
| **Queue overflow** | Medium | Medium | Drop counter | Re-sync viewport |

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal engineers and platform teams adopting fast session multiplexing. |
| **Positioning & Messaging** | Low-latency native multiplexer replacing heavyweight terminal stacks. |
| **Distribution & Acquisition Channels** | GitHub releases, Homebrew, and Cargo crates for self-serve adoption. |
| **Pricing, Packaging & Monetization** | Free MIT open-source package; commercial enterprise tier is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG developer onboarding with zero-config local launch. |
| **Ecosystem, Partnerships & Moats** | Plugin ecosystem, shell hooks, and terminal keymap habits. |
| **Retention, Expansion & Risks** | Paste spike pain points create churn risk toward `srx-pty`. |
"#,
    );
    let deep_audit = audit_dossier_text("warp", "dossiers/warp/README.md", &deep, &empty_subs);
    assert!(
        deep_audit.score >= 95,
        "expected deep strategic score >= 95, got {} (issues: {:?})",
        deep_audit.score,
        deep_audit.issues
    );
    assert_eq!(deep_audit.breakdown.strategic_frameworks, 20);
    assert_eq!(deep_audit.framework_count(), 6);
    assert!(deep_audit.has_gtm_strategy);
    assert!(deep_audit.is_strategic_grade());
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
    let audit = audit_dossier_text("bad", "dossiers/bad/README.md", bad, &empty_subs);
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
    let a1 = audit_dossier_text("other", "dossiers/other/README.md", stub, &empty_subs);
    let a2 = audit_dossier_text("warp", "dossiers/warp/README.md", t1_mid, &empty_subs);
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
    let design_dir = root.join("dossiers/demo");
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
    let _ = fs::create_dir_all(root.join("dossiers/existing"));
    let _ = fs::write(root.join("dossiers/existing/README.md"), "# Existing\n");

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
    let content = fs::read_to_string(root.join("dossiers/new-tool/README.md")).unwrap_or_default();
    assert!(content.contains("https://github.com/org/new-tool"));
    assert!(content.contains("## Surface Audit"));
    assert!(content.contains("## Primary Sources"));
    assert!(content.contains("## SWOT Analysis"));
    assert!(content.contains("## Competitive Positioning and TCO"));
    assert!(content.contains("## Jobs-to-be-Done, Personas, and Switching Costs"));
    assert!(content.contains("## STRIDE Threat Model"));
    assert!(content.contains("## Failure-Mode and Effects Analysis (FMEA)"));
    assert!(content.contains("## Go-to-Market (GTM) Strategy"));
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
    use srx_dossier::queue::build_queue_with_filters;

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
* Module `mod_a`, `mod_b`, `mod_c`, `mod_d`, `mod_e`, `mod_f`.
* Item `tok_g`, `tok_h`, `tok_i`, `tok_j`.
* Item `tok_k`, `tok_l`, `tok_m`, `tok_n`.
* Item `tok_o`, `tok_p`, `tok_q`, `tok_r`.
* Item `tok_s`, `tok_t`.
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
    let a_miss = audit_dossier_text("base", "dossiers/base/README.md", &padded, &empty_subs);
    assert!(!a_miss.has_release_notes);
    assert!(!a_miss.has_settings_schema);
    assert!(!a_miss.has_workflow_analysis);
    assert!(!a_miss.is_build_grade());
    assert!(!a_miss.is_strategic_grade());
    assert!(a_miss.score <= 80);

    let mut product_only = padded.clone();
    product_only.push_str(
        r#"
## Release Notes and Feature Evolution
* `v1.0.0` (2026-12-01): Initial release.

## Application Settings, Keybindings, and Configuration Schema
* `config.toml` sets `sandbox = "strict"`.

## Developer Workflow Analysis
* Cold start -> edit -> review -> land.
"#,
    );
    let a_prod = audit_dossier_text(
        "prod",
        "dossiers/prod/README.md",
        &product_only,
        &empty_subs,
    );
    assert!(a_prod.has_release_notes);
    assert!(a_prod.has_settings_schema);
    assert!(a_prod.has_workflow_analysis);
    assert_eq!(a_prod.framework_count(), 0);
    assert!(a_prod.score <= 80);
    assert!(!a_prod.is_build_grade());

    let mut full = product_only;
    full.push_str(
        r#"
## SWOT Analysis
| Quadrant | Notes |
| :--- | :--- |
| **Strengths** | Fast Rust core. |
| **Weaknesses** | Small ecosystem. |
| **Opportunities** | Air-gapped teams. |
| **Threats** | Incumbent lock-in. |

## Competitive Positioning and TCO
| Dimension | BaseTool | Rival | Sharbh |
| :--- | :--- | :--- | :--- |
| **Cost / Pricing** | Free | Paid | `MIT` |
| **Idle RAM / Footprint** | `20 MiB` | `300 MiB` | `<50 MB` |

## Jobs-to-be-Done, Personas, and Switching Costs
* **Persona (Engineer):** Fast local edits without cloud uploads.
* **Lock-in:** Zero proprietary format lock-in.
* **Switching friction:** Minimal config migration.

## STRIDE Threat Model
| Category | Vector | Control | Residual |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Fake peer | Token auth | Root |
| **Tampering** | Config edit | RO mount | Root |
| **Repudiation** | Silent action | Audit log | Gap |
| **Information Disclosure** | Secret leak | Proxy scrub | Custom |
| **Denial of Service** | Memory bomb | Limits | OOM |
| **Elevation of Privilege** | Escape | Sandbox | Kernel |

## Failure-Mode and Effects Analysis (FMEA)
| Failure Mode | Severity | Likelihood | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- |
| **Crash** | High | Low | Health check | Restart |
| **Drift** | Medium | Low | Hash verify | Restore |

## Go-to-Market (GTM) Strategy
| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo Rust developers and enterprise engineering teams. |
| **Positioning & Messaging** | Fast local-first editor with zero cloud lock-in. |
| **Distribution & Acquisition Channels** | GitHub releases and Cargo packages for self-serve adoption. |
| **Pricing, Packaging & Monetization** | Free OSS core; enterprise pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG developer adoption with quick onboarding. |
| **Ecosystem, Partnerships & Moats** | Open extensions and `srx-*` displacement wedge. |
| **Retention, Expansion & Risks** | Migration friction and ecosystem depth drive retention. |
"#,
    );
    let a_full = audit_dossier_text("full", "dossiers/full/README.md", &full, &empty_subs);
    assert_eq!(a_full.score, 100, "issues={:?}", a_full.issues);
    assert!(a_full.is_build_grade());
    assert!(a_full.is_strategic_grade());
    assert_eq!(a_full.framework_count(), 6);

    let all = vec![a_miss, a_prod, a_full];
    let summary = summarize_audits(&all);
    assert_eq!(summary.with_release_notes, 2);
    assert_eq!(summary.with_settings_schema, 2);
    assert_eq!(summary.with_workflow_analysis, 2);
    assert_eq!(summary.build_grade, 1);
    assert_eq!(summary.with_swot, 1);
    assert_eq!(summary.with_stride, 1);
    assert_eq!(summary.with_competitive_tco, 1);
    assert_eq!(summary.with_jtbd_switching, 1);
    assert_eq!(summary.with_fmea, 1);
    assert_eq!(summary.with_gtm_strategy, 1);
    assert_eq!(summary.strategic_grade, 1);

    let missing_prod_q = build_queue_with_filters(&all, TierFilter::All, None, true, false, 10);
    assert_eq!(missing_prod_q.len(), 1);
    assert_eq!(missing_prod_q[0].slug, "base");

    let missing_fw_q = build_queue_with_filters(&all, TierFilter::All, None, false, true, 10);
    assert_eq!(missing_fw_q.len(), 2);
}

#[test]
fn rejects_empty_framework_headings_without_substance() {
    let empty_subs = BTreeMap::new();
    let fake = r#"# FakeFrameworks

* **Category:** Section 1. Terminals
* **Access & License:** MIT
* **Sharbh Verdict:** **Supersede**

## SWOT Analysis
* Placeholder note.

## STRIDE Threat Model
| Category | Vector |
| :--- | :--- |
| Spoofing | TODO |

## Competitive Positioning and TCO
* Just a bullet, no table.

## Jobs-to-be-Done, Personas, and Switching Costs
* Short note.

## Failure-Mode and Effects Analysis (FMEA)
* No table here.

## Go-to-Market (GTM) Strategy
* Placeholder GTM note without table.
"#;
    let audit = audit_dossier_text("fake", "dossiers/fake/README.md", fake, &empty_subs);
    assert!(!audit.has_swot);
    assert!(!audit.has_stride);
    assert!(!audit.has_competitive_tco);
    assert!(!audit.has_jtbd_switching);
    assert!(!audit.has_fmea);
    assert!(!audit.has_gtm_strategy);
    assert_eq!(audit.breakdown.strategic_frameworks, 0);
    assert_eq!(audit.framework_count(), 0);
}

#[test]
fn strict_check_enforces_build_and_strategic_grade_on_all_dossiers() {
    let dir = temp_dir("strict-check");
    let weak_dir = dir.join("dossiers/non-tier1-weak");
    fs::create_dir_all(&weak_dir).ok();
    let weak = r#"# WeakTool

* **Category:** Section 12. CI/CD
* **Access & License:** MIT
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `example/weak` | SPDX `MIT` | release `v1.0.0` | stars `10` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

## Core Concepts
* Basic tool without product depth or strategic frameworks.
"#;
    fs::write(weak_dir.join("README.md"), weak).ok();

    let default_v = check_dossiers(&dir, None).unwrap_or_else(|e| panic!("{e}"));
    assert!(default_v.is_empty(), "unexpected default: {default_v:?}");

    let strict_v = check_dossiers_with_check_options(&dir, CheckOptions::strict())
        .unwrap_or_else(|e| panic!("{e}"));
    let codes: Vec<&str> = strict_v.iter().map(|v| v.code).collect();
    assert!(codes.contains(&"DOSSIER_DEPTH"), "codes={codes:?}");
    assert!(codes.contains(&"DOSSIER_BUILD_GRADE"), "codes={codes:?}");
    assert!(
        codes.contains(&"DOSSIER_STRATEGIC_GRADE"),
        "codes={codes:?}"
    );

    let full_dir = dir.join("dossiers/non-tier1-full");
    fs::create_dir_all(&full_dir).ok();
    let mut full = String::from(
        r#"# FullTool

* **Category:** Section 12. CI/CD
* **Source / Distribution:** [example/fulltool](https://github.com/example/fulltool)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `example/fulltool` | SPDX `MIT` | release `v2.0.0` | stars `500` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `fulltool run`. |
| **TUI** | None | CLI output. |
| **Desktop GUI** | None | None. |
| **IDE** | None | None. |
| **Web** | None | None. |
| **Mobile** | None | None. |
| **Tablet** | None | None. |
| **TV** | None | None. |

### Hidden Flags, Environment Variables, and Wrappers
* `FULLTOOL_LOG=debug` enables traces.

## Core Concepts and Technical Mechanisms
* Runs `runner`, `planner`, `verifier`, `store`, `cache`, `broker`, `router`, `logger`, `watcher`, and `cli`.
* Reads `fulltool.toml` with `mode = "strict"`, `timeout = 30`, `cache = true`, `sandbox = "ro"`, `threads = 4`, `json = true`, `offline = true`, `sig = "ed25519"`.
* Emits `json`, `sarif`, and `otlp` artifacts.
* Supports `run`, `check`, `verify`, `plan`, `status`, and `doctor` subcommands.
* Isolates external workers behind `Cedar` rules.
* Verifies SHA-256 digests before caching results.
* Tracks exit codes and stderr tails per step.
* Uses deterministic seeds for repeated runs.
* Keeps zero secrets inside child worker env vars.
* Writes structured audit receipts to disk.

```mermaid
flowchart LR
    Cli["fulltool CLI"] --> Gate["Cedar Gate"]
    Gate --> Worker["Isolated Worker"]
```

## Release Notes and Feature Evolution
* `v2.0.0` (2026-12-01): Added strict read-only mode.

## Application Settings, Keybindings, and Configuration Schema
* `fulltool.toml` configures sandbox and timeout defaults.

## Developer Workflow Analysis
* Configure -> run -> inspect -> archive.

## Empirical Metrics and Benchmarks
* Cold start: `18 ms`.
* Idle RSS: `12 MiB`.

## Security Posture, CVEs, and User Pain Points
* CVEs: None disclosed as of `2026-12-20`.
* Pain points: External install requirement (#12).

## Architectural Trade-offs and Limitations
* Out-of-process CLI only.

## SWOT Analysis
* **Strengths:** Fast Rust core.
* **Weaknesses:** Narrow scope.
* **Opportunities:** CI integration.
* **Threats:** Upstream drift.

## Competitive Positioning and TCO
| Dimension | FullTool | Rival | Sharbh |
| :--- | :--- | :--- | :--- |
| **Cost / Pricing** | Free | Paid | `MIT` |
| **RAM / Footprint** | `12 MiB` | `150 MiB` | `<50 MB` |

## Jobs-to-be-Done, Personas, and Switching Costs
* **Persona (Engineer):** Fast deterministic CLI checks.
* **Switching friction:** Low via open config.
* **Lock-in risk:** Minimal.

## STRIDE Threat Model
| Category | Vector | Control | Residual |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Fake peer | Auth | Low |
| **Tampering** | Config edit | Hash check | Low |
| **Repudiation** | Silent run | Receipts | Low |
| **Information Disclosure** | Env leak | Proxy | Low |
| **Denial of Service** | Flood | Timeout | Low |
| **Elevation of Privilege** | Escape | Sandbox | Low |

## Failure-Mode and Effects Analysis (FMEA)
| Failure Mode | Severity | Likelihood | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- |
| **Crash** | High | Low | Exit code | Retry |
| **Drift** | Medium | Low | Hash | Sync |

## Go-to-Market (GTM) Strategy
| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CI platform engineers running strict deterministic checks. |
| **Positioning & Messaging** | Minimal Rust verifier for automated repo gating. |
| **Distribution & Acquisition Channels** | GitHub releases and Cargo registry for self-serve setup. |
| **Pricing, Packaging & Monetization** | Free MIT package; commercial plans are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption through CI config onboarding. |
| **Ecosystem, Partnerships & Moats** | Optional `Interop` bridge paired with `srx-verify` wedge. |
| **Retention, Expansion & Risks** | Low lock-in and external install friction shape retention. |

## How Sharbh Surpasses or Uses This
### What Makes FullTool Effective Today
* Small pure-Rust CLI.
### How Sharbh Outperforms or Uses It
* Invokes it via `srx-verify` under `ADR-0007` and `FF-004`. Core Sharbh license stays `MIT`.
### Structural Weaknesses Sharbh Refuses to Inherit
* No ambient credentials inside worker shells.

## Primary Sources
* [Repo](https://github.com/example/fulltool)
* [Docs](https://example.dev/docs)
* [Releases](https://github.com/example/fulltool/releases)
"#,
    );
    for i in 0..12 {
        full.push_str(&format!("\n* Extra verified note `{i}`."));
    }
    let _ = fs::remove_dir_all(&weak_dir);
    fs::write(full_dir.join("README.md"), full).ok();

    assert_eq!(CheckOptions::strict().min_all_score, Some(95));
    let strict_ok = check_dossiers_with_check_options(&dir, CheckOptions::strict())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(strict_ok.is_empty(), "unexpected strict: {strict_ok:?}");

    // Confirm a build-grade, 6-framework dossier scoring 90-94 fails the 95 floor.
    let thin_core = full_dir.join("README.md");
    let full_text = fs::read_to_string(&thin_core).unwrap_or_default();
    let thinned = full_text.replace(
        "## Core Concepts and Technical Mechanisms\n\
* Runs `runner`, `planner`, `verifier`, `store`, `cache`, `broker`, `router`, `logger`, `watcher`, and `cli`.\n\
* Reads `fulltool.toml` with `mode = \"strict\"`, `timeout = 30`, `cache = true`, `sandbox = \"ro\"`, `threads = 4`, `json = true`, `offline = true`, `sig = \"ed25519\"`.\n\
* Emits `json`, `sarif`, and `otlp` artifacts.\n\
* Supports `run`, `check`, `verify`, `plan`, `status`, and `doctor` subcommands.\n\
* Isolates external workers behind `Cedar` rules.\n\
* Verifies SHA-256 digests before caching results.\n\
* Tracks exit codes and stderr tails per step.\n\
* Uses deterministic seeds for repeated runs.\n\
* Keeps zero secrets inside child worker env vars.\n\
* Writes structured audit receipts to disk.",
        "## Core Concepts and Technical Mechanisms\n\
* Runs `runner` and `cli`.\n\
* Reads `fulltool.toml`.\n\
* Emits `json` output.\n\
* Isolates workers.",
    );
    fs::write(&thin_core, &thinned).ok();
    let thin_v = check_dossiers_with_check_options(&dir, CheckOptions::strict())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        thin_v
            .iter()
            .any(|v| v.code == "DOSSIER_DEPTH" && v.message.contains("minimum 95")),
        "expected DOSSIER_DEPTH reporting minimum 95, got {thin_v:?}"
    );
    fs::write(&thin_core, &full_text).ok();

    // Confirm omitting GTM alone triggers DOSSIER_STRATEGIC_GRADE naming GTM.
    let no_gtm = full_dir.join("README.md");
    let stripped = fs::read_to_string(&no_gtm)
        .unwrap_or_default()
        .replace("## Go-to-Market (GTM) Strategy", "## Removed Strategy");
    fs::write(&no_gtm, stripped).ok();
    let missing_gtm_v = check_dossiers_with_check_options(&dir, CheckOptions::strict())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        missing_gtm_v
            .iter()
            .any(|v| v.code == "DOSSIER_STRATEGIC_GRADE" && v.message.contains("GTM")),
        "expected DOSSIER_STRATEGIC_GRADE mentioning GTM, got {missing_gtm_v:?}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_rejects_sharbh_mit_core_and_allows_third_party_mit() {
    let dir = temp_dir("mit-core-guard");
    let bad_dir = dir.join("dossiers/badtool");
    let ok_dir = dir.join("dossiers/oktool");
    fs::create_dir_all(&bad_dir).ok();
    fs::create_dir_all(&ok_dir).ok();

    fs::write(
        bad_dir.join("README.md"),
        "# Bad Tool\n\n* **Access & License:** Open-source, **AGPL-3.0** (incompatible with Sharbh's `MIT` core)\n",
    )
    .ok();
    fs::write(
        ok_dir.join("README.md"),
        "# Ok Tool\n\n* **Access & License:** Open-source, `MIT`\n",
    )
    .ok();

    let violations = check_dossiers_with_check_options(&dir, CheckOptions::default())
        .unwrap_or_else(|e| panic!("{e}"));
    let core_hits: Vec<_> = violations
        .iter()
        .filter(|v| v.code == "CORE_LICENSE")
        .collect();
    assert_eq!(
        core_hits.len(),
        1,
        "expected 1 CORE_LICENSE hit: {core_hits:?}"
    );
    assert!(core_hits[0].file.contains("badtool"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn explicit_github_urls_allow_orgs_overlapping_prose_tokens() {
    assert_eq!(
        srx_dossier::model::extract_github_repo("https://github.com/apache/apisix"),
        Some("apache/apisix".to_owned())
    );
    assert_eq!(
        srx_dossier::model::extract_github_repo("https://github.com/cli/cli"),
        Some("cli/cli".to_owned())
    );
    assert_eq!(
        srx_dossier::model::extract_github_repo("https://github.com/topics/rust"),
        None
    );
    assert!(!srx_dossier::model::is_valid_repo_pair("apache", "mit"));
}

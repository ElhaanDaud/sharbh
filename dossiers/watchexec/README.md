# Watchexec

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [watchexec/watchexec](https://github.com/watchexec/watchexec) *(`watchexec.github.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`Cargo.toml`, `LICENSE`)
* **Language / Stack:** **Rust** (`resolver = "2"`) modular filesystem-watcher CLI and library workspace (`crates/lib`, `crates/cli`, `crates/events`, `crates/signals`, `crates/supervisor`, `crates/filterer/globset`, `crates/filterer/ignore`, `crates/ignore-files`, `crates/project-origins`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Watchexec** (`watchexec/watchexec`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `watchexec/watchexec` | SPDX `Apache-2.0` | release `v2.9.1` | stars `7,434` | pushed `2026-12-18` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `watchexec` single Rust binary across Linux, macOS, and Windows triggering commands on filesystem changes. |
| **TUI** | None | Streaming stdout/stderr with clear/restart hooks; no full-screen TUI. |
| **Desktop GUI** | None | Headless CLI and reusable crate workspace. |
| **IDE** | Partial | Called inside terminal watch tasks and build loops (e.g. `cargo-watch` successor workflows). |
| **Web** | None | Local filesystem watcher. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **11-crate modular workspace (`Cargo.toml`):** Cleanly separates `crates/lib`, `crates/cli`, `crates/events`, `crates/signals`, `crates/supervisor`, `crates/filterer/globset`, `crates/filterer/ignore`, `crates/bosion`, `crates/ignore-files`, `crates/project-origins`, and `crates/test-socketfd`.
* **LTO release profile:** Ships `[profile.release]` with `lto = true`, `debug = 1` (for stack traces), `codegen-units = 1`, and `strip = "symbols"`.
* **Dedicated safety contract:** Root repo maintains `SAFETY.md` alongside `CITATION.cff`, `cliff.toml`, and `release-plz.toml`.
* **Socket activation & signal supervision:** Includes `crates/signals`, `crates/supervisor`, and `crates/test-socketfd` for clean process-tree restarts.

---

## Core Concepts and Technical Mechanisms

* **Modular event-filtering pipeline:** Splits event ingestion (`crates/events`), ignore-file discovery (`crates/ignore-files`, `crates/project-origins`), glob filtering (`crates/filterer/globset`), and gitignore filtering (`crates/filterer/ignore`).
* **Graceful process-group supervision:** `crates/supervisor` and `crates/signals` debounce rapid saves, send graceful signals (`SIGTERM`/`SIGINT`), and reap child trees cleanly across OSes.
* **Project-origin detection:** `crates/project-origins` detects Git/VCS roots automatically to anchor ignore files and watch scopes safely.
* **Embeddable `watchexec` library (`crates/lib`):** Exposes async Tokio watch-and-action primitives without forcing callers to spawn the `watchexec` CLI binary.
* **Permissive `Apache-2.0` licensing:** Zero copyleft terms across all workspace crates, matching Sharbh's Cargo allowlist cleanly.
* **Why Sharbh uses it as Foundation:** Sharbh wraps `watchexec`/`watchexec-filterer-ignore`/`watchexec-events` (`Apache-2.0`) behind first-party watch traits inside `srxd`/`srx-xtask` for reactive build, test, and doc-sync loops instead of reinventing debouncing, ignore discovery, and process supervision.

```mermaid
flowchart LR
    FS["CoW Worktree FS Events"] --> Trait["srx Watch Trait (MIT)"]
    Trait --> Filt["watchexec filterer/ignore + globset"]
    Filt --> Sup["Debounced Supervisor / Signal Gate"]
    Sup --> Task["Sandboxed Test / Build / Sync Job"]
```

---

## Release Notes and Feature Evolution

* **`v2.9.1` (`2026-12-12`, pushed `2026-12-18`, `7,434` stars, `Apache-2.0`):** Latest patch release in the `2.9.x` modular Rust workspace series (GitHub release body left blank; tracked via `cliff.toml` / git log).
* **`v2.9.0` (`2026-12-09`):** Preceding minor release in the `2.9.x` series.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** `resolver = "2"`, `members = ["crates/lib", "crates/cli", "crates/events", "crates/signals", "crates/supervisor", "crates/filterer/globset", "crates/filterer/ignore", "crates/bosion", "crates/ignore-files", "crates/project-origins", "crates/test-socketfd"]`.
* **Core shared deps:** `rand = "0.9.3"`, `uuid = "1.5.0"`.
* **Governance docs:** `LICENSE` (`Apache-2.0`), `SAFETY.md`, `CONTRIBUTING.md`, `release-plz.toml`, `completions/`.

---

## Developer Workflow Analysis

1. **Wrap behind first-party trait:** Isolate `watchexec` crates inside Sharbh's watch adapter so debounce/filter upgrades stay localized.
2. **Scope watches to worktree roots:** Anchor `crates/project-origins` strictly inside the active CoW worktree to prevent watching parent host directories.
3. **Never auto-exec untrusted commands:** Pair watch triggers with `srx-sandbox` approval policies before running repo-defined commands on save.
4. **Prevent storm loops:** Explicitly ignore build output directories (`target/`, `.git/`, `.srx/research-cache/`) to stop infinite rebuild cascades.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,434` stars on `watchexec/watchexec` (`Apache-2.0`), release `v2.9.1`.
* **Debounce / watch overhead:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Run-on-save command risk:** Watching untrusted repositories with auto-executed test/build scripts can trigger unintended code execution when files change.
* **Watch-descriptor exhaustion (Linux `inotify`):** Watching huge monorepos without strict ignore rules can exhaust host `max_user_watches` limits.
* **Infinite feedback loops:** Triggered commands writing into watched directories cause runaway CPU/disk storms unless output paths are excluded.
* **User pain points:** Platform differences between macOS `FSEvents`, Linux `inotify`, and Windows `ReadDirectoryChangesW`; blank GitHub release bodies require reading `CHANGELOG`/tags directly.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license (`7,434` stars), 11-crate modular Rust architecture (`crates/lib`, `events`, `signals`, `supervisor`, `filterer/*`), active `2026` releases (`v2.9.1`), and `SAFETY.md`.
* **Weaknesses:** Inherits OS-level watcher quirks (`inotify` limits); blank GitHub release notes on `v2.9.0`/`v2.9.1` reduce quick upgrade clarity.
* **Opportunities:** Powers Sharbh's native reactive rebuild, doc-sync, and test-loop runner without shell wrappers or duplicate debouncing code.
* **Threats:** Competes with raw `notify` or built-in framework watchers (`cargo`, `vite`), though `watchexec` adds superior filtering and supervision.

---

## Competitive Positioning and TCO

| Dimension | Watchexec (`v2.9.1`) | Sharbh Watch (`srxd` / `Foundation` Wrapper) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Modularity | `11` workspace crates | Wrapped behind first-party trait |
| Ignore filtering | `filterer/ignore` + `globset` | Reused + worktree root lock |
| Process supervision | `crates/signals` + `supervisor` | Reused inside `srx-sandbox` |
| Auto-exec trust | CLI-supplied command | Trust-gated per repo |
| Loop protection | Filter rules | Mandatory `target/` + `.srx/` excludes |

* **Operational TCO:** Eliminates writing custom cross-OS debouncing, ignore-file discovery, and child process-group teardown logic.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Software engineer:** Wants instant debounced test/build feedback on save across Linux, macOS, and Windows without runaway loops.
* **ADE operator:** Wants graceful process-tree termination when a running watch job restarts on rapid agent edits.
* **Security team:** Wants watch scopes pinned inside CoW worktrees and explicit trust approval before executing repo commands.
* **Switching costs:** Low; `watchexec` crates are permissive `Apache-2.0` components wrapped cleanly behind Sharbh traits.

---

## STRIDE Threat Model

| Category | Risk in Watchexec (`v2.9.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged FS events via symlinked dirs | Anchor watches to canonical worktree root |
| **Tampering** | Watched save triggers unreviewed script | Trust-gate + sandbox every watch command |
| **Repudiation** | Silent rebuild storms hide failures | Log trigger path + exit code in `srx-audit.db` |
| **Information Disclosure** | Watcher traverses outside repo root | Block out-of-tree symlinks in filterer |
| **Denial of Service** | `inotify` exhaustion or rebuild loop | Exclude `target/`/`node_modules/` + debounce |
| **Elevation of Privilege** | Child escapes signal teardown | Supervise via scoped process group/sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Build writes into watched directory | Infinite rebuild loop | High | Rate limiter | Ignore `target/` + cap restarts/min |
| Linux `inotify` watch limit hit | Missed file events | Medium | Watcher error | Emit clear sysctl guidance + scope ignores |
| Rapid parallel agent edits | Flapping restarts | Low | Debounce timer | Coalesce events with configurable window |
| Untrusted repo triggers save command | Arbitrary code run | High | Trust gate | Require explicit repo approval |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust developers, polyglot CLI engineers, and DevOps teams needing reliable cross-OS file-watching and command restarts. |
| **Positioning & Messaging** | Markets a modular, cross-platform Rust command-runner and watch library (`watchexec.github.io`, `v2.9.1`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `watchexec/watchexec` (`7,434` stars), crates.io (11 crates), Homebrew, Linux distros, and Scoop/Winget. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CLI and crate workspace (`$0`); no commercial SaaS tier. Sponsor income is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up Rust ecosystem adoption via `watchexec` CLI and direct crate embedding in dev servers and build tools. |
| **Ecosystem, Partnerships & Moats** | Clean crate decomposition (`events`, `signals`, `supervisor`, `filterer/*`), `SAFETY.md`, and cross-OS maturity. |
| **Retention, Expansion & Risks** | Low lock-in; lightweight raw `notify` suffices for simple apps, while `watchexec` wins full command-supervision workflows. |

### Sharbh Counter-GTM Playbook

* **Foundation reuse positioning:** Embed `watchexec` library crates (`Apache-2.0`) behind Sharbh watch traits rather than spawning an external CLI watcher or rebuilding supervision.
* **Zero-lock-in land-and-expand path:** Deliver zero-config reactive builds, tests, and doc-sync loops inside `srxd`/`srx-xtask` with automatic loop exclusions.
* **Boundary messaging:** Anchor watches strictly inside CoW worktrees, rate-limit rapid restarts, and trust-gate every auto-executed command (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Watchexec Effective Today

* Pairs `Apache-2.0` licensing (`7,434` stars, `v2.9.1`) with an 11-crate modular Rust architecture covering filtering, project origins, signals, and cross-OS process supervision.

### How Sharbh Outperforms or Uses It

* **In-process `Foundation` reuse:** Wraps `watchexec` crates directly inside Sharbh watch adapters with zero external CLI dependency.
* **Agent-safe debouncing:** Coalesces rapid multi-file agent edits and rate-limits restart storms automatically.
* **Sandbox enforcement:** Runs triggered commands strictly inside `srx-sandbox` with worktree-scoped watch roots.

### Structural Weaknesses Sharbh Refuses to Inherit

* Watching parent host directories outside explicit workspace roots.
* Running unapproved repository commands automatically on filesystem events.
* Permitting infinite rebuild loops when build artifacts land inside watched trees.

---

## Primary Sources

* [watchexec/watchexec Repository (Apache-2.0)](https://github.com/watchexec/watchexec)
* [Watchexec Official Website](https://watchexec.github.io)
* [Watchexec `Cargo.toml`](https://github.com/watchexec/watchexec/blob/main/Cargo.toml)
* [Watchexec `v2.9.1` Release](https://github.com/watchexec/watchexec/releases/tag/v2.9.1)

---

## Cross-References

* [just Dossier](../just/README.md)
* [fd Dossier](../fd/README.md)
* [ripgrep Dossier](../ripgrep/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

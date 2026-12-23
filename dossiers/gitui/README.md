# gitui

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [gitui-org/gitui](https://github.com/gitui-org/gitui)
* **Access & License:** Open-source, **MIT** (`Cargo.toml`, `LICENSE.md`)
* **Language / Stack:** **Rust** (`edition = "2021"`, MSRV `1.88`) async terminal Git UI (`asyncgit`, `filetreelist`, `git2-hooks`, `ratatui 0.30`, `syntect 5.3`, `two-face 0.4.4`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **gitui** (`gitui-org/gitui`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gitui-org/gitui` | SPDX `MIT` | release `v0.28.1` | stars `22,751` | pushed `2026-10-06` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `gitui` single Rust binary across Linux, macOS, and Windows with `--version` and configurable flags. |
| **TUI** | Full | Keyboard-first multi-tab Git staging, diff, commit, log, blame, stash, and remote management UI (`ratatui 0.30`). |
| **Desktop GUI** | None | Terminal UI only. |
| **IDE** | None | Launched inside terminal panes or multiplexed tabs. |
| **Web** | None | No web surface. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repo history:** `extrawurst/gitui` redirects cleanly to `gitui-org/gitui` on GitHub.
* **Custom modular workspace:** Separates `asyncgit` (`0.28.1`), `filetreelist` (`>=0.6`), `git2-hooks`, `git2-testing`, `invalidstring`, and `scopetime`.
* **Syntax regex features (`Cargo.toml`):** Supports selectable `regex-fancy` (pure Rust via `syntect`/`two-face`) and `regex-onig` (Oniguruma C) highlighting backends.
* **Optional Git tracing & OpenSSL:** Exposes `trace-libgit` and `vendor-openssl` Cargo features alongside `KEY_CONFIG.md` and `THEMES.md`.

---

## Core Concepts and Technical Mechanisms

* **Non-blocking `asyncgit` worker:** Offloads repository status, diffs, blame, and staging onto background `rayon-core` (`1.13`) / `crossbeam-channel` (`0.5`) threads so the `ratatui` UI stays responsive.
* **`libgit2` (`git2`) backend:** Executes repository operations via `asyncgit` and `git2-hooks` (adding proper `pre-push` hook handling in `v0.28.1`), inheriting C `libgit2` and optional OpenSSL surface.
* **Large-repo status caching (`v0.28.1`):** Replaced the older time-based cache to eliminate extremely slow status loading on large repositories.
* **Keybinding & theme customization:** Loads RON-style key bindings (`KEY_CONFIG.md`) and custom color themes (`THEMES.md`) independently of `.gitconfig`.
* **Full-cycle Git workflows (`v0.27.0`–`v0.28.0`):** Supports remote management, discard-changes on checkout, and go-to-line in blame inside one terminal interface.
* **Why Sharbh supersedes `gitui`:** Sharbh builds a pure-Rust **`gix`** Git surface across TUI (`Ratatui`), Desktop GUI, and Web centered on **multi-agent CoW worktree DAGs** and diff review threads — avoiding `libgit2` C linkage and single-repo TUI limits.

```mermaid
flowchart LR
    Worktrees["Multi-Agent CoW Worktrees"] --> Gix["srx-git Pure-Rust gix Trait"]
    Gix --> Diff["tree-sitter AST Diff + Review"]
    Diff --> Surf["srx-tui (Ratatui) / GUI / Web"]
```

---

## Release Notes and Feature Evolution

* **`v0.28.1` (`2026-03-24`, pushed `2026-10-06`, `22,751` stars, `MIT`):** Fixes slow status loading in large repos by replacing time-based caching; supports proper `pre-push` hook execution; bumps MSRV to `1.88`; improves `gitui --version`.
* **`v0.28.0` (`2025-12-14`):** Adds discard-changes option during dirty checkout and go-to-line inside blame view.
* **`v0.27.0` (`2025-01-14`):** Adds interactive remote management (`add-remote`, etc.).

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`Cargo.toml`):** `version = "0.28.1"`, `edition = "2021"`, `rust-version = "1.88"`, `license = "MIT"`, `deny.toml`.
* **Core dependencies:** `asyncgit 0.28.1`, `ratatui 0.30`, `ratatui-textarea 0.8`, `crossterm 0.29`, `syntect 5.3`, `two-face 0.4.4`, `rayon-core 1.13`, `crossbeam-channel 0.5`.
* **Config files:** Documents custom keymaps in `KEY_CONFIG.md` and color themes in `THEMES.md`.

---

## Developer Workflow Analysis

1. **Pure-Rust async VCS:** Replicate `asyncgit`'s non-blocking architecture using pure-Rust `gix` inside `srx-git`.
2. **Multi-worktree DAG awareness:** Show concurrent agent branches, diffs, and conflict checks together rather than one repository checkout at a time.
3. **AST diff highlighting:** Replace `syntect`/`two-face` TextMate regexes with incremental `tree-sitter` grammars shared across the editor.
4. **Hook trust gating:** Require explicit trust verification before firing `pre-push` or `pre-commit` hooks in untrusted repositories.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `22,751` stars and `816` forks on `gitui-org/gitui` (`MIT`), release `v0.28.1`.
* **Large-repo status benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **C library surface (`libgit2` + optional `OpenSSL`):** `asyncgit` and `git2-hooks` depend on C `libgit2`, plus `vendor-openssl` or `regex-onig` when enabled.
* **Automatic hook execution (`v0.28.1`):** Running repository-defined `pre-push` / `pre-commit` hooks on untrusted clones risks arbitrary code execution unless gated.
* **Single-repo model:** Focuses on one working tree at a time without native multi-agent worktree coordination or comment-thread workflows.
* **User pain points:** Slower release cadence (`v0.28.1` in March 2026, last push October 2026); historical slow status loads on huge repos (mitigated in `v0.28.1`); terminal-only UI.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license (`22,751` stars), fast Rust + `ratatui 0.30` UX, decoupled `asyncgit` crate, pure-Rust `regex-fancy` option, and large-repo cache fix (`v0.28.1`).
* **Weaknesses:** Relies on `libgit2` C linkage (`git2`); single-worktree scope; lacks native GUI/Web or agent review threads; slower 2026 release pace.
* **Opportunities:** Sharbh brings `gitui`-grade keyboard speed to pure-Rust `gix`, multi-agent CoW worktree DAGs, and shared TUI/GUI/Web diff views.
* **Threats:** Competes with `lazygit` (`84,623` stars) and integrated IDE Git panes.

---

## Competitive Positioning and TCO

| Dimension | gitui (`v0.28.1`) | Sharbh VCS (`srx-git` / `srx-tui`) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| VCS engine | `asyncgit` (`libgit2` C) | Pure-Rust `gix` trait |
| Diff highlighting | `syntect` / `two-face` regex | Incremental `tree-sitter` AST |
| Worktree scope | Single checkout | Multi-agent CoW worktree DAG |
| Hook safety | Executes `git2-hooks` | Trust-gated sandboxed hooks |
| Surfaces | Terminal TUI only | CLI, TUI, Desktop GUI, Web |

* **Operational TCO:** Removes `libgit2`/OpenSSL C build complexity and unifies Git UI with Sharbh's native agent orchestration.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Software engineer:** Wants instant keyboard staging, hunk diffs, blame jump-to-line, and remote management over SSH or local panes.
* **Multi-agent operator:** Wants to monitor and review diffs across parallel agent worktrees in one consolidated view.
* **Security team:** Wants pure-Rust `gix` (no `libgit2` C CVEs) and explicit trust gates before firing repo Git hooks.
* **Switching costs:** Low; standard Git repositories stay untouched, and `gitui` keybinding concepts translate cleanly into `srx-tui`.

---

## STRIDE Threat Model

| Category | Risk in gitui (`v0.28.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged unsigned commit metadata | Highlight SSH `%G?` signature verification |
| **Tampering** | Malicious `pre-push` hook alters repo | Trust-gate + sandbox repo hooks |
| **Repudiation** | Ad-hoc discards lack undo history | Record snapshot/tree refs in `srx-audit.db` |
| **Information Disclosure** | `libgit2`/OpenSSL memory-safety bugs | Pure-Rust `gix` + `rustls` stack |
| **Denial of Service** | Slow status on giant repos (`< v0.28.1`) | Async `gix` index + bounded diff loads |
| **Elevation of Privilege** | Untrusted hook executes host script | Deny unapproved hooks by default |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Untrusted repo fires `pre-push` hook | Arbitrary code run | High | Trust policy | Gate hook execution per trusted repo |
| Dirty discard erases uncommitted work | Lost code | High | Action prompt | Snapshot dirty state before discard |
| Huge monorepo stalls status thread | Frozen feedback | Medium | Latency timer | Incremental async status cache |
| `libgit2` lacks modern Git 3.0 feature | Compat gap | Medium | Feature audit | Standardize on evolving pure-Rust `gix` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust-leaning developers, Vim/Neovim users, and SSH operators wanting a fast, keyboard-first terminal Git client. |
| **Positioning & Messaging** | Markets "blazing fast terminal-ui for git written in rust" (`v0.28.1`) under `MIT` with zero Electron or Go overhead. |
| **Distribution & Acquisition Channels** | Distributed via `gitui-org/gitui` (`22,751` stars), crates.io, Homebrew, Linux distros, and Scoop/Winget. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source TUI (`$0`); no commercial enterprise tier. Sponsor funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up PLG adoption among Rust and terminal-first developers seeking a snappier alternative to `lazygit`. |
| **Ecosystem, Partnerships & Moats** | Early Rust TUI pioneer, modular `asyncgit` crate, `ratatui 0.30` polish, and customizable RON keymaps. |
| **Retention, Expansion & Risks** | Trails `lazygit` in stars (`22.7k` vs `84.6k`) and slowed in 2026; native ADE Git panes absorb interactive review loops. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Pair `gitui`-class `Ratatui` keyboard speed with pure-Rust `gix`, multi-agent worktree DAGs, and closed-loop diff review.
* **Migration path to pure-Rust MIT Sharbh:** Preserve hunk staging, blame jump, and remote management while adding Desktop GUI and Web parity.
* **Auditability & governance counter-messaging:** Drop `libgit2`/OpenSSL C dependencies and trust-gate every Git hook inside `srx-sandbox` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes gitui Effective Today

* Combines `MIT` licensing (`22,751` stars, `v0.28.1`), non-blocking `asyncgit` threads, `ratatui 0.30` responsiveness, pure-Rust `regex-fancy` highlighting, and large-repo cache fixes.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `gix` engine:** Removes `libgit2` and optional OpenSSL C dependencies across VCS operations.
* **Multi-agent worktree DAGs:** Coordinates staging, diffs, and conflict reviews across concurrent agent checkouts.
* **Hook safety & auditability:** Requires explicit trust approval before executing repo hooks and snapshots destructive discards.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking C `libgit2` (`git2`) and optional OpenSSL in the core Git client.
* Running unreviewed repository hooks automatically on untrusted checkouts.
* Restricting Git review workflows to one terminal-only checkout at a time.

---

## Primary Sources

* [gitui-org/gitui Repository (MIT)](https://github.com/gitui-org/gitui)
* [gitui `Cargo.toml`](https://github.com/gitui-org/gitui/blob/master/Cargo.toml)
* [gitui `v0.28.1` Release Notes](https://github.com/gitui-org/gitui/releases/tag/v0.28.1)

---

## Cross-References

* [Lazygit Dossier](../lazygit/README.md)
* [Ratatui Dossier](../ratatui/README.md)
* [delta Dossier](../delta/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

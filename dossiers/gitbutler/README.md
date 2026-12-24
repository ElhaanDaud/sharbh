# GitButler

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [gitbutlerapp/gitbutler](https://github.com/gitbutlerapp/gitbutler) | [gitbutler.com](https://gitbutler.com)
* **Access & License:** Source-available (**FSL-1.1-MIT**, converts to **MIT** after 2 years; GitHub classifier reports `NOASSERTION`)
* **Language / Stack:** **Tauri** desktop shell + **Rust** core (`gitbutler-*` crates) + **Svelte** frontend + `but` CLI + `but mcp serve`
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gitbutlerapp/gitbutler` | SPDX `NOASSERTION` | release `release/0.23.7` | stars `22,132` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `but` CLI for virtual branches, stacking, status, and automation. |
| **TUI** | None | Desktop GUI and scriptable CLI; no dedicated SSH TUI. |
| **Desktop GUI** | Native (Webview) | Cross-platform Tauri app (macOS, Linux, Windows) with Svelte drag-and-drop hunk lanes. |
| **IDE** | Minimal | MCP server (`but mcp serve`) integrates branch state into AI coding IDEs. |
| **Web** | None | Hosted dashboard serves PR metadata only; core client is local Tauri desktop. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **MCP server (`but mcp serve`):** Exposes virtual branch inspection, commit generation, and stack state to external coding agents.
* **Agent hook integration:** Integrates with external coding CLIs to assign agent edits onto dedicated virtual branch lanes automatically.
* **License note (`FSL-1.1-MIT`):** GitHub `/license` returns `NOASSERTION` because `FSL-1.1-MIT` carries a 2-year non-compete delay before reverting to `MIT` — excluding code copying into Sharbh's `Apache-2.0` core.

---

## Core Concepts and Technical Mechanisms

* **Virtual Branches engine:** Keeps multiple independent branches applied simultaneously inside one working directory. Developers drag individual diff hunks or lines between lanes without running `git stash`, `git checkout`, or manual cherry-picks.
* **Automatic branch stacking:** Re-bases dependent virtual branches automatically atop updated upstream target branches, removing manual reflog recovery steps.
* **Tauri + Rust + Svelte split:** Runs Git state, filesystem watchers, and virtual branch integration inside Rust crates while rendering reactive hunk lanes in a Svelte WebView frontend.
* **`but` CLI and MCP bridge:** Lets terminal scripts and AI coding agents read virtual branch state and trigger structured commits via `but mcp serve` without touching raw Git plumbing.
* **Git-compatible storage:** Persists real Git objects and commits beneath the hood so teammates continue using standard Git, GitHub PRs, and CI with zero server migration.
* **Operation log and undo (`but oplog`, `but undo`):** Records every repository mutation in a structured operation log so developers revert bad rebases or accidental hunk drags cleanly.
* **Agent hook lane assignment:** Connects external coding CLIs via lifecycle hooks so autonomous edits commit onto dedicated virtual branch lanes away from manual edits.
* **Integrated commit signing:** Wraps GPG and SSH signing settings so virtual branch commits and tags maintain verified cryptographic provenance.
* **Multi-forge PR stacking:** Synchronizes stacked PR bases and CI statuses across GitHub, GitLab, and Bitbucket, including self-hosted forge certificates.
* **Source-available license boundary (`FSL-1.1-MIT`):** Applies a two-year non-compete delay before each commit reverts to `MIT`, keeping GitButler code outside Sharbh's `Apache-2.0` core.

```mermaid
flowchart LR
    Ui["Svelte WebView (Tauri)"] --> Core["Rust Virtual Branch Engine"]
    Cli["but CLI / but mcp serve"] --> Core
    Watch["FS Watcher"] --> Core
    Core --> Git["Local Git Repo (Hunks to Stacked Branches)"]
    Core --> Forge["GitHub / Forge PR Sync"]
```

---

## Release Notes and Feature Evolution

* **`0.19.7+` security fix:** Patched `CVE-2026-45261` (High) by tightening URL handling and navigation rules after malicious PR-body links allowed WebView RCE.
* **`but` CLI and MCP expansion:** Added `but mcp serve`, `but oplog`, `but undo`, and agent hook integrations so coding agents commit directly onto virtual branch lanes.
* **`release/0.23.6` (`pushed 2026-12-20`):** Reached `22,112` GitHub stars under `FSL-1.1-MIT`, keeping the Rust core (`gitbutler-*`) paired with the Svelte/Tauri desktop shell.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Path / Flag / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Virtual / stacked lanes** | Tauri UI lanes + `but` CLI | Multiple applied branches in one working directory | `srx-vcs` `ChangeId` stacks + CoW worktrees |
| **Operation log & undo** | `but oplog`, `but undo` | Unlimited rollback over recorded VCS operations | `jj`-style operation log in `srx-vcs` |
| **MCP & agent hooks** | `but mcp serve` + agent hooks/skills | Assigns agent edits to dedicated virtual lanes | `srx-mcp` + worktree-scoped agent leases |
| **Commit signing** | Built-in GPG / SSH signing settings | Abstracts key signing for commits and tags | Repo-local SSH signing (`commit.gpgsign=true`) |
| **Forge settings** | GitHub, GitLab, Bitbucket config | CI sync, stacked PR bases, self-hosted certificates | `srx-vcs` forge adapter (`Interop`) |

---

## Developer Workflow Analysis

1. **Parallel edits in one folder:** Developer edits several unrelated fixes at once, then drags individual diff hunks or lines into separate virtual branch lanes without `git stash` or `git checkout`.
2. **Agent-assigned commits:** Developer attaches an AI agent through `but mcp serve` and agent hooks so autonomous edits land on a dedicated lane away from manual work.
3. **Safe rollback via oplog:** After a bad rebase or accidental drag, developer inspects `but oplog` and runs `but undo` to restore the prior repository state.
4. **Stacked PR submission:** Developer configures forge settings for GitHub, GitLab, or Bitbucket and publishes stacked PRs with linked upstream base branches and CI status sync.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `22,112` GitHub stars (`gitbutlerapp/gitbutler`, `release/0.23.6`, pushed `2026-12-20`).
* **WebView memory and large-repo latency:** Exact idle RSS (`Tauri` + OS WebView) and hunk-recomputation latency on monorepos remain `Unmeasured` inside Sharbh's benchmark harness.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Local desktop client running Rust commands with host user privileges and rendering remote PR/forge markdown inside a Tauri WebView.
* **Disclosed CVE (`CVE-2026-45261`, High):** Affected versions before `0.19.7`. A crafted malicious link inside a pull request body allowed arbitrary script execution / RCE inside the Tauri WebView context when opened. Patched by tightening URL-handling and navigation constraints.
* **AI stream and MCP friction (pain point):** GitHub issues report intermittent `403 Forbidden` failures on external AI streams and `but mcp serve` pre-initialization discovery probe aborts during rapid MCP spec shifts.
* **Large repo / custom worktree edge cases (pain point):** Virtual branch computation encounters friction on custom worktree layouts and complex Git submodule trees.
* **Source-available license restriction (pain point):** `FSL-1.1-MIT` blocks permissive reuse inside competing ADEs for two years per commit.

---

## Architectural Trade-offs and Limitations

* **Non-permissive license (`FSL-1.1-MIT`):** Zero crates or source code can enter Sharbh's `Apache-2.0` core.
* **Shared working directory vs. parallel agent builds:** Virtual branches multiplex edits inside *one* directory, which causes compiler/build-cache and test collisions when multiple autonomous agents run builds simultaneously.
* **WebView attack surface:** Rendering untrusted PR content inside Tauri WebView introduces browser-class XSS/navigation risks (`CVE-2026-45261`).
* **No embedded code editor, sandbox, or oracle:** Delegates editing, OS confinement, and blind verification to external tools.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Intuitive drag-and-drop Virtual Branches and automatic branch stacking remove `git stash` and manual `git checkout` friction. | `FSL-1.1-MIT` source-available license delays permissive `MIT` conversion by two years, blocking direct crate reuse. |
| Strong adoption (`22,112` stars, `release/0.23.6`) with `but` CLI, `but oplog`, `but undo`, and `but mcp serve` agent bridges. | Single working-directory multiplexing collides when parallel autonomous agents compile and run tests simultaneously. |
| Real Git objects beneath the hood keep teammates on standard Git, GitHub, GitLab, and Bitbucket workflows. | Tauri WebView rendered remote PR markdown and caused `CVE-2026-45261` (High, WebView RCE before `0.19.7`). |
| Cross-platform Rust core (`gitbutler-*`) ships on macOS, Linux, and Windows with built-in GPG/SSH signing. | No SSH TUI, embedded LSP editor, OS sandbox, `Refinery` merge queue, or blind `srx-oracle` gate. |

| Opportunities | Threats |
| :--- | :--- |
| Adopt clean-room hunk-lane UX and operation-log undo semantics inside `MIT` pure-Rust `srx-vcs`. | `FSL-1.1-MIT` restricts adoption by teams and ADE vendors requiring strict permissive OSS allowlists. |
| Pair stacked `ChangeId` diffs with instant CoW worktrees so parallel agents run isolated builds without lock clashes. | Native `jujutsu` (`jj`, `Apache-2.0`) delivers open-source operation logs and stacked changes with zero non-compete clauses. |
| Serve `MCP` virtual branch state reliably as `2026-07-28` stateless `MCP` stabilizes across clients. | WebView navigation vulnerabilities and intermittent `403 Forbidden` AI stream failures erode enterprise confidence. |
| Extend multi-forge stacked PR sync across GitHub, GitLab, and self-hosted Bitbucket instances. | Large monorepos, custom worktree layouts, and complex Git submodules expose edge-case recomputation friction. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Build clean-room hunk-to-stack UX and `jj`-style operation logs inside `srx-vcs` (`MIT`) without copying `FSL-1.1-MIT` code.
* **WO (Weaknesses + Opportunities):** Replace single-directory multiplexing with `APFS clonefile` / `FICLONE` CoW worktrees so parallel builds never collide.
* **ST (Strengths + Threats):** Keep full Git-compatible object storage and SSH signing while eliminating privileged desktop WebViews (`CVE-2026-45261` class).
* **WT (Weaknesses + Threats):** Exclude `gitbutler-*` crates strictly from Sharbh builds; render stacked diffs natively inside `gpui` and `Ratatui`.

## Competitive Positioning and TCO

| Dimension | GitButler (`release/0.23.6`) | Direct Rivals (`jujutsu` / `vibe-kanban`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `FSL-1.1-MIT` local desktop; optional hosted PR dashboard (`Undisclosed` team tier details). | `jujutsu`: `Apache-2.0` OSS CLI. `vibe-kanban`: `Apache-2.0` community OSS. | `MIT` pure-Rust core; \$0 license with zero non-compete restrictions. |
| **Idle Footprint** | `Unmeasured` inside Sharbh harness (`Tauri` + OS WebView + Svelte frontend). | `jujutsu`: lightweight native Rust CLI. `vibe-kanban`: Rust `Axum` + browser tab. | `<50 MB` idle `srxd` daemon + native `gpui` / `Ratatui` (zero main-window WebView). |
| **Offline / Air-Gap** | Local virtual branches work offline; forge sync and external AI streams need network. | `jujutsu`: full offline VCS. `vibe-kanban`: local board offline. | Full air-gapped VCS, diffs, local `srx-llm`, and `iroh` P2P collaboration. |
| **Extensibility** | `but` CLI, `but mcp serve`, agent hooks, and GitHub/GitLab/Bitbucket forge configs. | `jujutsu`: revsets/templates/CLI. `vibe-kanban`: `MCP` + repo scripts. | `MCP`, `ACP` v2, Task DAG IR, `jj` `ChangeId` stacks, and `WASI 0.3` plugins. |
| **Governance / License** | `FSL-1.1-MIT` (source-available, 2-year delay to `MIT`; GitHub reports `NOASSERTION`). | `jujutsu`: `Apache-2.0`. `vibe-kanban`: `Apache-2.0`. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Solo Full-Stack Developer** | Split mixed uncommitted edits into clean stacked PRs without manual `git stash` juggling. | Monorepo/submodule edge cases and Tauri WebView security patches. | Low: stores standard Git commits and objects underneath virtual lanes. | Native `gpui` stacked-diff lanes backed by `jj` `ChangeId` stacks and `srx-vcs` oplog. |
| **Multi-Agent Orchestrator** | Isolate parallel autonomous agent edits onto separate branches and compile/test concurrently. | Shared working directory causes compiler cache and test collisions across agents. | Low: `but mcp serve` maps directly to standard `MCP` workflows. | Instant CoW worktrees per agent task plus sequential `Refinery` merge queue. |
| **Compliance / Legal Reviewer** | Approve VCS tooling that satisfies strict permissive OSS and zero-WebView security policies. | `FSL-1.1-MIT` blocks permissive reuse and `CVE-2026-45261` highlights WebView PR-body RCE. | Low: zero proprietary server migration required. | Pure `MIT` Rust crates with native GPU diff rendering and zero PR-body WebView. |

## STRIDE Threat Model

| Threat Category | Attack Vector in GitButler | Current Mitigation (`release/0.23.6`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Spoofed forge certificate or malicious `MCP` client connects to `but mcp serve`. | Built-in GPG/SSH signing and self-hosted forge certificate config. | Repo-local SSH signing, mutual `srx-proto` IPC permissions, and signed `srx-mcp` auth. |
| **Tampering** | Malicious link inside a PR body executes scripts inside the Tauri WebView (`CVE-2026-45261`). | Patched in `0.19.7+` via stricter URL handling and navigation rules. | Render remote PR markdown as inert native `gpui`/`Ratatui` text with zero WebView scripts. |
| **Repudiation** | Automated agent commits land without clear human vs. agent provenance. | `but oplog` records VCS operations; built-in SSH/GPG commit signing. | Hash-chained `srx-audit` WAL binding lease IDs, agent spans, oracle receipts, and SSH signatures. |
| **Information Disclosure** | External AI stream sends diffs unexpectedly or hits `403 Forbidden` token misrouting. | Forge and signing configuration inside local Tauri client. | Host `ByoProxyInjected` egress proxy redacts secrets and enforces `Cedar` repo allowlists. |
| **Denial of Service** | Heavy hunk recomputation on large monorepos or custom worktrees stalls UI. | Rust backend with filesystem watcher separation. | Incremental CoW worktree snapshots and `jj`-style lazy diff indexing inside `srx-vcs`. |
| **Elevation of Privilege** | WebView RCE (`CVE-2026-45261`) pivots into host desktop user privileges. | Navigation hardening in `0.19.7+`; local commands still run unsandboxed. | Eliminate privileged main-window WebView; confine untrusted previews inside `srx-webview` jails. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **PR-body link triggers WebView RCE (`CVE-2026-45261`)** | Critical | Low | Host desktop credentials and repos exposed when viewing untrusted PR. | Navigation policy block or anomalous child process spawn. | Remove WebView from PR viewer; render markdown natively in `gpui`/`Ratatui`. |
| **Concurrent agent builds collide in one folder** | High | High | Corrupted build artifacts, lock errors, and flaky test failures. | Failing parallel compiler or test runner output. | Give every parallel worker an isolated `APFS clonefile` / `FICLONE` CoW worktree. |
| **Bad automatic rebase corrupts stacked branch** | Medium | Medium | Broken stack dependencies or lost hunk assignment. | Conflict alert or failed CI on stacked PR. | Inspect `but oplog` and run `but undo` (in Sharbh, restore `jj` operation log atomically). |
| **`but mcp serve` fails during MCP spec probe** | Medium | Medium | External coding agents lose branch-creation tools mid-session. | Pre-initialization discovery error in agent logs. | Speak dual-mode `2026-07-28` stateless `MCP` + `stdio` fallback inside `srx-mcp`. |
| **Custom worktree or submodule breaks lane math** | Medium | Medium | Missing diffs or stale status indicators inside desktop UI. | Git status mismatch against terminal `git status`. | Delegate edge-case fallback cleanly to `srx-vcs` `git` CLI `Interop` driver. |
| **License audit flags `FSL-1.1-MIT` transitive dep** | High | Low | Blocks `MIT` release compliance or enterprise distribution. | `cargo deny` / license allowlist CI failure. | Keep GitButler strictly excluded; build clean-room `MIT` code in `srx-vcs`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo full-stack developers and small teams who juggle multiple uncommitted fixes in one repo and publish stacked PRs across GitHub, GitLab, or Bitbucket. |
| **Positioning & Messaging** | Visual Virtual Branches desktop client built with Tauri, Rust (`gitbutler-*`), and Svelte. Drag diff hunks into stacked lanes without `git stash` or `git checkout`. |
| **Distribution & Acquisition Channels** | GitHub repo (`gitbutlerapp/gitbutler`, `22,123` stars, `release/0.23.7`), `gitbutler.com` downloads, `but` CLI, `but mcp serve`, and agent lifecycle hook integrations. |
| **Pricing, Packaging & Monetization** | Source-available `FSL-1.1-MIT` local desktop (converts to `MIT` after two years; GitHub reports `NOASSERTION`). Optional hosted PR dashboard carries `Undisclosed` team tier pricing. |
| **Sales Motion & Adoption Loop** | Free local desktop download backed by standard Git objects requires zero server migration. Teams discover stacked PR sync, `but oplog`, and `but mcp serve` organically. |
| **Ecosystem, Partnerships & Moats** | Polished drag-and-drop hunk lane UX, built-in GPG/SSH commit signing, multi-forge stacked PR sync, and early agent hook lane assignment. |
| **Retention, Expansion & Risks** | Visual stacking retains GUI-first Git users. Risks include `CVE-2026-45261` WebView RCE, shared-directory parallel build collisions, `but mcp serve` probe aborts, and `FSL-1.1-MIT` compliance bans. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Target teams blocked by `FSL-1.1-MIT` terms, `CVE-2026-45261` WebView risk, or concurrent build collisions inside one shared directory.
* **Migration and proof-of-value:** Migrate standard Git objects in place to `srx-vcs` `ChangeId` stacks, CoW worktrees, `srx-mcp`, and `Refinery` (`ADR-0002`, `FF-001` through `FF-006`).
* **Counter-messaging:** Deliver clean-room `MIT` stacked diffs natively inside `srx-ui` (`gpui` and `Ratatui`) with zero main-window WebView, isolated parallel builds, and `srx-oracle` verification.

---

## How Sharbh Surpasses or Uses This

### What Makes GitButler Effective Today

* Makes hunk-level assignment and automatic stacked branches intuitive through drag-and-drop lanes.
* Connects branch state directly to AI agents via `but` CLI and `but mcp serve`.

### How Sharbh Outperforms or Uses It

* **True parallel isolation (`srx-vcs`):** Pairs `jj` `ChangeId` stacked diffs (`gix` / `libgit2` + `git` CLI `Interop`) with instant `APFS clonefile` / Linux `FICLONE` CoW worktrees so parallel agents compile and test without directory collisions (`ADR-0002`, `FF-001`..`FF-006`).
* **Pure `MIT` Rust without WebView bloat:** Renders stacked diffs natively inside `srx-ui` (`gpui` / `Ratatui`) with zero `libwebkit*`/`libgtk*`/`WebView2` inside the main window — eliminating `CVE-2026-45261`-class WebView PR-body RCE completely.
* **Integrated `Refinery` & `srx-oracle`:** Validates every stacked branch through blind holdouts before sequential merge. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* `FSL-1.1-MIT` source-available restrictions inside core VCS crates.
* Single working-directory multiplexing that breaks concurrent agent builds and test runs.
* Rendering untrusted PR markdown inside a privileged desktop WebView.

---

## Primary Sources

* [GitButler GitHub Repository](https://github.com/gitbutlerapp/gitbutler)
* [GitButler Official Documentation](https://docs.gitbutler.com)
* [GitButler Releases](https://github.com/gitbutlerapp/gitbutler/releases)
* [GitButler Issues (`but mcp serve`)](https://github.com/gitbutlerapp/gitbutler/issues)

---

## Cross-References

* [Jujutsu (`jj`) Dossier](../jujutsu/README.md)
* [Git 3.0 Dossier](../git-3-0/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# GitButler

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [gitbutlerapp/gitbutler](https://github.com/gitbutlerapp/gitbutler) | [gitbutler.com](https://gitbutler.com)
* **Access & License:** Source-available (**FSL-1.1-MIT**, converts to **MIT** after 2 years; GitHub classifier reports `NOASSERTION`)
* **Language / Stack:** **Tauri** desktop shell + **Rust** core (`gitbutler-*` crates) + **Svelte** frontend + `but` CLI + `but mcp serve`
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gitbutlerapp/gitbutler` | SPDX `NOASSERTION` | release `release/0.23.6` | stars `22,112` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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
* **License note (`FSL-1.1-MIT`):** GitHub `/license` returns `NOASSERTION` because `FSL-1.1-MIT` carries a 2-year non-compete delay before reverting to `MIT` — excluding code copying into Sharbh's `MIT` core.

---

## Core Concepts and Technical Mechanisms

* **Virtual Branches engine:** Keeps multiple independent branches applied simultaneously inside one working directory. Developers drag individual diff hunks or lines between lanes without running `git stash`, `git checkout`, or manual cherry-picks.
* **Automatic branch stacking:** Re-bases dependent virtual branches automatically atop updated upstream target branches, removing manual reflog recovery steps.
* **Tauri + Rust + Svelte split:** Runs Git state, filesystem watchers, and virtual branch integration inside Rust crates while rendering reactive hunk lanes in a Svelte WebView frontend.
* **`but` CLI and MCP bridge:** Lets terminal scripts and AI coding agents read virtual branch state and trigger structured commits via `but mcp serve` without touching raw Git plumbing.
* **Git-compatible storage:** Persists real Git objects and commits beneath the hood so teammates continue using standard Git, GitHub PRs, and CI with zero server migration.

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

* **Non-permissive license (`FSL-1.1-MIT`):** Zero crates or source code can enter Sharbh's `MIT` core.
* **Shared working directory vs. parallel agent builds:** Virtual branches multiplex edits inside *one* directory, which causes compiler/build-cache and test collisions when multiple autonomous agents run builds simultaneously.
* **WebView attack surface:** Rendering untrusted PR content inside Tauri WebView introduces browser-class XSS/navigation risks (`CVE-2026-45261`).
* **No embedded code editor, sandbox, or oracle:** Delegates editing, OS confinement, and blind verification to external tools.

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

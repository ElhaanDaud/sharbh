# Parallel Code

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/johannesjo/parallel-code` (`https://parallelcode.app`, 1,131 stars, 8 curated lists)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript**, **Electron**, **SolidJS**, **Git worktrees**, wrapped CLI agents
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `johannesjo/parallel-code` | SPDX `MIT` | release `v6.0.1` | stars `1,131` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop-driven orchestration of external agent CLIs only. |
| **TUI** | None | No SSH or headless terminal multiplexer interface. |
| **Desktop GUI** | Native (Electron) | Cross-platform desktop app for macOS and Linux; no Windows focus noted. |
| **IDE** | None | Provides diff review and inline comments, not a full code editor or LSP client. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Isolated Git worktrees:** Each task creates a new Git branch and worktree folder. Shared ignored folders such as `node_modules` link automatically to save disk space.
* **State-sorted task board:** A central dashboard sorts tasks by attention state: `Needs you`, `Stopped`, `Working`, and `In pull request`.
* **Fast keyboard switch:** `Ctrl+Tab` cycles across active agent sessions for rapid human checks.
* **Inline diff review and tours:** Users inspect diffs against the base branch, add line comments routed back to the agent, or request a change tour.
* **One-click merge or discard:** Finished tasks merge locally, push for a pull request, or delete the worktree in one action.
* **Multi-CLI support:** Runs Claude Code, Codex CLI, Gemini CLI, OpenCode, and Copilot CLI side by side.

---

## Architectural Trade-offs and Limitations

* **Electron RAM overhead:** Bundled Chromium and Node.js add heavy base memory cost for what is essentially a worktree and diff manager.
* **No persistent headless daemon:** Tasks tie tightly to the desktop app lifecycle instead of an independent multi-surface daemon.
* **Desktop-only footprint:** Excludes TUI, Web, Mobile, Tablet, TV, and Windows parity.
* **Symlinked dependency risk:** Symlinks for `node_modules` let parallel agents mutate shared package caches and break sibling builds.
* **No sandbox or proof plane:** External CLIs run with host permissions and lack `Cedar` policies, OS isolation, and blind `srx-oracle` checks.

---

## How Sharbh Surpasses or Uses This

### What Makes Parallel Code Effective Today

* Makes parallel Git worktrees approachable with automatic branch setup, linked dependency folders, and one-click merge or discard.
* Sorts tasks by human attention (`Needs you`, `Stopped`, `Working`, `In pull request`) with fast keyboard switch keys.
* Closes the review loop with inline diff comments sent back to the agent and guided change tours.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Sub-15 MB daemon core:** `srxd` and `srx-vcs` replace Electron with native Rust and instant copy-on-write worktrees (`reflink`/APFS clone) without mutable symlinks.
* **Crash-isolated lifetimes:** `srx-pty` keeps live agents alive across UI closes, crashes, and upgrades.
* **Six-surface review loop:** Inline diff comments, `ChangeId` stacked diffs, and change tours work on CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.
* **Isolated verification:** Disposable sandboxed workers, `Cedar` policies, and blind `srx-oracle` checks prevent cross-worktree contamination and bad merges.

### Structural Weaknesses Sharbh Refuses to Inherit

* Electron/Chromium overhead for local worktree management and diff inspection.
* Mutable shared symlink caches that risk race conditions across parallel agent builds.
* Desktop-locked architecture with zero TUI, Web, Mobile, Tablet, or TV support.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Parallel Code.

---

## Cross-References

* [dmux Dossier](../dmux/README.md)
* [Claude Squad Dossier](../claude-squad/README.md)
* [Orca Dossier](../orca/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

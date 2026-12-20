# Herdr

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** `https://github.com/herdrdev/herdr` (companion repos: `herdrdev/herdr-core`, `herdrdev/herdr-app`, `sheprd-labs/sheprd`, `persiyanov/herdr-reviewr`)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** background runtime (`herdr-core` / `hc`), **Ratatui** TUI client, native desktop shell (`herdr-app`), socket and CLI API
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `herdrdev/herdr` | SPDX `Apache-2.0` | release `v0.9.5` | stars `55,973` | pushed `2026-12-05` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Provides `herdr` and `hc` commands to spawn panes, send prompts, wait on state, and script sessions. |
| **TUI** | Full | Ratatui interface with tmux-style keys, split panes, workspaces, and multi-host SSH views. |
| **Desktop GUI** | Companion | Separate `herdr-app` desktop client and independent **Sheprd** Rust/GPUI workspace attach to `herdr-core`. |
| **IDE** | None | No integrated code editor, Tree-sitter index, or LSP client. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Persistent background runtime:** `herdr-core` owns PTYs and agent processes outside client windows. Sessions survive closed terminals, dropped SSH links, and restarts.
* **Agent lifecycle states:** A sidebar marks each pane as `working`, `blocked`, or `idle`. Alerts show when an agent requests input or permission approval.
* **Agent-native socket API:** Agents call the CLI and local socket API to spawn peer panes. They also wait on blocks and exchange prompts.
* **Multi-host SSH views:** One TUI aggregates local panes and remote SSH sessions inside grouped workspaces.
* **Companion GUI clients:** **Sheprd** (formerly Herdr UI) connects to `herdr-core` as a Rust and GPUI desktop client with sidebar layouts and Git worktree views.
* **Plugin ecosystem:** Repositories under the `herdr-plugin` topic extend panes. For example, `persiyanov/herdr-reviewr` adds a syntax-colored diff pane for line comments sent back to the agent.

---

## Architectural Trade-offs and Limitations

* **Fragmented client stack:** Process ownership, TUI, `herdr-app`, **Sheprd**, and plugins live in separate repos with uneven UX and release cadences.
* **No IDE or VCS core:** Herdr manages terminal panes only. It omits an integrated `ropey` editor, `ChangeId` stacked diffs, and native CoW worktrees.
* **Weak isolation boundary:** Socket API access lacks default-deny `Cedar` capability policies and OS sandbox wrappers per agent pane.
* **No web, mobile, tablet, or TV clients:** Remote supervision requires SSH access to the TUI or a desktop app link.
* **No blind verification loop:** Agent self-report and manual `herdr-reviewr` comments lack blind `srx-oracle` proofs, property tests, or SARIF gates.

---

## How Sharbh Surpasses or Uses This

### What Makes Herdr Effective Today

* Replaces raw `tmux` text streams with an agent-aware Rust daemon that tracks `working`, `blocked`, and `idle` states.
* Exposes a clean CLI and socket API so agents spawn peer panes and coordinate work directly.
* Demonstrates practical community extensions through **Sheprd** and `persiyanov/herdr-reviewr`.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Single `MIT` stack across six surfaces:** Sharbh ships one Rust workspace (`srxd`, `srx`, `srx-ui`) for CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.
* **Hardened crash-isolated PTY daemon:** `srx-pty` (`<15 MB` base RSS) enforces default-deny `Cedar` policies, seccomp or Seatbelt sandboxes, and signed IPC sockets.
* **Built-in review and VCS stack:** `srx-vcs` provides CoW worktrees and `ChangeId` stacked diffs. Native inline review replaces add-on plugins such as `herdr-reviewr`.
* **Typed orchestration DAG:** `srx-kernel` tracks structured Task DAG IR, budgets, approvals, and blind `srx-oracle` checks instead of ad-hoc socket text prompts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Split maintenance across daemon, TUI, desktop shell, third-party GUI clients, and external review plugins.
* Terminal-only scope that forces users to stitch external editors, diff tools, and sandboxes together.
* Unrestricted pane-to-pane socket control without capability-scoped authorization.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Herdr, Sheprd, or `herdr-reviewr`.

---

## Cross-References

* [Zellij Dossier](../zellij/README.md)
* [dmux Dossier](../dmux/README.md)
* [Canario Dossier](../canario/README.md)
* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

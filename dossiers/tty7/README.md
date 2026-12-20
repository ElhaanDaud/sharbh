# tty7

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** `https://github.com/l0ng-ai/tty7`
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Pure **Rust** client-server architecture with **GPUI** GPU frontend, `alacritty_terminal` VT core, and `russh` native SSH/SFTP
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `l0ng-ai/tty7` | SPDX `Apache-2.0` | release `v26.10.0` | stars `1,614` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Exposes `tty7` CLI commands so users and AI agents drive panes programmatically. |
| **TUI** | None | Focused on the GPUI desktop client; no terminal-based multiplexer UI. |
| **Desktop GUI** | Native | Cross-platform Rust and GPUI window backed by a persistent background daemon. |
| **IDE** | None | Provides a multi-line `CmdEditor` for shell prompts, not a source code editor or LSP host. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Session persistence:** A background daemon owns PTYs, shells, and panes. Workspaces survive closed windows and can recover after host reboots.
* **GPU rendering:** Zed `gpui` renders terminal grids while a customized `alacritty_terminal` core parses VT sequences.
* **Native SSH and SFTP:** Pure-Rust `russh` handles remote workspaces, port forwards, and file transfers without external OpenSSH binaries.
* **Agent status tracking:** The UI tracks CLI tools such as Claude Code and Codex with `working`, `needs input`, and `done` badges.
* **Agent conversation fork:** Users split panes and fork active agent sessions. Agents can also script panes through the `tty7` CLI.
* **Command editor:** `CmdEditor` adds multi-line shell input, history ghost text, and explained tab completions.

---

## Architectural Trade-offs and Limitations

* **Terminal workbench scope:** `tty7` excludes a full `ropey` code editor, AST/SCIP index, `ChangeId` stacked diffs, and CoW worktree orchestration.
* **Desktop-only client reach:** Users have no TUI for SSH-only hosts and no Web, Mobile, Tablet, or TV surfaces.
* **Upstream `gpui` dependency:** Visual rendering depends on Zed `gpui` platform evolution and window-system trade-offs.
* **No sandbox policy plane:** Agent panes lack default-deny `Cedar` capability policies, disposable worker sandboxes, and blind `srx-oracle` verification.
* **Limited collaboration:** No CRDT peer review, live audio/voice mode, or P2P multi-user workspace sync.

---

## How Sharbh Surpasses or Uses This

### What Makes tty7 Effective Today

* Separates PTY lifetime from the GUI window with a clean pure-Rust daemon.
* Pairs `gpui` speed and `alacritty_terminal` VT parsing with built-in `russh` SSH and SFTP.
* Adds practical command-entry ergonomics (`CmdEditor`) plus agent state badges and pane scripting.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Full six-surface delivery:** Sharbh drives CLI, TUI, Desktop, Web (`wasm32`), Mobile, Tablet, and TV from one `srxd` daemon and shared `srx-ui` state model.
* **Complete ADE stack:** Sharbh integrates `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, Task DAG IR, and `srx-oracle` proofs in one workspace.
* **Strict `Foundation` trait seams:** Sharbh wraps `alacritty_terminal` and `russh` behind first-party traits so core logic stays independent of one UI or SSH crate.
* **Fail-closed agent isolation:** Disposable sandboxed workers and `Cedar` policies confine agent writes and CLI actions by default.

### Structural Weaknesses Sharbh Refuses to Inherit

* A pure-Rust daemon bound solely to a desktop GUI with zero TUI, Web, or mobile clients.
* Terminal-only workflows that omit code editing, VCS worktrees, stacked diffs, and verification gates.
* Agent pane control APIs that lack capability-scoped authorization policies.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from `tty7`.

---

## Cross-References

* [Alacritty Dossier](../alacritty/README.md)
* [Zed Dossier](../zed/README.md)
* [Canario Dossier](../canario/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Tempest

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/tempestai-dev/tempest` (`tempestai-dev/tempest`, `https://tempestai.dev`)
* **Access & License:** **Open Source** (`Apache-2.0`)
* **Language / Stack:** **Tauri 2** (**Rust** backend, **React 19** / **TypeScript** frontend), **SQLite** (Atlas graph), **D3**, **Hephaestus** sandbox crate
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tempestai-dev/tempest` | SPDX `Apache-2.0` | release `v0.1.25` | stars `204` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Wraps external agent CLIs inside worktrees. No standalone multiplexer CLI. |
| **TUI** | None | No SSH or headless terminal interface. |
| **Desktop GUI** | Native (Tauri 2) | Desktop workspace for parallel agent sessions, diff views, and graph canvas. |
| **IDE** | Partial | Visual knowledge base and session viewer only; no full LSP code editor. |
| **Web** | None | No hosted or `wasm32` browser client. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Parallel Git worktree isolation:** Tempest gives each agent session a dedicated Git branch and worktree to avoid merge collisions.
* **Atlas code-knowledge graph:** A local SQLite database (`.tempest/atlas/atlas.db`) stores shared symbol relations across all active agents. Agents query this graph instead of full file scans.
* **Visual knowledge canvas:** A D3 force-directed graph displays Atlas nodes and local documents (Markdown, PDF, YAML, JSON) linked by `describes` edges.
* **Hephaestus process isolation:** The Rust crate `src-tauri/crates/hephaestus` applies OS limits. It uses Windows Job Objects, macOS Seatbelt (`sandbox-exec`), and Linux `bubblewrap`.
* **Auto-approve flag injection:** Tempest can pass CLI skip-permission flags (`--dangerously-skip-permissions`, `--yolo`, `--dangerously-bypass-approvals-and-sandbox`). Project configs gate this with `allowSkipPermissions` (default `false`).

---

## Architectural Trade-offs and Limitations

* **Permission-skipping risk:** Auto-approve flags strip native CLI safety prompts when enabled. Operators then rely entirely on Hephaestus containment to stop destructive actions.
* **Webview desktop runtime:** Tauri 2 relies on OS WebView engines and React 19, which adds IPC overhead and platform variance.
* **Wrapped CLI dependency:** Tempest drives external CLIs (`Claude Code`, `Codex CLI`, `Gemini CLI`, `Cline`, `Aider`, `Goose`) instead of a native Rust harness.
* **Desktop-only footprint:** Tempest omits SSH TUI, Web, Mobile, Tablet, and TV clients.
* **Missing verification layer:** Tempest lacks `ChangeId` stacked diffs, blinded `srx-oracle` checks, and zero-SaaS P2P collaboration.

---

## How Sharbh Surpasses or Uses This

### What Makes Tempest Effective Today

* Shares a local Atlas code-knowledge graph across parallel agents to cut repeated scans and token use.
* Links user notes and specs straight to code symbols inside a visual graph view.
* Ships cross-platform isolation adapters in `hephaestus` across Windows, macOS, and Linux.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party pure-Rust graph and UI:** Sharbh indexes symbols natively with `SCIP` and Tree-sitter without a React or WebView shell.
* **Fail-closed defaults everywhere:** Sharbh forbids silent skip-permission flags and gates every tool call with `Cedar` policies and OS sandboxes.
* **Native Rust harness (`srx-agent`):** Sharbh runs first-party agent loops directly over `srx-pty` and keeps external CLIs as optional `Interop` targets.
* **Six-surface reach:** Sharbh serves CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV from one `srxd` daemon.

### Structural Weaknesses Sharbh Refuses to Inherit

* Optional skip-permission CLI flag injection that strips tool-level approval gates.
* WebView-based desktop UI overhead across React 19 and Tauri IPC boundaries.
* Primary reliance on third-party CLI agent wrappers rather than a native Rust runtime.

---

## Cross-References

* [Claude Squad Dossier](../claude-squad/README.md)
* [Orca Dossier](../orca/README.md)
* [SCIP Dossier](../scip/README.md)
* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [Bubblewrap Dossier](../bubblewrap/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# CLI Agent Orchestrator (CAO)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/awslabs/cli-agent-orchestrator` (`awslabs/cli-agent-orchestrator`, ~1.5k–2k GitHub stars; PyPI via `uv tool install`)
* **Access & License:** **Open Source** (`Apache-2.0`)
* **Language / Stack:** **Python 3.10+** (`cao-server`, CLI, MCP tools), **`tmux` 3.3+**, WebSocket PTY streaming, local Web UI (`localhost:9889`)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `awslabs/cli-agent-orchestrator` | SPDX `Apache-2.0` | release `v2.6.0` | stars `1,987` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cao-server`, `cao install`, `cao launch`, and `cao session status` manage agent fleets. |
| **TUI** | Partial | Uses raw `tmux` windows and panes rather than a custom rich TUI. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | None | No integrated code editor or LSP client. |
| **Web** | Partial | Local web monitor on `http://localhost:9889` streams PTY views. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Supervisor-worker topology:** A supervisor agent holds architecture context and delegates domain tasks to specialized worker CLI sessions.
* **Isolated `tmux` sessions:** Each supervisor and worker runs inside a dedicated `tmux` window. Operators inspect or attach to any pane directly.
* **`cao-server` control plane:** A local Python server routes commands, tracks session state, and streams PTY output over WebSockets.
* **Three coordination primitives:** CAO exposes **Handoff** (sync wait), **Assign** (parallel async worker), and **Send Message** (direct text) via MCP and HTTP.
* **Provider-neutral CLI reuse:** CAO drives installed CLIs (`Claude Code`, `Kiro CLI`, `Codex`, `GitHub Copilot CLI`, `Cursor CLI`) with their native login state.

---

## Architectural Trade-offs and Limitations

* **Fragile `tmux` IPC:** Pane scraping and keystroke injection break when prompt layouts or rich TUI screens change.
* **Python and `tmux` prerequisites:** Operators must install Python 3.10+, `uv`, `tmux` 3.3+, and each target CLI before first run.
* **No filesystem or OS isolation:** Multiple workers in one checkout risk concurrent file collisions without automatic worktrees or kernel sandboxes.
* **No typed policy gate:** Inter-agent delegation lacks `Cedar` capability enforcement, budget caps, and `ChangeId` diff attribution.
* **Local-only web monitor:** Port `9889` serves a basic local view without E2E-encrypted remote access, Mobile, Tablet, or TV layouts.

---

## How Sharbh Surpasses or Uses This

### What Makes CLI Agent Orchestrator Effective Today

* Defines a clear supervisor-worker pattern with three simple MCP verbs (`Handoff`, `Assign`, `Send Message`).
* Lets operators attach straight to any live worker terminal for instant inspection and override.
* Preserves vendor-native authentication across existing coding CLIs.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native typed daemon (`srxd`):** Sharbh replaces Python plus `tmux` keystroke scraping with typed IPC over `srx-pty` and `ACP v2` streams.
* **Single static binary:** `srx` ships with zero Python, `uv`, or `tmux` dependencies and starts in milliseconds.
* **Isolated CoW DAG workers:** Every delegated worker gets its own CoW worktree, `Cedar` policy envelope, and kernel sandbox automatically.
* **Full multi-surface control:** Operators steer supervisor-worker graphs across CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* `tmux` screen scraping and keystroke injection as an inter-agent transport layer.
* Shared working directories with zero automatic worktree or OS sandbox boundaries.
* Multi-runtime install chains that require Python, `uv`, and `tmux` version alignment.

---

## Cross-References

* [dmux Dossier](../dmux/README.md)
* [Claude Squad Dossier](../claude-squad/README.md)
* [MCP Dossier](../mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

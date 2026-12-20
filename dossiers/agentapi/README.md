# AgentAPI

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** `https://github.com/coder/agentapi` (Go binary with embedded web chat UI)
* **Access & License:** **Open Source** (`MIT` per GitHub SPDX API; archived `2026-09-13`)
* **Language / Stack:** **Go** (`lib/termexec`, `lib/screentracker`, `lib/httpapi`) plus embedded **Next.js** web UI
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `coder/agentapi` | SPDX `MIT` | release `v0.12.2` | stars `1,493` | pushed `2026-09-13` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launches a local HTTP server that wraps target CLI agent binaries. |
| **TUI** | None | No native terminal client. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | None | No embedded IDE extension. |
| **Web** | Partial | Embedded Next.js chat interface served at `http://localhost:3284/chat`. |
| **Mobile** | None | No native iOS or Android client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No wallboard view. |

---

## Core Concepts and Technical Mechanisms

* **Unified HTTP facade:** AgentAPI exposes one OpenAPI-backed HTTP interface across disparate CLI agents. It wraps Claude Code, Aider, Goose, Codex, Gemini, and Amp.
* **In-memory terminal emulation:** `lib/termexec` runs each CLI agent inside a virtual terminal. Inbound HTTP requests translate into simulated terminal keystrokes.
* **Screen-state parser:** `lib/screentracker` reads rendered terminal buffers to detect turn completion. It extracts assistant output as structured chat messages.
* **Embedded chat UI:** A bundled Next.js frontend compiles into the Go binary. Users inspect messages from any local browser without extra installs.
* **Automation bridge:** MCP servers, CI scripts, and review bots delegate tasks through simple HTTP calls instead of custom PTY code.

---

## Architectural Trade-offs and Limitations

* **Fragile screen scrape:** Terminal buffer heuristics break whenever an agent updates colors, spinners, or TUI layout.
* **Lost structured metadata:** Text-grid translation discards structured tool calls, token counts, and diffs.
* **No crash-isolated persistence:** A restart of the `agentapi` process tears down attached virtual terminals and loses state.
* **Minimal auth posture:** Loopback HTTP defaults lack fine-grained capability policy or `Cedar` rules for untrusted callers.
* **Go plus Next.js payload:** A bundled web stack inflates binary size and leaves no SSH TUI or native desktop client.

---

## How Sharbh Surpasses or Uses This

### What Makes AgentAPI Effective Today

* Exposes a single clean HTTP and OpenAPI contract in front of many closed and open CLI agents.
* Ships zero-dependency local web chat inside one compiled binary.
* Simplifies MCP delegation and pull-request bot automation.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native structured protocol:** Sharbh uses `ACP v2` and `MCP` natively for typed events, tool calls, token usage, and cancellations.
* **First-party Rust adapter fallback:** For legacy PTY-only tools, `srx-pty` isolates sessions in `srxd` with strict timeout and signal control.
* **Fail-closed capability API:** `srxd` authenticates local Unix sockets and remote `WebTransport` clients with `Cedar` policy checks.
* **Full ADE control surface:** Typed session APIs power CLI, TUI, Desktop GUI, Web, Mobile, Tablet, and TV simultaneously.

### Structural Weaknesses Sharbh Refuses to Inherit

* Screen-scraped keystroke bridges as the primary agent transport protocol.
* Loss of structured tool-call, error, and token telemetry inside flat terminal text.
* Unauthenticated HTTP endpoints that permit arbitrary prompt injection from local processes.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

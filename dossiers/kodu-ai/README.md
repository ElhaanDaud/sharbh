# Kodu AI

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [kodu-ai/claude-coder](https://github.com/kodu-ai/claude-coder)
* **Access & License:** Open-source extension (**`MIT`** claimed in docs; GitHub SPDX reports **`NOASSERTION`** — stalled upstream since `2025-04-30`)
* **Language / Stack:** **TypeScript** / **VS Code extension host** runtime
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Kodu AI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kodu-ai/claude-coder` | SPDX `NOASSERTION` | stars `5,184` | pushed `2025-04-30` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Kodu AI (`kodu-ai/claude-coder`) delivers an autonomous Claude-focused coding-agent loop inside the **VS Code extension host**, coordinating file edits, terminal invocations, and multi-step prompts within one VS Code window.

* **In-extension autonomous loop:** Drives multi-turn file editing, diff application, and shell commands via VS Code extension APIs rather than a standalone CLI daemon.
* **Anthropic Claude orientation:** Targets Anthropic Claude models (BYO keys or Kodu-managed credits/tokens) inside sidebar webviews.
* **Interactive approval prompts:** Surfaces tool-execution approvals and file diff reviews inside VS Code UI panels.
* **Workspace-trust gating:** Relies on VS Code's `Workspaces: Manage Workspace Trust` security boundary before enabling workspace edits.
* **Early Open VSX distribution:** Published extension builds through Open VSX and VS Code Marketplace channels during the 2024–2025 agent wave.
* **No headless CLI or SSH daemon:** Requires a live Electron VS Code window; cannot run unattended on headless servers or CI nodes.
* **No Git worktree orchestration:** Mutates the active editor checkout directly without isolated parallel CoW worktrees.
* **Stalled maintenance since April 2025:** Last repository push dates to `2025-04-30`—over 19 months without active commits as of December 2026.
* **Ecosystem migration:** Users largely moved toward the official **Claude Code** VS Code extension or actively maintained open-source forks such as **Cline**.
* **Distinct from similarly named tools:** Completely unrelated to `ikamensh/kodo` (Python orchestrator), `Kodo-IDE/Kodo` (`.NET`, `GPL-3.0`), and `OpenKodo/openkodo`.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Not shipped | Runs strictly inside the VS Code extension host. |
| TUI | Not shipped | No terminal UI. |
| Desktop GUI | Not shipped | Depends on host VS Code desktop window. |
| IDE | Primary (stalled) | TypeScript VS Code extension (`kodu-ai/claude-coder`). |
| Web | Not shipped | No standalone hosted web IDE. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Extension debugging:** Troubleshoots via VS Code `Developer: Show Logs` output channels and `Developer: Reload Window`.
* **Stall causes:** Frequently hangs on HTTP `429` rate limits, oversized context payloads, or stale API/credit auth tokens.
* **Name disambiguation:** Separate from `ikamensh/kodo`, `Kodo-IDE/Kodo`, and `OpenKodo/openkodo`.

---

## Architecture

```mermaid
flowchart LR
    Dev["VS Code User"] --> Host["VS Code Extension Host (Electron / Node)"]
    Host --> Ext["kodu-ai/claude-coder (Stalled Apr 2025)"]
    Ext --> API["Anthropic Claude API / Credit Service"]
    Ext --> Editor["Active Checkout Buffers & Terminal"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption & stagnation baseline:** Holds `5,184` GitHub stars with zero pushes since **`2025-04-30`** (>19 months dormant as of December 2026).
* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, completion-latency, or SWE-bench scores (`unmeasured` VS Code extension-host overhead).
* **SPDX clarity:** GitHub reports `NOASSERTION` (`0` Cargo-compatible Rust crates).

---

## Architectural Trade-offs, Security & User Pain Points

* **Stalled and aging repository:** Dormant since April 2025—missing modern Claude API features, MCP updates, and dependency security fixes.
* **Locked to Electron VS Code host:** Cannot operate headless over SSH, in terminal-only sessions, or across mobile/tablet surfaces.
* **Rate-limit & context-overload stalls:** Oversized repo reads and `429` retries hang sidebar sessions without persistent SQLite circuit breakers.
* **Direct checkout mutation risk:** Edits the user's primary working tree directly without CoW worktree isolation or atomic rollback checkpoints.
* **Ambiguous SPDX metadata:** `NOASSERTION` requires manual license review before touching any code.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Early accessible demonstration of sidebar autonomous coding loops inside VS Code with visual diff approvals.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes stalled `kodu-ai/claude-coder` completely from its `MIT` workspace and Cargo graph.
* **Pure-Rust headless + GUI engine:** `srx-agent` executes directly over `ropey` + `tree-sitter` buffers, crash-isolated `srx-pty`, APFS/FICLONE CoW worktrees, and `srx-sandbox` confinement with zero VS Code dependency.
* **Circuit-broken multi-provider loop:** Replaces silent extension hangs with `5` persistent SQLite circuit breakers and multi-provider routing via `srx-llm`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Tying core agent execution to VS Code's Electron extension-host lifecycle.
* Depending on dormant extensions stalled since April 2025 with `NOASSERTION` SPDX metadata.
* Mutating primary checkouts directly without worktree isolation.

---

## Primary Sources

* [kodu-ai/claude-coder GitHub repository](https://github.com/kodu-ai/claude-coder)
* [Kodu extension on Open VSX](https://open-vsx.org)
* [Cline actively maintained alternative](https://github.com/cline/cline)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 19)
* [Kodo Dossier (`ikamensh/kodo`)](../kodo/README.md)
* [Kodo IDE Dossier (`Kodo-IDE/Kodo`)](../kodo-ide/README.md)
* [Design Directory Index](../README.md)

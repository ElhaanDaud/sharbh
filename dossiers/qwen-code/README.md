# Qwen Code (`QwenLM/qwen-code`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [QwenLM/qwen-code](https://github.com/QwenLM/qwen-code)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** TypeScript and Node.js monorepo (forked from Gemini CLI; `packages/cli`, `packages/core`, `packages/acp-bridge`, `packages/sdk-typescript`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Qwen Code**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `QwenLM/qwen-code` | SPDX `Apache-2.0` | release `sdk-typescript-v0.1.58` | stars `31,493` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Qwen Code (`sdk-typescript-v0.1.58`) is Alibaba/Qwen's `Apache-2.0` multi-model terminal coding agent and daemon forked from Gemini CLI, spanning interactive Ink TUI sessions and a persistent `qwen serve` `ACP` bridge.

* **Persistent `qwen serve` daemon:** Runs as a long-lived HTTP + SSE background service letting VS Code, JetBrains, Zed, browser clients, and SDKs share active coding sessions.
* **Session multiplexing (`packages/acp-bridge`):** Multiplexes multiple HTTP clients over one workspace `ACP` child process using `MultiClientPermissionMediator`, `BridgeFileSystem`, and sequential `promptQueue` locking.
* **Multi-transport `MCP` client (`mcp-client.ts`):** Discovers and validates tools across `stdio`, SSE, and Streamable HTTP with `DiscoveredMCPTool` permission boundaries and explicit `qwen mcp approve` trust gating.
* **Layered sandbox backends:** Integrates container runtimes (`Docker`, `Podman`, `gVisor`, `LXC`, `OpenSandbox` code interpreters) and macOS `Seatbelt` alongside `--safe-mode` flags.
* **Multi-provider routing:** Supports `Qwen`, `OpenAI`, `Anthropic`, and `Gemini` model APIs rather than locking exclusively to Qwen endpoints.
* **Hub-and-spoke subagents:** Declares specialized subagent roles inside `.qwen/agents/` alongside auto-memory, LSP context, and sandboxed Git worktrees.
* **Built-in compaction commands:** Exposes `/compress` and `/compress-fast` slash commands to trim long sessions without restarting workspaces.
* **Full multi-surface suite:** Ships `qwen` CLI, Ink TUI, Desktop App (macOS/Windows/Linux), Web UI, and IDE extensions (VS Code, JetBrains, Zed).

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `qwen` interactive CLI, `qwen serve` daemon, and `qwen mcp approve` trust commands. |
| TUI | Full | Ink-based interactive terminal UI with subagents, compaction, and streaming tool approvals. |
| Desktop GUI | Full | Packaged desktop application for macOS, Windows, and Linux. |
| IDE | Full | Official extensions for VS Code, JetBrains, and Zed connecting via `qwen serve` / `ACP`. |
| Web | Full | Companion web session interface backed by `qwen serve` HTTP + SSE. |
| Mobile | None | No official mobile coding IDE. |
| Tablet | None | No official tablet coding IDE. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Daemon command:** `qwen serve` starts the persistent HTTP + SSE multi-client server wrapping `packages/acp-bridge`.
* **MCP trust gate:** `qwen mcp approve` authorizes external MCP servers inside untrusted directories; strict sandbox modes reject unauthorized network MCP configs outright.
* **Compaction slash commands:** `/compress` and `/compress-fast` summarize active session history inside long coding tasks.
* **Safe execution flag:** `--safe-mode` tightens tool execution permissions and blocks risky commands outside sandboxes.

---

## Architecture

```mermaid
flowchart LR
  User["BYO-Subscription User"] --> Gate["srx-sandbox + AgentPolicyGate (Cedar)"]
  Gate --> ACP["stdio ACP Escape Hatch (No Second HTTP Daemon)"]
  ACP --> Qwen["External Qwen Code (Node.js / Gemini CLI Fork)"]
  Alt["Native Sharbh srx-agent + srx-llm"] --> Model["Qwen Cloud API / Local mistral.rs / llama-server / mlx-lm"]
```

* Keeping `qwen-code` out-of-process behind `stdio` `ACP` prevents running a second Node.js HTTP+SSE daemon beside `srxd`, while native `srx-llm` executes Qwen weights directly.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `31,493` GitHub stars, release `sdk-typescript-v0.1.58`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`QwenLM/qwen-code`).
* **Runtime class:** TypeScript/Node.js monorepo (`packages/cli`, `packages/core`, `packages/acp-bridge`, `packages/sdk-typescript`).
* **Benchmark note:** Sharbh contains no measured idle-RSS or latency comparison between `qwen serve` (Node.js HTTP/SSE) and `srxd` (pure-Rust UDS).

---

## Architectural Trade-offs, Security & User Pain Points

* **Node.js runtime weight:** Cannot link into Sharbh's pure-Rust workspace; spawning `qwen serve` adds a second persistent JS daemon alongside `srxd`.
* **Gemini CLI fork debt:** Tracking upstream Gemini CLI refactors creates ongoing TypeScript maintenance churn and prompt drift.
* **HTTP+SSE local attack surface:** Exposing a local HTTP+SSE daemon broadens same-user IPC exposure compared with partitioned peer-credentialed Unix sockets.
* **Model-specific tuning:** Default prompts and tool-schema sanitizers cater heavily to Qwen API quirks rather than vendor-neutral local models.
* **No unified blind oracle:** Lacks Sharbh's `srx-oracle` holdout isolation, Refinery queue, and SQLite circuit breakers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Permissive `Apache-2.0` multi-model CLI offering a dedicated `packages/acp-bridge`, `qwen serve` session multiplexer, `qwen mcp approve` trust gating, and broad sandbox options.
* Thoughtful `/compress` and `/compress-fast` compaction ergonomics plus multi-IDE reach.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop`:** Attached strictly out-of-process via `stdio` `ACP` behind `AgentPolicyGate`, `srx-sandbox`, and the host egress proxy — zero Node.js inside core.
* **Direct pure-Rust Qwen execution:** Runs Qwen cloud APIs or local quantized Qwen weights natively through `srx-llm` (`mistral.rs`, `llama-server`, `mlx-lm`) and `srx-agent`.
* **Single UDS control plane:** Replaces `qwen serve` HTTP/SSE with Sharbh's single peer-credentialed, capability-tokened Unix-socket `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No second Node.js HTTP/SSE daemon running beside `srxd`.
* No Gemini CLI TypeScript fork churn inside Sharbh's primary pure-Rust execution engine.
* No untrusted network MCP servers sneaking past sandbox trust policies.

---

## Primary Sources

* [QwenLM/qwen-code GitHub repository](https://github.com/QwenLM/qwen-code)
* [Qwen Code documentation](https://qwen.ai/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

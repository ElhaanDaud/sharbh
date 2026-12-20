# Qwen Code (`QwenLM/qwen-code`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [QwenLM/qwen-code](https://github.com/QwenLM/qwen-code)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript / Node.js** monorepo (forked from Gemini CLI; `packages/cli`, `packages/core`, `packages/acp-bridge`, `packages/sdk-typescript`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Qwen Code**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `QwenLM/qwen-code` | SPDX `Apache-2.0` | release `sdk-typescript-v0.1.58` | stars `31,493` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Dual runtime & `qwen serve` ACP daemon:** Runs interactively via CLI/Ink TUI or as a `qwen serve` daemon exposing **ACP** wrapped in an **HTTP + SSE** control plane (`packages/acp-bridge`).
* **Multi-model MCP & inherited sandboxing:** Supports Qwen, OpenAI, Anthropic, and Gemini APIs; native **MCP** client (`mcp-client.ts` over stdio/SSE/Streamable HTTP with `DiscoveredMCPTool` permission boundaries); **Docker/Podman/gVisor/LXC** or macOS **Seatbelt** sandboxing; hub-and-spoke subagents (`.qwen/agents/`); and `/compress`/`/compress-fast` compaction.

### Surfaces and Unofficial / Power-User Variations
* **CLI and desktop apps:** Ships the `qwen` CLI alongside a Desktop App for macOS, Windows, and Linux.
* **Web and IDE extensions:** Provides a Web UI plus extensions for VS Code, JetBrains, and Zed.
* **Key workflows:** Includes subagents, agent teams, auto-memory, LSP integration, and sandboxed Git worktrees.

---

## Architectural Trade-offs & Limitations

* **Node.js/TypeScript runtime dependency:** Cannot link directly into Sharbh's pure-Rust workspace; carries Gemini CLI fork maintenance debt and Alibaba/Qwen-specific prompt tuning.
* **HTTP+SSE daemon surface:** `qwen serve` introduces an extra local JS daemon process compared to Sharbh's single authenticated Unix-socket `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Apache-2.0 multi-model CLI shipping a dedicated `packages/acp-bridge` and `qwen serve` daemon with gVisor/LXC/Docker/Seatbelt sandbox options and MCP permission scoping.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Invoked out of process behind Sharbh's stdio **ACP** adapter layer, `AgentPolicyGate`, and `srx-sandbox` egress proxies — zero Node.js inside core.
* **Direct Qwen model execution in pure Rust:** Runs Qwen cloud APIs or local quantized Qwen weights natively via `srx-llm` (`mistral.rs` / `llama-server` / `mlx-lm`) and `srx-agent` with no forked JS daemon.

### Structural Weaknesses Sharbh Refuses to Inherit
* Running a second Node.js HTTP/SSE daemon alongside `srxd`.
* Inheriting Gemini CLI TypeScript fork churn inside Sharbh's primary execution engine.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

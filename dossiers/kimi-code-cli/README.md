# Kimi Code CLI

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [MoonshotAI/kimi-cli](https://github.com/MoonshotAI/kimi-cli)
* **Access & License:** Open-source, **Apache-2.0** *(verified via GitHub SPDX API; archived `2026-09-22`)*
* **Language / Stack:** Node.js / TypeScript
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kimi Code CLI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `MoonshotAI/kimi-cli` | SPDX `Apache-2.0` | release `1.52.0` | stars `11,373` | pushed `2026-09-22` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* Provides an MIT-licensed terminal coding agent speaking **ACP** for editor/ADE attachment alongside **MCP** tool hosting and scoped **subagents**.
* Tuned around Kimi model endpoints for multi-step repository exploration and command execution.

### Surfaces and Unofficial / Power-User Variations
* **CLI and TUI:** Ships a terminal CLI and TUI for interactive sessions.
* **Desktop, web, and IDE:** Provides a Desktop App, a Web interface, and IDE integrations for VS Code and ACP.
* **Long-context workflows:** Supports context windows of `1M+` tokens for repository tasks.

---

## Architectural Trade-offs & Limitations

* **Node.js / TypeScript runtime:** Cannot link into Sharbh's pure-Rust workspace and adds a separate Node process per active session.
* **Model-vendor orientation & external sandbox boundary:** Optimized primarily for Kimi API routing and lacks Sharbh's integrated `srx-sandbox`, Task DAG IR, CoW worktree control plane, and Refinery merge queue.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* MIT-licensed CLI implementing standard **ACP**, **MCP**, and subagent workflows for Kimi-family model users.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Attached out of process over stdio **ACP** behind `srx-sandbox` and `AgentPolicyGate`, keeping Node.js outside Sharbh's core.
* **Pure-Rust primary runtime:** Sharbh executes compatible Kimi endpoints or local open-weight models directly through `srx-agent` and `srx-llm` with full `Cedar` policy, CoW worktrees, and `srx-oracle` gating.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding a Node.js vendor-CLI runtime inside a pure-Rust ADE core.
* Unbounded CLI tool execution lacking kernel-level `Landlock`/`seccomp`/microVM isolation.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

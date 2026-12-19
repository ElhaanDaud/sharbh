# ACP (Zed/JetBrains)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Apache-2.0**
* **Language / Stack:** JSON-RPC 2.0 stdio/WS (v1 stable, v2 draft)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **ACP** (Zed/JetBrains)

---

## Core Concepts & Technical Mechanisms

The Agent Client Protocol (ACP) was launched by Zed Industries (August 2025) and is jointly governed by Zed and JetBrains (`Apache-2.0`). It sits orthogonal to MCP: whereas MCP connects agents inward to tools and data, **ACP connects coding agents outward to the ADE UI**, editor buffers, diffs, terminal views, and permission prompts.

* **Core session lifecycle:** Uses JSON-RPC 2.0 over line-delimited `stdio` (or HTTP/WebSockets for remote agents) with methods including `initialize`, `session/new`, `session/prompt`, and streaming `session/update` events.
* **ACP Registry:** Enables cross-editor discovery and distribution of external CLI coding agents (Claude Code, Codex CLI, Gemini CLI, OpenCode, Kimi CLI, etc.) without custom per-editor adapters.
* **Protocol roadmap:** **v1** is stable for single-session interactive turns, diffs, and approval prompts; **v2 drafts** expand to background tasks, subagents, and structured multi-step plans.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Lightweight JSON-RPC 2.0 framed transport orchestrated inside `ade-daemon` / `ade-agent-worker`.
* **Licensing & supply-chain posture:** **Apache-2.0**; clean-room compatible with Sharbh's `MIT OR Apache-2.0` core.
* **Younger standard:** Less mature than LSP and MCP; v2 draft fields for background subagents and plans are still stabilizing, and some legacy CLI agents still need thin adapter shims if they lack native ACP support.
* **Posture boundary:** External CLI agents invoked over ACP are **optional BYO-subscription escape hatches**, never Sharbh's primary native Rust agent runtime.
* **Verdict rationale:** Standard ADE-to-agent contract (also powers optional BYO-subscription CLI escape hatches).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Eliminates brittle per-agent UI plugins and PTY screen-scraping for diff previews, structured session histories, and permission prompts.
* Joint Zed/JetBrains governance plus the ACP Registry establish a credible cross-ADE contract for both first-party and external agents.

### How Sharbh Outperforms or Uses It
* **Native contract for Sharbh's own `ade-agent-worker`:** Sharbh's first-party pure-Rust agent loop speaks ACP natively to Swappable Layout Clients (`Ratatui` TUI and GPU desktop clients), guaranteeing feature parity across UI frontends without locking agent logic to any single widget toolkit.
* **Optional BYO-subscription `Interop` bridge:** Allows users to plug in external ACP-speaking CLI agents (behind `Cedar` policy, `ade-sandbox`, and `ade-pty-shim`) when they want to reuse existing vendor subscriptions, while keeping Sharbh's primary engine 100% native Rust.
* **Stable v1 core + isolated v2 adapter:** Pins v1 session semantics while isolating v2 draft extensions (background subagents, Task DAG plans) behind internal Rust enums so draft churn does not destabilize UI clients.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No reliance on screen-scraping external TUIs as primary IPC:** Structured ACP events carry typed diffs, tool intents, and approval requests; OSC 7501/133 supplements legacy CLI processes in PTYs.
* **No bypassing `Cedar` approvals:** External ACP agents cannot auto-approve `Tier 3` destructive commands or expand OS egress tiers through UI callbacks; every permission prompt routes through `ade-daemon`'s immutable kernel policy check.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16A, Section 18)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

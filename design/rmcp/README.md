# `rmcp`

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** Open-source, **Apache-2.0** *(transitioned from MIT under the Model Context Protocol organization)*
* **Language / Stack:** **Rust** (`rmcp` `3.x` / `3.15.x`, **MSRV `1.88.0`**, Tokio async, `rmcp-macros`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`rmcp`** (`modelcontextprotocol/rust-sdk`)

---

## Core Concepts & Technical Mechanisms

`rmcp` is the official Rust SDK for the **Model Context Protocol (MCP)**, providing typed client and server implementations over both local `stdio` and Streamable HTTP transports:

* **Protocol codec & session lifecycle:** Implements JSON-RPC 2.0 MCP capability negotiation, tool/resource/prompt listing, streaming notifications, cancellation, and structured error mapping.
* **`rmcp-macros`:** Procedural macros generating typed JSON Schema tool descriptors and handlers directly from Rust structs and `schemars`.
* **Transport separation:** Runs over child-process `stdin`/`stdout` (standard for local tools) or Streamable HTTP/SSE for remote MCP servers.

---

## Architectural Trade-offs & Limitations

* **MSRV floor driver:** `rmcp 3.15.x` requires **Rust `1.88.0`**, setting Sharbh's workspace-wide MSRV floor (superseding `alacritty_terminal`'s `1.85.0` and `gix`'s `1.82.0`).
* **Spec-churn API breaks:** MCP revisions continue evolving rapidly (auth/OAuth, Streamable HTTP, structured outputs, elicitation), producing breaking changes across `rmcp` minor versions.
* **No built-in policy engine:** `rmcp` encodes and decodes wire messages; it does not enforce `Cedar` authorization, `TrustRank` tainting, double-masking prevention, or sandboxed child-process isolation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Official, Apache-2.0, Tokio-native Rust MCP SDK eliminating hand-rolled JSON-RPC framing and schema derivation boilerplate.
* First-class `stdio` and Streamable HTTP support aligns with Sharbh's external `Interop` strategy for browser QA, memory servers, and SRE tools.

### How Sharbh Outperforms or Uses It
* **Isolated wire-protocol codec behind `ade-mcp-port` trait inside `ade-agent-worker` (`Foundation`):**
  * Contains all `rmcp 3.x` breaking-change churn inside a single adapter crate so `ade-daemon`, `ade-kernel`, and UI layers never import `rmcp` types directly.
  * **Single `AgentPolicyGate` hop (zero duplicate proxy):** Every tool call flowing through `rmcp` crosses **exactly one** `AgentPolicyGate` combining monotonic deny-wins `Cedar` (`cedar_allow AND !cedar_forbid`) and optional OPA checks, tagged with `ade.policy_applied=true` to prevent double masking or double token counting.
  * **Sandboxed child stdio servers:** Local `stdio` MCP servers spawn inside `ade-sandbox` with zero ambient host API keys; URL-based remote MCP endpoints are restricted to user-global trust roots under Sharbh's host egress proxy.
  * **Zero unpinned launchers:** Refuses to auto-spawn `npx -y` or `uvx` MCP commands; requires explicit pinned binary paths or CAS-verified packages.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never exposes raw `rmcp` client types across the whole Sharbh workspace.
* Never builds a duplicate standalone MCP proxy stack alongside `ade-agent-worker`'s single `AgentPolicyGate`.
* Never trusts tool descriptions or tool responses emitted by external MCP servers without `TrustRank` taint tracking.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8B, Section 17.1, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

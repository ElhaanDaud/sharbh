# MCP (AAIF)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Apache-2.0**
* **Language / Stack:** JSON-RPC stdio / Streamable HTTP
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **MCP** (AAIF)

---

## Core Concepts & Technical Mechanisms

The Model Context Protocol (MCP) is the open tool, resource, and prompt bus connecting coding agents inward to external capabilities. Donated by Anthropic to the Linux Foundation's **Agentic AI Foundation (AAIF)** in December 2025 (`Apache-2.0` code/specs, `CC-BY-4.0` general docs).

* **Standardized capability primitives:** Exposes `tools` (callable functions with JSON Schemas), `resources` (read-only context URIs), and `prompts` (parameterized templates) over JSON-RPC 2.0.
* **Transport evolution (2025–2026):** Expanded from local `stdio`-only subprocess pipes to **Streamable HTTP** remote transports with OAuth/authorization hardening.
* **Rust SDK boundary (`rmcp`):** Sharbh uses **`rmcp` `3.15.x`** (`Apache-2.0`, **MSRV `1.88.0`** — driving the workspace MSRV floor) wrapped behind an internal `ade-mcp-port` trait inside `ade-agent-worker`.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Framed JSON-RPC over stdio or Streamable HTTP managed by `ade-agent-worker` (`<40 MB` idle RSS).
* **Licensing & supply-chain posture:** **Apache-2.0** under neutral AAIF governance. Third-party MCP servers vary widely in security hygiene and licensing.
* **Context-window bloat:** Eagerly injecting full JSON schemas for dozens of connected MCP servers burns thousands of tokens before the user types a task — degrading small local LLM accuracy below the ~30% context-fill ceiling.
* **Security & double-proxy hazard:** Uncurated third-party servers risk prompt injection, overly broad shell/FS permissions, or unpinned `npx`/`uvx` supply-chain execution. Remote HTTP MCP egress must pass **exactly one** `AgentPolicyGate` hop (never double-proxy `rmcp` and `agentgateway` policy layers).
* **Verdict rationale:** Default tool protocol with progressive schema disclosure (~50–100 token stubs).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Neutral AAIF governance and broad ecosystem adoption across developer tools, browsers (Playwright/CDP MCP), databases, and cloud services eliminate bespoke per-tool plugins.
* Streamable HTTP supports both zero-network local stdio tools and authenticated remote enterprise tool servers under one spec.

### How Sharbh Outperforms or Uses It
* **Progressive schema disclosure (`~50–100` token stubs):** Advertises lightweight tool stubs initially and expands full JSON Schemas on demand (paired with `llguidance`/`baml-bridge` decoding), preserving scarce context windows on local laptop models.
* **Single `AgentPolicyGate` hop:** Routes tool calls through `ade-mcp-port` wrapped around `rmcp` `3.15.x` with in-process `cedar-policy` evaluation (`forbid`-overrides-`permit`). Remote HTTP egress can hand off to an optional `agentgateway` sidecar stamped with `ade.policy_applied=true` so PII masking, RBAC, and telemetry never double-run.
* **Isolated `3.x` crate boundary:** Wrapping `rmcp` behind internal Sharbh traits prevents upstream breaking releases from leaking across workers.
* **Hardened supply-chain execution:** Forbids unpinned `npx`/`uvx` MCP launchers; verifies local plugin/skill artifacts via `sigstore` offline bundles and CAS file-descriptor execution.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No eager full-schema dump into LLM prompts:** Keeps baseline tool overhead small even when 20+ servers are registered.
* **No ambient host credentials in child MCP processes:** Injects secrets only at the host-side egress proxy for pinned `(scheme, host, path_prefix)` allowlists.
* **No unattributed confused-deputy tool calls:** Tags every tool response with provenance and `TrustRank` so untrusted MCP payloads cannot silently elevate privileges.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16A, Section 17.1, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

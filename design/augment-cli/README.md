# Augment CLI (`@augmentcode/auggie`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Augment Code](https://www.augmentcode.com)
* **Access & License:** **Proprietary** commercial SaaS/token-based license (`SEE LICENSE IN LICENSE.md` on npm)
* **Language / Stack:** **TypeScript / Node.js** (`@augmentcode/auggie` CLI and `@augmentcode/auggie-sdk`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Augment CLI**

---

## Core Concepts & Technical Mechanisms

* **Context Engine over MCP:** Indexes code, dependencies, commit history, and multi-repo relationship graphs locally (`auggie`) or remotely (GitHub App), exposing retrieval directly over **MCP** (`auggie --mcp` or remote HTTPS).
* **Native ACP & parallel subagents:** Provides native **ACP** session support in both CLI and SDK, plus parallel Markdown-defined subagents (`explore`, `plan`, custom `.augment/agents/`).

### Surfaces and Unofficial / Power-User Variations
* **`auggie` CLI and SDK:** Runs interactive terminal sessions, headless automation, native ACP mode, and MCP server exports.
* **Native IDE extensions:** Ships first-party VS Code and JetBrains extensions alongside the `auggie` CLI.
* **Context Engine:** Runs a proprietary engine that indexes 500k files with sub-100ms retrieval latency.

---

## Architectural Trade-offs & Limitations

* **Proprietary backend & metered retrieval pricing:** Closed-source indexing engine incurs ongoing token and retrieval charges outside offline local-first control.
* **No verified built-in OS sandbox:** Public docs recommend external sandboxing for untrusted command execution; Node.js/TS runtime adds overhead.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Decouples its relationship-graph **Context Engine** cleanly behind **MCP** (`auggie --mcp`), letting external agents query multi-repo context while keeping native **ACP** session compatibility.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Connects solely via native **ACP** or attaches Augment's Context Engine as an optional **MCP** tool server behind `AgentPolicyGate` and pinned egress allowlists.
* **Local-first open code index in `srx-index`:** Replaces metered proprietary indexing with pure-Rust **Tree-sitter + SCIP + PageRank + SQLite FTS5 + vector RRF (`k=60`)** (`<30 MB` idle RSS, `Local-Full` offline) and verified `srx-sandbox` confinement.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary, metered cloud context indexing required for basic code navigation.
* Unconfined CLI execution expecting users to bolt on external sandboxes.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

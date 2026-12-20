# Penpot MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [penpot/penpot-mcp](https://github.com/penpot/penpot-mcp)
* **Access & License:** **MPL-2.0** (file-level copyleft; free and self-hostable; incompatible with strict `MIT OR Apache-2.0` source incorporation)
* **Language / Stack:** TypeScript MCP server (`penpot/penpot` `mcp` directory), browser-hosted Penpot MCP Plugin, WebSocket bridge
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Penpot MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `penpot/penpot-mcp` | SPDX `MPL-2.0` | stars `539` | pushed `2026-03-19` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Penpot is a free, self-hostable open-source design platform; its official MCP integration bridges external coding agents into an open Penpot browser session.

* **WebSocket Plugin Bridge:** The browser-hosted Penpot MCP Plugin holds a live WebSocket connection to the local TypeScript MCP server.
* **Plugin API Sandbox Execution:** Agents submit code snippets over MCP that execute inside the Penpot Plugin API sandbox to inspect layers, styles, layout rules, and mutate open design files live.
* **Cross-Platform Self-Hosting:** Runs on both macOS and Linux via standard browsers and self-hosted Penpot instances with zero mandatory third-party cloud lock-in.

---

## Architectural Trade-offs & Limitations

* **Copyleft License Boundary (`MPL-2.0`):** `MPL-2.0` file-level copyleft prevents vendoring, copying, or linking Penpot MCP source directly into Sharbh's `MIT` core.
* **Active Browser Session Requirement:** Because mutations execute inside the Penpot Plugin API sandbox, a live browser tab running Penpot and the connected plugin must stay open — limiting headless CI automation.
* **Arbitrary Generated Code Execution:** Passing LLM-generated JavaScript snippets into the plugin sandbox increases blast radius unless scoped by strict user confirmation and policy gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides a free, self-hostable, open-standards alternative to proprietary Figma workflows on both macOS and Linux.
* Enables live bidirectional canvas reads and edits inside Penpot via a straightforward local WebSocket + MCP bridge.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh connects to a user's running Penpot MCP server strictly across the MCP wire boundary — zero `MPL-2.0` source code, schemas, or TypeScript packages enter Sharbh's Cargo graph or release archive.
* **Bounded execution & authorization:** `Cedar` policies and `AgentPolicyGate` govern which sessions may invoke mutating Penpot Plugin API tools, and the host egress proxy restricts loopback/self-hosted destinations explicitly.
* **Offline independence:** Repositories not using Penpot incur zero runtime cost, and Sharbh's native `.fig`/`.pen` Rust preview surfaces cover headless local inspection without requiring an open browser tab.

### Structural Weaknesses Sharbh Refuses to Inherit
* `MPL-2.0` copyleft code inside an `MIT OR Apache-2.0` core codebase.
* Requiring an open interactive browser tab as a hard prerequisite for agentic design inspection or CI diffs.
* Executing unreviewed LLM-generated scripts inside privileged browser plugin contexts without policy gates.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

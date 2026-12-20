# Penpot MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [penpot/penpot-mcp](https://github.com/penpot/penpot-mcp)
* **Access & License:** Open-source, **MPL-2.0** (file-level copyleft; free and self-hostable; incompatible with strict `MIT` source incorporation)
* **Language / Stack:** TypeScript MCP server (now merged into `penpot/penpot` under `mcp/`), browser-hosted Penpot MCP Plugin, WebSocket bridge
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Penpot MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `penpot/penpot-mcp` | SPDX `MPL-2.0` | stars `539` | pushed `2026-03-19` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Penpot is a self-hostable open-source design platform built on web standards (SVG, CSS Grid/Flexbox). The standalone `penpot/penpot-mcp` repository is **archived** as of `2026-03-19`; official MCP development moved into the main `penpot/penpot` monorepo (`mcp/` directory on the `develop` branch).

* **Monorepo consolidation:** Future updates, bug fixes, and schema changes ship inside `penpot/penpot/tree/develop/mcp` rather than the archived standalone repo.
* **WebSocket plugin bridge:** A browser-hosted Penpot MCP Plugin maintains a live WebSocket connection to the local TypeScript MCP server so AI clients reach open design documents.
* **Plugin API sandbox execution:** MCP tool calls execute inside the Penpot Plugin API JavaScript context to read layers, components, typography, CSS tokens, and layout constraints.
* **Bidirectional design mutation:** Supports both design-to-code inspection and AI-driven edits that create or modify shapes, frames, colors, and design tokens live on the canvas.
* **MCP client compatibility:** Connects standard MCP hosts such as Claude Desktop, Cursor, or Sharbh over stdio or HTTP/SSE transports.
* **Self-hosted privacy:** Works against local Docker or on-premise Penpot instances with zero mandatory third-party cloud lock-in.
* **Open standards data model:** Avoids proprietary binary file formats by representing canvas layouts in SVG-compatible and CSS-aligned structures.
* **Token extraction workflows:** Exports semantic colors, spacing, and typography tokens directly for frontend code generation.
* **Archived standalone boundary:** Read-only archive preserves historical issues and early prototypes while directing integrators to the main monorepo.
* **Cross-platform browser support:** Runs on macOS and Linux inside standard browsers without native platform SDK locks.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Local TypeScript MCP server launched via Node.js/npx inside `penpot/penpot/mcp`. |
| TUI | None | No terminal UI. |
| Desktop GUI | None | Uses web browser UI for Penpot canvas plus plugin side panel. |
| IDE | Partial | Integrates indirectly through external MCP clients (Claude Desktop, Cursor, VS Code MCP hosts). |
| Web | Full | Requires an active Penpot web app session with the MCP Plugin running and connected. |
| Mobile | None | No mobile plugin host or MCP server support. |
| Tablet | None | No tablet plugin workflow. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Upstream migration path:** Active code lives under `https://github.com/penpot/penpot/tree/develop/mcp`; pinning URLs to the archived `penpot/penpot-mcp` repo freezes deployments at `2026-03-19`.
* **Transport and port configuration:** Local MCP server binds a WebSocket bridge port for the browser plugin plus an MCP transport port/stdio stream for the AI client.
* **Browser pairing step:** Users must load the Penpot MCP Plugin URL inside the open Penpot file and trigger connection before tool calls succeed.
* **Community forks:** Several community MCP servers wrap Penpot REST APIs directly for headless reads without requiring the browser plugin, though with narrower mutation coverage.

---

## Architecture

```mermaid
flowchart LR
  Agent["MCP Client (Sharbh srx-mcp)"] --> Server["Penpot MCP Server (TypeScript, penpot/penpot/mcp)"]
  Server --> WS["Local WebSocket Bridge"]
  WS --> Plugin["Penpot MCP Plugin (Browser Sandbox)"]
  Plugin --> API["Penpot Plugin API"]
  API --> Canvas["Open Design File and Tokens"]
```

* Because mutations run through the browser Plugin API, the MCP server acts as a thin protocol relay between the AI client and an active Penpot browser tab.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `539` GitHub stars, pushed `2026-03-19`, status `ARCHIVED`, license `MPL-2.0`.
* **Upstream successor:** Development moved to `penpot/penpot` monorepo (`mcp/` directory).
* **Benchmark note:** No Sharbh-internal latency or token-efficiency benchmark compares Penpot MCP against Figma MCP or headless design parsers.

---

## Architectural Trade-offs, Security & User Pain Points

* **`MPL-2.0` copyleft boundary:** File-level copyleft blocks vendoring, copying, or linking Penpot MCP source code into Sharbh's `MIT` pure-Rust core.
* **Active browser session dependency:** Headless CI/CD pipelines cannot run plugin-backed inspection or mutation because an open browser tab with the connected plugin must remain live.
* **Arbitrary script execution risk:** Passing LLM-generated JavaScript snippets into the Plugin API sandbox widens blast radius without strict user approval and policy scoping.
* **Archived repo drift:** Integrators who track `penpot/penpot-mcp` miss updates merged into `penpot/penpot`.
* **Node.js sidecar footprint:** Running the local TypeScript MCP server requires an external Node.js runtime outside Sharbh's native binary graph.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Delivers a free, self-hostable, open-standards alternative to proprietary Figma workflows on macOS and Linux.
* Enables live bidirectional canvas inspection and design-token generation over standard MCP and WebSocket bridges.
* Consolidation into `penpot/penpot` aligns MCP evolution directly with upstream Plugin API releases.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Connects strictly across the MCP wire boundary to a user-managed Penpot MCP server from `penpot/penpot/mcp`. Zero `MPL-2.0` source or TypeScript dependencies enter Sharbh's `MIT` Cargo graph.
* **Policy-gated mutations:** Enforces `Cedar` policies and `AgentPolicyGate` approvals before invoking mutating Plugin API tools, and restricts host egress proxy targets to loopback or explicit self-hosted URLs.
* **Offline headless independence:** Repos that do not use Penpot pay zero runtime cost; native Rust preview surfaces handle local asset inspection without requiring an open browser tab.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `MPL-2.0` copyleft source code inside Sharbh's `MIT` codebase.
* No mandatory open browser tab for headless CI design checks.
* No unreviewed LLM-generated script execution inside browser plugin contexts without policy gates.

---

## Primary Sources

* [penpot/penpot-mcp archived repository](https://github.com/penpot/penpot-mcp)
* [penpot/penpot main monorepo (mcp/ directory)](https://github.com/penpot/penpot/tree/develop/mcp)
* [Penpot official website](https://penpot.app/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

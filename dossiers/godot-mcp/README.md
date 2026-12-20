# Godot MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Coding-Solo/godot-mcp](https://github.com/Coding-Solo/godot-mcp)
* **Access & License:** Godot Engine **MIT** (June 30, 2026 Foundation policy: no official AI/MCP server; autonomous AI PRs to engine core banned, game-level AI/MCP tooling permitted); `Coding-Solo/godot-mcp` **MIT**; `IvanMurzak/Godot-MCP` **Apache-2.0**; `NPGameDev/godot-mcp-server` **MIT**; `youichi-uda/godot-mcp-pro` mixed (**MIT** plugin plus **Proprietary** commercial backend)
* **Language / Stack:** `Coding-Solo/godot-mcp` (`Node.js`/`TypeScript` `stdio` via `npx`, Godot CLI, `godot_operations.gd` GDScript utility); `IvanMurzak/Godot-MCP` (C# editor addon for Godot 4.3+ `.NET`/Mono, NuGet Roslyn execution, `RQL` query/mutate/schema, local loopback or `GameDev-MCP-Server` relay)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Godot MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Coding-Solo/godot-mcp` | SPDX `MIT` | stars `7,193` | pushed `2026-04-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

With no official Godot Foundation MCP server, game developers rely on third-party permissive bridges spanning headless GDScript CLI workflows and live `.NET` editor `RQL` automation on macOS and Linux.

* **`Coding-Solo/godot-mcp` (`MIT`, external CLI bridge):** Runs over `stdio` via `npx` (`@coding-solo/godot-mcp`) without keeping the Godot editor open, launching the Godot binary plus bundled `godot_operations.gd` scripts.
* **Headless scene and project ops:** Provides ~14 core tools for launching the editor, running projects in debug mode, capturing console errors, creating scenes, adding nodes, loading sprites, and updating Godot 4.4+ UID structures.
* **`IvanMurzak/Godot-MCP` (`Apache-2.0`, in-editor C# addon):** Targets Godot 4.3+ `.NET`/Mono builds, hooking directly into the live running editor with Roslyn dynamic code execution and custom C# tool registration.
* **Unified `RQL` mutation layer:** Exposes `rql-query`, `rql-mutate`, and `rql-schema` alongside tool families for `script`, `game`, `screenshot`, `console`, `reflection`, `runtime-errors`, `session`, and `skills`.
* **Text-native asset friendliness:** Godot stores scenes (`.tscn`) and resources (`.tres`) as readable text files well suited to Git diffs and agentic patching.
* **Relay and loopback flexibility:** `IvanMurzak/Godot-MCP` connects over local loopback or self-hosted `GameDev-MCP-Server` (optional commercial `ai-game.dev` relay exists externally).
* **Engine governance boundary:** Godot Foundation's June 30, 2026 policy bans autonomous AI pull requests to engine core while keeping game-level MCP tooling open.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `Coding-Solo/godot-mcp` invokes Godot CLI headlessly over `stdio` via `npx`. |
| TUI | None | Standard MCP JSON-RPC `stdio` streams and Godot stdout/stderr logs; no TUI. |
| Desktop GUI | Partial | `IvanMurzak/Godot-MCP` operates as an in-editor addon inside the running Godot Desktop Editor. |
| IDE | Full | Attaches as an MCP server to Claude, Cursor, Cline, VS Code, and ACP/MCP hosts. |
| Web | None | No browser-based Godot MCP studio UI (external cloud relays excluded from offline workflows). |
| Mobile | None | No mobile MCP host client. |
| Tablet | None | No tablet MCP host client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Godot binary override:** `GODOT_PATH` selects the target Godot 4.x executable when multiple standard and `.NET` builds coexist on macOS or Linux.
* **Debug launch capture:** Running projects via debug launch tools streams structured stdout/stderr and GDScript parse errors back to the agent loop.
* **UID maintenance (Godot 4.4+):** Exposes utilities to read and update `.uid` resource references after file moves or scene generation.
* **License hygiene split:** Community directory includes mixed-license hybrids such as `youichi-uda/godot-mcp-pro` (`MIT` addon plus proprietary backend); Sharbh defaults strictly to `MIT` and `Apache-2.0` servers.

---

## Architecture

```mermaid
flowchart LR
  Agent["srx-agent"] --> Gate["AgentPolicyGate + Cedar Policy"]
  Gate --> CS["Coding-Solo godot-mcp (stdio / npx / MIT)"]
  Gate --> IM["IvanMurzak Godot-MCP (C# Addon / Apache-2.0)"]
  CS --> CLI["Godot CLI + godot_operations.gd (Headless)"]
  IM --> Ed["Live Godot .NET Editor (RQL + Roslyn)"]
  CLI --> VCS["srx-vcs (.tscn / .tres Diffs + Crash Logs)"]
  Ed --> VCS
```

* External `stdio` attachment keeps `Node.js`, `.NET` SDKs, and Roslyn compilers completely outside `srxd` and respects Godot Foundation's governance boundary.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `7,193` GitHub stars, pushed `2026-04-16`, SPDX license `MIT` (`Coding-Solo/godot-mcp`).
* **Maintenance cadence note:** `Coding-Solo/godot-mcp` last pushed `2026-04-16` (8 months stale relative to December 2026), warranting pin and compatibility checks against newer Godot 4.x releases.
* **Benchmark note:** Sharbh contains no measured scene-mutation latency comparison between headless GDScript CLI operations and live in-editor C# `RQL` calls.

---

## Architectural Trade-offs, Security & User Pain Points

* **No official upstream server:** Fragmented community servers diverge in tool schemas, maintenance cadence, and license cleanliness.
* **Runtime split (`Node.js` vs `.NET`):** `Coding-Solo` needs `Node.js` (`npx`), whereas `IvanMurzak` requires the Godot `.NET` edition and .NET SDK even for GDScript-centric teams.
* **Headless viewport blind spot:** Headless `godot_operations.gd` edits `.tscn` trees reliably but cannot capture live viewport screenshots or runtime physics anomalies without launching a window.
* **Roslyn arbitrary code risk:** In-editor dynamic C# execution executes arbitrary host code inside the editor process unless gated by strict `Cedar` policies and workspace sandboxes.
* **Mixed-license trap:** Proprietary commercial backends (such as `godot-mcp-pro`) break pure open-source offline reproducibility if mistakenly templated as defaults.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Sits atop a fully `MIT` cross-platform game engine with Git-friendly `.tscn` and `.tres` text serialization.
* Gives teams both editor-closed headless CLI automation (`Coding-Solo`, `MIT`) and rich live-editor `RQL` queries with screenshot capture (`IvanMurzak`, `Apache-2.0`).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** Connects over `stdio` MCP to `Coding-Solo/godot-mcp` or `IvanMurzak/Godot-MCP` without bundling `Node.js`, `.NET`, or Roslyn in `srxd`.
* **Policy-gated mutations:** Wraps scene edits and Roslyn dynamic execution behind `AgentPolicyGate`, `Cedar` rules, and sandboxed worker scopes.
* **Unified diff and log capture:** Stores `.tscn`/`.tres` diffs, Godot stdout/stderr traces, and crash reports inside `srx-vcs` and `VerificationEnvelope`.
* **Strict license hygiene:** Recommends exclusively `MIT` and `Apache-2.0` servers, excluding proprietary-backend hybrids from default templates.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `Node.js` or `.NET` SDK runtimes bundled inside Sharbh's `MIT` pure-Rust core.
* No proprietary commercial MCP backends disguised inside open-source starter templates.
* No unconfined Roslyn arbitrary code execution bypassing `Cedar` authorization.
* Respects Godot Foundation's June 2026 policy by keeping game-level MCP tooling strictly separate from engine-core contributions.

---

## Primary Sources

* [Coding-Solo/godot-mcp GitHub repository](https://github.com/Coding-Solo/godot-mcp)
* [IvanMurzak/Godot-MCP GitHub repository](https://github.com/IvanMurzak/Godot-MCP)
* [Godot Asset Library MCP listing](https://godotengine.org/asset-library/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

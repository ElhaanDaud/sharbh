# Godot MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Coding-Solo/godot-mcp](https://github.com/Coding-Solo/godot-mcp)
* **Access & License:** Godot Engine **MIT** *(June 30, 2026 Foundation policy: no official AI/MCP server; autonomous AI PRs to engine core banned, game-level AI/MCP tooling unrestricted)*; `Coding-Solo/godot-mcp` **MIT**; `IvanMurzak/Godot-MCP` **Apache-2.0**; `NPGameDev/godot-mcp-server` **MIT** *(paired `godot-mcp-toolkit` language unverified)*; `youichi-uda/godot-mcp-pro` mixed (**MIT** plugin + **Proprietary** commercial backend)
* **Language / Stack:** `Coding-Solo/godot-mcp`: Node.js/TypeScript (`stdio` via `npx`) + Godot CLI + `godot_operations.gd` GDScript utility; `IvanMurzak/Godot-MCP`: C# editor addon (requires Godot `.NET`/Mono build + .NET SDK), NuGet Roslyn code-exec, RQL (`rql-query`/`rql-mutate`/`rql-schema`), local loopback or cloud relay (`GameDev-MCP-Server`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Godot MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Coding-Solo/godot-mcp` | SPDX `MIT` | stars `7,193` | pushed `2026-04-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

With no official Godot Foundation MCP server, the ecosystem relies on third-party permissive bridges spanning GDScript-first headless workflows and .NET live-editor RQL control on macOS and Linux.

* **`Coding-Solo/godot-mcp` (`MIT`):** Runs over `stdio` via Node.js/TypeScript, launching the Godot CLI alongside a bundled `godot_operations.gd` script to create/modify scenes and nodes, run projects, and capture debug output headlessly or interactively.
* **`IvanMurzak/Godot-MCP` (`Apache-2.0`):** Targets Godot `.NET` builds with a C# editor addon, Roslyn dynamic execution, and structured scene queries/mutations via RQL (`rql-query`, `rql-mutate`, `rql-schema`).
* **Engine Governance Boundary:** Godot Foundation's June 30, 2026 policy draws a clear line between engine core contributions (autonomous AI PRs banned) and game-level tooling (unrestricted).

---

## Architectural Trade-offs & Limitations

* **Fragmented Third-Party Maintainers:** Without a single official server, tool schemas, stability, and license purity vary widely across repos (`youichi-uda/godot-mcp-pro` mixes an `MIT` plugin with a proprietary backend).
* **Runtime Split (Node vs .NET):** `Coding-Solo` requires Node.js (`npx`), while `IvanMurzak/Godot-MCP` requires the Godot `.NET` build and .NET SDK even for pure-GDScript projects.
* **Headless Viewport Blind Spot:** Headless GDScript operations (`Coding-Solo`) manipulate `.tscn` trees reliably but lack live viewport screenshot and runtime physics feedback without launching a display/game window.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Built atop a fully `MIT`-licensed, cross-platform macOS/Linux game engine with clean text-based `.tscn`/`.tres` scene formats.
* Offers both lightweight headless CLI/GDScript automation (`Coding-Solo`, `MIT`) and rich structured RQL live-tree mutation (`IvanMurzak`, `Apache-2.0`).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh attaches over standard `stdio` MCP to `Coding-Solo/godot-mcp` (or `IvanMurzak/Godot-MCP` for `.NET` projects) without bundling Node.js, .NET SDKs, or Roslyn inside `srxd`.
* **License hygiene & policy gates:** Sharbh defaults documentation and templates to permissive `MIT` / `Apache-2.0` bridges (excluding proprietary-backend hybrids like `godot-mcp-pro`), gates scene mutations and Roslyn arbitrary code execution through `Cedar` policies, and runs inside sandboxed worker boundaries.
* **Unified VCS & debug capture:** Captures Godot stdout/stderr, crash traces, and `.tscn` diffs cleanly inside `srx-vcs` and `VerificationEnvelope` alongside engine-level unit/integration checks.

### Structural Weaknesses Sharbh Refuses to Inherit
* Bundling Node.js or .NET SDK runtimes inside a pure-Rust ADE core.
* Mixing proprietary commercial MCP backends into workflows advertised as open-source.
* Unconfined Roslyn code execution inside a running editor without explicit `Cedar` policy authorization.
* Respecting Godot Foundation's June 2026 policy: Sharbh keeps game-level MCP tooling completely distinct from upstream engine-core contribution workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

# Baku

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/baku](https://github.com/anomalyco/baku)
* **Access & License:** Open-source, **`GPL-3.0-or-later`** *(strong copyleft — strict out-of-process isolation required)*
* **Language / Stack:** **Rust** warm headless Blender daemon + **Psychoscript** (confined JS VM exposing `bpy`) + separate GPU render workers (EEVEE/Cycles/bakes) + CLI (`ba`) + MCP (`ba mcp`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Baku** (`anomalyco/baku`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/baku` | SPDX `NOASSERTION` | release `v0.7.5` | stars `1,233` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Baku is an agent-first headless Blender daemon from Anomaly (`anomalyco`) built in Rust, demonstrating confined scripting, CPU/GPU worker separation, and atomic rollback for high-risk agent tool execution.

* **Confined Psychoscript VM Instead of Raw Python:** Rather than exposing arbitrary Blender Python (`bpy` with full OS, filesystem, and network access — an RCE risk), Baku requires agents to script scene mutations in **Psychoscript**, a confined JavaScript-like VM exposing `bpy` bindings with zero ambient OS, filesystem, or network permissions.
* **Millisecond Atomic Rollbacks & Warm Daemon:** Keeps each 3D document loaded in a warm CPU-only headless Blender daemon process capable of exact millisecond atomic rollbacks whenever an agent script throws or leaves a scene corrupted.
* **CPU Edit / GPU Render Process Isolation:** Runs scene editing and scripting strictly on CPU inside the document daemon while offloading GPU-heavy rendering (EEVEE, Cycles, texture bakes) to separate render workers — so a GPU hang, OOM, or crashed render never kills the editing session or its rollback history.
* **`anomalyco` Dual CLI + MCP Surface:** Exposes identical document, script, rollback, and render operations via both CLI (`ba`) and MCP (`ba mcp`).

---

## Architectural Trade-offs & Limitations

* **`GPL-3.0-or-later` Copyleft Isolation Requirement:** Because Blender linkage pulls Baku under **`GPL-3.0-or-later`**, zero Baku source code, Rust crates, bindings, or schemas may be linked, vendored, copied, or statically/dynamically combined into Sharbh's `MIT` core.
* **Blender Runtime Footprint:** Requires an installed headless Blender runtime and dedicated GPU render workers for Cycles/EEVEE outputs.
* **3D-Specific Domain Scope:** Scene manipulation belongs outside Sharbh's general-purpose software-engineering kernel.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Replaces unrestricted agent Python execution with a confined, no-ambient-authority scripting VM (Psychoscript) paired with fast atomic rollbacks when mutations fail.
* Isolates stateful CPU editing daemons from crash-prone GPU render workers, preserving undo/snapshot integrity under load.
* Delivers clean `anomalyco` dual CLI (`ba`) + MCP (`ba mcp`) parity for deterministic agent control of Blender.

### How Sharbh Outperforms or Uses It
* **Strict `GPL-3.0-or-later` out-of-process `Interop` only:** Sharbh invokes Baku exclusively as a separate, user-installed external process across the `ba` CLI or `ba mcp` `stdio`/MCP wire boundary. **Sharbh NEVER links, vendors, embeds, or copies any `GPL-3.0-or-later` Baku code into its `MIT OR Apache-2.0` Cargo workspace or release binaries.**
* **Independent clean-room architecture adoption:** Sharbh's own core applies analogous *conceptual* safety patterns independently using permissive components: confined scripting via `MIT`-licensed `psychoscript` / `WASI 0.3` inside `srx-agent`, OS-level sandboxing (`Landlock`/microVM), `Cedar` policies, and process-isolated disposable workers protecting `srxd`.
* **Policy-gated asset automation:** Every `ba` / `ba mcp` invocation runs behind `Cedar` authorization, `AgentPolicyGate`, and Sharbh's Resource Lease Broker so GPU render workers do not starve local LLM inference or compilation lanes.
* **Zero offline/core dependency:** Non-3D projects run without Blender or Baku installed.

### Structural Weaknesses Sharbh Refuses to Inherit
* Any `GPL-3.0-or-later` code, crate linkage, or derivative contamination entering Sharbh's `MIT` license boundary.
* Raw unrestricted Python `bpy` execution inside agent loops with ambient filesystem/network privileges.
* Co-locating stateful document/session history inside crash-prone GPU rendering processes.
* Mandatory Blender runtime weight inside a `<50 MB` idle ADE control plane.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

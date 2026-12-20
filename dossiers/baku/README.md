# Baku

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/baku](https://github.com/anomalyco/baku)
* **Access & License:** Open-source, **`GPL-3.0-or-later`** (strong copyleft triggered by Blender linkage; strict out-of-process wire isolation required)
* **Language / Stack:** Rust warm headless **Blender 5.3** daemon + **Psychoscript** (confined strict-mode JS VM mapping `bpy` / `D.objects`) + separate GPU render workers (`EEVEE`, `Cycles`, bakes) + CLI (`ba`) + MCP (`ba mcp`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Baku** (`anomalyco/baku`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/baku` | SPDX `NOASSERTION` | release `v0.7.5` | stars `1,233` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Baku (`v0.7.5`) is Anomaly's agent-first headless Blender 5.3 daemon in Rust, isolating LLM-authored 3D scene edits inside a confined JavaScript VM with millisecond atomic rollbacks and CPU/GPU process separation.

* **Confined `Psychoscript` VM:** Replaces unrestricted Blender Python (`bpy`, full OS/filesystem/network RCE surface) with a strict-mode JavaScript VM exposing `bpy`-equivalent scene handles (such as `D.objects`) with zero ambient filesystem or network access.
* **Warm CPU-only document daemon:** Keeps each `.blend` document loaded inside a dedicated headless CPU process so iterative agent edits execute without cold-start Blender launches.
* **Millisecond atomic snapshots and rollbacks:** Wraps scripts in transactional checkpoints that revert broken edits automatically in milliseconds if exceptions occur or explicit revert commands run.
* **CPU edit / GPU render isolation:** Delegates heavy `Cycles`, `EEVEE`, and texture-bake jobs to separate GPU worker processes so driver hangs, OOMs, or crashes never kill the editing daemon or undo stack.
* **Dual `ba` CLI and `ba mcp` parity:** Exposes identical document, script, snapshot, rollback, and render operations over both command-line `ba` and `stdio` MCP (`ba mcp`).
* **Strong copyleft boundary (`GPL-3.0-or-later`):** Because Blender linkage invokes `GPL-3.0-or-later`, Baku cannot link, vendor, or combine into Sharbh's `MIT` codebase.
* **No-GUI server ergonomics:** Targets headless agent-driven asset generation pipelines across macOS and Linux without launching Blender's full desktop UI.
* **Structured scene introspection:** Exposes object hierarchies, materials, modifiers, and frame ranges through typed JSON responses so agents inspect state before writing mutations.
* **Deterministic render handoff:** Serializes `.blend` checkpoints before dispatching isolated GPU render workers (`Cycles` or `EEVEE`), keeping failed bakes isolated from editor history.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `ba` CLI manages warm document daemons, `Psychoscript` execution, rollbacks, and render dispatch. |
| TUI | None | Non-interactive CLI output and MCP tool responses; no full-screen TUI. |
| Desktop GUI | None | Headless-first; users open saved `.blend` outputs separately in Blender Desktop if desired. |
| IDE | Partial | Integrates with Claude, Cursor, Codex, and MCP hosts via `ba mcp` (`stdio`). |
| Web | None | No browser studio UI. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **MCP server entrypoint:** `ba mcp` exposes warm document control, script evaluation, rollback, and render tools over `stdio` MCP.
* **Blender 5.3 anchor:** Built around headless Blender 5.3 APIs; requires matching user-installed Blender runtime on host machines.
* **No-ambient-authority VM:** `Psychoscript` deliberately strips filesystem, subprocess, and network globals from agent scripts.
* **SPDX caveat:** GitHub API returns `NOASSERTION`, yet repository terms and Blender linkage enforce `GPL-3.0-or-later`.
* **Snapshot revert CLI:** Supports explicit checkpoint and revert subcommands via `ba` so shell scripts or agent hooks restore clean `.blend` state deterministically after errors.

---

## Architecture

```mermaid
flowchart LR
  Agent["srx-agent"] --> Gate["AgentPolicyGate + Cedar + Resource Lease"]
  Gate --> Wire["Out-of-Process Wire Boundary (ba / ba mcp stdio)"]
  Wire --> Doc["Baku Warm CPU Daemon (GPL-3.0-or-later, External)"]
  Doc --> VM["Psychoscript VM (No FS / Net) + Atomic Rollback"]
  Doc --> GPU["Separate GPU Render Workers (Cycles / EEVEE / Bakes)"]
```

* Communicating strictly over `ba` / `ba mcp` keeps `GPL-3.0-or-later` completely isolated from Sharbh's `MIT` Cargo workspace and binaries.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `1,233` GitHub stars, release `v0.7.5`, pushed `2026-12-20`, SPDX `NOASSERTION` (`anomalyco/baku`, `GPL-3.0-or-later`).
* **Rollback speed claim:** Upstream demos report millisecond-level atomic rollback on failed `Psychoscript` mutations inside warm CPU daemons.
* **Benchmark note:** Sharbh contains no measured Cycles/EEVEE GPU worker contention benchmark alongside local LLM inference leases.

---

## Architectural Trade-offs, Security & User Pain Points

* **`GPL-3.0-or-later` contamination risk:** Linking, vendoring, or copying any Baku crate, source file, or verbatim schema violates Sharbh's strict `MIT` core license boundary.
* **Heavy Blender installation:** Requires an external headless Blender 5.3 runtime outside Cargo.
* **GPU VRAM contention:** Separate render workers (`Cycles`/`EEVEE`) compete directly with local LLM inference engines unless gated by Sharbh's Resource Lease Broker.
* **Domain specificity:** 3D scene authoring belongs outside Sharbh's core software-engineering kernel.
* **Script capability limits:** Confining `Psychoscript` blocks arbitrary external Python add-ons that legacy Blender studios depend on.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Replaces dangerous arbitrary Python `bpy` execution with a confined, no-ambient-authority VM (`Psychoscript`) and millisecond atomic rollbacks.
* Protects stateful editing daemons and undo stacks from crash-prone GPU rendering workers.

### How Sharbh Outperforms or Uses It
* **Strict `GPL-3.0-or-later` out-of-process `Interop`:** Invokes user-installed `ba` / `ba mcp` strictly across CLI/`stdio` MCP wire boundaries — **never linking, vendoring, embedding, or copying `GPL-3.0-or-later` code into Sharbh's `MIT` workspace**.
* **Clean-room conceptual adoption:** Applies analogous safety concepts independently using permissive crates: confined `MIT` `psychoscript` / `WASI 0.3` inside `srx-agent`, OS sandboxing (`Landlock`/microVM), `Cedar` policies, and disposable workers protecting `srxd`.
* **Brokered GPU leases:** Gates `ba` render invocations through Sharbh's Resource Lease Broker so `Cycles`/`EEVEE` workers never OOM local LLM inference or builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `GPL-3.0-or-later` code or crate linkage entering Sharbh's `MIT` license boundary.
* No unrestricted Python `bpy` execution carrying ambient filesystem or network privileges.
* No Blender runtime requirement for non-3D workspaces inside `<50 MB` idle `srxd`.

---

## Primary Sources

* [anomalyco/baku GitHub repository](https://github.com/anomalyco/baku)
* [Blender licensing documentation (GPL)](https://www.blender.org/about/license/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

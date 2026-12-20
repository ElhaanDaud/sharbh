# Fiend

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/fiend](https://github.com/anomalyco/fiend)
* **Access & License:** Open-source *(exact root `LICENSE` file SPDX identifier requires direct verification prior to any dependency decision)*
* **Language / Stack:** TypeScript, Three.js 3D editor, Cloudflare Workers, Durable Objects (SQLite storage chunks), Cloudflare Browser Run (headless rendering/export), MCP server, GLB export
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Fiend** (`anomalyco/fiend`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/fiend` | stars `19` | pushed `2026-11-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Fiend is a live collaborative 3D asset workshop from Anomaly (`anomalyco`) enabling humans and AI agents to co-author, inspect, and export reusable 3D game/web assets.

* **Constrained Three.js Modeling Tools:** Rather than dumping raw arbitrary mesh buffers from an LLM, Fiend exposes constrained geometric, material (PBR), lighting, and camera tools inside a live Three.js editor so edits remain structurally valid and reusable.
* **Cloudflare Collaborative Backend:** Uses Cloudflare Workers and Durable Objects backed by SQLite storage chunks for real-time collaborative sessions and edit history, plus Cloudflare Browser Run for headless rendering and export jobs.
* **`anomalyco` MCP-First Collaboration Pattern:** Agents interact over MCP directly against the shared live scene alongside human edits, then export compiled **GLB** assets ready for Godot, Unity, Bevy, or Three.js projects.

---

## Architectural Trade-offs & Limitations

* **Unverified Root SPDX License:** While most `anomalyco` repositories use permissive licenses (`MIT` or `Apache-2.0`), the exact SPDX identifier in `anomalyco/fiend`'s root `LICENSE` file was not independently confirmed in the December 2026 research record and must be verified before any deeper reuse.
* **Cloudflare Hosting Coupling:** The default collaborative backend relies on Cloudflare Workers, Durable Objects, and Cloudflare Browser Run — incompatible with strictly offline, zero-egress, local-first ADE core operation.
* **TypeScript / Three.js Stack:** WebGL/Three.js and Cloudflare runtime dependencies belong outside a pure-Rust `<50 MB` idle `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Constrained modeling/material/lighting tool primitives keep agent-generated 3D assets coherent and inspectable instead of emitting broken vertex soup.
* Pairs live human-agent collaboration with direct GLB export for downstream game engines (Bevy, Godot, Unity) and web apps.
* Applies the `anomalyco` MCP-first contract so agents manipulate structured scene state directly rather than blindly patching binary assets.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh connects to Fiend strictly as an optional external MCP endpoint when users author 3D GLB assets — keeping TypeScript, Three.js, and Cloudflare services completely outside Sharbh's core `MIT` Cargo graph.
* **Credential & egress boundary:** Any remote Cloudflare Workers or Browser Run access traverses Sharbh's host credential-injecting egress proxy and `Cedar` policy checks, preventing autonomous uploads of proprietary scene assets.
* **Local-first asset pipeline:** Exported `.glb` outputs land inside project worktrees under `srx-vcs` tracking and `VerificationEnvelope` validation, feeding downstream local engines (such as Bevy BRP or Godot MCP) cleanly without coupling Sharbh's core to Cloudflare.

### Structural Weaknesses Sharbh Refuses to Inherit
* Unverified repository licenses treated as permissive by assumption.
* Mandatory Cloudflare Workers / Durable Objects / Browser Run infrastructure inside a local-first solo developer tool.
* Heavy TypeScript/WebGL asset-authoring editors linked into Sharbh's core daemon.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

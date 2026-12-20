# Fiend

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [anomalyco/fiend](https://github.com/anomalyco/fiend)
* **Access & License:** Open-source (`anomalyco/fiend`; root `LICENSE` SPDX identifier pending direct file audit — `NOASSERTION` in snapshot metadata, kept strictly out-of-process)
* **Language / Stack:** **TypeScript**, **Three.js** live 3D editor, **Cloudflare Workers**, **Durable Objects** (SQLite storage chunks), **Cloudflare Browser Run**, **MCP server**, **GLB** export
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Fiend** (`anomalyco/fiend`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/fiend` | stars `19` | pushed `2026-11-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Fiend (`anomalyco/fiend`) is a live collaborative **3D asset workshop** from Anomaly (`anomalyco`) letting humans and AI agents co-author, inspect, and export reusable **`GLB`** game and web assets over **MCP**.

* **Constrained `Three.js` modeling tools:** Exposes structured geometric, `PBR` material, lighting, and camera primitives instead of dumping raw arbitrary LLM mesh buffers.
* **Cloudflare Durable Objects state:** Coordinates real-time collaborative edits, WebSocket sessions, and atomic undo/history states using Durable Objects backed by SQLite storage chunks.
* **Headless `Cloudflare Browser Run` export:** Renders preview snapshots and compiles reusable `.glb` assets server-side for `Godot`, `Unity`, `Bevy`, and `Three.js`.
* **Public MCP-first collaboration:** Lets coding agents create, modify, inspect, and export 3D scenes programmatically alongside live human editors.
* **Capability-URL security model:** Passes **256-bit edit secrets** inside URL fragments (`#...`) so secrets never leak in HTTP `Referer` headers.
* **Bearer-token write validation:** Durable Objects verify hashed edit secrets as `Bearer` tokens on mutations while keeping public viewer links strictly read-only.
* **Atomic scene history & undo:** Serializes scene-graph mutations transactionally inside Durable Objects to prevent conflicting human/agent overwrites.
* **Web-native zero-install preview:** Shares live interactive 3D scenes straight in the browser without requiring local Blender or Unity installs for reviewers.
* **Standard `.glb` interchange output:** Exports self-contained binary glTF (`GLB`) models directly into project repositories.
* **Early experimental footprint:** Small focused `anomalyco` experiment (`19` stars, pushed `2026-11-14`) showcasing structured agentic 3D manipulation.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Not shipped | No standalone CLI binary; driven via Web UI and MCP endpoint. |
| TUI | Not shipped | 3D graphical workshop incompatible with character-cell terminals. |
| Desktop GUI | Not shipped | Runs inside browser WebGL rather than native desktop installers. |
| IDE | MCP target | Agents drive scene edits remotely via the public MCP endpoint. |
| Web | Primary | Live `Three.js` collaborative editor hosted on Cloudflare Workers + Durable Objects. |
| Mobile | Viewer only (browser) | Read-only browser inspection; desktop WebGL preferred for editing. |
| Tablet | Viewer only (browser) | Same browser WebGL path. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Capability auth:** Edit URLs embed a `256`-bit secret in the URL fragment (`#...`), converted into a `Bearer` token checked against a stored hash inside Durable Objects.
* **Cloudflare bindings:** Uses Workers + Durable Objects SQLite storage chunks + Browser Run bindings configured via Wrangler deployment configs.
* **Downstream targets:** Exported `.glb` files plug directly into `Bevy` (`BRP`), `Godot` MCP, `Unity`, and `Three.js` projects.

---

## Architecture

```mermaid
flowchart LR
    Human["Human Designer (Browser Three.js)"] --> Worker["Cloudflare Worker (Fragment Secret / Bearer)"]
    Agent["Sharbh Optional MCP Interop"] --> Proxy["Host Egress Proxy + Cedar Gate"]
    Proxy --> MCP["Fiend Public MCP Endpoint"]
    MCP --> Worker
    Worker --> DO["Durable Object (SQLite Chunks + Undo History)"]
    DO --> Export["Cloudflare Browser Run GLB Export"]
    Export --> WT["Project Worktree (.glb Asset)"]
```

---

## Empirical Metrics & Benchmarks

* **Repository baseline:** Holds `19` GitHub stars with commits pushed `2026-11-14`.
* **Security parameter:** Uses **`256`-bit** edit-secret hashes for write authorization inside Durable Objects while leaving viewer URLs read-only.
* **Measured runtime benchmarks:** Upstream publishes no polygon-count scaling, WebSocket p99 latency, or headless Browser Run render-cost benchmarks (`unmeasured` asset export times).

---

## Architectural Trade-offs, Security & User Pain Points

* **Pending direct root `LICENSE` audit:** GitHub snapshot omits an SPDX identifier; strict Sharbh compliance forbids assuming `MIT`/`Apache-2.0` before inspecting the root `LICENSE` file.
* **Cloudflare hosting coupling:** Default runtime binds tightly to Cloudflare Workers, Durable Objects, and Browser Run—blocking zero-egress offline local-first operation.
* **TypeScript / WebGL stack mismatch:** Heavy `Three.js` and browser rendering code sits outside a `<50 MB` pure-Rust `srxd`.
* **Cloud upload exposure:** Sending proprietary game scenes or prototypes to a remote Worker requires explicit egress authorization.
* **Early experimental maturity:** Small star base (`19`) signals experimental scope subject to breaking changes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Smart constrained modeling/PBR/lighting primitives keep agent-generated 3D assets coherent instead of broken vertex soup.
* Clean capability-URL fragment secret design (`256`-bit hash + read-only viewer default) and standard `.glb` export.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Connects solely as an optional external MCP endpoint when users author `.glb` assets—keeping TypeScript, `Three.js`, and Cloudflare strictly outside Sharbh's `MIT` Cargo graph.
* **Host proxy & `Cedar` egress gate:** Guards any Cloudflare Worker or Browser Run call behind Sharbh's credential-injecting proxy to stop autonomous upload of private scenes.
* **Worktree-tracked `.glb` outputs:** Lands exported `.glb` binaries inside `srx-vcs` worktrees with `VerificationEnvelope` checks feeding `Bevy` / `Godot` / `Unity` cleanly.

### Structural Weaknesses Sharbh Refuses to Inherit

* Assuming permissive repository licenses when SPDX metadata is absent.
* Requiring Cloudflare Workers, Durable Objects, or Browser Run inside a local-first solo developer tool.
* Linking heavy WebGL/`Three.js` editors into the core Rust daemon.

---

## Primary Sources

* [anomalyco/fiend GitHub repository](https://github.com/anomalyco/fiend)
* [Cloudflare Durable Objects SQLite storage docs](https://developers.cloudflare.com/durable-objects/)
* [glTF / GLB 2.0 specification (Khronos)](https://www.khronos.org/gltf/)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

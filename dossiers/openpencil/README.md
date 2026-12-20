# OpenPencil

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [open-pencil/open-pencil](https://github.com/open-pencil/open-pencil)
* **Access & License:** Core editor, rendering engine, CLI, Vue SDK, and `@open-pencil/mcp` **MIT**; optional OpenPencil Cloud server **Apache-2.0**
* **Language / Stack:** TypeScript, Vue 3, Reka UI, Tailwind CSS 4, Rust/Tauri v2 desktop wrapper, Skia (CanvasKit WASM), `Taffy` WASM (Rust CSS Flexbox/Grid), Kiwi binary + Zstd `.fig` codec, Yjs CRDT + WebRTC (Trystero), `@open-pencil/mcp`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenPencil** (`open-pencil/open-pencil`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-pencil/open-pencil` | SPDX `MIT` | release `v0.18.0` | stars `10,904` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenPencil is a local-first vector design canvas with native `.fig` binary read/write interoperability, running on macOS and Linux.

* **Binary `.fig` Codec:** Implements a Kiwi binary schema encoder/decoder paired with Zstd compression to open and write `.fig` files locally without requiring a Figma cloud account or desktop binary.
* **Layout & Rendering Pipeline:** Combines `Taffy` (a Rust CSS Flexbox/Grid layout engine compiled to WASM) with Skia CanvasKit WASM for vector drawing and layout calculation.
* **Collaboration & Sync:** Uses Yjs CRDTs over WebRTC (Trystero) for peer-to-peer multi-user canvas editing alongside an optional `Apache-2.0` cloud relay server.
* **Agentic MCP Surface:** Ships `@open-pencil/mcp` under `MIT` so coding agents can inspect layout trees, query node properties, and mutate vector designs programmatically.

---

## Architectural Trade-offs & Limitations

* **Webview & JS Runtime Footprint:** The Vue 3, Reka UI, and CanvasKit WASM frontend requires either a Tauri v2 webview or a Node.js/TypeScript runtime, duplicating UI and memory overhead inside a native Rust ADE.
* **Dual WASM Compilation Layer:** Compiling Rust's `Taffy` to WASM only to call it from TypeScript adds serialization overhead relative to linking `taffy` directly inside a pure-Rust renderer.
* **Unverified Feature Parity:** As of December 2026, full feature parity with Figma's vector booleans, variable modes, prototyping, and component variants has not been independently verified.
* **Licensing Posture:** Permissive `MIT` (core/MCP) and `Apache-2.0` (cloud) terms allow architectural study and selective crate reuse (`taffy`), while keeping the TypeScript/Vue frontend out of Sharbh's core dependency graph.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides genuine local-first `.fig` read/write interoperability on macOS and Linux with zero vendor cloud lock-in.
* Uses `Taffy` for standards-based Flexbox/Grid auto-layout math and Yjs CRDTs for offline-capable collaboration.
* Exposes a bidirectional `MIT`-licensed MCP server (`@open-pencil/mcp`) so agents can inspect and edit structured layouts rather than guessing from flat screenshots.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust canvas surface:** Sharbh clean-room builds local-first `.fig` inspection, layout preview, and vector canvas panes directly in Rust — linking `taffy` natively alongside a GPU renderer instead of wrapping Vue 3, CanvasKit WASM, and a Tauri webview.
* **Unified CRDT & daemon topology:** Instead of stacking a separate Yjs/Trystero stack and Tauri process, canvas collaboration and preview state share Sharbh's chosen single CRDT engine (`srx-collab`), `iroh` QUIC P2P transport, and `<50 MB` idle `srxd`.
* **Native binary `.fig` parser & MCP parity:** Sharbh can implement a pure-Rust Kiwi + Zstd `.fig` decoder/encoder from public format specifications and expose the same structured layout/node tools directly inside `srxd` behind Z3-analyzable `Cedar` policies and `VerificationEnvelope` gates.
* **Optional interop during transition:** Workspaces already using `@open-pencil/mcp` can attach to it as an out-of-process MCP endpoint until Sharbh's native canvas pane covers their required subset.

### Structural Weaknesses Sharbh Refuses to Inherit
* Webview memory bloat from Tauri + Vue 3 + CanvasKit WASM sitting alongside an existing native GPU surface.
* Calling Rust layout code (`Taffy`) through a JavaScript-to-WASM boundary when Sharbh already compiles Rust natively.
* Separate ad-hoc WebRTC signaling/collaboration stacks bypassing Sharbh's audited `iroh` P2P layer and `Cedar` authorization boundary.
* All clean-room design derives from public specs and observable behavior; no UI templates or verbatim schemas are copied blindly into core crates.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [OpenDesign](../opendesign/README.md)
* [DESIGN.md](../design-md/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

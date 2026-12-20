# OpenPencil

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [open-pencil/open-pencil](https://github.com/open-pencil/open-pencil)
* **Access & License:** Core editor, rendering engine, CLI, Vue SDK, and `@open-pencil/mcp` **MIT**; optional OpenPencil Cloud server **Apache-2.0**
* **Language / Stack:** TypeScript, Vue 3, Reka UI, Tailwind CSS 4, Rust/Tauri v2 desktop wrapper, Skia (`CanvasKit` WASM), `Taffy` WASM (Rust CSS Flexbox/Grid), `Kiwi` binary + `Zstd`/ZIP `.fig` codec, `Yjs` CRDT + WebRTC (`Trystero`), `@open-pencil/mcp`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenPencil** (`open-pencil/open-pencil`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-pencil/open-pencil` | SPDX `MIT` | release `v0.18.0` | stars `10,904` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenPencil (`v0.18.0`) is an `MIT`-licensed, local-first vector design editor providing native `.fig` binary read/write compatibility and built-in MCP agent editing on macOS and Linux.

* **Native binary `.fig` codec:** Implements a `Kiwi` schema encoder/decoder wrapped with `Zstd` and ZIP compression for local `.fig` read/write and Figma copy-paste without cloud accounts.
* **Skia `CanvasKit` WASM renderer:** Draws vector layers, fills, strokes, and text on HTML5 canvas using Google's Skia compiled to WebAssembly.
* **`Taffy` Flexbox/Grid auto-layout:** Compiles Rust's `Taffy` layout engine to WASM so auto-layout frames follow CSS Flexbox and Grid specifications directly.
* **Serverless `Yjs` P2P sync:** Uses `Yjs` CRDTs over WebRTC (`Trystero`) for account-free peer-to-peer collaboration alongside an optional `Apache-2.0` cloud relay.
* **Read/write `@open-pencil/mcp`:** Exposes design-tree inspection, layer creation, frame edits, and style mutations over both `stdio` and HTTP MCP transports.
* **Tauri v2 desktop shell:** Packages the Vue 3, Reka UI, and Tailwind CSS 4 frontend inside a cross-platform Rust/Tauri webview wrapper.
* **Vue SDK extensibility:** Publishes reusable canvas and layout components under `MIT` for embedding inside custom frontend tooling.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Companion CLI for inspecting, converting, and running headless `.fig` operations. |
| TUI | None | Visual vector canvas only; no TUI. |
| Desktop GUI | Full | Rust/Tauri v2 desktop app bundling Vue 3, `CanvasKit` WASM, and `Taffy` WASM. |
| IDE | Partial | Attaches to Claude Code, Cursor, and Windsurf over `@open-pencil/mcp` (`stdio` / HTTP). |
| Web | Full | Runs in browsers using `CanvasKit` WASM and serverless `Yjs` / WebRTC collaboration. |
| Mobile | None | No native mobile editor client. |
| Tablet | Partial | Browser canvas works on tablets with reduced desktop shortcut ergonomics. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **MCP transports:** `@open-pencil/mcp` supports both local `stdio` and HTTP server modes for external coding agents.
* **Optional cloud server:** Separate `Apache-2.0` OpenPencil Cloud server handles relay/hosting when WebRTC NAT traversal falls short.
* **Binary format detail:** `.fig` archives wrap `Kiwi`-encoded scene graphs inside `Zstd` / ZIP containers, enabling round-trip clipboard interchange with Figma.
* **Dual WASM stack:** Loads both `CanvasKit` WASM (Skia) and `Taffy` WASM inside the browser/webview JS heap.

---

## Architecture

```mermaid
flowchart LR
  Fig[".fig File (Kiwi + Zstd / ZIP)"] --> Codec["Pure-Rust Kiwi/Zstd Codec (srx-design)"]
  Codec --> Layout["Native Rust taffy (Zero JS-to-WASM Hop)"]
  Layout --> GPU["Native GPU Renderer (srx-ui)"]
  GPU --> Collab["srx-collab CRDT + iroh QUIC P2P"]
  GPU --> MCP["srxd MCP Tools (Cedar Policy Gate)"]
```

* Linking `taffy` natively in Rust removes both the Tauri webview footprint and the JS-to-WASM layout serialization hop.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `10,904` GitHub stars, release `v0.18.0`, pushed `2026-12-19`, SPDX license `MIT` (`open-pencil/open-pencil`).
* **Asset footprint:** `CanvasKit` WASM plus `Taffy` WASM and Tauri webview processes add substantial RAM overhead over a native GPU canvas.
* **Benchmark note:** Sharbh contains no measured layout-frame latency comparison between `Taffy` WASM inside WebView and native Rust `taffy`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Webview and JS memory bloat:** Bundling Vue 3, Reka UI, `CanvasKit` WASM, and Tauri v2 duplicates rendering engines inside a native Rust ADE.
* **Redundant WASM bridge:** Calling Rust `Taffy` through JavaScript-to-WASM adds serialization latency compared with direct native Rust linkage.
* **Incomplete Figma parity:** Exact parity across complex vector booleans, variable modes, prototyping links, and nested component variants remains unverified.
* **Separate P2P signaling stack:** `Yjs` over WebRTC (`Trystero`) duplicates collaboration transport outside Sharbh's audited `iroh` QUIC layer.
* **Unconfined MCP mutations:** Granting external agents full write access via `@open-pencil/mcp` needs explicit `Cedar` scope boundaries and undo checkpoints.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Genuine local-first `.fig` binary read/write interoperability on macOS and Linux with zero vendor cloud lock-in.
* Clean reuse of `Taffy` CSS Flexbox/Grid auto-layout math, `Yjs` serverless sync, and bidirectional `MIT` `@open-pencil/mcp` agent tooling.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust canvas pane:** Builds local-first `.fig` inspection, layout preview, and vector canvas panes in pure Rust linking `taffy` natively with a GPU renderer — zero Vue 3, `CanvasKit` WASM, or Tauri webview.
* **Unified CRDT and `iroh` stack:** Routes canvas sync through `srx-collab` and `iroh` QUIC P2P inside `<50 MB` idle `srxd` instead of a parallel `Yjs`/WebRTC stack.
* **Native `Kiwi` + `Zstd` codec:** Implements a clean-room pure-Rust `.fig` parser/encoder exposing structured layout tools behind `Cedar` policies and `VerificationEnvelope` gates.
* **Interim out-of-process MCP interop:** Existing `@open-pencil/mcp` workflows attach externally until Sharbh's native canvas pane covers their required feature subset.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Tauri + Vue 3 + `CanvasKit` WASM webview stack sitting beside Sharbh's native GPU UI.
* No JS-to-WASM hop wrapping a Rust layout crate (`taffy`) Sharbh already compiles natively.
* No ad-hoc WebRTC signaling bypassing `iroh` P2P and `Cedar` authorization.

---

## Primary Sources

* [open-pencil/open-pencil GitHub repository](https://github.com/open-pencil/open-pencil)
* [Taffy Rust layout engine repository](https://github.com/DioxusLabs/taffy)
* [Kiwi binary schema format](https://github.com/evanw/kiwi)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [OpenDesign](../opendesign/README.md)
* [DESIGN.md](../design-md/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

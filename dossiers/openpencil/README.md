# OpenPencil

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [open-pencil/open-pencil](https://github.com/open-pencil/open-pencil)
* **Access & License:** Core editor, rendering engine, CLI, Vue SDK, and `@open-pencil/mcp` **MIT**; optional OpenPencil Cloud server **Apache-2.0**
* **Language / Stack:** TypeScript, Vue 3, Reka UI, Tailwind CSS 4, Rust/Tauri v2 desktop wrapper, Skia (`CanvasKit` WASM), `Taffy` WASM (Rust CSS Flexbox/Grid), `Kiwi` binary + `Zstd`/ZIP `.fig` codec, `Yjs` CRDT + WebRTC (`Trystero`), `@open-pencil/mcp`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenPencil** (`open-pencil/open-pencil`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-pencil/open-pencil` | SPDX `MIT` | release `v0.18.0` | stars `10,944` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v0.18.0` (`pushed 2026-12-19`, `10,904` stars, `MIT` core + `Apache-2.0` Cloud):** Ships native `Kiwi` + `Zstd`/ZIP `.fig` read/write codec, Skia `CanvasKit` WASM renderer, `Taffy` WASM Flexbox/Grid auto-layout, serverless `Yjs` + WebRTC (`Trystero`) sync, Vue 3/Tauri v2 desktop app, and `@open-pencil/mcp` (`stdio`/HTTP).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Package / Transport / Stack | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Binary codec** | `Kiwi` + `Zstd`/ZIP `.fig` | Local read/write + Figma clipboard | Pure-Rust `srx-design` codec |
| **Layout engine** | `Taffy` WASM | CSS Flexbox and Grid auto-layout | Native Rust `taffy` (no WASM hop) |
| **MCP server** | `@open-pencil/mcp` (`stdio` / HTTP) | Read/write design tree + layers | `Cedar`-gated `srxd` MCP tools |
| **Collaboration** | `Yjs` + WebRTC (`Trystero`) | Account-free P2P (+ `Apache-2.0` Cloud) | Unified `srx-collab` + `iroh` QUIC |
| **Desktop shell** | Vue 3 + Reka UI + Tailwind 4 + Tauri v2 | Bundles `CanvasKit` + `Taffy` WASM | Native GPU `srx-ui` (`ADR-0001`) |

---

## Developer Workflow Analysis

1. **Open `.fig` locally:** Designer loads a `.fig` file directly via the `Kiwi` + `Zstd`/ZIP codec with zero cloud account.
2. **Edit auto-layout:** `Taffy` computes Flexbox/Grid frames rendered by `CanvasKit` WASM inside the Tauri v2 desktop shell.
3. **Collaborate P2P:** Peers sync live vector edits via `Yjs` over WebRTC (`Trystero`) or optional OpenPencil Cloud.
4. **Automate via MCP:** Coding agents inspect and mutate layers over `@open-pencil/mcp` (`stdio`/HTTP).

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

## SWOT Analysis

* **Strengths**
  * Genuine local-first `.fig` binary read/write codec (`Kiwi` + `Zstd`/ZIP) with `10,904` stars (`MIT`).
  * Bidirectional `@open-pencil/mcp` (`stdio`/HTTP) connects design trees directly to coding agents.
  * Account-free `Yjs`/WebRTC sync plus optional `Apache-2.0` OpenPencil Cloud server.
* **Weaknesses**
  * Vue 3 + Reka UI + `CanvasKit` WASM + Tauri v2 adds webview RAM bloat inside a Rust ADE.
  * Calls Rust `Taffy` across a redundant JS-to-WASM serialization bridge.
  * `Yjs`/WebRTC (`Trystero`) duplicates collaboration transport outside audited `iroh` QUIC.
* **Opportunities**
  * Sharbh links native Rust `taffy` directly inside GPU `srx-ui` with a clean-room `Kiwi`/`Zstd` codec.
  * Gates design-tree MCP mutations with `Cedar` policies, undo checkpoints, and `iroh` sync.
* **Threats**
  * Complex Figma features (booleans, variable modes, variants) risk incomplete round-trip parity.
  * Unconfined `@open-pencil/mcp` write calls can corrupt large design documents silently.

---

## STRIDE Threat Model

| Category | Threat in `OpenPencil` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue WebRTC peer joins unverified `Trystero` room | Unauthorized edits on shared canvas | Authenticated `iroh` QUIC + MLS (`ADR-0002`, `ADR-0006`) |
| **Tampering** | Malicious `.fig` `Kiwi`/`Zstd` payload hits parser | Corrupt scene tree or crash | Fuzz-tested bounds-checked Rust codec |
| **Repudiation** | Unlogged MCP mutation alters shared design tree | Cannot trace agent vs. human layer change | Immutable undo + `srx-audit.db` receipts |
| **Information Disclosure** | Exposed HTTP `@open-pencil/mcp` port leaks mockups | Local process reads private product UI | `SO_PEERCRED` UDS + `Cedar` gates (`ADR-0007`) |
| **Denial of Service** | Dual WASM heaps (`CanvasKit` + `Taffy`) bloat RAM | Slow canvas or browser tab crash | Native GPU `srx-ui` + native `taffy` (`ADR-0001`) |
| **Elevation of Privilege** | Agent writes arbitrary design/export paths via MCP | Overwrites unrelated repo files | Scoped `Cedar` write policy + CoW checkpoints |

---

## Competitive Positioning and TCO

| Dimension | `OpenPencil` (`v0.18.0`) | Sharbh (`srx-design` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | `MIT` core + `Apache-2.0` Cloud | `MIT` pure-Rust core | Auditable `MIT` |
| **Pricing / TCO** | Free local; dual JS/WASM maintenance cost | Free native Rust; zero webview tax | Zero SaaS fee |
| **Idle RSS / Footprint** | Tauri + Vue + `CanvasKit`/`Taffy` WASM | Native GPU `srx-ui` + native `taffy` | Low native RSS |
| **Offline / Air-Gap** | Local `.fig` offline; optional Cloud relay | Full offline codec + `iroh` LAN sync | `AirgapLocal` default |
| **Layout Bridge** | JS-to-WASM `Taffy` serialization hop | Direct native Rust `taffy` calls | Zero bridge tax |
| **P2P Transport** | Separate `Yjs` + WebRTC (`Trystero`) | Unified `srx-collab` + `iroh` QUIC | Single sync stack |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Local-first designer:** Opens `.fig` files without Figma cloud accounts; switching to `srx-design` keeps binary parity with zero webview friction.
* **Design-to-code engineer:** Drives layout updates via MCP; moving from `@open-pencil/mcp` to `Cedar`-gated `srxd` removes silent-overwrite friction.
* **Systems performance team:** Drops redundant JS-to-WASM layout hops; migration to native `taffy` cuts heap and latency friction.
* **Air-gapped team:** Syncs canvases offline without WebRTC signaling clouds; `iroh` LAN sync removes relay lock-in.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **Unscoped MCP overwrite** | Agent mutates layers with no undo gate | Destroyed design frames or tokens | High | `Cedar` scope + atomic undo checkpoints (`ADR-0007`) |
| **Figma parity loss** | Complex booleans or variable modes dropped | Broken visual round-trip on save | Medium | Round-trip fixture tests + non-destructive warnings |
| **Dual WASM heap bloat** | `CanvasKit` + `Taffy` run inside webview | High RAM use on large files | Medium | Native GPU `srx-ui` + Rust `taffy` (`ADR-0001`) |
| **WebRTC NAT failure** | Firewall blocks direct P2P signaling | Peers disconnect without Cloud relay | Low | Unified `iroh` QUIC relay (`ADR-0006`) |
| **Malformed `.fig` bomb** | Crafted `Zstd` archive expands huge buffer | Desktop app OOMs on file open | High | Decompression byte cap in pure-Rust codec |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Local-first product designers, design-to-code engineers, and air-gapped teams needing `.fig` binary compatibility and agent MCP edits without Figma SaaS. |
| **Positioning & Messaging** | `MIT` vector design editor (`v0.18.0`, `10,944` stars) delivering native `Kiwi`/`Zstd` `.fig` read/write, `Taffy` Flexbox/Grid, `Yjs` P2P, and `@open-pencil/mcp`. |
| **Distribution & Acquisition Channels** | GitHub (`open-pencil/open-pencil`), Tauri v2 desktop builds, browser web app, npm `@open-pencil/mcp` (`stdio`/HTTP), and `Apache-2.0` OpenPencil Cloud. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` editor, CLI, Vue SDK, and MCP server plus free self-hostable `Apache-2.0` Cloud relay; commercial hosting revenue remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Designers open `.fig` files offline, collaborate via account-free `Yjs` WebRTC rooms, and attach Claude Code, Cursor, or Windsurf over `@open-pencil/mcp`. |
| **Ecosystem, Partnerships & Moats** | Rare open `.fig` binary codec, Figma clipboard interchange, Vue SDK embedding, and bidirectional MCP mutations create high community pull. |
| **Retention, Expansion & Risks** | Dual `CanvasKit` + `Taffy` WASM heaps inside Tauri v2 (`Unmeasured` latency), separate WebRTC sync, unconfined MCP writes, and unverified Figma parity threaten retention. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target systems-performance and security teams hitting `CanvasKit` + `Taffy` WASM heap bloat, WebRTC NAT failures, or unconfined `@open-pencil/mcp` layer overwrites.
* **Migration and proof-of-value:** Bridge existing `@open-pencil/mcp` flows temporarily while moving `.fig` inspection onto `srx-design` (native Rust `taffy` + clean-room `Kiwi`/`Zstd` codec), `srx-ui` GPU rendering, `srx-collab` + `iroh` QUIC, and `Cedar` undo gates (`ADR-0001`, `ADR-0002`, `ADR-0006`, `ADR-0007`).
* **Counter-messaging:** Deliver local-first `.fig` binary fidelity and agent layout editing natively in pure Rust with zero JS-to-WASM layout hops or webview RAM tax.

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

* [ADR-0001: Cross-Platform UI Architecture](../../adr/0001-ui.md)
* [ADR-0002: Local-First CRDT Collaboration](../../adr/0002-crdt.md)
* [ADR-0006: Transport and P2P Networking](../../adr/0006-transport.md)
* [ADR-0007: Sandbox and Isolation Policy](../../adr/0007-sandbox.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [OpenDesign](../opendesign/README.md)
* [DESIGN.md](../design-md/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

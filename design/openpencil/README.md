# OpenPencil

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** Core/MCP **MIT**; Cloud **Apache-2.0**
* **Language / Stack:** TS/Vue 3, Rust/Tauri v2, CanvasKit WASM, `Taffy` WASM, `.fig` Kiwi+Zstd codec, Yjs
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenPencil** (`open-pencil/open-pencil`)

---

## Core Concepts & Technical Mechanisms

Local-first vector canvas with `.fig` read/write, Rust/`Taffy` layout engine, CRDT collab, and MIT MCP server.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS/Vue 3, Rust/Tauri v2, CanvasKit WASM, `Taffy` WASM, `.fig` Kiwi+Zstd codec, Yjs.
* Licensing & supply-chain posture: Core/MCP **MIT**; Cloud **Apache-2.0**.
* Verdict rationale: Clean-room build local-first `.fig`/layout/canvas preview panes natively in Rust (`Taffy` + GPU renderer) without Vue/Tauri webviews.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Local-first vector canvas with `.fig` read/write, Rust/`Taffy` layout engine, CRDT collab, and MIT MCP server.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room build local-first `.fig`/layout/canvas preview panes natively in Rust (`Taffy` + GPU renderer) without Vue/Tauri webviews.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Core/MCP **MIT**; Cloud **Apache-2.0**; TS/Vue 3, Rust/Tauri v2, CanvasKit WASM, `Taffy` WASM, `.fig` Kiwi+Zstd codec, Yjs).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

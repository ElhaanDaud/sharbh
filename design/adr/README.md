# Sharbh Architecture Decision Records (`design/adr/`)

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Status:** All 7 gates **Accepted** (ready for `/egm-draft` normative specs)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

These seven records lock Sharbh's foundation crates and runtime boundaries before `/egm-draft` starts. Each record documents trade-offs, a first-party library or fork path, future enhancements, rejected options, and an exit trigger.

## First-Party Library and Fork Policy

Sharbh treats every `Foundation` crate as a replaceable dependency behind an internal trait.

* If an upstream crate meets Sharbh's needs, link it behind the trait and pin its version.
* If an upstream crate lacks required capabilities, fork permissive allowlisted code with attribution or build a new clean-room pure-Rust `ade-*` crate.
* Never copy source code, prompts, templates, or verbatim schemas from copyleft, source-available, proprietary, or all-rights-reserved repositories.

## Decision Summary

| ADR | Gate | Status | Chosen Stack | License | Unlocked Spec |
| :--- | :--- | :--- | :--- | :--- | :--- |
| [ADR-0001](./0001-gpu-ui-framework.md) | GPU UI Framework | **Accepted** | `gpui` (`0.2.x–0.3.x`) behind UDS RPC | `Apache-2.0` | Desktop client and `AccessKit` |
| [ADR-0002](./0002-crdt-engine.md) | CRDT Engine | **Accepted** | `loro` (Eg-walker) | `MIT OR Apache-2.0` | `DeltaDB` and `ade-collab-worker` |
| [ADR-0003](./0003-local-search-backend.md) | Local Search Backend | **Accepted** | Bundled SQLite FTS5 (`ade-index.db`) | `MIT` / Public Domain | `ade-index-worker` |
| [ADR-0004](./0004-text-buffer-line.md) | Text Buffer Line | **Accepted** | `ropey 1.6.x` with typed offsets | `MIT` | `ade-editor-core` |
| [ADR-0005](./0005-vt-parser-backend.md) | VT Parser Backend | **Accepted** | `alacritty_terminal 0.26.x` (opt `libghostty-vt`) | `Apache-2.0` | `ade-pty-shim` `VtBackend` |
| [ADR-0006](./0006-agent-runtime-and-llm-transport.md) | Agent Runtime and Transport | **Accepted** | First-party loop + `opencode-ai` | `MIT` | `ade-agent-worker` and `ade-llm-worker` |
| [ADR-0007](./0007-ptc-and-extension-boundary.md) | PTC and Extension Boundary | **Accepted** | `WASI 0.3` + opt `psychoscript` | `Apache-2.0 WITH LLVM-exception` / `MIT` | `ade-wasm-worker` and PTC |

## Trade-offs and Future Enhancements Matrix

| ADR | Primary Trade-off | Mitigation | First-Party / Fork Path | Key Future Enhancements |
| :--- | :--- | :--- | :--- | :--- |
| [ADR-0001](./0001-gpu-ui-framework.md) | Missing table, editor, and a11y widgets; large shader graph | Build `ade-editor-core`, `AccessKit`, and `ADEMark` gates | Fork `gpui` or build `ade-ui-kit` / `sharbh-gpu` | Partial-damage paint, `cpu-boot`, headless UI test driver, narrow `<768 px`, `wasm32` |
| [ADR-0002](./0002-crdt-engine.md) | Non-Yjs wire bytes; undo vs checkpoint split | JSON/OT edge bridge; separate `Keystroke Undo` | Fork `loro` or build clean-room `ade-crdt` | Binary `iroh` deltas, `ChangeId` compaction, MLS mailboxes, time-travel UI |
| [ADR-0003](./0003-local-search-backend.md) | Slower than `tantivy` on huge regex queries; alpha vectors | Optional `Zoekt`; rebuildable schema stamp | Build safe pure-Rust `ade-search-index` | Merkle SHA-256 skip, `SCIP` PageRank RRF, quantized HNSW/IVF |
| [ADR-0004](./0004-text-buffer-line.md) | `char`-to-byte conversion; no generic `SumTree` | Typed offset newtypes and `proptest` round-trips | Fork `ropey` or build clean-room `ade-rope` | `ropey 2.0` bytes, multi-cursor CAS, `O(log n)` block heights, `>100 MB` paging |
| [ADR-0005](./0005-vt-parser-backend.md) | Kitty gaps on pure-Rust default; optional Zig SBOM | Feature-gate `libghostty-vt` behind `VtBackend` | Fork `alacritty_terminal` or build `ade-vt` | Pure-Rust Kitty parity, `DEC 2026`, LZ4 scrollback, `100 KB/5 KB` `FlowControl` |
| [ADR-0006](./0006-agent-runtime-and-llm-transport.md) | Pre-1.0 (`0.1.1`) churn; block `.from_env()` | Pin revisions behind `LlmTransport`; use `.no_auth()` | Fork `opencode-ai` or build `ade-llm-transport` | Fallback chains, `60k`-lead compaction, local+remote router, `CAS` `read_cas_span` |
| [ADR-0007](./0007-ptc-and-extension-boundary.md) | Two runtimes widen test matrix; Cranelift CVEs | Pin `wasmtime 48.0.x` LTS; run `AgentPolicyGate` | Fork `psychoscript` or build `ade-ptc-vm` | WASI 0.3 async streams, `SCM_RIGHTS` SHM, `toBytes` resume, `wasmCloud` burst |

## Dependency Map to `/egm-draft` Specs

```mermaid
flowchart LR
    ADR1["ADR-0001: gpui"] --> S1["Desktop UI + AccessKit"]
    ADR2["ADR-0002: loro"] --> S2["DeltaDB + ade-collab-worker"]
    ADR3["ADR-0003: SQLite FTS5"] --> S3["ade-index-worker"]
    ADR4["ADR-0004: ropey 1.6.x"] --> S4["ade-editor-core"]
    ADR5["ADR-0005: alacritty_terminal"] --> S5["ade-pty-shim"]
    ADR6["ADR-0006: opencode-ai"] --> S6["ade-agent-worker + ade-llm-worker"]
    ADR7["ADR-0007: WASI 0.3 + psychoscript"] --> S7["ade-wasm-worker + PTC"]
```

## Cross-References

* [Sharbh Concept Brief](../sharbh_modular_rust_ade.md)
* [ADE Landscape Matrix](../ade_landscape_matrix.md)
* [Design Directory Index](../INDEX.md)
* [arXiv Research Index](../../research/README.md)
* [Root README](../../README.md)

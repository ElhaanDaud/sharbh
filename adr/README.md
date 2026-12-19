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
| [ADR-0001](./ui.md) | GPU UI Framework | **Accepted** | `gpui` (`0.2.x–0.3.x`) behind UDS RPC | `Apache-2.0` | Desktop client and `AccessKit` |
| [ADR-0002](./crdt.md) | CRDT Engine | **Accepted** | `loro` (Eg-walker) | `MIT OR Apache-2.0` | `DeltaDB` and `srb-collab` |
| [ADR-0003](./search.md) | Local Search Backend | **Accepted** | Bundled SQLite FTS5 (`srb-index.db`) | `MIT` / Public Domain | `srb-index` |
| [ADR-0004](./buffer.md) | Text Buffer Line | **Accepted** | `ropey 1.6.x` with typed offsets | `MIT` | `srb-editor` |
| [ADR-0005](./vt.md) | VT Parser Backend | **Accepted** | `alacritty_terminal 0.26.x` (opt `libghostty-vt`) | `Apache-2.0` | `srb-pty` `VtBackend` |
| [ADR-0006](./transport.md) | Agent Runtime and Transport | **Accepted** | First-party loop + `opencode-ai` | `MIT` | `srb-agent` and `srb-llm` |
| [ADR-0007](./sandbox.md) | PTC and Extension Boundary | **Accepted** | `WASI 0.3` + opt `psychoscript` | `Apache-2.0 WITH LLVM-exception` / `MIT` | `srb-wasm` and PTC |

## Trade-offs and Future Enhancements Matrix

| ADR | Primary Trade-off | Mitigation | First-Party / Fork Path | Key Future Enhancements |
| :--- | :--- | :--- | :--- | :--- |
| [ADR-0001](./ui.md) | Missing table, editor, and a11y widgets; large shader graph | Build `srb-editor`, `AccessKit`, and `ADEMark` gates | Fork `gpui` or build `srb-ui-kit` / `sharbh-gpu` | Partial-damage paint, `cpu-boot`, headless UI test driver, narrow `<768 px`, `wasm32` |
| [ADR-0002](./crdt.md) | Non-Yjs wire bytes; undo vs checkpoint split | JSON/OT edge bridge; separate `Keystroke Undo` | Fork `loro` or build clean-room `srb-crdt` | Binary `iroh` deltas, `ChangeId` compaction, MLS mailboxes, time-travel UI |
| [ADR-0003](./search.md) | Slower than `tantivy` on huge regex queries; alpha vectors | Optional `Zoekt`; rebuildable schema stamp | Build safe pure-Rust `srb-search` | Merkle SHA-256 skip, `SCIP` PageRank RRF, quantized HNSW/IVF |
| [ADR-0004](./buffer.md) | `char`-to-byte conversion; no generic `SumTree` | Typed offset newtypes and `proptest` round-trips | Fork `ropey` or build clean-room `srb-rope` | `ropey 2.0` bytes, multi-cursor CAS, `O(log n)` block heights, `>100 MB` paging |
| [ADR-0005](./vt.md) | Kitty gaps on pure-Rust default; optional Zig SBOM | Feature-gate `libghostty-vt` behind `VtBackend` | Fork `alacritty_terminal` or build `srb-vt` | Pure-Rust Kitty parity, `DEC 2026`, LZ4 scrollback, `100 KB/5 KB` `FlowControl` |
| [ADR-0006](./transport.md) | Pre-1.0 (`0.1.1`) churn; block `.from_env()` | Pin revisions behind `LlmTransport`; use `.no_auth()` | Fork `opencode-ai` or build `srb-transport` | Fallback chains, `60k`-lead compaction, local+remote router, `CAS` `read_cas_span` |
| [ADR-0007](./sandbox.md) | Two runtimes widen test matrix; Cranelift CVEs | Pin `wasmtime 48.0.x` LTS; run `AgentPolicyGate` | Fork `psychoscript` or build `srb-ptc` | WASI 0.3 async streams, `SCM_RIGHTS` SHM, `toBytes` resume, `wasmCloud` burst |

## Dependency Map to `/egm-draft` Specs

```mermaid
flowchart LR
    ADR1["ADR-0001: gpui"] --> S1["Desktop UI + AccessKit"]
    ADR2["ADR-0002: loro"] --> S2["DeltaDB + srb-collab"]
    ADR3["ADR-0003: SQLite FTS5"] --> S3["srb-index"]
    ADR4["ADR-0004: ropey 1.6.x"] --> S4["srb-editor"]
    ADR5["ADR-0005: alacritty_terminal"] --> S5["srb-pty"]
    ADR6["ADR-0006: opencode-ai"] --> S6["srb-agent + srb-llm"]
    ADR7["ADR-0007: WASI 0.3 + psychoscript"] --> S7["srb-wasm + PTC"]
```

## Cross-References

* [Sharbh Concept Brief](../design/sharbh.md)
* [ADE Landscape Matrix](../design/landscape.md)
* [Design Directory Index](../design/INDEX.md)
* [arXiv Research Index](../research/README.md)
* [Root README](../README.md)

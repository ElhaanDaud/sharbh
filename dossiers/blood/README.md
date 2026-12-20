# Blood (`anomalyco/blood`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [anomalyco/blood](https://github.com/anomalyco/blood)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Self-hosting memory-safe systems language (`LLVM 18` native backend + `WebAssembly`/`WASI`), algebraic effects, refinement types, content-addressed definitions (no garbage collector, zero `unsafe`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Blood** (`anomalyco/blood`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/blood` | SPDX `MIT` | stars `2,605` | pushed `2026-12-13` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Blood (`anomalyco/blood`) is an experimental `MIT`-licensed, self-hosting systems programming language compiling to native code (`LLVM 18`) and `WebAssembly`/`WASI`. It pairs zero-`unsafe` memory safety and typed algebraic effects with Unison-style content-addressed definitions aimed at verifiable AI-assisted systems development.

* **Zero `unsafe` escape hatch:** Enforces memory safety with no tracing garbage collector and no `unsafe` keyword, replacing Rust-style lifetime annotations with value semantics and generational memory references.
* **Typed algebraic effects:** Declares side effects (I/O, state, errors, external capabilities) directly inside function signatures and handles them cleanly in user code (similar conceptually to `Koka` or `Effect-TS`).
* **Refinement types:** Encodes bounds and domain constraints (such as array index ranges) directly into types checked at compile time.
* **Multiple dispatch:** Selects function implementations dynamically across all argument types, drawing inspiration from `Julia`.
* **Content-addressed hashed definitions:** Keys functions and types by cryptographic AST/semantic hash (Unison-style) rather than fragile filenames, eliminating rename drift and redundant recompilation.
* **Millisecond-scale incremental checks:** Targets tight feedback loops suited to interactive editors and iterative coding-agent edit cycles.
* **`LLVM 18` native codegen:** Emits optimized native machine code for CLI tools and server workloads.
* **`WebAssembly` / `WASI` target:** Compiles isolated effect-bounded modules straight to `WASM`/`WASI` guests runnable inside `wasmtime`.
* **Self-hosting bootstrap:** Compiler infrastructure is written in Blood itself, targeting byte-identical multi-generation bootstrap binaries.
* **Permissive `MIT` license:** Cleanly aligned with Sharbh's design-reference and `WASI` guest rules.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Self-hosting Blood compiler CLI building native `LLVM 18` and `WASI`/`WASM` targets. |
| TUI | None | Compiler stdout/diagnostic output only. |
| Desktop GUI | None | No standalone desktop ADE. |
| IDE | Partial | Emerging editor/LSP tooling far smaller than `rust-analyzer`. |
| Web | Partial | Compiles to `WASM` modules; no first-party hosted web IDE. |
| Mobile | None | No native mobile IDE or compiler target. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Dual backend targets:** Supports native executables via `LLVM 18` plus sandboxed `WASM`/`WASI` output suitable for `wasmtime` hosts.
* **Effect handler discipline:** Functions calling I/O or host operations must explicitly propagate or handle corresponding algebraic effect types.
* **Related lineage:** Earlier research repos (such as `jkindrix/blood`) carry dual `MIT OR Apache-2.0` licensing; Sharbh pins references to `anomalyco/blood` (`MIT`).
* **Ecosystem maturity note:** Experimental language lifecycle means compilers, stdlib APIs, and diagnostics evolve rapidly without Rust's stability guarantees.

---

## Architecture

```mermaid
flowchart LR
  Src["Blood Source (Effects + Refinements + Zero unsafe)"] --> Hash["Content-Addressed AST / Semantic Hash"]
  Hash --> Check["Type / Effect / Refinement Checker"]
  Check --> LLVM["LLVM 18 Native Machine Code"]
  Check --> WASI["WebAssembly / WASI Guest Module"]
  WASI --> Host["Sharbh srx-wasm (wasmtime + fuel Caps)"]
```

* Combining explicit algebraic effects with content-addressed hashing aligns naturally with capability-gated `WASI` execution and incremental proof caching.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,605` GitHub stars, pushed `2026-12-13`, license `MIT`.
* **Ecosystem gap:** Library, debugger, profiler, and IDE ecosystem remains far smaller than stable Rust (`1.100.x`, rolling MSRV `1.92.0+`).
* **Benchmark note:** Sharbh contains no measured compile-speed or runtime comparison between Blood (`LLVM 18`) and stable Rust.

---

## Architectural Trade-offs, Security & User Pain Points

* **Immature library ecosystem:** Cannot replace Rust's audited crate graph (`tokio`, `rustls`, `wasmtime`, `tree-sitter`, `cedar-policy`, `rusqlite`, `iroh`, `wgpu`).
* **Tooling and debugger gap:** Fewer production profilers, fuzzers, IDE integrations, and long-term ABI guarantees than stable Rust.
* **Runtime check trade-off:** Generational references avoid Rust borrow-checker friction at the cost of runtime generation checks compared to purely static zero-cost borrows.
* **External compiler maintenance:** Embedding an experimental self-hosting compiler inside Sharbh's core build pipeline would stall cross-platform packaging.
* **Language safety != OS sandbox:** Compiling memory-safe code still requires outer `wasmtime` / `srx-sandbox` isolation against DoS, resource exhaustion, and host-call abuse.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines zero `unsafe`, typed algebraic effects, refinement types, and content-addressed hashing inside one `MIT` systems language.
* Strong conceptual fit for generating auditable, effect-bounded `WASI` guest plugins.
* Fast incremental re-checks support tight interactive coding-agent edit loops.

### How Sharbh Outperforms or Uses It
* **Optional target language & `WASI` guest (`Interop`):** Developers authoring Blood projects run the external Blood compiler/LSP inside Sharbh worktrees and execute Blood-compiled `WASM` modules inside `srx-wasm` (`wasmtime 48.0.x` LTS) under `fuel` and linear-memory caps.
* **Proof-cache architecture reuse:** Blood's Unison-style content-addressed hashing directly informs `srx-oracle.db` verification cache keys—`(ast_hash, spec_hash, solver_version, flags)`—skipping re-verification across whitespace or rename edits.
* **Capability alignment:** Mirrors Sharbh's capability-passing model in `srx-sandbox` (`psychoscript` removed per `ADR-0007`), requiring explicit `Cedar` / `AgentPolicyGate` grants for every external effect.

### Structural Weaknesses Sharbh Refuses to Inherit
* No replacement of stable Rust (`1.100.x`, MSRV `1.92.0+`) as Sharbh's host language or sacrifice of Rust's security/UI crate ecosystem.
* No external self-hosting compiler linked inside `srxd`.
* No assumption that a memory-safe guest language removes the need for OS or `WASI` sandboxing.

---

## Primary Sources

* [anomalyco/blood GitHub repository](https://github.com/anomalyco/blood)
* [MIT License text](https://opensource.org/license/mit)
* [LLVM Project documentation (LLVM 18)](https://llvm.org/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
* [ADR-0009: Two-Track Architecture](../../adr/0009-shulini.md)

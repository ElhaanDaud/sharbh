# Fire (`justrach/firelang`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [justrach/firelang](https://github.com/justrach/firelang)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** AI-agent-native language compiling to native binaries (via `Zig` linker) and `WebAssembly` (`WASM` + `.d.ts`/JS wrappers), `requires`/`ensures` contracts, built-in `fire pkg` / `fire add` (`SHA-256`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Fire** (`justrach/firelang`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `justrach/firelang` | SPDX `MIT` | release `v0.0.3.9` | stars `113` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Fire (`justrach/firelang`, `v0.0.3.9`) is an `MIT`-licensed experimental programming language built explicitly for AI coding agents and iterative contract-preserving optimization loops.

* **Checkable Design-by-Contract clauses:** Embeds `requires` preconditions and `ensures` postconditions directly beside function signatures so automated verifiers check agent edits statically or dynamically.
* **Automated prover hooks:** Targets formal verification workflows (`Z3`, `Lean`) verifying behavioral equivalence before promoting candidate optimizations.
* **Dual native + `WASM` compilation:** Emits standalone native binaries (Linux, macOS, Windows on `x64`/`arm64`) using `Zig` for linking, plus `WebAssembly` modules with TypeScript declarations and JS wrappers.
* **Zero heavy runtime:** Compiled binaries run standalone with no Python or JavaScript VM requirement.
* **Built-in package manager (`fire pkg` / `fire add`):** Fetches small reusable packages (such as `ringkit`, `bytekit`, `debounce`) verified locally via `SHA-256` digests.
* **Agent-friendly compiler diagnostics:** Aims for unambiguous compiler feedback enabling automated generate-check-refine cycles without human parsing.
* **Composable optimization kernels:** Structures small units so successive agent runs swap faster or lower-memory implementations while holding contract signatures fixed.
* **Interactive browser playground:** Executes and tests compiled `WASM` modules directly inside the browser (`firelang.si`).
* **Active early prototyping:** Rapid `v0.0.x` commits (`pushed 2026-12-20`, `113` stars) reflect active experimental exploration.
* **Permissive `MIT` license:** Cleanly compatible with optional `WASI` guest execution and architectural study.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `fire` compiler/package CLI (`build`, `check`, `pkg`, `add`) targeting native and `WASM`. |
| TUI | None | Compiler stdout diagnostics only. |
| Desktop GUI | None | No standalone desktop ADE. |
| IDE | Partial | Early editor syntax/tooling; far smaller than `rust-analyzer`. |
| Web | Full | Interactive browser playground (`firelang.si`) executing compiled `WASM` modules. |
| Mobile | None | No native mobile IDE. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Cross-platform linker:** Native builds rely on `Zig` as the underlying linker/toolchain targeting Linux, macOS, and Windows across `x64` and `arm64`.
* **Digest-verified packages:** `fire add` checks downloaded packages against local `SHA-256` hashes before linking.
* **External solver tools:** Heavy formal verification hooks invoke external `Z3` or `Lean 4` binaries (kept out-of-process per Sharbh Section 17.2).
* **Pre-1.0 churn:** Version `v0.0.3.9` signals fast-moving grammar and stdlib changes unfit for core ADE infrastructure.

---

## Architecture

```mermaid
flowchart LR
  Agent["Coding Agent"] --> Src["Fire Source (requires / ensures Contracts)"]
  Src --> Comp["fire Compiler + fire pkg (SHA-256)"]
  Comp --> Verify["Z3 / Lean 4 Verification (Tier 2 External)"]
  Comp --> Native["Native Binary (via Zig Linker)"]
  Comp --> WASM["WASM Module (+ .d.ts / JS Wrapper)"]
  WASM --> Host["Sharbh srx-wasm (wasmtime + fuel Caps)"]
```

* Pairing contract-checked compilation with `WASM` emission makes Fire straightforward to run as an isolated guest while keeping experimental compilers outside `srxd`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `113` GitHub stars, release `v0.0.3.9`, pushed `2026-12-20`, license `MIT`.
* **Adoption stage:** Very early experimental (`v0.0.3.9`, `113` stars) with small library and debugger coverage.
* **Benchmark note:** Sharbh contains no measured execution-speed or verification-time benchmark comparing Fire against Rust + `Verus` or `Kani`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Early-stage ecosystem:** Tiny standard/third-party library catalog, limited debuggers, and unstable `0.0.x` grammar prevent use as a host ADE language.
* **Heavy external prover latency:** Invoking `Z3` or `Lean 4` adds compile-time spikes and non-Cargo binary dependencies (Section 17.2).
* **Narrow algorithmic sweet spot:** Optimized for small contract-checked kernels rather than large GUI, PTY, or OS-daemon codebases.
* **No host-level isolation alone:** Agent-generated `WASM` outputs still require `wasmtime` `fuel` and linear-memory caps to prevent infinite loops or OOM DoS.
* **`Zig` toolchain dependency:** Native linking pulls an external `Zig` toolchain outside Rust's Cargo ecosystem.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Makes contract-preserving iterative optimization by chained AI agents a first-class language primitive.
* `SHA-256`-verified package adds and dual native/`WASM` targets align cleanly with reproducible guest sandboxing.
* Permissive `MIT` license enables transparent evaluation and guest experimentation.

### How Sharbh Outperforms or Uses It
* **Optional target & `WASI` guest (`Interop`):** Discovers `fire` via `srx doctor`; never bundles the compiler inside Sharbh's `MIT` archives. Executes compiled `WASM` modules in `srx-wasm` (`wasmtime 48.0.x` LTS with `fuel` + memory caps) and caches `Z3`/`Lean` runs inside `srx-verify` Tier 2 keyed by `(ast_hash, spec_hash, solver_version, flags)`.
* **Generalized optimization for mainstream languages:** Applies Fire's *"propose -> verify contract -> benchmark -> promote"* loop to **Rust, C, Python, and TypeScript** using `srx-oracle` blind holdouts, `bolero`/`proptest` differential checks, and `hyperfine`/bench gates—no language rewrite required.

### Structural Weaknesses Sharbh Refuses to Inherit
* No experimental compilers or heavy `Lean 4` toolchains linked into `srxd`.
* No forcing repos off Rust, Python, TypeScript, or Go to obtain contract-checked optimization loops.
* No un-metered `WASM` guest execution lacking `fuel` and memory caps.

---

## Primary Sources

* [justrach/firelang GitHub repository](https://github.com/justrach/firelang)
* [Fire language site and WASM playground](https://firelang.si/)
* [justrach/firelang releases (v0.0.3.9)](https://github.com/justrach/firelang/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D, Section 14, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

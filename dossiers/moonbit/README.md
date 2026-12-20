# MoonBit

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [moonbitlang/moonbit-docs](https://github.com/moonbitlang/moonbit-docs)
* **Access & License:** Mixed — **Apache-2.0** core standard libraries; **Relaxed SSPL** (non-OSI source-available) compiler during beta (user output artifacts unrestricted)
* **Language / Stack:** Statically-typed, garbage-collected multi-target language compiling to compact `WasmGC` / `WASI` Component Model binaries, JavaScript, and native code via `moon` CLI
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **MoonBit** (`moonbitlang/*`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `moonbitlang/moonbit-docs` | SPDX `NOASSERTION` | release `v1.0.0-rc2` | stars `2,607` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

MoonBit (`v1.0.0-rc2`) targets fast compilation, compact WebAssembly artifacts, and strict static checking for cloud/edge functions and LLM-authored plugin workloads.

* **Wasm-first output (`WasmGC` and Component Model):** Compiles to compact WebAssembly modules (documentation highlights roughly 27 KB HTTP handlers), enabling fast cold starts inside `wasmtime`.
* **Managed GC memory model:** Eliminates manual borrow-lifetime annotation for simple plugin authors while preserving strong static types and exhaustive pattern matching.
* **Unified `moon` CLI:** Bundles project init, build, test, formatting, doc generation, and package management in one toolchain binary.
* **Package registry (`mooncakes.io`):** Hosts reusable community libraries outside `crates.io` and `npm`.
* **AI-oriented guidance (`moonbitlang/skills`):** Publishes portable coding-agent skills documenting syntax, testing, and module conventions for LLMs.
* **Multi-target emission:** Produces WebAssembly, JavaScript, and native binaries from one shared codebase.
* **Mixed license boundary:** Core libraries carry `Apache-2.0`, while the compiler uses **Relaxed SSPL** terms restricting commercial compiler modification during beta without restricting compiled user artifacts.
* **Module manifest layout:** Projects declare package metadata in `moon.mod.json` and per-package imports and test hooks in `moon.pkg.json`, giving LLMs deterministic, schema-checked project boundaries.
* **Native inline test blocks:** Embeds `test "name" { ... }` blocks and snapshot expectations (`inspect`) directly beside implementation code so `moon test` runs verification without extra test harnesses.
* **Trait-based generic interfaces:** Supports structural traits, algebraic data types, exhaustive `match` expressions, and error-return annotations (`!`) that fail compilation on unhandled failure paths.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `moon` all-in-one CLI handles build, test, check, fmt, publish, and component bundling. |
| TUI | None | Standard terminal diagnostics and test runner output; no full-screen TUI. |
| Desktop GUI | None | No standalone desktop GUI. |
| IDE | Partial | Official VS Code extension with LSP diagnostics and interactive code actions. |
| Web | Partial | Browser playground (`try.moonbitlang.com`) and `mooncakes.io` registry portal. |
| Mobile | None | No official mobile IDE client. |
| Tablet | None | Browser playground only. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Target selection:** `moon build --target wasm-gc`, `--target wasm`, `--target js`, and `--target native` switch compilation backends.
* **Agent skills repo:** `moonbitlang/skills` distributes reusable `SKILL.md` packs for external coding agents.
* **Release check mode:** `moon check --deny-warn` enforces strict diagnostic failure inside CI pipelines.
* **License distinction:** Compiled `.wasm` user outputs are unrestricted under Relaxed SSPL, whereas compiler source redistribution stays prohibited under Sharbh's `MIT` core allowlist.
* **Component Model workflow:** `wit-bindgen` or `moon component` adapters wrap exported `moon` functions into typed `WASI` Component Model worlds for execution inside `wasmtime`.
* **Snapshot test update flag:** `moon test --update` refreshes inline `inspect(...)` snapshot assertions inside source files during rapid refactoring loops.
* **Formatter check flag:** `moon fmt --check` verifies canonical formatting inside CI without rewriting working-tree files.

---

## Architecture

```mermaid
flowchart LR
  Dev["External Developer Machine"] --> Moon["User-Installed moon CLI (Relaxed SSPL)"]
  Moon --> Wasm["Compiled .wasm Guest (Apache-2.0 stdlib)"]
  Wasm --> CAS["CAS Content Hash + Attribution (srx-cas)"]
  CAS --> Host["srx-wasm (wasmtime 48.0.x LTS)"]
  Host --> Caps["Fuel, Memory Caps, and Cedar Grants"]
```

* Keeping `moon` strictly external isolates Sharbh's `MIT` Cargo workspace and release archives from non-OSI compiler terms.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,607` GitHub stars, release `v1.0.0-rc2`, pushed `2026-12-18`, SPDX `NOASSERTION` (`moonbitlang/moonbit-docs` docs repo).
* **Binary size claim:** Project documentation cites roughly 27 KB compiled WebAssembly output for minimal HTTP service handlers.
* **Benchmark note:** Sharbh contains no measured cold-start or memory benchmark comparing MoonBit `WasmGC` guests with Rust `wasm32-wasip2` guests inside `wasmtime`.
* **Diagnostic throughput:** Incremental `moon check` skips full backend codegen so type, trait, and exhaustiveness checks return rapidly inside agent edit loops.
* **Dependency audit boundary:** External `mooncakes.io` packages require separate license and provenance checks because they live outside `Cargo.lock` and `cargo-deny`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Non-OSI compiler license (Relaxed SSPL):** Blocks vendoring, linking, or redistributing the MoonBit compiler inside Sharbh's `MIT` core or release archives.
* **Smaller library ecosystem:** Fewer audited cryptography, parsing, and security crates exist on `mooncakes.io` than on `crates.io`.
* **`WasmGC` host requirement:** Guests compiled with `--target wasm-gc` require `WasmGC` runtime support rather than plain linear-memory Wasm 1.0 hosts.
* **External install friction:** Contributors must install and update `moon` outside Cargo, complicating reproducible offline builds.
* **Sandbox trust boundary:** Any third-party compiled `.wasm` guest still requires strict `fuel`, linear-memory caps, and capability attenuation inside `wasmtime`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Small `WasmGC` artifacts, fast incremental compilation, and strict compiler diagnostics suit AI-authored sandboxed extensions and edge handlers.
* `Apache-2.0` standard libraries and unrestricted output artifacts allow safe runtime execution of externally built `.wasm` modules.

### How Sharbh Outperforms or Uses It
* **External guest compiler (`Interop` only):** Developers with `moon` installed externally compile WASI guests and run them inside `srx-wasm` (`wasmtime 48.0.x` LTS) under `fuel`, memory limits, and `Cedar` capability grants.
* **100% OSI first-party plugin path:** Sharbh promotes Rust targeting `wasm32-wasip2` and `WASI 0.3` as the primary plugin toolchain so contributors stay strictly within `MIT` and `Apache-2.0` tooling offline.
* **CAS provenance tracking:** External `.wasm` artifacts enter CAS storage with content hash and attribution metadata outside Cargo dependencies.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Relaxed SSPL compiler source or binary bundled inside Sharbh's `MIT` repository or release archives.
* No plugin ecosystem or offline developer flow gated on `moon` availability.
* No execution of guest `.wasm` modules without `wasmtime` `fuel`, linear-memory caps, and explicit capability grants.

---

## Primary Sources

* [moonbitlang/moonbit-docs GitHub repository](https://github.com/moonbitlang/moonbit-docs)
* [MoonBit language documentation](https://docs.moonbitlang.com/)
* [mooncakes.io package registry](https://mooncakes.io/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 8D, 17.2, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

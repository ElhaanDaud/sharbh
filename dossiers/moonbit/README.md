# MoonBit

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [moonbitlang/moonbit-docs](https://github.com/moonbitlang/moonbit-docs)
* **Access & License:** Mixed — **Apache-2.0** core standard libraries; **Relaxed SSPL** (non-OSI source-available) compiler during beta (user output artifacts unrestricted)
* **Language / Stack:** Statically-typed, garbage-collected multi-target language compiling to compact `WasmGC` / `WASI` Component Model binaries, JavaScript, and native code via `moon` CLI
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **MoonBit** (`moonbitlang/*`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `moonbitlang/moonbit-docs` | SPDX `NOASSERTION` | release `v1.0.0-rc2` | stars `2,610` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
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
* **License distinction:** Compiled `.wasm` user outputs are unrestricted under Relaxed SSPL, whereas compiler source redistribution stays prohibited under Sharbh's `Apache-2.0` core allowlist.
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

## Release Notes and Feature Evolution

* **v1.0.0-rc2 (`2026-12-18` snapshot):** Reaches release-candidate stability (`2,607` stars, `NOASSERTION` docs repo; `Apache-2.0` stdlib + Relaxed SSPL compiler).
* **Compact `WasmGC` outputs:** Emits small WebAssembly modules (~27 KB minimal HTTP handlers) tuned for fast `wasmtime` cold starts.
* **Unified `moon` toolchain:** Bundles init, build, check, test, format, doc generation, and `mooncakes.io` publishing in one CLI.
* **Inline tests and error checks:** Supports embedded `test "name"` blocks, `inspect` snapshot assertions, and mandatory `!` error-return handling.
* **Agent skill packs:** Publishes `moonbitlang/skills` to teach external coding agents syntax, `moon.mod.json`, and `moon.pkg.json` boundaries.

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `moon.mod.json` | Module manifest | Declares package metadata, version, and `mooncakes.io` dependencies. | Audited separately from `Cargo.lock` and `cargo-deny`. |
| `moon.pkg.json` | Package manifest | Configures per-package imports and test hooks deterministically. | Keeps LLM edits scoped to explicit package boundaries. |
| `moon build --target` | Target flag | Selects `wasm-gc`, `wasm`, `js`, or `native` compilation backend. | Emits guest `.wasm` artifacts for optional `srx-wasm` execution. |
| `moon check --deny-warn` | CI check flag | Runs fast incremental type and trait checks without full codegen. | Used in optional plugin verification pipelines. |
| `moon test --update` | Test flag | Refreshes inline `inspect(...)` snapshot assertions inside source files. | Disallowed on unattended CI checks; requires explicit review. |
| `moon fmt --check` | Format gate | Checks canonical formatting without rewriting working-tree files. | Safe read-only verification step inside `srx-verify`. |
| `moon` binary | External compiler | Distributed under non-OSI Relaxed SSPL terms during beta. | Strictly external; never vendored or redistributed in Sharbh archives. |

## Developer Workflow Analysis

1. **Compile externally:** Developers with host-installed `moon` run `moon check --deny-warn` and `moon build --target wasm-gc` outside Sharbh's Cargo graph.
2. **Verify inline tests:** `moon test` and `moon fmt --check` validate inline snapshot expectations before exporting the compiled `.wasm` artifact.
3. **Register CAS provenance:** Sharbh hashes the `.wasm` guest inside `srx-cas` with attribution metadata separated from `MIT` core dependencies.
4. **Execute sandboxed guest:** `srx-wasm` (`wasmtime 48.0.x` LTS) runs the guest under `fuel` limits, memory caps, and explicit `Cedar` capability grants.

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,607` GitHub stars, release `v1.0.0-rc2`, pushed `2026-12-18`, SPDX `NOASSERTION` (`moonbitlang/moonbit-docs` docs repo).
* **Binary size claim:** Project documentation cites roughly 27 KB compiled WebAssembly output for minimal HTTP service handlers.
* **Benchmark note:** Sharbh contains no measured cold-start or memory benchmark comparing MoonBit `WasmGC` guests with Rust `wasm32-wasip2` guests inside `wasmtime`.
* **Diagnostic throughput:** Incremental `moon check` skips full backend codegen so type, trait, and exhaustiveness checks return rapidly inside agent edit loops.
* **Dependency audit boundary:** External `mooncakes.io` packages require separate license and provenance checks because they live outside `Cargo.lock` and `cargo-deny`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Non-OSI compiler license (Relaxed SSPL):** Blocks vendoring, linking, or redistributing the MoonBit compiler inside Sharbh's `Apache-2.0` core or release archives.
* **Smaller library ecosystem:** Fewer audited cryptography, parsing, and security crates exist on `mooncakes.io` than on `crates.io`.
* **`WasmGC` host requirement:** Guests compiled with `--target wasm-gc` require `WasmGC` runtime support rather than plain linear-memory Wasm 1.0 hosts.
* **External install friction:** Contributors must install and update `moon` outside Cargo, complicating reproducible offline builds.
* **Sandbox trust boundary:** Any third-party compiled `.wasm` guest still requires strict `fuel`, linear-memory caps, and capability attenuation inside `wasmtime`.

---

## SWOT Analysis

* **Strengths:** Compact ~27 KB `WasmGC` outputs, fast incremental `moon check`, inline tests, exhaustive types, and `Apache-2.0` standard libraries.
* **Weaknesses:** Non-OSI Relaxed SSPL compiler license, smaller `mooncakes.io` ecosystem, `WasmGC` host requirement, and external install friction.
* **Opportunities:** Unrestricted compiled `.wasm` outputs allow safe optional execution inside `srx-wasm` (`wasmtime 48.0.x` LTS) for polyglot plugin authors.
* **Threats:** Relaxed SSPL terms block bundling or offline redistribution, and unaudited `mooncakes.io` packages sit outside `cargo-deny`.

## STRIDE Threat Model

| Threat Category | Attack Surface | Impact | Sharbh Mitigation |
| --- | --- | --- | --- |
| Spoofing | Tampered `.wasm` guest or spoofed `mooncakes.io` package. | Loads malicious plugin code inside ADE extension host. | Track SHA-256 content hashes and attribution inside `srx-cas`. |
| Tampering | Unreviewed `moon test --update` overwrites failing snapshots. | Hides regressions behind silently updated assertions. | Forbid `--update` in CI; diff snapshot edits explicitly. |
| Repudiation | Missing compiler version or SPDX metadata on guest `.wasm`. | Blocks compliance audits of redistributed plugin artifacts. | Record `moon` version and `Apache-2.0`/SSPL boundary in `srx-cas`. |
| Information Disclosure | Third-party `.wasm` guest attempts unauthorized filesystem reads. | Leaks workspace secrets from the host machine. | Enforce `wasmtime` capability attenuation and `Cedar` grants. |
| Denial of Service | Infinite loop or memory spike inside GC-managed Wasm guest. | Freezes extension host or exhausts desktop RAM. | Cap execution `fuel` and linear/GC memory limits in `srx-wasm`. |
| Elevation of Privilege | Compiler source accidentally vendored into `MIT` Sharbh repo. | Violates clean-room OSI license policy and legal compliance. | Keep `moon` strictly external as `Interop`; enforce `cargo-deny`. |

## Competitive Positioning and TCO

| Tool | License | Core Runtime | Wasm Output | Cost & Footprint Profile |
| --- | --- | --- | --- | --- |
| **MoonBit (`v1.0.0-rc2`)** | `Apache-2.0` stdlib + Relaxed SSPL | Managed GC compiler | ~27 KB `WasmGC` / Component Model | Free CLI; non-OSI compiler license; compact guest footprint. |
| **Rust (`wasm32-wasip2`)** | `MIT OR Apache-2.0` | Zero-cost native | Compact linear-memory Wasm | 100% OSI license; offline first-party path; zero GC overhead. |
| **AssemblyScript** | `Apache-2.0` | TypeScript-like subset | Linear-memory Wasm | Zero license cost; smaller type safety; extra npm footprint. |
| **TinyGo** | `BSD-3-Clause` | Go subset (LLVM) | Larger Wasm binaries | Permissive license; heavier GC runtime footprint than MoonBit. |
| **Sharbh `srx-wasm` host** | `MIT` | `wasmtime 48.0.x` LTS | Runs Rust + external `.wasm` | Bounded RAM footprint; offline-capable for Rust WASI guests. |

## Jobs-to-be-Done, Personas, and Switching Costs

* **Edge plugin engineer:** Wants compact `WasmGC` modules without borrow annotations; `mooncakes.io` lock-in raises switching cost to `crates.io`.
* **Compliance team:** Blocks non-OSI Relaxed SSPL compilers from release archives; external `Interop` isolation removes legal friction.
* **Platform operator:** Runs multi-language extensions inside `wasmtime`; `WasmGC` requirements create host compatibility friction on Wasm 1.0 runners.
* **Sharbh core team:** Requires 100% OSI offline plugin builds; Rust `wasm32-wasip2` remains primary with zero `moon` migration risk.

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| License boundary violation | Relaxed SSPL compiler binary bundled in release archive. | Violates Sharbh `MIT` allowlist and distribution terms. | Critical | Keep `moon` host-installed only; check archives in release CI. |
| Host rejects `WasmGC` guest | Artifact built with `--target wasm-gc` runs on Wasm 1.0 host. | Module fails to instantiate at runtime. | Medium | Verify `wasmtime 48.0.x` feature flags before loading guests. |
| Unbounded guest loop | Buggy plugin skips termination condition under user input. | Hangs plugin host and drains battery or CPU. | High | Enforce `wasmtime` `fuel` metering and memory caps in `srx-wasm`. |
| Unaudited dependency risk | `moon.mod.json` pulls unreviewed `mooncakes.io` package. | Bypasses `Cargo.lock` and `cargo-deny` audit gates. | High | Flag external `.wasm` provenance inside `srx-cas` before loading. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud/edge function builders and LLM-assisted developers who want compact `WasmGC` binaries without Rust borrow-lifetime annotations. |
| **Positioning & Messaging** | Positions MoonBit (`v1.0.0-rc2`) as a fast, AI-native multi-target language that compiles small (~27 KB) WebAssembly handlers with inline tests. |
| **Distribution & Acquisition Channels** | Acquires developers via `moonbitlang/moonbit-docs` (`2,610` stars), `try.moonbitlang.com` browser playground, `mooncakes.io`, VS Code LSP, and `moonbitlang/skills`. |
| **Pricing, Packaging & Monetization** | Offers `Apache-2.0` standard libraries and unrestricted `.wasm` outputs with a free beta CLI under non-OSI Relaxed SSPL; paid pricing stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Drives self-serve adoption: install `moon`, run `moon check` and `moon test` with inline snapshots, and publish packages to `mooncakes.io`. |
| **Ecosystem, Partnerships & Moats** | Locks in workflows via `mooncakes.io` libraries, `moon.mod.json`/`moon.pkg.json` manifests, and portable `SKILL.md` packs for external coding agents. |
| **Retention, Expansion & Risks** | Retains users through fast incremental checks; non-OSI Relaxed SSPL compiler terms, `WasmGC` host requirements, and `mooncakes.io` audit gaps block enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `moon` (`Interop`) strictly as an external host-installed compiler whose unrestricted `.wasm` artifacts run safely inside `srx-wasm` (`wasmtime 48.0.x` LTS).
* **Zero-lock-in land-and-expand path:** Hash external `.wasm` guests into `srx-cas` with attribution and `Cedar` capability limits (`ADR-0007`). Move teams over time to offline `MIT` Rust `wasm32-wasip2` and `WASI 0.3` plugins.
* **Boundary messaging:** Sharbh never bundles Relaxed SSPL compiler bits or gates core workflows on `moon` availability (`ADR-0009`), so `MIT` release compliance stays intact.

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
* [Sandbox Isolation ADR](../../adr/0007-sandbox.md)
* [Shulini Track B ADR](../../adr/0009-shulini.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)

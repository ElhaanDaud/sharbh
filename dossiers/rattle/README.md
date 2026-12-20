# Rattle (`anthropics/rattle` + AnTT)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [anthropics/rattle](https://github.com/anthropics/rattle)
* **Access & License:** Open-source, **Apache-2.0** (folder-specific license exceptions; unmaintained December 2026 research preview)
* **Language / Stack:** Rust-like dependently-typed systems language (`rattle/`), Cartesian cubical proof assistant (`antt/`), and formal x86-64/Linux model (`x86-model/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Rattle** (`anthropics/rattle` + **AnTT**)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/rattle` | SPDX `Apache-2.0` | stars `22,496` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Rattle (`anthropics/rattle`, released December 17, 2026) is an unmaintained research-preview monorepo built to test end-to-end mathematical verification for AI-authored x86-64 Linux executables.

* **Coupled monorepo (`rattle/`):** Implements a Rust-like systems language featuring Polonius-style borrow checking, dependent types, and first-class `requires`/`ensures` contracts.
* **Cubical proof assistant (`antt/`):** Implements a predicative Cartesian cubical type theory checker designed for predictable verification of AI-authored proof terms.
* **Formal machine model (`x86-model/`):** Encodes x86-64-v3 instruction semantics and a Linux process model in Lean and AnTT to ground emitted binary behavior.
* **End-to-end contract-to-byte goal:** Targets proof preservation from high-level `requires`/`ensures` specifications through to emitted x86-64 machine code bytes rather than stopping at IR.
* **Static bounds-check elimination:** Proven caller preconditions allow safe `unsafe`-style indexed pointer access without redundant runtime bounds checks.
* **Built-in agent context:** Bundles `AGENTS.md` and `SKILL.md` operational guidance so LLMs construct Rattle programs and AnTT proofs systematically.
* **Unmaintained preview status:** Upstream explicitly frames the repository as an unmaintained research preview without security audits or external contribution intake.
* **Explicit ownership and lifetimes:** Reuses Rust-inspired borrowing rules with Polonius-style region inference so dependent-type signatures reason about mutable references and aliasing without garbage collection.
* **Predictable proof checking:** Targets deterministic elaboration and checking inside `antt/` instead of opaque heuristic tactic search so LLM agents receive stable, reproducible error diagnostics.
* **Verified lowering intent:** Links surface AST contracts, intermediate representations, and `x86-model/` instruction semantics so optimizer bugs cannot silently invalidate proven safety claims.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Command-line compiler and proof-checker toolchain across `rattle/`, `antt/`, and `x86-model/`. |
| TUI | None | Standard terminal proof diagnostics and compiler errors; no TUI app. |
| Desktop GUI | None | No desktop GUI. |
| IDE | None | No official IDE extension; agent interaction relies on CLI plus bundled `AGENTS.md`/`SKILL.md`. |
| Web | None | No hosted web playground. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Monorepo layout:** Separate subdirectories isolate `rattle/` (compiler), `antt/` (proof checker), `x86-model/` (formal semantics), and agent skill files.
* **Lean cross-model boundary:** Portions of `x86-model/` are authored in Lean alongside AnTT representations, requiring Lean tooling only when checking those models.
* **Known soundness caveats:** Release notes explicitly warn of known proof holes, parser edge cases, and absence of third-party security audits.
* **Target lock-in:** Emits Linux x86-64 binaries exclusively; macOS Apple Silicon (ARM64) native output is absent.
* **Bundled agent files:** `AGENTS.md` and `SKILL.md` sit directly in the repository root to teach external coding agents syntax rules, proof idioms, and build commands.
* **No external solver runtime:** Unlike SMT-heavy verifiers (`Z3` or `cvc5`), `antt/` checks explicit proof terms directly through cubical type theory rules rather than calling an external SMT solver.
* **Audit scope warning:** Repository documentation warns users not to deploy generated binaries into security-critical or production environments.

---

## Architecture

```mermaid
flowchart LR
  WS["Optional Rattle Workspace"] --> Verify["srx-verify (Out-of-Process)"]
  Verify --> T0["rattle/ Compiler (requires and ensures)"]
  T0 --> AnTT["antt/ Cubical Proof Checker"]
  AnTT --> X86["x86-model/ (Linux x86-64-v3)"]
  T0 --> Cache["srx-oracle.db (ast_hash and spec_hash)"]
  Cache --> Env["VerificationEnvelope"]
```

* Keeping Rattle strictly outside Sharbh's core preserves stable Rust (`Edition 2024`, Rust `1.100.x`, rolling MSRV `1.92.0+`) and macOS ARM64 portability.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `22,496` GitHub stars, pushed `2026-12-17`, SPDX license `Apache-2.0` (`anthropics/rattle`).
* **Maintenance state:** Unmaintained research preview released December 17, 2026; external pull requests are not accepted.
* **Benchmark note:** Sharbh contains no measured incremental proof-check latency benchmark between Rattle/AnTT and `Verus` or `Kani` on equivalent contracts.
* **Ecosystem isolation:** Lacks crates.io interoperability, package registry tooling, and mature standard-library bindings for async I/O, TLS, or GUI rendering.
* **Comparison baseline:** Production Rust projects continue targeting `Verus`, `Kani`, `Miri`, and `cargo-fuzz` rather than migrating away from `rustc` and `LLVM`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Unmaintained preview risk:** Known proof holes, parser edge cases, and zero security audits disqualify Rattle as a production host language.
* **Platform restriction:** Linux x86-64 target limitation blocks native macOS Apple Silicon (ARM64) desktop ADE builds.
* **Folder-specific license exceptions:** While repository metadata shows `Apache-2.0`, individual folders contain exceptions requiring manual audit before vendoring.
* **High proof-authoring friction:** Complex systems data structures and OS FFI boundaries demand substantial dependent-type proof effort beyond routine Rust.
* **Misplaced trust hazard:** Treating un-audited research-preview proof outputs as production security guarantees creates false assurance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Demonstrates a concrete monorepo pairing a Rust-like borrow-checked language, a cubical proof checker (`antt/`), and a formal x86-64/Linux model (`x86-model/`).
* Provides bundled `AGENTS.md`/`SKILL.md` patterns showing how formal contracts guide iterative AI code generation.

### How Sharbh Outperforms or Uses It
* **External target and oracle (`Interop` only):** Inside workspaces explicitly using Rattle, `srx-verify` invokes user-installed tooling out-of-process inside `srx-sandbox`, caching results by `(ast_hash, spec_hash, solver_version, flags)` in `srx-oracle.db`.
* **Stable pure-Rust core:** Sharbh remains written in stable Rust (`1.100.x`, rolling MSRV `1.92.0+`) with native macOS ARM64 and Linux support.
* **Clear envelope reporting:** Maps verified and failed `requires`/`ensures` obligations into `VerificationEnvelope` while tagging Rattle outputs as research-preview signals rather than audited guarantees.

### Structural Weaknesses Sharbh Refuses to Inherit
* No core ADE runtime, daemon, or UI dependency on an unmaintained x86-64 Linux research preview.
* No bundling of Rattle, AnTT, or Lean artifacts with un-audited folder-level license exceptions inside Sharbh's `MIT` core.
* No blocking of interactive editor rendering (`<16 ms` budget) by slow proof checks.

---

## Primary Sources

* [anthropics/rattle GitHub repository](https://github.com/anthropics/rattle)
* [Rattle announcement and research-preview notes](https://github.com/anthropics/rattle#readme)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 8D, 14, 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
* [ADR-0009: Two-Track Architecture](../../adr/0009-shulini.md)

# Verus

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [verus-lang/verus](https://github.com/verus-lang/verus)
* **Access & License:** Open-source, **MIT** (`verus-lang/verus` and `Z3` SMT backend **MIT**; project logos separately `CC-BY-4.0`)
* **Language / Stack:** Rust customized `rustc` verifier driver (`VIR`), `Z3` SMT solver, `vstd` standard library, `verus-analyzer` LSP, `verusfmt` (Linux primary; macOS Intel and Apple Silicon)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Verus** (`verus-lang/verus`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `verus-lang/verus` | SPDX `MIT` | release `release/0.2026.12.13.c2ee748` | stars `4,393` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Verus (`release/0.2026.12.13.c2ee748`) is an `MIT`-licensed deductive verifier for low-level safe and `unsafe` Rust code. Instead of forcing engineers to rewrite algorithms in an external modeling language, developers embed mathematical specifications right inside `verus! { ... }` blocks and prove full functional correctness statically with zero runtime overhead.

* **In-place `verus!` contracts:** Annotates real Rust functions with `requires` preconditions, `ensures` postconditions, loop invariants, and termination measures.
* **Three-mode erasure (`spec`, `proof`, `exec`):** Separates pure math (`spec`) and proof steps (`proof`) from executable machine code (`exec`); both `spec` and `proof` erase completely at compile time.
* **Linear ownership for verification:** Uses Rust's borrow checker and linear type system to reason about mutation and aliasing instead of pushing heavy separation-logic framing onto SMT solvers.
* **Linear ghost variables:** Tracks proof-only permissions, protocols, locks, and concurrency state with zero production memory overhead.
* **`VIR` lowering to `Z3`:** Compiles annotated Rust via a customized `rustc` driver into Verification Intermediate Representation (`VIR`), discharging obligations via Microsoft's `Z3` SMT solver (`MIT`).
* **Zero runtime overhead:** Emits normal compiled Rust binaries with no extra runtime assertions or GC wrappers (unlike `dafny_runtime`).
* **Verified standard library (`vstd`):** Provides SMT-friendly mathematical `Map`, `Set`, `Seq`, and helper lemmas out of the box.
* **IDE and formatting tools:** Ships `verus-analyzer` (fork of `rust-analyzer`) for inline diagnostics and `verusfmt` for Verus-aware formatting.
* **Industrial production adoption:** Used on critical systems code including AWS Nitro Isolation Engine components, page tables, concurrent allocators, and crash-safe storage.
* **No OCaml/`Why3` copyleft:** Entire `Verus` + `Z3` stack is `MIT`, avoiding `Creusot`'s `LGPL-2.1` `Why3`/OCaml dependency chain.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `verus` verifier driver binary with `--rlimit`, `--verify-module`, `--verify-function`, and JSON diagnostics. |
| TUI | None | Compiler-style stdout/JSON error diagnostics only. |
| Desktop GUI | None | No standalone desktop app. |
| IDE | Full | `verus-analyzer` LSP extension for VS Code and compatible editors with inline verification errors. |
| Web | Partial | Browser playground/tutorial exists externally; production verification runs locally/CI. |
| Mobile | None | Targets systems Rust crates; no mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Pinned toolchain rule:** Verus hooks into private `rustc` internals and requires an isolated `rust-toolchain.toml` pinned strictly to each Verus release.
* **Resource-limit determinism:** `--rlimit` replaces wall-clock timeouts in CI so proof checks stay reproducible across varying CPU speeds.
* **Selective verification:** `--verify-module <mod>` and `--verify-function <fn>` speed local edit-verify loops on large leaf crates.
* **Trigger annotations:** Complex quantified proofs require explicit `#[trigger]` annotations and lemma factoring to prevent `Z3` matching loops.

---

## Architecture

```mermaid
flowchart LR
  Src["Rust Leaf Crate (verus! spec / proof / exec)"] --> Drv["Verus Driver (Pinned rustc Fork)"]
  Drv --> Erase["Erase spec and proof Modes (exec Only)"]
  Drv --> VIR["VIR (Borrow-Checked Linear Invariants)"]
  VIR --> Z3["Z3 SMT Solver (MIT, --rlimit)"]
  Z3 --> Out["Proof Pass / Counterexample / Timeout"]
  Out --> Env["Sharbh VerificationEnvelope"]
```

* Keeping Verus in isolated synchronous leaf-crate directories lets Sharbh prove critical invariants without pinning the entire async workspace to a forked `rustc`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `4,393` GitHub stars, rolling release `release/0.2026.12.13.c2ee748`, pushed `2026-12-20`, license `MIT` (logos separately `CC-BY-4.0`).
* **Runtime cost:** Zero production binary overhead because `spec` and `proof` items erase completely before LLVM codegen.
* **Authoring cost:** Proof-to-code ratio is materially higher than unit or property tests, concentrating Verus on high-assurance synchronous leaf modules (allocators, ring buffers, framing, lease transitions).

---

## Architectural Trade-offs, Security & User Pain Points

* **Async and trait-object gaps:** `async fn`, `async` traits, and `Pin`-based async state machines lack native support; `FnMut`, `dyn Trait`, and opaque types remain limited.
* **Pinned `rustc` lock-in:** Cannot follow Sharbh's rolling stable Rust toolchain directly, risking `rust-analyzer` friction if mixed into main workspace roots.
* **`Z3` matching-loop fragility:** Quantified invariants suffer timeouts and solver regressions across `Z3` upgrades without careful `#[trigger]` tuning.
* **High specification effort:** Impractical for rapid UI, PTY rendering, or daemon glue crates better verified by `proptest`, `turmoil`, `tear`, and `Miri`.
* **Timeout vs pass confusion:** Naive CI wrappers that ignore solver timeouts can falsely treat unproven modules as verified.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Verifies real safe and `unsafe` Rust in-place under permissive `MIT` licensing with zero runtime overhead.
* Proves unbounded correctness across all inputs—far stronger than bounded fuzzing or example tests for critical algorithms.
* Runs natively on Linux and macOS (Intel and Apple Silicon) with zero `.NET` or `OCaml`/`OPAM` runtime.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Runs as an external Tier 2 CLI verifier inside `srx-verify` against isolated synchronous Rust leaf crates—never linking Verus's pinned `rustc` driver inside `srxd`.
* **Isolated `rust-toolchain.toml` boundary:** Keeps Verus crates inside dedicated directories with pinned toolchains so the main Sharbh workspace stays on stable Rust with clean `rust-analyzer` UX.
* **Explicit `VerificationEnvelope` states:** Enforces `--rlimit` budgets and distinguishes `verified` from `timeout` or `counterexample` inside envelope provenance.
* **Right tool per layer:** Leaves async orchestration to `turmoil`/`tear` DST and dynamic `unsafe`/FFI checks to `Miri` and `cargo-fuzz`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No workspace-wide pinning of Sharbh's async Tokio crates onto a forked `rustc` toolchain.
* No silent conversion of `Z3` quantifier timeouts into pass/skip states.
* No `rustc` fork internals embedded inside `srxd`.

---

## Primary Sources

* [verus-lang/verus GitHub repository](https://github.com/verus-lang/verus)
* [Verus official tutorial and guide](https://verus-lang.github.io/verus/guide/)
* [Verus systems verification paper on arXiv](https://arxiv.org/abs/2303.05491)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

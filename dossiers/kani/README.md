# Kani

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [model-checking/kani](https://github.com/model-checking/kani)
* **Access & License:** Kani (`model-checking/kani`) **MIT** or **Apache-2.0**; mandatory **`CBMC`** backend carries **`BSD-4-Clause`** (includes Clause 3 advertising clause, blocking redistribution inside Sharbh artifacts)
* **Language / Stack:** Rust MIR compiler driver plus C/C++ `CBMC` bounded model checker (`cargo kani`), Linux (primary) and macOS (`x86_64` and `aarch64`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kani** (`model-checking/kani`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `model-checking/kani` | SPDX `Apache-2.0` | release `kani-0.68.0` | stars `3,938` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Kani (`kani-0.68.0`) is AWS's bit-precise bounded model checker for Rust. It lowers Rust **MIR** into `CBMC` goto-programs and exhaustively explores reachable symbolic states via SAT/SMT solvers.

* **Symbolic proof harnesses (`#[kani::proof]`):** Marks functions as verification entry points where `kani::any()` yields unconstrained symbolic values instead of single concrete test inputs.
* **Built-in safety properties:** Checks panics, `unwrap` failures, unreachable branches, arithmetic overflows, division by zero, bit shifts, and `unsafe` pointer dereferences or out-of-bounds accesses.
* **Loop unwinding bounds (`#[kani::unwind(N)]`):** Unrolls loops and recursion up to `N` iterations; unwinding assertions fail explicitly when `N` is too small to cover all paths.
* **Function stubbing (`#[kani::stub(orig, repl)]`):** Substitutes complex FFI calls, OS syscalls, or slow dependencies with simpler mock models during checking.
* **Modular contracts (`#[kani::requires]` / `#[kani::ensures]`):** Verifies preconditions and postconditions compositionally to support scalable and unbounded sub-proofs beyond naive unrolling.
* **Lower proof burden than deductive provers:** Automates bit-vector reasoning for codecs, parsers, and arithmetic routines with far fewer manual lemmas than `Verus` or `Lean 4`.
* **Critical `BSD-4-Clause` backend boundary:** While Kani's frontend is permissive (`MIT`/`Apache-2.0`), its mandatory `CBMC` backend contains `BSD-4-Clause` advertising obligations barred from Sharbh release archives.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Invoked via `cargo kani`, `cargo kani --harness <name>`, and `cargo kani setup`. |
| TUI | None | Prints verification property tables and concrete counterexample traces to stdout; no TUI. |
| Desktop GUI | None | No desktop GUI. |
| IDE | Partial | Runs indirectly through editor terminal tasks or CI annotations. |
| Web | Partial | Outputs optional HTML coverage/verification summaries when configured in CI. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Unwind control:** `--default-unwind <N>` sets global loop-unrolling bounds; `--no-unwinding-checks` risks silently hiding bugs beyond bound `N`.
* **Contract feature flag:** `--enable-unstable -Z function-contracts` enables modular `#[kani::requires]` and `#[kani::ensures]` checks.
* **Stub activation:** `--enable-unstable -Z stubbing` activates `#[kani::stub]` replacements inside proof harnesses.
* **`bolero-kani` exclusion:** Sharbh excludes `bolero-kani` from core workspace features to avoid pulling `CBMC` transitively into release checks.

---

## Architecture

```mermaid
flowchart LR
  User["User-Installed cargo kani (Optional Host Tool)"] --> Verify["srx-verify Tier 1/2 Runner (Out-of-Process)"]
  Verify --> MIR["Rust MIR Driver (MIT / Apache-2.0)"]
  MIR --> CBMC["External CBMC (BSD-4-Clause, Never Bundled)"]
  CBMC --> Unwind["Unwind Assertion Check + SAT/SMT Solver"]
  Unwind --> Env["VerificationEnvelope (Bounded Status Explicit)"]
```

* Keeping Kani strictly user-installed and out-of-process respects Sharbh's `MIT` / `Apache-2.0` / `BSD-3-Clause` distribution allowlist with zero `CBMC` redistribution.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `3,938` GitHub stars, release `kani-0.68.0`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`model-checking/kani`).
* **Verification profile:** Exhaustive bit-level checking scales cleanly on small leaf crates and codecs; deep loops trigger exponential SAT/SMT blowup without contracts.
* **Benchmark note:** Sharbh contains no measured harness timing comparison between `cargo kani` and `Verus` or `Miri` across workspace leaf crates.

---

## Architectural Trade-offs, Security & User Pain Points

* **`BSD-4-Clause` `CBMC` license trap:** Clause 3 requires acknowledgment in advertising materials, violating Sharbh's permissive release artifact policy and blocking bundling/auto-download.
* **Bounded-unwinding blind spot:** Small `--default-unwind` limits miss deep bugs unless unwinding assertions remain enabled and pass.
* **SAT/SMT state explosion:** Unbounded loops, hash maps, and crypto primitives quickly stall solver runs into timeouts.
* **FFI and asm stubbing friction:** Arbitrary C FFI, inline assembly (`core::arch`), and heavy trait-object dispatch require manual `#[kani::stub]` shims.
* **Pinned nightly toolchain:** Couples compilation to a Kani-matched nightly `rustc`, unsuitable for Sharbh's stable `1.100.x` production builds.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Low specification burden for exhaustive bit-level checking of small Rust parsers, codecs, and integer arithmetic routines.
* Reuses Rust MIR directly, catching edge cases across full bit-vector ranges that random fuzzing can miss.

### How Sharbh Outperforms or Uses It
* **Strict user-installed `Interop` only:** `srx-verify` invokes `cargo kani` only when independently installed by the developer — Sharbh never links, bundles, auto-downloads, or redistributes `BSD-4-Clause` `CBMC`.
* **Honest bounded reporting:** Passes explicit unwind limits and timeouts, records whether unwinding assertions passed inside `VerificationEnvelope`, and never labels bounded checks as unbounded proofs.
* **Permissive default lanes:** Ships `MIT`/`Apache-2.0` verification lanes (`proptest`, `cargo-fuzz`, `bolero`, `turmoil`, `Miri`, `Z3`, optional `Verus`) requiring zero `BSD-4-Clause` tooling.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `BSD-4-Clause` `CBMC` redistributed directly or transitively via `bolero-kani`.
* No misreporting of truncated bounded runs as universal proofs when unwinding assertions are disabled.
* No coupling of stable `cargo build` (`1.100.x`, rolling MSRV `1.92.0+`) to a pinned nightly compiler driver.

---

## Primary Sources

* [model-checking/kani GitHub repository](https://github.com/model-checking/kani)
* [Kani Rust Verifier documentation](https://model-checking.github.io/kani/)
* [Kani releases (`kani-0.68.0`)](https://github.com/model-checking/kani/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Verus

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [verus-lang/verus](https://github.com/verus-lang/verus)
* **Access & License:** **MIT** (`verus-lang/verus`; depends on **Z3** `MIT`; project logos separately `CC-BY-4.0`)
* **Language / Stack:** Rust (`rustc`-integrated verifier driver) + Z3 SMT solver (Linux primary; macOS Intel and Apple Silicon)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Verus** (`verus-lang/verus`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `verus-lang/verus` | SPDX `MIT` | release `release/0.2026.12.13.c2ee748` | stars `4,393` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Verus performs **in-place deductive verification** of safe and `unsafe` Rust source code without requiring developers to rewrite algorithms in an external modeling language. Developers annotate Rust functions and structs with:

* **`requires` / `ensures` contracts** and loop invariants.
* **Ghost and proof code** (erased at runtime with zero production overhead).
* **Linear ownership types** using Rust's borrow checker to reason about mutable state and aliasing without full general separation logic.

Verus compiles Rust through a customized `rustc` driver into its **Verification Intermediate Representation (VIR)** and discharges verification conditions via **Z3** to mathematically prove functional correctness, memory safety, and absence of panics or integer overflows across all inputs.

---

## Architectural Trade-offs & Limitations

* **Async & trait-object gaps:** **`async fn`**, **`async` traits**, and **`Pin`-based async state machines are not natively supported**. Mutable closure captures (`FnMut`), **`dyn Trait`**, and opaque types have only **limited / partial support**.
* **Pinned Rust toolchain lock-in:** Verus hooks deep into `rustc` internals and requires an **isolated, pinned `rust-toolchain.toml`** matching each Verus release, decoupling verification targets from Sharbh's primary rolling stable Rust toolchain.
* **Z3 quantifier-instantiation fragility:** Complex proofs with quantified invariants trigger **Z3 matching loops** and solver timeouts unless engineers manually annotate `#[trigger]` hints and refactor lemmas.
* **High specification-authoring cost:** Practical primarily for small, high-value synchronous leaf modules (allocators, ring buffers, cryptographic framing, consensus/lease transitions) rather than whole UI/async daemon crates.
* **Rolling release cadence:** Exact latest release tag as of Dec 2026 is unverified (Verus ships rolling releases).
* **Licensing & supply-chain posture:** Core code and Z3 backend are **MIT**; logos are separately `CC-BY-4.0`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Verifies actual safe and `unsafe` Rust source code in-place under an **MIT** license—avoiding the **`LGPL-2.1`** Why3/OCaml stack required by Creusot.
* Zero-cost erased ghost/proof code proves unbounded correctness (beyond fuzzing or bounded loop unwinding).
* Runs natively on both Linux and macOS (Intel and Apple Silicon) with no OCaml/OPAM or .NET runtime.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Invoked as an external Tier 2 CLI verifier inside `srx-verify` against isolated synchronous Rust leaf crates—never linking Verus's pinned `rustc` fork driver inside Sharbh's core binary.
* **Isolated `rust-toolchain.toml` boundary:** Sharbh runs Verus inside dedicated leaf verification directories with their own pinned `rust-toolchain.toml` so main workspace builds remain on stable Rust without toolchain drift or broken IDE `rust-analyzer` sessions.
* **Bounded Z3 resource limits:** Applies per-function `--rlimit` / timeout budgets and surfaces counterexample/trigger diagnostics cleanly inside `VerificationEnvelope` artifacts, distinguishing `timeout` from `verified`.
* **Complements async/FFI tools:** Leaves async orchestration to `turmoil`/`tear` DST and `unsafe` FFI/dynamic checks to `Miri` and `cargo-fuzz`, keeping Verus focused where synchronous pure-Rust invariants pay off.

### Structural Weaknesses Sharbh Refuses to Inherit
* Forcing Sharbh's whole async Tokio workspace onto Verus's pinned `rustc` toolchain or rewriting async traits around unsupported `async`/`Pin` limits.
* Treating Z3 quantifier-instantiation timeouts as pass/skip states rather than explicit unverified results.
* Embedding `rustc` fork internals inside `srxd`.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

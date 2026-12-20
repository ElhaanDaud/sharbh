# Miri

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [rust-lang/miri](https://github.com/rust-lang/miri)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** Rust nightly MIR interpreter (`rust-lang/miri`, distributed as a `rustup` component on macOS and Linux)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Miri`** (`rust-lang/miri`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rust-lang/miri` | SPDX `Apache-2.0` | stars `6,834` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Miri is the official Rust **Mid-level Intermediate Representation (MIR)** interpreter maintained under `rust-lang/miri`. Rather than compiling test suites to native machine code, it executes Rust unit and property tests step-by-step on MIR with shadow memory and provenance metadata to catch **undefined behavior (UB)** in `unsafe` Rust code:

* **Memory & concurrency bugs detected:** Out-of-bounds reads/writes, use-after-free, uninitialized memory reads, alignment violations, invalid enum discriminants/dangling references, memory leaks, and data races.
* **Aliasing models:** Defaults to **Stacked Borrows**, and also supports experimental **Tree Borrows** (`-Zmiri-tree-borrows`), which tracks parent-child borrow trees and accepts more valid real-world pointer patterns than Stacked Borrows while still catching aliasing violations.
* **Deterministic execution hooks:** Supports deterministic scheduling and seeded checks via Miri flags for catching subtle interleavings in unsafe concurrency primitives.

---

## Architectural Trade-offs & Limitations

* **Dynamic path coverage only:** Like testing, Miri only verifies paths actually executed by the test suite; it does not prove absence of UB across all symbolic inputs (unlike bounded model checking or deductive proofs).
* **Interpretation overhead:** Runs orders of magnitude slower than native compiled binaries—unsuitable for whole-ADE end-to-end integration tests, heavy crypto/ML loops, or full GUI frames.
* **FFI isolation gap:** Cannot interpret arbitrary C/C++ FFI calls directly (`libz3`, `libonnxruntime`, `whisper.cpp`, OS sandbox syscalls require stubs, isolation disables, or native ASan/TSan lanes).
* **Nightly toolchain dependency:** Requires a pinned nightly Rust toolchain (`rustup +nightly component add miri`). Tree Borrows (`-Zmiri-tree-borrows`) remains experimental and is not yet Rust's finalized aliasing specification.
* **Licensing & supply-chain posture:** **MIT OR Apache-2.0**, executed strictly out-of-process as a `rustup` CLI component (`cargo +nightly miri test`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Authoritative, first-party **MIT OR Apache-2.0** undefined-behavior detector maintained directly alongside `rustc` internals.
* Catches subtle pointer-provenance and Stacked/Tree Borrows aliasing errors that native ASan/ValGrind miss completely.
* Installs offline via `rustup` with zero external C++, .NET, OCaml, or solver setup.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Invoked externally via `cargo +nightly miri` in Tier 1 verification lanes inside `srx-verify`—never embedded in Sharbh's runtime daemon or forced onto stable `cargo build`.
* **Scoped to `unsafe` leaf crates:** Sharbh isolates platform FFI, ring buffers, lock-free queues, and syscall wrappers into small leaf crates (such as `srx-sandbox-sys` and low-level PTY/buffer helpers) so Miri checks stay fast and focused instead of timing out across full workspaces.
* **Dual aliasing CI check:** Runs targeted unit and `proptest` suites under default Stacked Borrows and records advisory **`-Zmiri-tree-borrows`** runs so internal `unsafe` invariants stay clean under both models without mistaking experimental Tree Borrows behavior for stable language guarantees.
* **Complements fuzzing & proofs:** Pairs cleanly with `cargo-fuzz` (ASan/TSan over native FFI boundaries) and optional `Verus`/`Kani` proofs for synchronous unsafe modules.

### Structural Weaknesses Sharbh Refuses to Inherit
* Coupling Sharbh's primary production build to nightly `rustc` internals or Miri's compiler-driver APIs.
* Running un-scoped `cargo miri` across C-FFI-heavy crates and misinterpreting skipped/isolated FFI stubs as verified safety.
* Keeping `unsafe` scattered throughout high-level daemon/UI crates instead of concentrating it inside small Miri-tested leaf crates.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

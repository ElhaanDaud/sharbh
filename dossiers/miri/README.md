# Miri

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [rust-lang/miri](https://github.com/rust-lang/miri)
* **Access & License:** Open-source, **Apache-2.0** (GitHub SPDX; dual **MIT** or **Apache-2.0** Rust project terms)
* **Language / Stack:** Rust nightly MIR interpreter (`rust-lang/miri`, distributed as a `rustup` component on macOS and Linux)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`Miri`** (`rust-lang/miri`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rust-lang/miri` | SPDX `Apache-2.0` | stars `6,834` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Miri is the official Rust **Mid-level Intermediate Representation (MIR)** interpreter under `rust-lang/miri`. It executes unit and property tests step-by-step on MIR with shadow memory and pointer provenance to detect **undefined behavior (UB)** inside `unsafe` Rust code.

* **Shadow-memory UB detection:** Flags out-of-bounds accesses, use-after-free, uninitialized reads, alignment faults, invalid enum discriminants, dangling references, memory leaks, and data races.
* **Stacked Borrows (default model):** Tracks borrow permissions per byte in a linear stack, catching invalid reference and raw-pointer aliasing patterns during retagging.
* **Tree Borrows (`-Zmiri-tree-borrows`):** Experimental tree-based per-byte finite state machine modeling parent-child borrows, protectors, and `UnsafeCell` semantics. Evaluations report roughly 54% fewer false positives than Stacked Borrows on real-world crates.
* **Pointer provenance tracking:** Preserves allocation IDs across integer-pointer casts so strict-provenance violations fail loudly instead of hiding behind optimizer assumptions.
* **Deterministic concurrency interleavings:** Supports seeded scheduler exploration to expose subtle data races and ordering bugs in lock-free primitives.
* **Isolation mode default:** Blocks arbitrary host syscalls, filesystem writes, and network calls unless explicitly disabled with `-Zmiri-disable-isolation`.
* **Symbolic alignment checks:** Supports strict alignment verification beyond accidental hardware allocator alignment so unaligned pointer dereferences fail even on forgiving `x86_64` hosts.
* **Data-race vector clocks:** Tracks per-byte happens-before vector clocks across spawned threads and atomic orderings (`Acquire`, `Release`, `SeqCst`, `Relaxed`) to flag subtle UB interleavings.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Invoked via `cargo +nightly miri test`, `cargo +nightly miri run`, or `cargo +nightly miri setup`. |
| TUI | None | Standard terminal diagnostics and backtraces; no interactive TUI. |
| Desktop GUI | None | No desktop GUI. |
| IDE | Partial | Runs indirectly via editor terminal tasks or custom `rust-analyzer` check commands. |
| Web | Partial | Available inside Rust Playground for quick snippet UB checks externally. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **`MIRIFLAGS` variable:** Passes interpreter options such as `-Zmiri-tree-borrows`, `-Zmiri-strict-provenance`, and `-Zmiri-disable-isolation` to `cargo +nightly miri`.
* **Deterministic seed flag:** `-Zmiri-seed=<n>` and `-Zmiri-preemption-rate=<p>` reproduce concurrency interleavings deterministically across CI runs.
* **Backtrace flag:** `-Zmiri-backtrace=full` prints allocation and deallocation stack frames for use-after-free and leak diagnostics.
* **Leak checker toggle:** `-Zmiri-ignore-leaks` suppresses intentional static test leaks when auditing external dependencies.
* **Nightly sysroot setup:** `rustup +nightly component add miri` installs the matched `miri` binary and rebuilds an instrumented test sysroot on first run.
* **Alignment flag:** `-Zmiri-symbolic-alignment-check` rejects pointers whose byte addresses only pass alignment by coincidence.
* **Tag GC tuning:** `-Zmiri-retag-fields` and borrow-tag tracking flags tune precision versus memory use on large `unsafe` collection tests.

---

## Architecture

```mermaid
flowchart LR
  Leaf["Unsafe Leaf Crates (srx-sandbox-sys, queues)"] --> Verify["srx-verify Tier 1 Runner"]
  Verify --> CLI["cargo +nightly miri test (Out-of-Process)"]
  CLI --> SB["Stacked Borrows (Default)"]
  CLI --> TB["Tree Borrows (-Zmiri-tree-borrows Advisory)"]
  SB --> Env["VerificationEnvelope (UB Findings)"]
  TB --> Env
```

* Keeping `Miri` strictly out-of-process isolates stable production builds (`Edition 2024`, Rust `1.100.x`, rolling MSRV `1.92.0+`) from nightly `rustc` internals.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `6,834` GitHub stars, pushed `2026-12-19`, SPDX license `Apache-2.0` (`rust-lang/miri`).
* **Aliasing model difference:** Tree Borrows evaluations cite roughly 54% fewer false-positive rejections than Stacked Borrows across tested Rust codebases.
* **Execution overhead:** Step-by-step MIR interpretation runs orders of magnitude slower than native binaries, limiting practical runs to focused leaf-crate test suites.

---

## Architectural Trade-offs, Security & User Pain Points

* **Dynamic path coverage only:** Executes only paths reached by tests; cannot prove universal UB absence across all symbolic inputs like `Verus` or `Kani`.
* **FFI blind spot:** Cannot interpret arbitrary C/C++ FFI calls (`libz3`, `libonnxruntime`, OS sandbox syscalls), requiring stubs, `-Zmiri-disable-isolation`, or native ASan/TSan lanes.
* **Nightly coupling risk:** Depends on a pinned nightly `rustc` release whose internal MIR representation changes frequently.
* **Experimental Tree Borrows:** `-Zmiri-tree-borrows` is not yet Rust's finalized aliasing specification, so passing Tree Borrows alone does not guarantee permanent soundness.
* **CI wall-clock cost:** Running `cargo miri` across full workspaces hits timeouts and encourages developers to skip checks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Authoritative first-party Rust UB interpreter maintained alongside `rustc` under permissive `Apache-2.0` / `MIT` terms.
* Catches subtle provenance and Stacked/Tree Borrows aliasing bugs that native ASan and Valgrind miss.
* Installs offline via `rustup` without external C++, OCaml, or SMT solver toolchains.

### How Sharbh Outperforms or Uses It
* **Out-of-process Tier 1 `Interop`:** `srx-verify` invokes `cargo +nightly miri` externally inside dedicated CI lanes without tying Sharbh's stable `cargo build` to nightly `rustc`.
* **Leaf-crate isolation:** Sharbh concentrates `unsafe` code inside small leaf crates (platform FFI, ring buffers, lock-free queues) so Miri stays fast and actionable.
* **Dual aliasing audit:** Runs unit and `proptest` suites under default Stacked Borrows and logs advisory `-Zmiri-tree-borrows` results for comparison.
* **Layered verification pairing:** Pairs Miri with `cargo-fuzz` (ASan/TSan over FFI boundaries) and optional `Verus` or `Kani` proofs for synchronous unsafe invariants.

### Structural Weaknesses Sharbh Refuses to Inherit
* No production daemon or UI build dependency on nightly `rustc` or Miri compiler-driver APIs.
* No misreporting of skipped or stubbed C-FFI boundaries as Miri-verified safety.
* No scattering of `unsafe` blocks across high-level `srxd` or UI crates outside Miri-tested leaf modules.

---

## Primary Sources

* [rust-lang/miri GitHub repository](https://github.com/rust-lang/miri)
* [Miri README and flags reference](https://github.com/rust-lang/miri#running-miri)
* [Tree Borrows documentation](https://perso.crans.org/vanille/treebor/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

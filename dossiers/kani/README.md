# Kani

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [model-checking/kani](https://github.com/model-checking/kani)
* **Access & License:** Kani (`model-checking/kani`) **MIT OR Apache-2.0**; **mandatory backend trap: `CBMC` is `BSD-4-Clause`** (contains the Clause 3 advertising clause)
* **Language / Stack:** Rust MIR compiler driver + C/C++ **CBMC** backend (`cargo kani`); Linux (primary) and macOS (`x86_64` and `aarch64`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kani** (`model-checking/kani`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `model-checking/kani` | SPDX `Apache-2.0` | release `kani-0.68.0` | stars `3,938` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Kani (`model-checking/kani`) is AWS's **bit-precise bounded model checker** for Rust (`cargo kani`). Instead of executing concrete test inputs, developers write symbolic proof harnesses (`#[kani::proof]`, `kani::any()`). Kani lowers Rust **MIR** into **CBMC goto-programs** and exhaustively explores all reachable states up to a configured loop-unwinding bound using SAT/SMT solvers to check:

* Panics, unwrap failures, unreachable branches, and explicit assertions.
* Arithmetic overflows, division by zero, and bit-level shifts.
* `unsafe` memory safety bugs (null/dangling dereferences, OOB accesses) and optional function/loop contracts.

Compared to deductive verifiers like Verus, Kani requires far less manual proof/lemma authoring when checking small self-contained harnesses.

---

## Architectural Trade-offs & Limitations

* **`BSD-4-Clause` CBMC backend license trap:** Although Kani itself is **`MIT OR Apache-2.0`**, it relies on **`CBMC`**, which carries the original **`BSD-4-Clause`** license including **Clause 3 (the advertising clause)** requiring acknowledgment in advertising materials mentioning features or use. That clause violates strict `MIT OR Apache-2.0` / `BSD-3-Clause` distribution allowlists, preventing Sharbh from bundling or redistributing Kani+CBMC inside release artifacts.
* **Bounded loop unwinding & state-space explosion:** `--default-unwind` bounds either **miss bugs beyond the bound** (unless paired with unwinding assertions that fail verification) or trigger exponential SAT/SMT formula blowup and solver timeouts.
* **FFI, inline asm & dispatch limits:** Arbitrary C FFI, inline assembly (`core::arch`), certain compiler intrinsics, and heavy dynamic dispatch typically require manual **`#[kani::stub]`** replacements.
* **Pinned Rust toolchain:** Like other MIR compiler drivers, Kani pins a specific matching Rust toolchain.
* **Unverified version:** Exact latest release tag as of Dec 2026 is unverified.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Low specification burden relative to full deductive verification (`Verus`/`Lean 4`) for exhaustive bit-level checking of small Rust parsers, codecs, and arithmetic routines.
* Reuses Rust MIR directly, catching subtle edge cases across all integer/bit-vector combinations that random fuzzing can miss.
* **MIT OR Apache-2.0** frontend tooling ergonomics (`cargo kani`, harness contracts, unwinding assertions).

### How Sharbh Outperforms or Uses It
* **Optional user-installed out-of-process `Interop` only:** Invoked strictly when a developer independently installs `cargo kani` on the host machine—**Sharbh never links, bundles, auto-downloads, or redistributes `BSD-4-Clause` `CBMC`** inside its Cargo graph, installers, or release archives.
* **Isolated harness execution:** `srx-verify` passes explicit unwinding limits and timeouts, records whether unwinding assertions passed (distinguishing bounded coverage from silent truncation), and rejects `bolero-kani` from core workspace features.
* **Permissive default verification stack:** Workspaces without Kani rely on Sharbh's default `MIT`/`Apache-2.0` verification lanes: `proptest`, `cargo-fuzz`, `bolero`, `turmoil`, `tear`, `Miri`, `Z3`, and optional `Verus`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Violating the `MIT OR Apache-2.0` release artifact policy by redistributing **`BSD-4-Clause` `CBMC`** directly or transitively via `bolero-kani`.
* Reporting bounded checks as "proven for all inputs" when unwinding assertions were disabled or skipped.
* Coupling Sharbh's core `cargo build` to Kani's pinned nightly compiler driver.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

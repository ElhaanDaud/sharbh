# Creusot / Rocq (ex-Coq)

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [creusot-rs/creusot](https://github.com/creusot-rs/creusot)
* **Access & License:** **`LGPL-2.1-or-later`** (`creusot-rs/creusot`); required platform **`Why3`** is **`LGPL-2.1`** (`LGPL-2.1-only` / `LGPL-2.1-or-later`); **The Rocq Prover** (renamed from Coq starting at `9.0.0`, Mar 2025; `9.2.0` Mar 2026; `9.3.0` Sep 2026) is **`LGPL-2.1`**
* **Language / Stack:** Creusot: Rust `rustc` MIR driver -> **Coma** / **Why3** (OCaml/OPAM) -> SMT solvers (Z3, CVC5, Alt-Ergo); Rocq: OCaml (OPAM / Dune / Rocq Platform) on macOS and Linux
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Creusot / Rocq (ex-Coq)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `creusot-rs/creusot` | SPDX `LGPL-2.1` | release `v0.16.0` | stars `2,027` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Creusot (`creusot-rs/creusot`):** Deductive verifier for safe Rust using ownership and **prophecy-based encoding of mutable borrows** to lower Rust MIR to **Coma/Why3** verification conditions solved by Z3, CVC5, or Alt-Ergo.
* **The Rocq Prover (formerly Coq):** Mature interactive theorem prover based on the Calculus of Inductive Constructions with a small trusted kernel, machine-checked proofs, and extraction to functional languages. Renamed from Coq to Rocq in `9.0.0` (March 2025), advancing through `9.2.0` and `9.3.0` in 2026.

---

## Architectural Trade-offs & Limitations

* **`LGPL-2.1` copyleft license trap:** Creusot (`LGPL-2.1-or-later`), its mandatory **Why3** platform (`LGPL-2.1`), and **Rocq** (`LGPL-2.1`) all fail Sharbh's Cargo license allowlist.
* **OCaml/OPAM operational weight:** Both ecosystems add OCaml/OPAM/Dune toolchain setup alongside Rust, increasing install, caching, and offline CI complexity.
* **No direct Rust verification in Rocq:** Verifying Rust code with Rocq requires external translation/extraction pipelines (e.g., Aeneas/Charon).
* **Unverified version:** Exact latest Creusot release tag as of Dec 2026 is unverified.
* **Licensing & supply-chain posture:** Disqualified from Cargo linking, bundling, and default workflows.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Creusot:** Clean prophecy-based mutable-borrow verification model backed by multiple SMT solvers (Z3, CVC5, Alt-Ergo) via Why3.
* **Rocq:** Decades-tested proof assistant with a small trusted kernel and deep academic formal-methods library ecosystem.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and default verification lanes due to **`LGPL-2.1`** copyleft across Creusot, Why3, and Rocq.
* **Permissive functional equivalents:** Sharbh standardizes on **MIT**-licensed **`Verus`** for in-place deductive Rust verification and **Apache-2.0**-licensed **`Lean 4` (+ `Pantograph`)** for kernel-checked theorem proving and structured LLM proof-search REPLs.
* **Clean-room conceptual inspiration only:** Zero LGPL-2.1 source code, Why3 drivers, or Rocq libraries are copied or bundled.

### Structural Weaknesses Sharbh Refuses to Inherit
* Introducing **`LGPL-2.1`** copyleft obligations into an `MIT OR Apache-2.0` core stack.
* Requiring dual Rust + OCaml/OPAM/Why3 toolchains when MIT `Verus` and Apache-2.0 `Lean 4` avoid the extra runtime and license friction.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

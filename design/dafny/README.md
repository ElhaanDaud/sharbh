# Dafny

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [dafny-lang/dafny](https://github.com/dafny-lang/dafny)
* **Access & License:** **MIT** (`dafny-lang/dafny`; intermediate verifier **Boogie** `boogie-org/boogie` **MIT**; backend **Z3** **MIT**)
* **Language / Stack:** C# / .NET toolchain -> Boogie IVL -> Z3 SMT solver; compiles verified code to C#, Java, JavaScript, Python, and **Rust** (`-t:rs` + `dafny_runtime` crate) on macOS and Linux
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dafny** (`dafny-lang/dafny`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dafny-lang/dafny` | SPDX `NOASSERTION` | release `v4.11.0` | stars `3,752` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Dafny is a verification-aware programming language built around **correctness-by-construction**: developers write algorithms alongside first-class pre/post-conditions (`requires`/`ensures`), loop invariants, termination metrics (`decreases`), and helper lemmas. The compiler lowers code through **Boogie** (an intermediate verification language) into **Z3** SMT queries to verify specification conformance statically before compiling verified modules to target languages—including **Rust (`-t:rs`)** backed by the `dafny_runtime` crate.

---

## Architectural Trade-offs & Limitations

* **Does not verify existing Rust crates:** Requires authoring modules in Dafny rather than annotating idiomatic Rust directly (unlike `Verus`).
* **.NET runtime dependency:** Installing and running Dafny brings in a C# / .NET runtime alongside Boogie and Z3—far heavier than Sharbh's target local toolchain footprint.
* **Non-idiomatic generated Rust:** Compiled `-t:rs` output depends on `dafny_runtime` wrapper types (e.g., runtime integer/sequence/GC-like helper representations) rather than idiomatic zero-cost Rust slices, borrows, and enums in all cases.
* **Z3 trigger instability:** Quantified specifications and lemmas suffer Z3 quantifier-instantiation flakiness and timeout sensitivity across solver version updates.
* **Unverified version:** Exact latest Dafny release tag as of Dec 2026 is unverified.
* **Licensing & supply-chain posture:** Entire Dafny -> Boogie -> Z3 pipeline is **MIT**.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Fully **MIT**-licensed end-to-end verification pipeline (`Dafny` + `Boogie` + `Z3`) with mature textbook/industrial ergonomics for algorithm specification.
* Multi-target code generation (including Rust `-t:rs`) lets one verified spec emit identical reference logic across multiple ecosystems.
* Clear separation of termination proofs (`decreases`), framing (`reads`/`modifies`), and functional lemmas.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Invoked solely as an external spec-to-Rust compiler for repositories that explicitly opt into `.dfy` modules—avoiding any mandatory .NET runtime dependency in Sharbh's local installation.
* **Leaf-module boundary:** Any generated Rust output is checked into an isolated sub-crate with explicit `VerificationEnvelope` provenance tracking the `.dfy` source hash, Dafny version, and Z3 status so unreviewed manual edits do not silently drift from the verified spec.
* **Prefer `Verus` for native Rust:** For core Sharbh leaf crates that must remain idiomatic zero-cost Rust without `dafny_runtime`, Sharbh prefers `Verus` (`MIT`) or `proptest`/`bolero`/`Miri` instead of Dafny compilation.

### Structural Weaknesses Sharbh Refuses to Inherit
* Adding a mandatory .NET SDK runtime dependency to a native Rust ADE.
* Letting `dafny_runtime` allocation wrappers leak across hot-path `srxd`, PTY, or editor-buffer interfaces.
* Treating generated Rust files as trustworthy after manual edits without re-verifying the originating `.dfy` specification.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

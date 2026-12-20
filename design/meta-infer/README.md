# Meta Infer

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [meta/infer](https://github.com/meta/infer)
* **Access & License:** **MIT** (`meta/infer`, formerly `facebook/infer`; no commercial restrictions)
* **Language / Stack:** OCaml (`opam` build stack); mature frontends: C, C++, Java, Objective-C; experimental frontends: Python, Swift, and **Rust** (via **Charon** IR); prebuilt macOS/Linux binaries & Homebrew (`brew install infer`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Meta Infer** (`meta/infer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `meta/infer` | SPDX `MIT` | release `v1.3.0` | stars `15,797` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Meta Infer is a compositional static analyzer built around separation logic and abstract interpretation. Beginning with `v1.2.0` (which made the **Pulse** engine the default replacement for Biabduction and dropped Quandary) and refined in `v1.3.0` (Clang/LLVM 21 updates), Infer analyzes functions incrementally to produce per-procedure summaries scaling to large polyglot repositories. It detects:

* Null dereferences, use-after-free, and memory/resource leaks.
* Retain cycles and ownership mistakes in C, C++, Java, and Objective-C codebases.
* Experimental capture paths for Python, Swift, and **Rust** via **Charon** MIR translation.

---

## Architectural Trade-offs & Limitations

* **Experimental Rust frontend:** Rust support is academic/community-driven and unstable. Release builds of `v1.3.0` hit missing `models.sil` crashes on Rust capture without manual workarounds, making Infer unsuitable as a primary Rust verifier.
* **Heavy OCaml/OPAM build stack:** Compiling from source requires OCaml/OPAM plus LLVM/Clang toolchains.
* **Not a full functional prover:** Pulse finds bug patterns via bounded/abstract summaries rather than proving complete `requires`/`ensures` functional contracts.
* **Licensing & supply-chain posture:** **MIT**, compatible for optional out-of-process CLI invocation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **MIT**-licensed, scalable compositional analyzer (`Pulse`) with zero commercial licensing barriers (unlike proprietary `CodeQL` CLI terms).
* Mature detection of memory, nullability, leak, and retain-cycle defects in C, C++, Java, and Objective-C companion codebases.
* Incremental procedure-summary architecture handles large real-world repositories without whole-program SMT blowup.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Wired strictly as an optional external CLI inside `srx-verify` for **companion C/C++/Java/Objective-C** repositories (or C/C++ FFI subdirectories)—never invoked as Sharbh's primary Rust checker.
* **Zero OCaml bundling:** Consumes user-installed prebuilt `infer` binaries or Homebrew packages externally without pulling OCaml/OPAM into Sharbh builds.
* **Native Rust verification first:** For Rust crates, Sharbh relies on `rustc`/`clippy`, `Miri`, `proptest`, `cargo-fuzz`, `bolero`/`turmoil`, and optional `Verus` rather than Infer's experimental Charon frontend.

### Structural Weaknesses Sharbh Refuses to Inherit
* Depending on an experimental, crash-prone `models.sil` Charon Rust frontend for core ADE safety gates.
* Bundling OCaml/OPAM and LLVM 21 toolchains inside Sharbh's release artifacts.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

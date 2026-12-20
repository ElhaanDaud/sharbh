# Rattle (`anthropics/rattle` + AnTT)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [anthropics/rattle](https://github.com/anthropics/rattle)
* **Access & License:** Open-source, **Apache-2.0** *(with folder-specific license exceptions; December 2026 research preview)*
* **Language / Stack:** Rust-like dependently-typed systems language compiler + **AnTT** (dependently-typed proof assistant) targeting x86-64 Linux executables
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Rattle** (`anthropics/rattle` + **AnTT**)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/rattle` | SPDX `Apache-2.0` | stars `22,496` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Rattle is an experimental systems programming language released as a research preview in December 2026 specifically for **AI-authored, mathematically verified executables**:

* **End-to-end binary verification (`requires` / `ensures` -> x86-64 bytes):** Functions declare formal preconditions (`requires`) and postconditions (`ensures`). Rattle compiles through **AnTT**, proving functional correctness and memory/bounds safety **down to the actual emitted x86-64 machine-code bytes** rather than trusting an unverified backend optimizer or LLVM IR.
* **Sub-100 ms incremental checks:** Designed for tight agent edit-verify loops so AI coding agents get near-instant counterexample/proof feedback instead of waiting minutes for heavyweight theorem-prover batch runs.
* **Static bounds-check elimination:** Proven array/slice invariants remove runtime bounds checks from the verified binary output without sacrificing memory safety.

---

## Architectural Trade-offs & Limitations

* **Research-preview maturity & instability:** Released December 2026; compiler internals, standard library coverage, proof tactics, and language syntax remain unstable—unsuitable as the host implementation language for Sharbh itself.
* **Architecture scope (x86-64 Linux):** Does not yet provide mature macOS Apple Silicon (ARM64) native targets needed for Sharbh's cross-platform desktop ADE.
* **Folder-specific license exceptions:** While the repository carries Apache-2.0, folder-specific exceptions must be audited before bundling or vendoring any component.
* **Proof-authoring ergonomics:** Complex algorithms and OS FFI boundaries still demand specialized dependent-type proof work beyond routine Rust coding.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Validated the architecture of sub-100 ms incremental contract checking plus machine-code-level proof certificates designed specifically for iterative AI code generation.
* Gives Sharbh a concrete benchmark for fast formal-verification oracle loops.

### How Sharbh Outperforms or Uses It
* **External target language & Tier 0/2 verifier oracle (`Interop`):**
  * **Sharbh itself stays in stable Rust (MSRV `1.88.0`):** Never rewrites Sharbh's kernel, daemon, or UI in a preview-stage language.
  * **Invoked out-of-process via CLI/LSP:** Inside workspaces targeting Rattle, `srx-verify` runs the user-installed Rattle/AnTT verifier in **Tier 0** (incremental `<100 ms` function checks) and **Tier 2** (full x86-64 proof certification inside `srx-sandbox`), caching results by `(ast_hash, spec_hash, solver_version, flags)` inside `srx-oracle.db`.
  * **Mapped into `VerificationEnvelope`:** Reports verified/failed `requires`/`ensures` obligation IDs and counterexample classes back to the coding agent without leaking blind holdout specs.
  * **Zero bundling hazard:** Excluded from Sharbh's release archive pending maturity and folder-exception license audit.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bets core ADE runtime stability or macOS ARM64 portability on a December 2026 x86-64 research preview.
* Never bundles AnTT/Rattle artifacts with un-audited folder-specific license exceptions into Sharbh's `MIT` core.
* Never treats an uncached slow proof run as blocking interactive editing (`srx-editor` stays `<16 ms`).

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8D, Section 14, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

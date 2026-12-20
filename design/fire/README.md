# Fire (`justrach/firelang`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [justrach/firelang](https://github.com/justrach/firelang)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** AI-agent-native language compiling to native code + WebAssembly with automated verification hooks (Z3 / Lean)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Fire** (`justrach/firelang`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `justrach/firelang` | SPDX `MIT` | release `v0.0.3.9` | stars `113` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Fire (`firelang`) explores languages built explicitly for **multi-agent code evolution and optimization chains**:

* **Checkable contracts:** Encodes behavioral invariants directly alongside module definitions so automated verifiers (including Z3 and Lean integration paths) can check candidate agent mutations before accepting them.
* **Composable optimization structures:** Structures code units so successive agents can substitute faster or lower-memory implementations while preserving verified contract signatures.
* **Native + WebAssembly output:** Compiles verified modules to native binaries or sandboxable WASM artifacts for isolated execution.

---

## Architectural Trade-offs & Limitations

* **Early-stage ecosystem:** Young language with small library availability, sparse debugger support, and evolving grammar—unsuitable as a primary ADE host language.
* **External solver toolchain overhead:** Full verification flows invoke heavy external provers (`Z3`, `Lean 4`), introducing latency spikes and non-Cargo binary dependencies (Section 17.2).
* **Domain specificity:** Optimized for modular algorithmic/agent-evolved kernels rather than full OS/GUI/PTY systems programming.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Treats contract-preserving optimization by chained AI agents as a first-class language concept rather than an afterthought tested only by unit tests.
* MIT license and WASM output target make guest sandboxing straightforward.

### How Sharbh Outperforms or Uses It
* **Optional target & WASM guest language via CLI/LSP (`Interop`):**
  * Discovered via `srx doctor`; never bundled inside Sharbh's `MIT` release archive.
  * Executes compiled Fire WASM outputs inside `srx-wasm` (`wasmtime 48.0.x` LTS with `fuel` + memory caps) and invokes Z3/Lean verification jobs inside isolated `srx-verify` **Tier 2** lanes cached by `(ast_hash, spec_hash, solver_version, flags)`.
  * **Generalized contract-preserving optimization in Sharbh:** Brings Fire's core workflow ("propose optimization -> verify contract equivalence -> benchmark -> promote") to **mainstream languages (Rust, C, Python, TS)** via `srx-oracle` blind holdouts, `bolero`/`proptest` differential checks, and `cargo-bench` / `hyperfine` gates—without requiring developers to rewrite repositories in Fire.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never links experimental language compilers or heavy `Lean 4` toolchains into `srxd`.
* Never forces developer repositories off Rust/Python/TypeScript/Go to gain contract-checked agent optimization loops.
* Never skips `fuel`/memory sandboxing when running agent-generated WASM guests.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8D, Section 14, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

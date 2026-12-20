# Lean 4 (+ Pantograph / LeanDojo-v2)

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [leanprover/lean4](https://github.com/leanprover/lean4)
* **Access & License:** `leanprover/lean4` **Apache-2.0** (stable line ~`v4.37.x` late 2026); `leanprover/Pantograph` **Apache-2.0**; `lean-dojo/LeanDojo-v2` **MIT** *(supersedes deprecated original `LeanDojo`)*
* **Language / Stack:** Lean 4 (self-hosted parser, elaborator, compiler frontend, LSP) + small C++ trusted typechecker kernel (TCB) & runtime; compiles to C then native via `clang`/`gcc`; Pantograph is Lean 4; LeanDojo-v2 is Python + Lean instrumentation (macOS and Linux)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Lean 4 (+ Pantograph / LeanDojo-v2)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `leanprover/lean4` | SPDX `Apache-2.0` | release `v4.37.1` | stars `11,094` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Lean 4 is a dependently typed interactive theorem prover and programming language engineered around a small C++ trusted computing base (TCB) kernel. Every tactic script emitted by a human or LLM elaborates into a proof term that the kernel independently type-checks—**automatically rejecting hallucinated, incomplete, or logically unsound proof steps** regardless of model confidence.

Key agent-facing companion projects:

* **Pantograph (`leanprover/Pantograph`, Apache-2.0):** Machine-to-machine REPL and proof-search server exposing structured proof-state trees, goal states, and tactic transitions over a programmatic protocol instead of fragile human CLI scraping.
* **LeanDojo-v2 (`lean-dojo/LeanDojo-v2`, MIT):** Supersedes the deprecated original `LeanDojo`, adding repository tracing, theorem dataset management, and retrieval/deployment harnesses for automated proving workflows.
* **Built-in LSP:** Lean 4 ships a native Language Server Protocol implementation reporting incremental elaboration diagnostics and goal states at cursor positions.

---

## Architectural Trade-offs & Limitations

* **No direct Rust source verification:** Lean 4 proves mathematical models, state-machine specs, and protocol invariants—it does not verify existing Rust code directly without a separate manual translation or extraction toolchain.
* **Resource & build cost:** `lake`/Mathlib builds and heavy elaborator checks consume substantial CPU and RAM, making in-process embedding inside a `<50 MB` Rust daemon untenable.
* **Proof-authoring effort:** Writing non-trivial inductive proofs or matching formal specs to real system behavior demands significant effort and specialized LLM guidance.
* **Python stack in LeanDojo-v2:** Using LeanDojo-v2 directly pulls in a Python ML stack, which must stay completely outside Sharbh's native Rust core.
* **Licensing & supply-chain posture:** Permissive (**Apache-2.0** for Lean 4 & Pantograph; **MIT** for LeanDojo-v2), kept out-of-process due to runtime weight and domain separation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Small, independently audited kernel provides hard logical soundness that stops LLM proof hallucinations cold.
* **Pantograph** gives coding/proving agents clean structured proof-state tree search (branching, backtracking, goal inspection) over **Apache-2.0** interfaces.
* Permissive license avoids **`LGPL-2.1`** obligations carried by Rocq (formerly Coq) and Creusot/Why3.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Runs as a Tier 2 LSP/REPL oracle supervised by `srx-verify` when a workspace declares Lean 4 specifications or protocol proofs.
* **Structured agent proof loop:** Connects Sharbh agents to Lean 4's LSP and Pantograph REPL over explicit stdio/IPC pipes, surfacing kernel-rejected goals, tactic traces, and `sorry` checks inside `VerificationEnvelope` gates—**forbidding `sorry`/`axiom` shortcuts** from marking proofs as verified.
* **Resource isolation:** Caps elaboration memory and wall-clock timeouts under `SandboxProvider` / `srx-verify` so runaway Mathlib builds cannot starve `srxd`, editor panes, or local LLM leases.
* **Zero Python requirement:** Core Sharbh interacts directly with `lean` and `pantograph` binaries; Python-based LeanDojo-v2 stays strictly optional for external ML dataset/retrieval pipelines.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding Lean 4's C++ runtime, Lake build engine, or LeanDojo-v2's Python ML stack inside `srxd`.
* Accepting un-checked LLM tactic claims or proofs containing unresolved `sorry` axioms as verified results.
* Adopting `LGPL-2.1` Rocq (formerly Coq) when Apache-2.0 Lean 4 + Pantograph supply stronger agent-harness ergonomics.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

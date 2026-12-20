# Lean 4 (+ Pantograph / LeanDojo-v2)

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [leanprover/lean4](https://github.com/leanprover/lean4)
* **Access & License:** `leanprover/lean4` **Apache-2.0**; `leanprover/Pantograph` **Apache-2.0**; `lean-dojo/LeanDojo-v2` **MIT** (supersedes deprecated original `LeanDojo`)
* **Language / Stack:** Lean 4 self-hosted parser/elaborator/LSP + small C++ trusted typechecker kernel (`TCB`) compiling via C (`clang`/`gcc`); `lake` build manager; `Pantograph` Lean 4 RPC server; `LeanDojo-v2` Python ML harness
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Lean 4 (+ Pantograph / LeanDojo-v2)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `leanprover/lean4` | SPDX `Apache-2.0` | release `v4.37.1` | stars `11,094` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Lean 4 (`v4.37.1`) is a dependently typed theorem prover and programming language engineered around a small C++ trusted computing base (`TCB`) kernel that independently type-checks every proof term.

* **Small soundness kernel:** Elaborates human- or LLM-authored tactic scripts into proof terms verified by the kernel — rejecting hallucinated or unsound steps regardless of model confidence.
* **Native build system (`lake`):** Manages package dependencies (such as `mathlib4`), `.olean` artifacts, and toolchain pinning through `elan`.
* **Machine-to-machine RPC (`Pantograph`):** `leanprover/Pantograph` (`Apache-2.0`) exposes structured proof-state trees, metavariables, tactic application, branching, and backtracking directly — bypassing human-oriented LSP limitations for MCTS/agent search.
* **AI proving framework (`LeanDojo-v2`):** `lean-dojo/LeanDojo-v2` (`MIT`) drives `Pantograph` for repository tracing, lifelong theorem datasets, SFT/RL training (`GRPO`), and deployment evaluation.
* **Built-in Language Server (`LSP`):** Reports incremental elaboration diagnostics, type errors, and tactic goal states at cursor positions natively.
* **Permissive license lineage:** `Apache-2.0` (`Lean 4` and `Pantograph`) and `MIT` (`LeanDojo-v2`) avoid `LGPL-2.1` obligations carried by Rocq (Coq) and Creusot/Why3.
* **Axiom and `sorry` auditing:** Built-in `#print axioms` inspects completed theorems to detect unproved `sorry` placeholders or custom axioms before acceptance.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `lean`, `lake`, `elan`, and `Pantograph` RPC binaries for builds, checking, and proof search. |
| TUI | None | Standard CLI/JSON diagnostics; interactive goal views run inside editors or REPLs. |
| Desktop GUI | None | No standalone desktop app; relies on VS Code / Neovim Infoview extensions. |
| IDE | Full | Built-in `LSP` powers rich VS Code and Neovim Infoview goal-state inspection. |
| Web | Partial | Community web playgrounds (Lean 4 Web) run subsets externally in browsers. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Toolchain manager:** `elan` reads `lean-toolchain` files to select exact Lean 4 release tags per repository.
* **Prebuilt cache fetch:** `lake exe cache get` downloads precompiled `mathlib4` `.olean` archives to avoid hours of local compilation.
* **Axiom check gate:** Running `#print axioms <theorem>` fails verification if `sorryAx` or unexpected axioms remain in the proof term.
* **Pantograph vs LSP:** Automated tree-search agents prefer `Pantograph` over raw `LSP` because `Pantograph` exposes immutable goal states for safe branching and backtracking.

---

## Architecture

```mermaid
flowchart LR
  WS["Lean 4 Spec / Protocol Workspace"] --> Verify["srx-verify Tier 2 Runner (Sandbox Caps)"]
  Verify --> Lake["lake / elan (Pinned lean-toolchain)"]
  Verify --> Panto["Pantograph RPC (Proof-State Tree Search)"]
  Verify --> LSP["lean --server (Incremental LSP)"]
  Panto --> Kernel["Lean 4 C++ TCB Kernel (+ Axiom Audit)"]
  LSP --> Kernel
  Kernel --> Env["VerificationEnvelope (No sorry Allowed)"]
```

* Supervising `lean` and `Pantograph` out-of-process keeps Lake/Mathlib CPU and RAM spikes isolated while keeping `LeanDojo-v2`'s Python stack strictly optional.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `11,094` GitHub stars, release `v4.37.1`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`leanprover/lean4`).
* **Resource profile:** Full `mathlib4` elaboration and compilation consume multiple gigabytes of RAM, unsuitable for embedding inside a `<50 MB` Rust daemon.
* **Benchmark note:** Sharbh contains no measured tactic-step latency comparison between `Pantograph` RPC and standard `lean --server` LSP interactions.

---

## Architectural Trade-offs, Security & User Pain Points

* **No direct Rust code verification:** Proves mathematical models and protocol specs; verifying Rust implementations requires manual translation or separate extraction toolchains.
* **Heavy CPU and RAM footprint:** `lake` and `mathlib4` builds easily saturate laptop cores and RAM without sandbox resource caps.
* **High proof-authoring effort:** Formalizing real systems invariants requires specialized dependent-type skills and careful spec review.
* **Python stack in `LeanDojo-v2`:** Using `LeanDojo-v2` pulls in PyTorch/ML dependencies that remain outside Sharbh's native Rust core.
* **`sorry` / axiom cheating hazard:** Naive agent harnesses can mark theorems "green" by inserting `sorry` or extra `axiom` declarations unless audited via `#print axioms`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Small audited `TCB` kernel stops LLM proof hallucinations with hard mathematical soundness under permissive `Apache-2.0` terms.
* `Pantograph` gives automated agents clean structured proof-state branching and backtracking without fragile CLI scraping.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** `srx-verify` supervises `lean` and `Pantograph` inside `Tier 2` sandboxes whenever a workspace declares Lean 4 specifications.
* **Zero-`sorry` `VerificationEnvelope`:** Surfaces kernel-rejected goals, tactic traces, and `#print axioms` checks — blocking `sorryAx` or unauthorized axioms from passing verification.
* **Resource lease caps:** Enforces memory and timeout caps via `SandboxProvider` so runaway Mathlib builds cannot starve `srxd` or local LLM leases.
* **Python-free core integration:** Talks directly to `lean` and `Pantograph` over stdio/IPC; `LeanDojo-v2` stays strictly optional for external ML training pipelines.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Lean 4 C++ runtime, Lake build engine, or `LeanDojo-v2` Python stack embedded inside `srxd`.
* No acceptance of un-checked LLM claims or proofs containing `sorry` or custom axioms as verified results.
* No `LGPL-2.1` Rocq (Coq) dependency when `Apache-2.0` Lean 4 + `Pantograph` provide superior agent ergonomics.

---

## Primary Sources

* [leanprover/lean4 GitHub repository](https://github.com/leanprover/lean4)
* [leanprover/Pantograph GitHub repository](https://github.com/leanprover/Pantograph)
* [LeanDojo-v2 documentation](https://leandojo.org/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

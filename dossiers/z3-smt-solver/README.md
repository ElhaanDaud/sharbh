# Z3 SMT Solver (`Z3Prover/z3`)

* **Category:** Section 6. Sandboxing, MicroVMs, Policy & Security
* **Source / Distribution:** [Z3Prover/z3](https://github.com/Z3Prover/z3) | [microsoft.github.io/z3guide](https://microsoft.github.io/z3guide/)
* **Access & License:** Open-source, **MIT** *(GitHub classifier reports `NOASSERTION` due to notice/subcomponents)*
* **Language / Stack:** **C++** DPLL(T)/CDCL SMT solver (`SMT-LIB2` / `SMT-LIB3` alpha) + C/C++/Python/.NET/Java/OCaml/Rust bindings
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Z3Prover/z3` | SPDX `NOASSERTION` | release `z3-5.5.0` | stars `13,153` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `z3` binary solves `.smt2` formulas with timeout, memory, tactic, and proof-export flags. |
| **TUI** | None | Batch solver CLI and embeddable library. |
| **Desktop GUI** | None | Headless verification engine. |
| **IDE** | Indirect | Powers static analyzers, Verus, Kani, Lean/F* exporters, and policy verifiers (`Cedar`). |
| **Web** | Partial | Official WASM builds power interactive browser guides (`z3guide`). |
| **Mobile** | None | Heavy C++ build; server/desktop verification only. |
| **Tablet** | None | Unsupported. |
| **TV** | None | Unsupported. |

### Hidden Flags, Environment Variables, and Wrappers

* **Tactic combinators:** Composes solver pipelines with `and-then`, `or-else`, `repeat`, timeouts, and parallel local-search (`SLS`) workers.
* **Algebraic bit-vector abstraction:** `int-blast` reduces large bit-width problems without exponential bit-blasting memory blowups.
* **Proof certificates (`v4.15`–`v5.5`):** Exports native proofs targeting **Lean** and **F*** reconstruction for fragments including `QF_UF` and `QF_LRA`.
* **Platform wheels:** Ships pre-built binaries/wheels across `x86_64`, `ARM64`, and `riscv64`.

---

## Core Concepts and Technical Mechanisms

* **DPLL(T) / CDCL architecture:** Couples a conflict-driven clause-learning (`CDCL`) SAT core with modular decidable theory solvers communicating via shared equality and conflict propagation.
* **Rich built-in theories:** Covers Linear/Non-linear Arithmetic (`LIA`, `LRA`, `NIA`, `NRA` with Hensel-lifting factorization in `NLSAT`), Bit-Vectors, extensional Arrays, algebraic Datatypes, Strings/Sequences, Uninterpreted Functions (`UF`), and Quantifiers (E-matching / MBQI).
* **Tactics & tacticals pipeline:** Breaks complex verification goals into simplified subgoals via Gaussian elimination, rewriting, bit-blasting, and parallel solver portfolios.
* **Policy invariant proving:** Evaluates symbolic encodings of `Cedar` authorization sets (`cedar-policy-symcc`) to prove properties mathematically — for example proving no rule path grants `SecretRead` + `NetworkWrite` without a `DeclassificationReceipt`.
* **`z3-5.x` modernization:** Expanded alpha polymorphic types (`declare-type-var`), cut multi-threaded difference-logic mutex contention, and broadened proof-certificate exporters.

```mermaid
flowchart LR
    Pol["Cedar Policies / Formal Specs"] --> Enc["SMT-LIB2 Symbolic Encoder"]
    Enc --> Tac["Z3 Tactics Pipeline (Simplify / Blast)"]
    Tac --> Sat["CDCL SAT Core + Theory Solvers (BV / LIA / Str)"]
    Sat --> Res["SAT (Counterexample) / UNSAT (Proof / Lean)"]
```

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `13,153` GitHub stars (`Z3Prover/z3`, `z3-5.5.0`, pushed `2026-12-19`).
* **Benchmark ecosystem:** Evaluated annually in international **SMT-COMP** competitions across `QF_BV`, `QF_LRA`, `QF_UF`, and quantified logics.
* **Policy-check latency:** Exact `srx-policy` pre-flight check timings on Sharbh's `Cedar` invariant suite remain `Unmeasured` until `srx-policy` lands in `v0.1.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Heavy C++ parser/solver running on caller-supplied SMT-LIB inputs. Treat solver invocations on untrusted formulas as DoS-sensitive (enforce hard `-T:<sec>` and `-memory:<mb>` limits out of process).
* **Soundness vs. CVEs:** Most critical Z3 advisories are **soundness bugs** (wrong `sat`/`unsat` verdicts) or memory-safety/assertion crashes triggered by deeply nested quantifiers or extreme polynomials — tracked via GitHub issues rather than traditional web CVEs.
* **C++ compile weight (pain point):** Linking `z3-sys` directly into Cargo multiplies build times and pulls C++ toolchain requirements into pure-Rust workflows.
* **Non-determinism across versions (pain point):** Small formula changes or version bumps can shift heuristic solver runtimes from milliseconds to timeouts.

---

## Architectural Trade-offs and Limitations

* **Heavy C++ dependency:** Must *not* compile directly into `srxd --no-default-features`; invoke `z3` binary out of process (or optional feature gate) during `srx doctor` / CI policy verification.
* **Hot-path unsuitability:** Runs strictly at policy-load/authoring/CI time — runtime tool checks stay inside microsecond `cedar-policy`.
* **Soundness risk mitigation:** Safety-critical invariants benefit from cross-checking proofs with `cvc5` (`BSD-3-Clause`, `Interop`) or Lean proof certificates.
* **Timeout sensitivity:** Complex quantified formulas can diverge unpredictably without explicit tactic bounds.

---

## How Sharbh Surpasses or Uses This

### What Makes Z3 Effective Today

* Industry-standard `MIT` SMT solver powering `Cedar` symbolic analysis, `Verus`, `Kani`, and `SMT-COMP` baselines with `Lean`/`F*` proof export (`z3-5.5.0`).
* Gives mathematical counterexamples showing the *exact* policy input that violates a security invariant.

### How Sharbh Outperforms or Uses It

* **Out-of-process `Foundation` verifier (`srx-policy`):** Invokes Z3 strictly off the hot path (policy-load, `srx doctor`, CI gates) with hard CPU timeout and memory caps (`ADR-0003`, `ADR-0006`, `FF-023`) — zero C++ linked into `srxd`.
* **Dual-solver cross-check:** Pairs Z3 (`MIT`) with optional `cvc5` (`BSD-3-Clause`, `Interop`) to guard against single-solver soundness bugs on critical security invariants. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Compiling C++ `z3-sys` into the default pure-Rust `srxd` binary.
* Running unbounded SMT solver queries on the live per-tool-call hot path.
* Relying on unverified policy checks without hard `-T`/`-memory` bounds.

---

## Primary Sources

* [Z3 GitHub Repository](https://github.com/Z3Prover/z3)
* [Z3 Releases (`z3-5.5.0`)](https://github.com/Z3Prover/z3/releases)
* [Z3 Interactive Guide](https://microsoft.github.io/z3guide/)
* [SMT-COMP Benchmarks](https://smt-comp.github.io)

---

## Cross-References

* [Cedar Policy Dossier](../cedar-policy/README.md)
* [Verus Dossier](../verus/README.md)
* [CBMC Dossier](../cbmc/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

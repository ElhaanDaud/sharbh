# CBMC

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [diffblue/cbmc](https://github.com/diffblue/cbmc)
* **Access & License:** **`BSD-4-Clause`** (original BSD license with **Clause 3 advertising clause**; GitHub SPDX reports `NOASSERTION`; external solvers like Z3, CVC5, Boolector, and MiniSat carry separate licenses)
* **Language / Stack:** **C++** (CPROVER framework) on macOS, Linux, and Windows
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CBMC** (`diffblue/cbmc`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `diffblue/cbmc` | SPDX `NOASSERTION` | release `cbmc-6.11.0` | stars `1,211` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

CBMC (C Bounded Model Checker) is the C++ bounded model checking engine inside the CPROVER framework. It converts C/C++ or lowered Rust MIR programs into SAT/SMT formulas to check pointer safety, buffer bounds, overflows, and assertions.

* **Compiler drop-in (`goto-cc`):** Replaces `gcc` or `clang` during builds to compile source code into intermediate **GOTO binary** program models instead of machine code.
* **Symbolic execution engine:** Walks control-flow graphs in SSA form with configurable loop unwinding (`--unwind`) and optional `--unwinding-assertions`.
* **Built-in bit-vector SAT solver:** Ships a default MiniSat-derived bit-precise solver for self-contained C/C++ verification runs.
* **Incremental SMT-LIB v2.6 backend:** Pipes constraints in `QF_AUFBV` logic to external solvers via `--incremental-smt2-solver 'z3 -smt2 -in'`.
* **CBMC 6.x default safety checks:** Enables standard undefined-behavior checks automatically unless callers pass `--no-standard-checks`.
* **CBMC 6.x null-allocation semantics:** Treats `malloc` as capable of returning `NULL` by default (`--no-malloc-may-fail` restores legacy assumptions).
* **Strict missing-body errors:** Fails verification in 6.x when target code calls declared functions without bodies or stubs.
* **Structured trace reporting:** Emits counterexample execution traces showing exact variable assignments that violate assertions or memory bounds.
* **Multi-language frontends:** Verifies C/C++ directly and serves as the backend verifier for AWS Kani's Rust MIR-to-GOTO lowering pass.
* **Deterministic property enumeration:** Checks array bounds, pointer dereferences, division-by-zero, signed integer overflow, and user `__CPROVER_assert` obligations.
* **Static instrumentation tools:** Pairs with CPROVER utilities such as `goto-instrument` and `goto-analyzer` for slicing, call-graph inspection, and invariant checks.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `cbmc`, `goto-cc`, `goto-instrument`, and `goto-analyzer` binaries. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No desktop app (Diffblue commercial tools sit separately). |
| IDE | Not shipped | No official first-party editor plugin in `diffblue/cbmc`. |
| Web | Not shipped | No hosted web workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **CBMC 6.x compatibility flags:** `--no-standard-checks`, `--no-malloc-may-fail`, and `--verbosity 8` restore pre-6.0 behavior (6.x defaults to verbosity level `6`).
* **Solver selection flags:** `--incremental-smt2-solver`, `--z3`, `--cvc5`, and `--sat-preprocessor` switch decision procedures and simplification passes.
* **Community wrappers:** AWS **Kani** compiles Rust MIR into GOTO binaries and invokes CBMC out-of-process; CI workflows often wrap `cbmc --json-ui` or SARIF exporters.

---

## Architecture

```mermaid
flowchart LR
    Source["C/C++ or Rust MIR (via Kani)"] --> GotoCC["goto-cc / MIR Lowering"]
    GotoCC --> GotoBin["GOTO Binary IR"]
    GotoBin --> SymEx["CBMC Symbolic Execution & Unwinding"]
    SymEx --> Formula["Bit-Vector / SMT-LIB v2.6 Formula"]
    Formula --> Solver["MiniSat Built-in or Z3 / CVC5"]
    Solver --> Trace["Pass Proof or Counterexample Trace"]
```

---

## Empirical Metrics & Benchmarks

* **Measured runtime benchmarks:** CBMC publishes no unified IDE-latency benchmark (`unmeasured` ADE inner-loop RSS and wall-clock medians); solver runtime scales exponentially with loop bound and bit-width.
* **Repository baseline:** `cbmc-6.11.0` carries `1,211` GitHub stars with active commits pushed `2026-12-19`.
* **Breaking-default shift:** CBMC 6.x increased default verification strictness (standard UB checks + nullable `malloc`), reducing false-negative passes at higher formula size.

---

## Architectural Trade-offs, Security & User Pain Points

* **`BSD-4-Clause` advertising clause trap:** Clause 3 mandates explicit developer acknowledgement in all advertising materials mentioning use or features of the software. This violates strict `MIT`, `Apache-2.0`, and `BSD-3-Clause` distribution allowlists and creates GPL compatibility conflicts.
* **Bounded unwinding blind spots:** Low `--unwind` caps miss deeper loop bugs silently unless `--unwinding-assertions` is enabled and satisfied.
* **State-space explosion:** Heap-heavy or string-heavy functions quickly expand SAT/SMT formulas into solver timeouts and multi-gigabyte memory spikes.
* **Indirect Rust ergonomics:** Direct Rust verification requires installing Kani and lowering MIR through a separate toolchain.
* **No official SPDX header clarity:** GitHub reports `NOASSERTION` because the repository aggregates CPROVER, solver, and historical license texts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Mature bit-precise symbolic execution and GOTO IR that catch subtle pointer, overflow, and UB bugs missed by unit tests.
* Pluggable SMT-LIB v2.6 backend architecture supporting Z3 and CVC5.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes CBMC from its `MIT` core, Cargo graph, bundled binaries, installers, and CI release archives because of the `BSD-4-Clause` advertising clause.
* **Optional external boundary via Kani:** Developers who want Rust bounded model checking install Kani independently out-of-process (`Interop`, see [Kani dossier](../kani/README.md)).
* **Permissive default verification stack:** Sharbh defaults to `Miri`, `cargo-fuzz`, `proptest`, `bolero`, `turmoil`, and optional `Z3` (`MIT`) or `Verus` (`MIT`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Triggering `BSD-4-Clause` Clause 3 advertising obligations inside redistributed Sharbh packages or enterprise adopters.
* Bundling C++ CPROVER executables inside a pure-Rust `MIT` ADE.
* Treating unverified loop bounds as sound proofs without explicit unwinding assertions.

---

## Primary Sources

* [diffblue/cbmc GitHub repository](https://github.com/diffblue/cbmc)
* [CPROVER / CBMC official documentation](https://www.cprover.org/cbmc/)
* [SPDX BSD-4-Clause license specification](https://spdx.org/licenses/BSD-4-Clause.html)
* [CBMC incremental SMT2 manual](https://manpages.ubuntu.com/manpages/noble/en/man1/cbmc.1.html)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Kani Dossier](../kani/README.md)
* [Design Directory Index](../README.md)

# CBMC

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [diffblue/cbmc](https://github.com/diffblue/cbmc)
* **Access & License:** **`BSD-4-Clause`** (original BSD license with **Clause 3 advertising clause**; GitHub SPDX reports `NOASSERTION`; external solvers like Z3, CVC5, Boolector, and MiniSat carry separate licenses)
* **Language / Stack:** **C++** (CPROVER framework) on macOS, Linux, and Windows
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CBMC** (`diffblue/cbmc`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `diffblue/cbmc` | SPDX `NOASSERTION` | release `cbmc-6.11.0` | stars `1,214` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cbmc`, `goto-cc`, `goto-instrument`, and `goto-analyzer` binaries. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No desktop app (Diffblue commercial tools sit separately). |
| **IDE** | None | No official first-party editor plugin in `diffblue/cbmc`. |
| **Web** | None | No hosted web workspace. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **CBMC 6.x compatibility flags:** `--no-standard-checks`, `--no-malloc-may-fail`, and `--verbosity 8` restore pre-6.0 behavior (6.x defaults to verbosity level `6`).
* **Solver selection flags:** `--incremental-smt2-solver`, `--z3`, `--cvc5`, and `--sat-preprocessor` switch decision procedures and simplification passes.
* **Community wrappers:** AWS **Kani** compiles Rust MIR into GOTO binaries and invokes CBMC out-of-process; CI workflows often wrap `cbmc --json-ui` or `SARIF` exporters.

---

## Core Concepts & Technical Mechanisms

CBMC (`C` Bounded Model Checker) is the `C++` bounded model checking engine inside the `CPROVER` framework. It converts `C`/`C++` or lowered `Rust` `MIR` programs into `SAT`/`SMT` formulas to check pointer safety, buffer bounds, overflows, and assertions.

* **Compiler drop-in (`goto-cc`):** Replaces `gcc` or `clang` during builds to compile source code into intermediate **`GOTO` binary** program models instead of machine code.
* **Symbolic execution engine:** Walks control-flow graphs in `SSA` form with configurable loop unwinding (`--unwind`) and optional `--unwinding-assertions`.
* **Built-in bit-vector `SAT` solver:** Ships a default `MiniSat`-derived bit-precise solver for self-contained `C`/`C++` verification runs.
* **Incremental `SMT-LIB v2.6` backend:** Pipes constraints in `QF_AUFBV` logic to external solvers via `--incremental-smt2-solver 'z3 -smt2 -in'`.
* **`CBMC 6.x` default safety checks:** Enables standard undefined-behavior checks automatically unless callers pass `--no-standard-checks`.
* **`CBMC 6.x` null-allocation semantics:** Treats `malloc` as capable of returning `NULL` by default (`--no-malloc-may-fail` restores legacy assumptions).
* **Strict missing-body errors:** Fails verification in `6.x` when target code calls declared functions without bodies or stubs.
* **Structured trace reporting:** Emits counterexample execution traces showing exact variable assignments that violate assertions or memory bounds.
* **Multi-language frontends:** Verifies `C`/`C++` directly and serves as the backend verifier for `AWS Kani` `Rust` `MIR`-to-`GOTO` lowering.
* **Deterministic property enumeration:** Checks array bounds, pointer dereferences, division-by-zero, signed integer overflow, and `__CPROVER_assert` obligations.
* **Static instrumentation tools:** Pairs with `goto-instrument` and `goto-analyzer` for slicing, call-graph inspection, and invariant checks.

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

## Release Notes and Feature Evolution

* **`CBMC 6.x` strict defaults:** Turned on standard UB checks and nullable `malloc` semantics by default (`--no-standard-checks` / `--no-malloc-may-fail` restore 5.x behavior).
* **`cbmc-6.11.0` (`1,211` stars, pushed `2026-12-19`):** Active `C++` `CPROVER` release (`BSD-4-Clause` advertising clause, GitHub SPDX `NOASSERTION`).
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` from bundling or Cargo graph due to `BSD-4-Clause` Clause 3; Rust users may invoke `Kani` independently out-of-process (`Interop`).

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--unwind` / `--unwinding-assertions` | Bounds | Loop bound + soundness check | Mandatory assertions in `Interop` |
| `--no-standard-checks` | `6.x` compat | Disables default UB checks | Keep strict checks on by default |
| `--no-malloc-may-fail` | `6.x` compat | Assumes infallible `malloc` | Fail-closed memory assumptions |
| `--incremental-smt2-solver` | Backend | Pipes `QF_AUFBV` to `z3`/`cvc5` | Direct `z3` (`MIT`) / `cvc5` (`BSD-3`) |
| `--json-ui` / `--verbosity` | Output | Structured JSON (`verbosity 6` in `6.x`) | Open `SARIF` / `srx-verify` JSON |

---

## Developer Workflow Analysis

1. **Lower to `GOTO`:** Engineer builds `C`/`C++` with `goto-cc` (or lowers Rust `MIR` out-of-process via `AWS Kani`).
2. **Unwind & solve:** `cbmc` executes symbolically with `--unwind` / `--unwinding-assertions` against `MiniSat`, `Z3`, or `CVC5`.
3. **Inspect trace:** Counterexample output pinpoints exact failing assignments for overflow, bounds, or `__CPROVER_assert` violations.
4. **Sharbh approach:** Defaults to permissive `Miri`, `cargo-fuzz`, `proptest`, `bolero`, `turmoil`, `Z3` (`MIT`), and `Verus` (`MIT`), leaving `Kani` strictly as optional user-installed `Interop`.

---

## Empirical Metrics and Benchmarks

* **Measured runtime benchmarks:** CBMC publishes no unified IDE-latency benchmark (`Unmeasured` ADE inner-loop RSS and wall-clock medians); solver runtime scales exponentially with loop bound and bit-width.
* **Repository baseline:** `cbmc-6.11.0` carries `1,211` GitHub stars with active commits pushed `2026-12-19`.
* **Breaking-default shift:** CBMC 6.x increased default verification strictness (standard UB checks + nullable `malloc`), reducing false-negative passes at higher formula size.

---

## Security Posture, CVEs, and User Pain Points

* **`BSD-4-Clause` advertising clause trap:** Clause 3 mandates explicit developer acknowledgement in all advertising materials mentioning use or features of the software—violating strict `MIT`, `Apache-2.0`, and `BSD-3-Clause` allowlists and conflicting with GPL.
* **Bounded unwinding blind spots (pain point):** Low `--unwind` caps miss deeper loop bugs silently unless `--unwinding-assertions` is enabled and satisfied.
* **State-space explosion (pain point):** Heap-heavy or string-heavy functions quickly expand `SAT`/`SMT` formulas into solver timeouts and multi-gigabyte memory spikes.
* **Indirect Rust ergonomics:** Direct Rust verification requires installing `Kani` and lowering `MIR` through a separate toolchain.
* **No official SPDX header clarity:** GitHub reports `NOASSERTION` because the repository aggregates `CPROVER`, solver, and historical license texts.
* **CVEs and advisories:** No major NVD CVE entries verified specifically for `cbmc-6.11.0` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Mature bit-precise symbolic execution (`1,211` stars, `cbmc-6.11.0`); strict `6.x` defaults; pluggable `SMT-LIB v2.6` (`Z3`/`CVC5`); powers `AWS Kani`. |
| **Weaknesses** | `BSD-4-Clause` Clause 3 advertising clause fails allowlist; SPDX `NOASSERTION`; loop-unwinding blind spots; multi-GB state explosion; `C++` toolchain. |
| **Opportunities** | Defaulting `srx-verify` to permissive `Miri`, `cargo-fuzz`, `proptest`, `bolero`, `turmoil`, `Z3` (`MIT`), and `Verus` (`MIT`) with optional out-of-process `Kani`. |
| **Threats** | Accidental `BSD-4-Clause` advertising obligations inside redistributed Sharbh archives or enterprise adopters. |

### Strategic Takeaways

* **SO:** Default `srx-verify` to permissive Rust verification (`Miri`, `cargo-fuzz`, `proptest`, `bolero`, `turmoil`, `Z3`, `Verus`) (`FF-VRF-004`).
* **WO:** Let Rust users needing bounded model checking run `Kani` independently out-of-process (`Interop`).
* **ST:** Exclude `diffblue/cbmc` strictly from Sharbh's Cargo graph, installers, and release archives (`ADR-0001`, `ADR-0006`).
* **WT:** Require `--unwinding-assertions` whenever bounded model checking claims soundness.

---

## Competitive Positioning and TCO

| Dimension | `CBMC` (`BSD-4-Clause`) | `Kani` (`Interop` Wrapper) | `Sharbh` (`srx-verify`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `BSD-4-Clause` (excluded) | User-installed `Interop` | `MIT` core (`$0`) | Pure permissive |
| **Idle Footprint** | `C++` + multi-GB formulas | `MIR` + `CBMC` | `<200 ms` Lane 0 + `bolero` | Low RSS |
| **Offline / Air-Gap** | Fully local | Fully local | Full `AirgapLocal` default | Local-first |
| **Rust Ergonomics** | Indirect via `Kani` | Native Rust harness | Native `Miri`/`bolero`/`proptest` | First-class Rust |
| **Sharbh Status** | **Disqualified** | Optional `Interop` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Systems Rust Eng** | Prove absence of UB/overflows. | `CBMC` requires `Kani` + `BSD-4` care. | Low; run `Miri` + `bolero` first. | Permissive `srx-verify` lanes. |
| **Compliance Officer** | Eliminate Clause 3 ad obligations. | `NOASSERTION` hides `BSD-4-Clause`. | Zero; excluded from archives. | `MIT`/`Apache-2.0`/`BSD-3` only. |
| **Formal Verification Dev** | Run bounded model checks on demand. | State explosion hangs CI. | Zero via optional `Kani` `Interop`. | Timeout-capped `Interop` lane. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged proof log hides failing check. | Re-run verifier in CI. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Tampering** | `--no-standard-checks` weakens UB proof. | Strict `6.x` defaults. | Locked policy forbidding weakened flags. |
| **Repudiation** | Disputed unsound `--unwind` pass. | `--unwinding-assertions` flag. | Record exact flags/bounds in receipt. |
| **Information Disclosure** | External proof service exposes source. | Local execution only. | `AirgapLocal` default in `srx-verify`. |
| **Denial of Service** | Formula explosion exhausts host RAM/CPU. | Timeout / OS limits. | Broker CPU/RAM/wall-clock caps. |
| **Elevation of Privilege** | Hostile target stub runs during build. | Standard build perms. | Run `Interop` provers inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`BSD-4-Clause` bundled in `MIT` release** | Critical | Low | Legal Clause 3 obligation | License/SBOM audit | Never bundle `cbmc`; keep `Interop` only. |
| **Silent missed bug under low `--unwind`** | High | High | False proof confidence | Missing assertion | Require `--unwinding-assertions`. |
| **SAT/SMT state-space OOM timeout** | Medium | High | Blocked CI check | Solver timeout | Tier checks: `Miri` -> `bolero` -> `Interop`. |
| **Missing function body breaks `6.x` run** | Low | Medium | Verification error | Build diagnostic | Add explicit checked stubs. |
| **License header ambiguity (`NOASSERTION`)** | Medium | Medium | Delayed compliance review | SPDX audit | Document `BSD-4-Clause` explicitly. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Safety-critical `C/C++` verification engineers, compiler researchers, and Rust `Kani` users proving bounds, pointer safety, and overflow properties. |
| **Positioning & Messaging** | `CBMC` positions as the mature `CPROVER` bit-precise bounded model checker with `6.x` strict UB/nullable-`malloc` defaults and pluggable `Z3` or `CVC5` solving. |
| **Distribution & Acquisition Channels** | Open-source `diffblue/cbmc` GitHub (`cbmc-6.11.0`, `1,214` stars), `cprover.org`, distro packages, and downstream pull from `AWS Kani` `Rust` `MIR` workflows. |
| **Pricing, Packaging & Monetization** | Open-source `BSD-4-Clause` binary and source (`$0` tool cost). Separate Diffblue commercial Java/enterprise product pricing remains `Undisclosed` outside `cbmc`. |
| **Sales Motion & Adoption Loop** | Engineers compile targets with `goto-cc` (or `Kani` out-of-process), tune `--unwind` and `--unwinding-assertions`, and inspect counterexample traces. |
| **Ecosystem, Partnerships & Moats** | Decades of `CPROVER` `GOTO` binary tooling, `MiniSat`/`Z3`/`CVC5` solver backends, and `AWS Kani` adoption form a deep formal-methods moat. |
| **Retention, Expansion & Risks** | `BSD-4-Clause` Clause 3 advertising mandates, SPDX `NOASSERTION` ambiguity, and multi-GB formula blowups block permissive `MIT` ADE bundling. |

### Sharbh Counter-GTM Playbook

* **Clean-room license and compliance wedge:** Eliminate `BSD-4-Clause` Clause 3 advertising obligations and `NOASSERTION` SBOM ambiguity by excluding `diffblue/cbmc` from Sharbh archives, installers, and Cargo graphs (`ADR-0001`, `ADR-0006`).
* **Migration path to pure-Rust `MIT` crates:** Default `srx-verify` to permissive native lanes (`Miri`, `cargo-fuzz`, `proptest`, `bolero`, `turmoil`, `Z3` `MIT`, `Verus` `MIT` under `FF-VRF-004`, `ADR-0002`, `ADR-0004`). Keep user-installed `Kani` strictly as optional out-of-process `Interop`.
* **Auditability and governance counter-messaging:** Require `--unwinding-assertions` on any optional `Interop` run, record exact flags and signed `DSSE` receipts in `srx-audit.db` (`ADR-0003`, `ADR-0008`), and cap solver RAM inside `srx-sandbox` (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Mature bit-precise symbolic execution and GOTO IR that catch subtle pointer, overflow, and UB bugs missed by unit tests.
* Pluggable SMT-LIB v2.6 backend architecture supporting Z3 and CVC5.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes CBMC from its `MIT` core, Cargo graph, bundled binaries, installers, and CI release archives because of the `BSD-4-Clause` advertising clause (`ADR-0001`, `ADR-0006`).
* **Optional external boundary via Kani:** Developers who want Rust bounded model checking install Kani independently out-of-process (`Interop`, see [Kani dossier](../kani/README.md)) (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).
* **Permissive default verification stack:** Sharbh defaults to `Miri`, `cargo-fuzz`, `proptest`, `bolero`, `turmoil`, and optional `Z3` (`MIT`) or `Verus` (`MIT`) (`ADR-0002`, `ADR-0004`, `FF-VRF-004`).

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

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Kani Dossier](../kani/README.md)
* [Design Directory Index](../README.md)

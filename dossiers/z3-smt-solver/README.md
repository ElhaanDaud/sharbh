# Z3 SMT Solver (`Z3Prover/z3`)

* **Category:** Section 6. Sandboxing, MicroVMs, Policy & Security
* **Source / Distribution:** [Z3Prover/z3](https://github.com/Z3Prover/z3) | [microsoft.github.io/z3guide](https://microsoft.github.io/z3guide/)
* **Access & License:** Open-source, **MIT** *(GitHub classifier reports `NOASSERTION` due to notice/subcomponents)*
* **Language / Stack:** **C++** DPLL(T)/CDCL SMT solver (`SMT-LIB2` / `SMT-LIB3` alpha) + C/C++/Python/.NET/Java/OCaml/Rust bindings
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Z3Prover/z3` | SPDX `NOASSERTION` | release `z3-5.5.0` | stars `13,162` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **Algebraic bit-vector abstraction (`int-blast`):** Converts wide bit-vector formulas into integer arithmetic to avoid exponential bit-blasting memory blowups.
* **Composable tactic portfolios:** Chains `and-then`, `or-else`, `repeat`, timeouts, and parallel local-search (`SLS`) workers over `.smt2` goals.
* **Proof certificates (`Lean` / `F*`):** Emits independently checkable `UNSAT` proof objects for fragments including `QF_UF` and `QF_LRA` (`v4.15`–`v5.5`).
* **Resource-bounded CLI invocation:** Enforces hard CPU (`-T:<sec>`) and heap (`-memory:<mb>`) ceilings out of process so C++ solver runs never stall `srxd`.

```mermaid
flowchart LR
    Pol["Cedar Policies / Formal Specs"] --> Enc["SMT-LIB2 Symbolic Encoder"]
    Enc --> Tac["Z3 Tactics Pipeline (Simplify / Blast)"]
    Tac --> Sat["CDCL SAT Core + Theory Solvers (BV / LIA / Str)"]
    Sat --> Res["SAT (Counterexample) / UNSAT (Proof / Lean)"]
```

---

## Release Notes and Feature Evolution

* **`z3-5.5.0` (verified `2026-12-19`, `13,153` stars):** Advances alpha polymorphic types (`declare-type-var`) and lowers multi-threaded difference-logic mutex contention.
* **Lean and F\* proof export (`v4.15`–`v5.5`):** Emits checkable proof certificates for fragments including `QF_UF` and `QF_LRA`.
* **Tactic and abstraction upgrades:** Composes `and-then`, `or-else`, `repeat`, parallel `SLS`, and `int-blast` to avoid bit-blasting blowups.
* **Cross-platform builds:** Distributes pre-built binaries and wheels across `x86_64`, `ARM64`, and `riscv64` targets.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `-T:<sec>` | CLI | Hard CPU timeout per SMT-LIB2 invocation | Mandatory cap inside `srx-policy` pre-flight check |
| `-memory:<mb>` | CLI | Hard heap ceiling to prevent runaway solver OOM | Enforced by out-of-process `srx-policy` worker |
| `and-then` / `or-else` / `repeat` / `SLS` | Tactics | Chains simplification, rewriting, and local-search portfolios | Reproducible tactic profile per invariant suite |
| `int-blast` | Tactic | Abstracts wide bit-vectors into integer arithmetic | Keeps wide policy-mask proofs tractable |
| `declare-type-var` | SMT-LIB3 | Enables polymorphic type declarations in alpha formulas | Optional future formal-spec input |
| Proof export (Lean / F\*) | Output | Generates independently checkable `UNSAT` certificates | Optional CI attestation for critical invariants |
| `cedar-policy-symcc` + `cvc5` | Integration | Encodes `Cedar` rules and cross-checks verdicts across solvers | Dual-solver check guards against soundness bugs |

---

## Developer Workflow Analysis

1. **Policy authoring check:** When engineers edit `.srx/policy.cedar`, `srx doctor` or CI encodes the rules via `cedar-policy-symcc` off the hot path.
2. **Bounded solver execution:** `srx-policy` spawns `z3` out of process with explicit `-T:<sec>` and `-memory:<mb>` bounds and zero C++ inside `srxd`.
3. **Counterexample debugging:** If Z3 returns `SAT`, it prints the exact input request that violates an invariant such as secret-read plus network-write.
4. **Dual-solver confirmation:** Safety-critical invariants cross-check Z3 `UNSAT` results against optional `cvc5` (`BSD-3-Clause`, `Interop`) or Lean proof certificates.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Industry-standard `MIT` SMT solver (`13,153` stars, `z3-5.5.0`) powering `Cedar`, `Verus`, `Kani`, and `SMT-COMP`. | Heavy C++ codebase (`z3-sys`) slows Cargo builds and adds toolchain friction inside pure-Rust projects. |
| Rich decidable theories (`LIA`, `LRA`, `NIA`, `NRA`, Bit-Vectors, Arrays, Strings, `UF`, Quantifiers). | Unsuitable for live hot-path tool checks; small formula tweaks can shift runtime into timeouts. |
| Emits concrete `SAT` counterexamples showing exact policy inputs that break safety invariants. | Rare soundness bugs (wrong `sat`/`unsat`) or assertion crashes appear under complex quantifiers. |
| Exports checkable `Lean` and `F*` proof certificates across `x86_64`, `ARM64`, and `riscv64` wheels. | Requires explicit `-T:<sec>` and `-memory:<mb>` limits to bound adversarial or runaway formulas. |

| Opportunities | Threats |
| :--- | :--- |
| Run `z3` out-of-process during `srx doctor` and CI to prove `Cedar` policy invariants off the hot path. | Single-solver soundness bugs could miss a dangerous `SecretRead` + `NetworkWrite` policy path. |
| Cross-check critical `UNSAT` proofs with optional `cvc5` (`BSD-3-Clause`, `Interop`) or Lean certificates. | Linking `z3-sys` directly inside `srxd` bloats binaries and breaks offline Cargo-only builds. |
| Use `int-blast` and composable tactics (`and-then`, `or-else`, `SLS`) to keep wide bit-mask proofs fast. | Untrusted `.smt2` inputs act as CPU/memory DoS vectors if executed without hard process caps. |
| Embed official WASM builds (`z3guide`) selectively inside browser-based policy inspection tools. | Non-deterministic solver timing across version bumps causes flaky CI policy gates unless pinned. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Invoke `z3` (`MIT`) out-of-process inside `srx-policy` at authoring/`srx doctor`/CI time with `cedar-policy-symcc` (`ADR-0003`, `ADR-0006`).
* **WO (Weaknesses + Opportunities):** Keep zero C++ linked inside `srxd --no-default-features` and keep hot-path decisions strictly inside microsecond `cedar-policy`.
* **ST (Strengths + Threats):** Dual-check critical `UNSAT` verdicts against optional `cvc5` (`Interop`) or Lean proof certificates to neutralize soundness bugs.
* **WT (Weaknesses + Threats):** Never execute unbounded solver calls; always pass `-T:<sec>` and `-memory:<mb>` inside isolated child processes.

## Competitive Positioning and TCO

| Dimension | Z3 (`z3-5.5.0`) | Direct Rivals (`cvc5` / manual review) | Sharbh (`srx-policy` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` open-source (classifier `NOASSERTION`); \$0 license, prebuilt wheels. | `cvc5`: `BSD-3-Clause`. Manual review: high human audit cost. | `MIT` core invoking `z3` optionally out-of-process off the hot path. |
| **Idle Footprint** | Zero daemon overhead when invoked on demand; `srx-policy` latency `Unmeasured` until `v0.1.0`. | `cvc5`: comparable batch SMT solver footprint. | Zero bytes in `<50 MB` idle `srxd`; bounded child worker only. |
| **Offline / Air-Gap** | 100% offline local binary across `x86_64`, `ARM64`, and `riscv64`. | `cvc5`: 100% offline local binary. | 100% offline invariant proving inside `srx doctor` and CI. |
| **Extensibility** | `SMT-LIB2`/`3`, tactics, `SLS`, `int-blast`, Lean/`F*` proofs, multi-language bindings. | `cvc5`: `SMT-LIB2`, strong string/proof support. | Dual-solver `Z3` + optional `cvc5` cross-checking `Cedar` rules. |
| **Governance / License** | `MIT` (`Z3Prover/z3`, `13,153` stars). | `cvc5`: `BSD-3-Clause`. | `MIT` core repository keeping C++ solvers strictly out-of-process. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Security Policy Author** | Prove mathematically that `.srx/policy.cedar` blocks secret exfiltration before rollout. | Rare soundness bugs and timeout shifts across solver upgrades. | Low: standard `SMT-LIB2` inputs transfer cleanly between `Z3` and `cvc5`. | Built-in `srx doctor` check with `SAT` counterexamples + dual-solver option. |
| **Formal Methods Engineer** | Export checkable `Lean`/`F*` proofs for critical invariants and verify Rust crates (`Verus`/`Kani`). | C++ `z3-sys` linking multiplies build times across Cargo workspaces. | Low: prebuilt `z3` CLI binaries work cleanly out of process. | Zero `z3-sys` linkage in `srxd`; clean `Interop`/CLI invocation. |
| **CI Platform Owner** | Run deterministic policy gates without runaway CPU or OOM CI failures. | Complex quantified formulas can diverge unpredictably on solver bumps. | Low: pinned binary versions and `-T`/`-memory` flags stabilize runs. | Hard timeout, heap caps, and pinned tactic profiles inside `srx-policy`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Z3 | Current Mitigation (`z3-5.5.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged `z3` binary on `PATH` returns fake `UNSAT` approving unsafe policy. | Release hashes and pinned platform wheels. | Pin expected `z3` digest and reject tampered binaries fail-closed. |
| **Tampering** | Solver soundness bug emits false `UNSAT` hiding a `Cedar` policy leak. | Lean/`F*` proof certificate export and `SMT-COMP` testing. | Cross-check critical invariants with optional `cvc5` or checkable Lean proofs. |
| **Repudiation** | Policy change passes CI with no recorded solver version or proof artifact. | Textual `sat`/`unsat` stdout output. | Record solver SHA-256, policy digest, flags, and verdict in `srx-audit`. |
| **Information Disclosure** | Untrusted SMT formula reads environment or writes files if misconfigured. | Pure formula solver with minimal I/O surface. | Spawn `z3` inside `Tier2OsSandbox` with stripped env and stdin/stdout pipes. |
| **Denial of Service** | Deeply nested quantifiers or nonlinear polynomials exhaust CI CPU/RAM. | `-T:<sec>` timeout, `-memory:<mb>` heap cap, and tactics. | Enforce hard timeout, cgroup/Job Object heap caps, and fail-closed abort. |
| **Elevation of Privilege** | C++ memory-safety bug triggered by untrusted `.smt2` input inside host process. | Ongoing bug fixes; C++ parser remains memory-unsafe class. | Run `z3` strictly out of process inside OS sandbox — never linked in `srxd`. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Soundness bug returns false `UNSAT`** | Critical | Low | Unsafe `Cedar` policy ships allowing data leak. | Cross-check mismatch against `cvc5` or failed Lean proof. | Fail-closed policy reject; pin fixed `z3` version and tighten test suite. |
| **Quantified formula hangs CI past timeout** | Medium | High | Blocked PR gate or delayed `srx doctor` run. | `-T:<sec>` exit code or watchdog kill signal. | Refactor formula with `int-blast`/bounded sorts; fail closed or retry tactic. |
| **Runaway solver memory causes OOM kill** | Medium | Medium | Aborted verification job on developer laptop/CI. | `-memory:<mb>` cap trigger or OS OOM event. | Reduce bit-widths, enforce child-process cgroup cap, and keep `srxd` unaffected. |
| **Linking `z3-sys` breaks Cargo offline build** | Medium | High | Contributors fail to compile `srx` without C++ SDK. | Build error on missing `libz3`/C++ headers. | Ban `z3-sys` inside core `srxd`; invoke optional prebuilt `z3` CLI out of process. |
| **Version bump flips runtime into flakiness** | Low | Medium | Intermittent CI timeouts after dependency update. | Solver benchmark duration spike in CI logs. | Pin `z3` release version and store deterministic tactic profiles in repo. |
| **C++ crash on adversarial `.smt2` input** | High | Low | Child solver aborts with assertion or segfault. | Non-zero exit signal from isolated worker. | Quarantine input, stay fail-closed on policy load, and never link in `srxd`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Formal methods engineers, security policy authors (`Cedar`), Rust verification teams (`Verus`, `Kani`), and CI owners who prove safety invariants offline. |
| **Positioning & Messaging** | Serves as the de facto `MIT` `DPLL(T)`/`CDCL` SMT solver (`z3-5.5.0`) across `SMT-LIB2`/`3`, tactics, `int-blast`, and checkable `Lean`/`F*` proof certificates. |
| **Distribution & Acquisition Channels** | `Z3Prover/z3` GitHub repository (`13,162` stars, pushed `2026-12-21`), prebuilt `x86_64`/`ARM64`/`riscv64` wheels, `z3guide` WASM playground, `SMT-COMP` benchmarks, and language bindings. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source solver (`NOASSERTION` GitHub classifier from notice/subcomponents) with zero paid commercial tier documented. |
| **Sales Motion & Adoption Loop** | Toolchain maintainers invoke `z3` via `cedar-policy-symcc`, `Verus`, `Kani`, or `.smt2` scripts, debug `SAT` counterexamples, and enforce `-T:<sec>` and `-memory:<mb>` ceilings in CI. |
| **Ecosystem, Partnerships & Moats** | Deep ecosystem entrenchment across `Cedar`, `Verus`, `Kani`, `Lean`, `F*`, and polyglot bindings (`C`, `C++`, `Python`, `.NET`, `Java`, `OCaml`, `Rust`). |
| **Retention, Expansion & Risks** | Universal `SMT-LIB2` standard locks in tool integrations, while heavy `z3-sys` C++ build friction, rare quantifier soundness bugs, and version timeout shifts demand out-of-process isolation. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Credit `Z3Prover/z3` (`MIT`, `z3-5.5.0`) as a `Foundation` verifier inside `srx-policy` (`FF-023`) via `cedar-policy-symcc` off the hot path (`ADR-0003`). Invoke the `z3` binary out of process instead of `z3-sys` inside `srxd --no-default-features`.
* **Dual-solver hedge and supply-chain governance:** Pin `z3` SHA-256 digests, enforce `-T:<sec>`, `-memory:<mb>`, and `Tier2OsSandbox` caps, and record verdicts in `srx-audit`. Cross-check critical `UNSAT` invariants with optional `cvc5` (`BSD-3-Clause`, `Interop`) or `Lean` proofs (`ADR-0006`).
* **Clean boundary messaging:** Wrap `z3` as an out-of-process CLI foundation rather than fork an SMT solver prematurely. This keeps offline pure-Rust Cargo builds fast and runtime `cedar-policy` checks in microseconds.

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

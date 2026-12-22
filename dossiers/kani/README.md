# Kani

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [model-checking/kani](https://github.com/model-checking/kani)
* **Access & License:** Kani (`model-checking/kani`) **MIT** or **Apache-2.0**; mandatory **`CBMC`** backend carries **`BSD-4-Clause`** (includes Clause 3 advertising clause, blocking redistribution inside Sharbh artifacts)
* **Language / Stack:** Rust MIR compiler driver plus C/C++ `CBMC` bounded model checker (`cargo kani`), Linux (primary) and macOS (`x86_64` and `aarch64`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kani** (`model-checking/kani`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `model-checking/kani` | SPDX `Apache-2.0` | release `kani-0.68.0` | stars `3,950` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Invoked via `cargo kani`, `cargo kani --harness <name>`, and `cargo kani setup`. |
| **TUI** | None | Prints verification property tables and concrete counterexample traces to stdout; no TUI. |
| **Desktop GUI** | None | No desktop GUI. |
| **IDE** | Partial | Runs indirectly through editor terminal tasks or CI annotations. |
| **Web** | Partial | Outputs optional HTML coverage/verification summaries when configured in CI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Unwind control:** `--default-unwind <N>` sets global loop-unrolling bounds; `--no-unwinding-checks` risks silently hiding bugs beyond bound `N`.
* **Contract feature flag:** `--enable-unstable -Z function-contracts` enables modular `#[kani::requires]` and `#[kani::ensures]` checks.
* **Stub activation:** `--enable-unstable -Z stubbing` activates `#[kani::stub]` replacements inside proof harnesses.
* **`bolero-kani` exclusion:** Sharbh excludes `bolero-kani` from core workspace features to avoid pulling `CBMC` transitively into release checks.

---

## Core Concepts & Technical Mechanisms

Kani (`kani-0.68.0`) is AWS's bit-precise bounded model checker for `Rust`. It lowers `Rust` **`MIR`** into `CBMC` goto-programs and exhaustively explores reachable symbolic states via `SAT`/`SMT` solvers.

* **Symbolic proof harnesses (`#[kani::proof]`):** Marks functions as verification entry points where `kani::any()` yields unconstrained symbolic values instead of single concrete inputs.
* **Built-in safety properties:** Checks panics, `unwrap` failures, unreachable branches, arithmetic overflows, division by zero, bit shifts, and `unsafe` pointer/bounds errors.
* **Loop unwinding bounds (`#[kani::unwind(N)]`):** Unrolls loops and recursion up to `N` iterations; unwinding assertions fail explicitly when `N` is too small.
* **Function stubbing (`#[kani::stub(orig, repl)]`):** Substitutes complex `FFI` calls, `OS` syscalls, or slow dependencies with simpler mock models during checking.
* **Modular contracts (`#[kani::requires]` / `#[kani::ensures]`):** Verifies preconditions and postconditions compositionally under `-Z function-contracts` beyond naive unrolling.
* **Lower proof burden than deductive provers:** Automates bit-vector reasoning for codecs, parsers, and arithmetic with fewer manual lemmas than `Verus` or `Lean 4`.
* **Pinned nightly `rustc` driver:** Couples `MIR` lowering to a Kani-matched nightly `rustc` rather than stable `1.100.x`.
* **Critical `BSD-4-Clause` `CBMC` boundary:** Frontend carries `MIT`/`Apache-2.0`, yet mandatory `CBMC` contains Clause 3 advertising terms barred from Sharbh archives.
* **`bolero-kani` workspace exclusion:** Sharbh excludes `bolero-kani` so `CBMC` never pulls transitively into release builds.
* **Honest bounded reporting:** Records explicit unwind bounds and assertion status inside `VerificationEnvelope` without mislabeling bounded checks as unbounded proofs.

```mermaid
flowchart LR
  User["User-Installed cargo kani (Optional Host Tool)"] --> Verify["srx-verify Tier 1/2 Runner (Out-of-Process)"]
  Verify --> MIR["Rust MIR Driver (MIT / Apache-2.0)"]
  MIR --> CBMC["External CBMC (BSD-4-Clause, Never Bundled)"]
  CBMC --> Unwind["Unwind Assertion Check + SAT/SMT Solver"]
  Unwind --> Env["VerificationEnvelope (Bounded Status Explicit)"]
```

---

## Release Notes and Feature Evolution

* **`kani-0.68.0` (`3,938` stars, pushed `2026-12-20`):** Active `Apache-2.0` frontend release with `#[kani::proof]`, `-Z function-contracts`, `-Z stubbing`, and concrete counterexample traces.
* **Nightly toolchain coupling:** Requires pinned nightly `rustc` managed by `cargo kani setup`, separate from stable `1.100.x`.
* **Sharbh intake status (verified `2026-12-20`):** Strict user-installed out-of-process **`Interop`** only; never bundles or auto-downloads `BSD-4-Clause` `CBMC`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Flag / Attr | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `#[kani::proof]` / `kani::any()` | Harness | Symbolic verification entrypoint | Optional `srx-verify` Tier 1/2 lane |
| `--default-unwind <N>` | Bounds | Global loop-unroll cap | Record exact `N` in `VerificationEnvelope` |
| `--no-unwinding-checks` | Unsafe flag | Silently hides bugs past `N` | Forbidden in Sharbh `Interop` runs |
| `-Z function-contracts` | Unstable | Enables `requires`/`ensures` | Modular proof scaling |
| `-Z stubbing` | Unstable | Enables `#[kani::stub]` mocks | Isolate `FFI`/syscalls cleanly |

---

## Developer Workflow Analysis

1. **User installs locally:** Developer installs `cargo kani` independently (`cargo kani setup`) outside Sharbh release archives.
2. **Author harnesses:** Engineer writes `#[kani::proof]` harnesses on small codecs, parsers, or arithmetic leaf crates with explicit `#[kani::unwind(N)]`.
3. **Invoke out-of-process:** `srx-verify` runs `cargo kani` with unwinding assertions ON and records exact bounded status in `VerificationEnvelope`.
4. **Permissive default lanes:** Standard CI runs `proptest`, `cargo-fuzz`, `bolero`, `turmoil`, `Miri`, `Z3`, and optional `Verus` with zero `BSD-4-Clause` tooling.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,938` GitHub stars, release `kani-0.68.0`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`model-checking/kani`).
* **Verification profile:** Exhaustive bit-level checking scales cleanly on small leaf crates and codecs; deep loops trigger exponential `SAT`/`SMT` blowup without contracts.
* **Benchmark note:** Sharbh contains no measured harness timing comparison between `cargo kani` and `Verus` or `Miri` across workspace leaf crates (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`BSD-4-Clause` `CBMC` license trap (pain point):** Clause 3 requires acknowledgment in advertising materials, violating Sharbh's permissive release artifact policy and blocking bundling/auto-download.
* **Bounded-unwinding blind spot (pain point):** Small `--default-unwind` limits miss deep bugs unless unwinding assertions remain enabled and pass.
* **`SAT`/`SMT` state explosion:** Unbounded loops, hash maps, and crypto primitives quickly stall solver runs into timeouts.
* **`FFI` and `asm` stubbing friction:** Arbitrary `C` `FFI`, inline assembly (`core::arch`), and heavy trait-object dispatch require manual `#[kani::stub]` shims.
* **Pinned nightly toolchain:** Couples compilation to a Kani-matched nightly `rustc`, unsuitable for Sharbh's stable `1.100.x` production builds.
* **CVEs and advisories:** No specific NVD CVE entries verified for `kani-0.68.0` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Low spec burden for bit-precise `Rust` checking (`3,938` stars, `kani-0.68.0`); catches edge cases missed by random fuzzing; `MIR`-native contracts & stubs. |
| **Weaknesses** | Mandatory `BSD-4-Clause` `CBMC` blocks bundling; pinned nightly `rustc`; `SAT`/`SMT` explosion on deep loops; `FFI`/asm stub friction. |
| **Opportunities** | Running user-installed `cargo kani` out-of-process with honest bounded `VerificationEnvelope` reporting alongside permissive default lanes. |
| **Threats** | Accidental `BSD-4-Clause` redistribution via `bolero-kani` and false proof confidence if `--no-unwinding-checks` disables bounds assertions. |

### Strategic Takeaways

* **SO:** Run user-installed `cargo kani` strictly out-of-process in `srx-verify` Tier 1/2 with explicit unwind bounds (`FF-VRF-004`).
* **WO:** Keep default CI on permissive `proptest`, `cargo-fuzz`, `bolero`, `turmoil`, `Miri`, `Z3`, and optional `Verus`.
* **ST:** Exclude `bolero-kani` and never bundle or auto-download `BSD-4-Clause` `CBMC` (`ADR-0001`, `ADR-0006`).
* **WT:** Never label truncated bounded checks as universal proofs inside `VerificationEnvelope`.

---

## Competitive Positioning and TCO

| Dimension | `Kani` (`Interop` + `CBMC`) | `Miri` / `bolero` | `Sharbh` (`srx-verify`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` + `BSD-4` `CBMC` | Permissive OSS | `MIT` core (`$0`) | Zero `BSD-4` bundle |
| **Idle Footprint** | Nightly + `CBMC` binary | Standard Rust toolchain | `<200 ms` Lane 0 default | Low CI cost |
| **Offline / Air-Gap** | Fully local (user-installed) | Fully local | Full `AirgapLocal` default | Local-first |
| **Toolchain** | Pinned nightly `rustc` | Nightly (`Miri`) / stable | Stable `1.100.x` core | Decoupled builds |
| **Sharbh Status** | User-installed `Interop` | Default permissive lanes | Built-in runner | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Leaf-Crate Rust Eng** | Exhaustively verify codecs/parsers. | Manual lemmas in deductive tools. | Zero; run own `cargo kani`. | Out-of-process `Interop` envelope. |
| **Compliance Lead** | Prevent `BSD-4-Clause` distribution. | `CBMC` carries Clause 3 ad rule. | Zero; excluded from archives. | No `bolero-kani` / no auto-download. |
| **Core Maintainer** | Keep stable `1.100.x` builds clean. | Kani pins nightly `rustc`. | Zero; decoupled verify lane. | Stable core + opt-in Tier 1/2. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged verification summary claims proof. | Re-run prover in CI. | Signed `DSSE` `VerificationEnvelope`. |
| **Tampering** | `--no-unwinding-checks` hides deep bug. | Forbid flag in runner. | Record exact CLI args in receipt. |
| **Repudiation** | Bounded run mislabeled as full proof. | Explicit bounded field. | Immutable `VerificationEnvelope` schema. |
| **Information Disclosure** | Cloud proof service exposes source. | Local execution only. | `AirgapLocal` default in `srx-verify`. |
| **Denial of Service** | `SAT`/`SMT` blowup hangs CI indefinitely. | Explicit timeouts. | Hard Broker CPU/wall-clock caps. |
| **Elevation of Privilege** | Build script / stub runs arbitrary code. | User-owned toolchain. | Run `cargo kani` inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`BSD-4-Clause` `CBMC` bundled via `bolero-kani`** | Critical | Low | Legal Clause 3 obligation | `cargo-deny` / SBOM | Exclude `bolero-kani` from workspace. |
| **Truncated unwind misses real bug** | High | High | False proof confidence | Missing assertion | Require unwinding assertions ON. |
| **Solver state explosion stalls CI** | Medium | High | Blocked merge queue | Timeout kill | Cap unwind; use contracts or `bolero`. |
| **Nightly `rustc` mismatch breaks build** | Medium | High | Harness compile error | Toolchain check | Decouple stable `1.100.x` builds. |
| **Incomplete `FFI`/asm stub hides UB** | High | Medium | Unsound harness result | Code review | Pair with `Miri` + integration tests. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust systems, cryptography, codec, and infrastructure engineers who verify safety invariants and arithmetic bounds without manual deductive proof scripts. |
| **Positioning & Messaging** | AWS-backed bit-precise bounded model checker (`kani-0.68.0`) that lowers Rust `MIR` to `CBMC` for automated `#[kani::proof]` checks, stubs, and contracts. |
| **Distribution & Acquisition Channels** | GitHub open-source (`model-checking/kani`, `3,950` stars), `cargo kani setup` installer, AWS engineering publications, and Rust formal-methods community workflows. |
| **Pricing, Packaging & Monetization** | Free open-source verifier (`MIT`/`Apache-2.0` Rust frontend plus mandatory `BSD-4-Clause` `CBMC` backend). Commercial tiers or support contracts remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Leaf-crate proof adoption: install `cargo kani` with pinned nightly `rustc`, add `#[kani::proof]` harnesses on parsers or arithmetic, and run CI checks. |
| **Ecosystem, Partnerships & Moats** | Low specification effort relative to `Verus` or `Lean 4`, `#[kani::stub]` `FFI` mocks, and `-Z function-contracts` make `MIR`-level bounded checking practical. |
| **Retention, Expansion & Risks** | Proof harnesses build test investment. Risks include `BSD-4-Clause` `CBMC` Clause 3 redistribution bans, pinned nightly `rustc`, `SAT`/`SMT` timeouts, and unwind truncation. |

### Sharbh Counter-GTM Playbook

* Position `cargo kani` strictly as an optional, user-installed out-of-process `Interop` verifier inside `srx-verify` Tier 1/2 (`FF-VRF-004`). Keep Sharbh releases 100% free of `BSD-4-Clause` `CBMC` and `bolero-kani` (`ADR-0001`, `ADR-0006`).
* Give teams a stable-toolchain default lane with permissive `MIT`/`Apache-2.0` tools (`proptest`, `cargo-fuzz`, `bolero`, `turmoil`, `Miri`, `Z3`, optional `Verus`). Record exact `#[kani::unwind(N)]` bounds honestly inside `VerificationEnvelope` (`ADR-0002`, `ADR-0004`, `ADR-0007`).
* Maintain strict boundary messaging: Sharbh blocks `--no-unwinding-checks` and isolates external `cargo kani` inside `srx-sandbox`. Stable `1.100.x` builds never couple to a pinned nightly driver (`ADR-0003`, `ADR-0005`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Low specification burden for exhaustive bit-level checking of small Rust parsers, codecs, and integer arithmetic routines.
* Reuses Rust MIR directly, catching edge cases across full bit-vector ranges that random fuzzing can miss.

### How Sharbh Outperforms or Uses It

* **Strict user-installed `Interop` only:** `srx-verify` invokes `cargo kani` only when independently installed by the developer — Sharbh never links, bundles, auto-downloads, or redistributes `BSD-4-Clause` `CBMC` (`ADR-0001`, `ADR-0006`).
* **Honest bounded reporting:** Passes explicit unwind limits and timeouts, records whether unwinding assertions passed inside `VerificationEnvelope`, and never labels bounded checks as unbounded proofs (`ADR-0004`, `ADR-0007`, `FF-VRF-004`).
* **Permissive default lanes:** Ships `MIT`/`Apache-2.0` verification lanes (`proptest`, `cargo-fuzz`, `bolero`, `turmoil`, `Miri`, `Z3`, optional `Verus`) requiring zero `BSD-4-Clause` tooling (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `BSD-4-Clause` `CBMC` redistributed directly or transitively via `bolero-kani`.
* No misreporting of truncated bounded runs as universal proofs when unwinding assertions are disabled.
* No coupling of stable `cargo build` (`1.100.x`, rolling MSRV `1.92.0+`) to a pinned nightly compiler driver.

---

## Primary Sources

* [model-checking/kani GitHub repository](https://github.com/model-checking/kani)
* [Kani Rust Verifier documentation](https://model-checking.github.io/kani/)
* [Kani releases (`kani-0.68.0`)](https://github.com/model-checking/kani/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Z3 SMT Solver

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Source / Distribution:** [Z3Prover/z3](https://github.com/Z3Prover/z3)
* **Access & License:** **MIT** (`Z3Prover/z3`, plus Rust bindings `z3` `0.25.x` / `z3-sys` `0.14.x` from `prove-rs/z3.rs`)
* **Language / Stack:** C++ core library (`libz3`) + Rust FFI crates (`z3`, `z3-sys`, `z3-src`) supporting macOS and Linux
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Z3 SMT Solver (`z3` / `z3-sys`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Z3Prover/z3` | SPDX `NOASSERTION` | release `z3-5.5.0` | stars `13,153` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Z3 is a high-performance **Satisfiability Modulo Theories (SMT)** solver supporting bit-vectors, arrays, linear and non-linear integer/real arithmetic, strings/sequences, algebraic datatypes, and first-order quantifiers. In Sharbh, Z3 serves as the automated reasoning engine behind:

* **`Cedar` policy analysis:** Statically checking authorization rules for unreachable grants, overly broad permissions, or policy conflicts across Autonomy x Sandbox x Egress axes before applying agent policies.
* **Invariant & constraint checking:** Solving scheduling, resource-lease, and schema compatibility constraints locally without external cloud calls.
* **Verification backend ecosystem:** Underlying solver powering external `Interop` verifiers (`Verus`, `Dafny`, and optional `CBMC` configurations).

### Critical `prove-rs/z3` Cargo Feature Flags (Build Trap)

Feature flags determine how `z3-sys` locates or builds `libz3`:

* **Default (no feature flags):** Links against a **system-installed `libz3`** (e.g., Homebrew `z3` on macOS or distro `libz3-dev` on Linux). Fastest CI/dev builds and clean binary separation.
* **`vendored` (replaces deprecated `bundled`):** The historical `bundled` feature was **deprecated as a compatibility alias** for **`vendored`**. Enabling `vendored` compiles the bundled Z3 C++ source tree in `z3-src` locally via **CMake** and statically links it—**fully offline-capable**, but adds multi-minute cold C++ compilation time and substantial binary size.
* **`gh-release`:** Downloads a pre-compiled `libz3` static binary directly from **GitHub Releases** during `build.rs` (commonly paired with `Z3_SYS_Z3_VERSION`). **Breaks air-gapped/offline builds** and pulls un-audited external binaries outside Cargo checksums unless explicitly cached.

---

## Architectural Trade-offs & Limitations

* **Undecidability & solver timeouts:** Quantified formulas and non-linear arithmetic are undecidable in general. Unbounded quantifier-instantiation loops can stall checks until explicit solver timeouts (`timeout` param) fire, returning `unknown` rather than `sat`/`unsat`.
* **C++ compile & binary cost:** Enabling `vendored` requires CMake and a C++ toolchain, lengthening cold workspace builds and inflating the binary if linked directly into the main daemon.
* **Version parity watch-item:** PyPI `z3-solver` reached `4.14.0` (Feb 2025), `4.15.x` (May 2025–Feb 2026), `4.16.0` (Feb 2026), `5.0.0` (July 2026), and `5.1–5.5` later in 2026; exact `Z3Prover/z3` GitHub release tag parity was not directly confirmed and should be checked before pinning `z3-sys` / `Z3_SYS_Z3_VERSION`.
* **Licensing & supply-chain posture:** Both `Z3Prover/z3` and `prove-rs/z3` / `z3-sys` are **MIT**.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **MIT**-licensed, battle-tested SMT engine spanning bit-vectors, strings, arrays, arithmetic, and quantifiers.
* Official-quality Rust bindings (`prove-rs/z3`) expose structured AST/solver APIs rather than spawning fragile SMT-LIB2 string-piping scripts for every query.
* Directly powers static **`Cedar` policy verification** and automated reasoning without cloud services.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Optional feature-gated crate isolated inside Sharbh's policy-analysis and `srx-verify` crates—never mandatory in `srxd`'s minimal runtime path so default idle RSS stays `<50 MB`.
* **Strict offline build policy:** Defaults to system `libz3` (via package manager / pre-installed SDK); allows opt-in **`vendored`** (never deprecated `bundled`) for self-contained offline builds; **forbids `gh-release`** in offline/reproducible CI build profiles.
* **Bounded timeout discipline:** Every solver invocation sets deterministic resource limits (`rlimit` / timeout) and treats `unknown` as **fail-closed** for security-critical `Cedar` policy checks rather than silently allowing unverified grants.
* **Single pin across workspace:** Checked via CI `cargo tree` and Section 17.2 non-Cargo SBOM gates so conflicting `libz3` versions never collide in one binary.

### Structural Weaknesses Sharbh Refuses to Inherit
* Using deprecated `bundled` feature aliases or enabling `gh-release` downloads inside air-gapped or reproducible release builds.
* Linking multi-megabyte C++ `libz3` unconditionally into the always-running `srxd` process.
* Treating Z3 `unknown`/timeout results as implicit pass states on security policies.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

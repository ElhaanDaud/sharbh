# Z3 SMT Solver

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** **MIT**
* **Language / Stack:** C++ `libz3` + Rust FFI (`z3 0.25.x`, `z3-sys 0.14.x`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Z3 SMT Solver (`z3` / `z3-sys`)**

---

## Core Concepts & Technical Mechanisms

SMT solver verifying `Cedar` authorization policies, invariants, and constraints. **Build trap:** feature renamed from `bundled` to **`vendored`** (`z3-src` CMake); `gh-release` downloads prebuilt binaries from GitHub (breaks offline builds).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C++ `libz3` + Rust FFI (`z3 0.25.x`, `z3-sys 0.14.x`).
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Optional feature-gated crate preferring system `libz3` (never enable `gh-release` in offline profiles).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: SMT solver verifying `Cedar` authorization policies, invariants, and constraints. **Build trap:** feature renamed from `bundled` to **`vendored`** (`z3-src` CMake); `gh-release` downloads prebuilt binaries from GitHub (breaks offline builds).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Optional feature-gated crate preferring system `libz3` (never enable `gh-release` in offline profiles).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (C++ `libz3` + Rust FFI (`z3 0.25.x`, `z3-sys 0.14.x`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

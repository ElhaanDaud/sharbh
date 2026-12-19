# proptest / cargo-fuzz

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** (`proptest 1.12.0`; LLVM `libFuzzer`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`proptest` / `cargo-fuzz`**

---

## Core Concepts & Technical Mechanisms

Property shrinking (`proptest`); ASan/TSan fuzzing (`cargo-fuzz`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`proptest 1.12.0`; LLVM `libFuzzer`).
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: Standard verification dev-dependencies for Sharbh state machines and OSC/wire parsers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Property shrinking (`proptest`); ASan/TSan fuzzing (`cargo-fuzz`).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Standard verification dev-dependencies for Sharbh state machines and OSC/wire parsers.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (`proptest 1.12.0`; LLVM `libFuzzer`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

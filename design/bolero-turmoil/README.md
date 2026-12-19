# bolero / turmoil

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** **MIT**
* **Language / Stack:** **Rust** (`bolero 0.13.x`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`bolero` / `turmoil`**

---

## Core Concepts & Technical Mechanisms

Unified fuzz/property/check harness (`bolero`); single-threaded Tokio network/FS fault-injection DST (`turmoil`, skips UDS by default).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`bolero 0.13.x`).
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Standard DST and fuzzing harness inside `ade-sf-worker` (keep optional `bolero-kani` external).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Unified fuzz/property/check harness (`bolero`); single-threaded Tokio network/FS fault-injection DST (`turmoil`, skips UDS by default).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Standard DST and fuzzing harness inside `ade-sf-worker` (keep optional `bolero-kani` external).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (`bolero 0.13.x`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

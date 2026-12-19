# SCIP

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Apache-2.0** (indep. gov. Mar 2026)
* **Language / Stack:** Protobuf symbol graph
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **SCIP**

---

## Core Concepts & Technical Mechanisms

Cross-file symbol graph (~8x smaller than LSIF); pair with LSP for unsaved edits.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Protobuf symbol graph.
* Licensing & supply-chain posture: **Apache-2.0** (indep. gov. Mar 2026).
* Verdict rationale: Default cross-file symbol graph format inside `ade-index-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Cross-file symbol graph (~8x smaller than LSIF); pair with LSP for unsaved edits.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default cross-file symbol graph format inside `ade-index-worker`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Protobuf symbol graph).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

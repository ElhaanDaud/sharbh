# SQLx

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** async + `sqlx-cli`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **SQLx** (`launchbadge/sqlx`)

---

## Core Concepts & Technical Mechanisms

Raw SQL migrations + compile-time query checking backed by offline `.sqlx/` JSON cache.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** async + `sqlx-cli`.
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: Supported workspace crate for Rust storage migrations and offline-checked SQL.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Raw SQL migrations + compile-time query checking backed by offline `.sqlx/` JSON cache.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Supported workspace crate for Rust storage migrations and offline-checked SQL.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** async + `sqlx-cli`).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

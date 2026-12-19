# Tear

* **Category:** Section 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust**
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Tear (`tear-pbt`)** (`anomalyco/tear`)

---

## Core Concepts & Technical Mechanisms

Deterministic simulation and model-based property testing (used to verify `opencode-ai` SSE/provider streams).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust**.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Companion DST/model-based verification crate alongside `turmoil`/`proptest`/`bolero`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Deterministic simulation and model-based property testing (used to verify `opencode-ai` SSE/provider streams).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Companion DST/model-based verification crate alongside `turmoil`/`proptest`/`bolero`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust**).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 14)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

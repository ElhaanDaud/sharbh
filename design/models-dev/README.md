# models.dev

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** JSON / TypeScript open database
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`models.dev`** (`anomalyco/models.dev`)

---

## Core Concepts & Technical Mechanisms

Live catalog of AI models, capabilities, context windows, and pricing.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: JSON / TypeScript open database.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Offline-cacheable catalog powering Sharbh's context budgets and 5 SQLite cost circuit breakers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Live catalog of AI models, capabilities, context windows, and pricing.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Offline-cacheable catalog powering Sharbh's context budgets and 5 SQLite cost circuit breakers.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (JSON / TypeScript open database).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

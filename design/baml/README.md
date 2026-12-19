# BAML

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Statically-typed prompt/schema DSL -> Rust bridge crate
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **BAML (`baml-bridge` / `baml-macros`)** (`BoundaryML/baml`)

---

## Core Concepts & Technical Mechanisms

Typed LLM function contracts, schema-aligned extraction. **Offline hazard:** `baml-bridge` downloads a platform shared library into `$BAML_HOME/bridges` on first run unless pre-warmed (`baml_bridge::loader::ensure_library_cached()?`) with `BAML_BRIDGE_DISABLE_DOWNLOAD=1`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Statically-typed prompt/schema DSL -> Rust bridge crate.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Schema/prompt parser inside `ade-agent-worker` only (not a second HTTP transport); CI pre-warms `$BAML_HOME`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Typed LLM function contracts, schema-aligned extraction. **Offline hazard:** `baml-bridge` downloads a platform shared library into `$BAML_HOME/bridges` on first run unless pre-warmed (`baml_bridge::loader::ensure_library_cached()?`) with `BAML_BRIDGE_DISABLE_DOWNLOAD=1`.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Schema/prompt parser inside `ade-agent-worker` only (not a second HTTP transport); CI pre-warms `$BAML_HOME`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Statically-typed prompt/schema DSL -> Rust bridge crate).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

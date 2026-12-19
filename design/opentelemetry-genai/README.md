# OpenTelemetry GenAI

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Access & License:** **Apache-2.0** (`semantic-conventions-genai`, v1.42.0 Jun 2026)
* **Language / Stack:** Schema/YAML; Rust `opentelemetry` + `tracing-opentelemetry`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **OpenTelemetry GenAI (`gen_ai.*`)**

---

## Core Concepts & Technical Mechanisms

Standard attributes (`gen_ai.operation.name`, tokens, model, agent/tool/MCP spans). Mostly **Development** stability; **`opentelemetry-semantic-conventions 0.33.x` stripped inline `gen_ai.*` constants**.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Schema/YAML; Rust `opentelemetry` + `tracing-opentelemetry`.
* Licensing & supply-chain posture: **Apache-2.0** (`semantic-conventions-genai`, v1.42.0 Jun 2026).
* Verdict rationale: Map typed internal `AdeSpanEvent` records to custom `KeyValue` string keys inside `ade-telemetry` pinned to `semconv-genai-dev`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Standard attributes (`gen_ai.operation.name`, tokens, model, agent/tool/MCP spans). Mostly **Development** stability; **`opentelemetry-semantic-conventions 0.33.x` stripped inline `gen_ai.*` constants**.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Map typed internal `AdeSpanEvent` records to custom `KeyValue` string keys inside `ade-telemetry` pinned to `semconv-genai-dev`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (Schema/YAML; Rust `opentelemetry` + `tracing-opentelemetry`).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

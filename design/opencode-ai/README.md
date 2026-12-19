# opencode-ai

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **MIT**
* **Language / Stack:** **Rust** Edition 2024 (**MSRV `1.88.0`**, `#![deny(unsafe_code)]`, `reqwest` + `rustls` + `tokio`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`opencode-ai`** (`anomalyco/opencode`, `packages/ai-rs/`)

---

## Core Concepts & Technical Mechanisms

42 provider definitions, bundled `models.dev` catalogs, zero-copy SSE/AWS-event-stream/WS decoding, `tear-pbt` property tests, cassette replay fixtures.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** Edition 2024 (**MSRV `1.88.0`**, `#![deny(unsafe_code)]`, `reqwest` + `rustls` + `tokio`).
* Licensing & supply-chain posture: **MIT**.
* Verdict rationale: Candidate single `LlmTransport` backend inside `ade-llm-worker` (ADR vs `genai` and `Goose` `oi-kit`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: 42 provider definitions, bundled `models.dev` catalogs, zero-copy SSE/AWS-event-stream/WS decoding, `tear-pbt` property tests, cassette replay fixtures.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Candidate single `LlmTransport` backend inside `ade-llm-worker` (ADR vs `genai` and `Goose` `oi-kit`).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** Edition 2024 (**MSRV `1.88.0`**, `#![deny(unsafe_code)]`, `reqwest` + `rustls` + `tokio`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

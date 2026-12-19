# genai

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** (Tokio, `reqwest`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`genai`** (`jeremychone/rust-genai`)

---

## Core Concepts & Technical Mechanisms

Single Rust HTTP client covering OpenAI, Anthropic, Gemini, Ollama, Groq, and OpenAI-compatible servers.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (Tokio, `reqwest`).
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: Candidate single `LlmTransport` backend **owned exclusively by `ade-llm-worker`** (ADR vs `opencode-ai` and `Goose` `oi-kit`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Single Rust HTTP client covering OpenAI, Anthropic, Gemini, Ollama, Groq, and OpenAI-compatible servers.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Candidate single `LlmTransport` backend **owned exclusively by `ade-llm-worker`** (ADR vs `opencode-ai` and `Goose` `oi-kit`).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (Tokio, `reqwest`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

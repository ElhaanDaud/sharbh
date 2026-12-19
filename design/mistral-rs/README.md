# mistral.rs

* **Category:** Section 8A. Local LLM Inference Engines
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (Candle, Metal/CUDA/CPU)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`mistral.rs`** (`EricLBuehler/mistral.rs`)

---

## Core Concepts & Technical Mechanisms

GGUF, ISQ, PagedAttention, LoRA, tool calling, OpenAI/Anthropic HTTP serving.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (Candle, Metal/CUDA/CPU).
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Linked inside disposable `ade-llm-worker` only (never linked into `<50 MB` idle `ade-daemon`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: GGUF, ISQ, PagedAttention, LoRA, tool calling, OpenAI/Anthropic HTTP serving.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Linked inside disposable `ade-llm-worker` only (never linked into `<50 MB` idle `ade-daemon`).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (Candle, Metal/CUDA/CPU)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

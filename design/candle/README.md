# Candle

* **Category:** Section 8A. Local LLM Inference Engines
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** (Metal/CUDA/CPU/WASM)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Candle** (`huggingface/candle`)

---

## Core Concepts & Technical Mechanisms

Rust tensor runtime for quantized embeddings, rerankers, small classifiers.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (Metal/CUDA/CPU/WASM).
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: Linked inside `ade-index-worker` or `ade-llm-worker` only.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Rust tensor runtime for quantized embeddings, rerankers, small classifiers.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Linked inside `ade-index-worker` or `ade-llm-worker` only.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (Metal/CUDA/CPU/WASM)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

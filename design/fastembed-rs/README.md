# fastembed-rs

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Access & License:** **Apache-2.0** (`v4.0+`; `v3.x` **MIT**)
* **Language / Stack:** **Rust**
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`fastembed-rs`**

---

## Core Concepts & Technical Mechanisms

Python-free local dense/sparse embeddings and cross-encoder reranking.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust**.
* Licensing & supply-chain posture: **Apache-2.0** (`v4.0+`; `v3.x` **MIT**).
* Verdict rationale: Linked inside `ade-index-worker` via shared `ade-onnx-adapter`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Python-free local dense/sparse embeddings and cross-encoder reranking.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Linked inside `ade-index-worker` via shared `ade-onnx-adapter`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust**).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

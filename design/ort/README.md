# ort

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** (`2.0.0-rc.12+` supporting ORT `1.17–1.31` via `api-*` flags)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`ort`**

---

## Core Concepts & Technical Mechanisms

ONNX Runtime bindings (CPU/CUDA/TensorRT/CoreML) for embeddings, routing classifiers, and VAD.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`2.0.0-rc.12+` supporting ORT `1.17–1.31` via `api-*` flags).
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: Pinned once inside `ade-onnx-adapter` shared by `ade-index-worker`, `ade-llm-worker`, and `ade-voice-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: ONNX Runtime bindings (CPU/CUDA/TensorRT/CoreML) for embeddings, routing classifiers, and VAD.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Pinned once inside `ade-onnx-adapter` shared by `ade-index-worker`, `ade-llm-worker`, and `ade-voice-worker`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (`2.0.0-rc.12+` supporting ORT `1.17–1.31` via `api-*` flags)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

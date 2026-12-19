# Parakeet TDT 0.6B ONNX

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Access & License:** Weights **`CC-BY-4.0`** (external download); crate **MIT OR Apache-2.0**
* **Language / Stack:** FastConformer + TDT ONNX (`ort` or `burn`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Parakeet TDT `0.6B` ONNX (`parakeet-rs`)**

---

## Core Concepts & Technical Mechanisms

~2.16% LibriSpeech WER; INT8 ~1.5–2 GB RAM, throughput **~18–29x RT** (faster-than-real-time; inverse of `RTF < 1.0`) on CPU and ~128x RT on CUDA.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: FastConformer + TDT ONNX (`ort` or `burn`).
* Licensing & supply-chain posture: Weights **`CC-BY-4.0`** (external download); crate **MIT OR Apache-2.0**.
* Verdict rationale: Default downloadable local ASR model with `CC-BY-4.0` attribution outside source license.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: ~2.16% LibriSpeech WER; INT8 ~1.5–2 GB RAM, throughput **~18–29x RT** (faster-than-real-time; inverse of `RTF < 1.0`) on CPU and ~128x RT on CUDA.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default downloadable local ASR model with `CC-BY-4.0` attribution outside source license.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (FastConformer + TDT ONNX (`ort` or `burn`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

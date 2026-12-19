# Kokoro-82M TTS

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Access & License:** Weights **Apache-2.0** *(default G2P uses `espeak-ng` **GPL-3.0-or-later**)*
* **Language / Stack:** 82M ONNX (`kokoro-rs`/`sherpa-onnx`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Kokoro-82M TTS**

---

## Core Concepts & Technical Mechanisms

Local neural TTS (`<2 GB` VRAM).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: 82M ONNX (`kokoro-rs`/`sherpa-onnx`).
* Licensing & supply-chain posture: Weights **Apache-2.0** *(default G2P uses `espeak-ng` **GPL-3.0-or-later**)*.
* Verdict rationale: Use Apache-2.0 weights with permissive dictionary/rule G2P only (never link GPL-3.0 `espeak-ng`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Local neural TTS (`<2 GB` VRAM).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Use Apache-2.0 weights with permissive dictionary/rule G2P only (never link GPL-3.0 `espeak-ng`).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (82M ONNX (`kokoro-rs`/`sherpa-onnx`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

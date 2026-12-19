# sherpa-onnx

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Access & License:** **Apache-2.0** *(verify `espeak-ng` GPL-3.0 flags if TTS enabled)*
* **Language / Stack:** C++ ONNX Runtime + safe RAII Rust crate (`2.0.4`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`sherpa-onnx`**

---

## Core Concepts & Technical Mechanisms

Streaming offline ASR + **Aho-Corasick hotword boosting** (`modified_beam_search`) for repo code identifiers + bundled VAD.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C++ ONNX Runtime + safe RAII Rust crate (`2.0.4`).
* Licensing & supply-chain posture: **Apache-2.0** *(verify `espeak-ng` GPL-3.0 flags if TTS enabled)*.
* Verdict rationale: Primary offline streaming ASR/hotword engine inside `ade-voice-worker` (disable/exclude `espeak-ng`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Streaming offline ASR + **Aho-Corasick hotword boosting** (`modified_beam_search`) for repo code identifiers + bundled VAD.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Primary offline streaming ASR/hotword engine inside `ade-voice-worker` (disable/exclude `espeak-ng`).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (C++ ONNX Runtime + safe RAII Rust crate (`2.0.4`)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

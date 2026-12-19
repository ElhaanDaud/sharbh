# whisper-rs / whisper.cpp

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Access & License:** `whisper.cpp`/weights **MIT**; `whisper-rs` **`Unlicense`**
* **Language / Stack:** C/C++ GGML + Rust FFI (Metal/CoreML/CUDA/Vulkan)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`whisper-rs` / `whisper.cpp`**

---

## Core Concepts & Technical Mechanisms

Multilingual offline ASR (`large-v3-turbo` Q5_K_M ~620 MB); `initial_prompt` / GBNF biasing.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C/C++ GGML + Rust FFI (Metal/CoreML/CUDA/Vulkan).
* Licensing & supply-chain posture: `whisper.cpp`/weights **MIT**; `whisper-rs` **`Unlicense`**.
* Verdict rationale: Optional fallback local ASR backend inside `ade-voice-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: Multilingual offline ASR (`large-v3-turbo` Q5_K_M ~620 MB); `initial_prompt` / GBNF biasing.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Optional fallback local ASR backend inside `ade-voice-worker`.
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (C/C++ GGML + Rust FFI (Metal/CoreML/CUDA/Vulkan)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

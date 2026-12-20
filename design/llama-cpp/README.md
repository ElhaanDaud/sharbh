# `llama.cpp` (`llama-server`)

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **C / C++** (`ggml`, Metal, Vulkan, CUDA, CPU) exposing OpenAI-compatible HTTP server (`llama-server`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`llama.cpp` (`llama-server`)** (`ggml-org/llama.cpp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ggml-org/llama.cpp` | SPDX `MIT` | release `v1.2.0` | stars `139,924` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`llama.cpp` is the de facto baseline runtime for quantized local GGUF inference across consumer laptops and workstations:

* **Day-zero model architecture coverage:** Nearly every major open-weight release lands GGUF quantization and kernel support in `llama.cpp` first, often weeks ahead of Rust or specialized serving engines.
* **Broad hardware acceleration:** Runs across Apple Metal, Vulkan, CUDA, ROCm, and SIMD CPU paths with minimal setup and predictable memory-mapped loading.
* **Constrained decoding (`GBNF` / `llguidance`):** Supports grammar-guided token masking natively inside the sampler loop for reliable structured JSON and tool-call generation.
* **OpenAI-compatible `llama-server`:** Serves `/v1/chat/completions`, embeddings, slot-based KV caching, and speculative decoding over localhost HTTP.

---

## Architectural Trade-offs & Limitations

* **C/C++ build & FFI surface:** Linking `llama.cpp` via C++ FFI crates inside Sharbh's Rust workspace introduces C++ compiler toolchains, cross-compile friction, and memory-safety hazards (segfaults/aborts taking down the hosting Rust worker).
* **Binary packaging policy:** Per Section 17.2, Sharbh keeps `llama-server` outside its core `MIT OR Apache-2.0` Rust release archive to avoid shipping platform-specific CUDA/Vulkan/Metal C++ binaries.
* **Single-user memory contention:** Running an unmanaged `llama-server` alongside Rust builds, browsers, and tests can exhaust unified memory or VRAM unless coordinated.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Unmatched day-zero GGUF architecture compatibility, mature quantization matrix (Q4–Q8, K-quants, IQ-quants), and reliable Metal/Vulkan/CUDA acceleration on commodity developer hardware.
* Clean localhost OpenAI-compatible HTTP API with built-in grammar constraints.

### How Sharbh Outperforms or Uses It
* **Auto-discovered / supervised out-of-process `Interop` server:**
  * `srx doctor` discovers user-installed `llama-server` binaries and running localhost endpoints; when supervised by Sharbh, `srx-llm` launches `llama-server` in its own crash-isolated OS process (zero C++ FFI linked into Sharbh).
  * **Resource Lease Broker integration:** Tracks `llama-server` VRAM / unified memory budgets explicitly, pausing or unloading idle slots under memory pressure so local `cargo check` or browser verification never triggers OS OOM kills.
  * **Single `LlmTransport` facade:** Calls `llama-server` over localhost `127.0.0.1` HTTP using the exact same `LlmTransport` trait used for `mistral.rs`, `Ollama`, `mlx-lm`, `vLLM`, and cloud providers—enabling automatic fallback without duplicating SDK code.
  * **Strict `Airgap-Local` compatibility:** Bound to loopback with no outbound network access needed once GGUF weights reside locally.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never links C/C++ `ggml` / `llama.cpp` FFI directly into `srxd`, `srx-pty`, or `srx-ui`.
* Never bundles heavy CUDA/Metal/Vulkan `llama-server` binaries inside Sharbh's core release archives (Section 17.2).
* Never leaves unmanaged background model processes squatting on unified memory during builds or test runs.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8A, Section 17.2, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

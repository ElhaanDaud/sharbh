# `mistral.rs`

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [EricLBuehler/mistral.rs](https://github.com/EricLBuehler/mistral.rs)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (Candle-based, Metal/CUDA/CPU kernels, in-situ quantization)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`mistral.rs`** (`EricLBuehler/mistral.rs`)

---

## Core Concepts & Technical Mechanisms

`mistral.rs` is a pure-Rust local LLM and VLM inference engine built on Candle that removes Python and C++ server dependencies for supported model families:

* **In-Situ Quantization (ISQ) & GGUF:** Quantizes Hugging Face safetensors directly at load time into memory-efficient formats (or loads pre-quantized GGUF weights) for macOS Metal, Linux CUDA, and CPU targets.
* **PagedAttention & prefix caching:** Reduces KV-cache fragmentation across concurrent local agent turns and repeated system/context prefixes.
* **LoRA, tool calling & OpenAI/Anthropic HTTP serving:** Supports adapter loading, structured tool-call extraction, and standard wire-compatible endpoints directly from Rust.

---

## Architectural Trade-offs & Limitations

* **Heavy compile-time & binary footprint:** Pulling `mistral.rs` and GPU kernels inflates link times, binary sizes, and idle RSS well beyond Sharbh's `<50 MB` `srxd` target.
* **GPU-driver & toolchain coupling:** CUDA/Metal feature flags, shader compilation, and driver mismatches can crash the host process on unsupported GPUs.
* **Day-zero architecture lag:** New open-weight model architectures frequently reach `llama.cpp` GGUF kernels before `mistral.rs` adds Rust implementations.
* **External weight license tracking:** Code is **MIT**, but downloaded model weights carry heterogeneous licenses (`Apache-2.0`, `MIT`, `CC-BY-4.0`, or custom non-commercial terms) that must be tracked separately under Section 17.2.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust local inference supporting GGUF, ISQ, PagedAttention, LoRA adapters, and structured tool calling on both macOS Metal and Linux CUDA/CPU.
* Eliminates Python virtualenv friction for embedded offline model execution.

### How Sharbh Outperforms or Uses It
* **Linked strictly inside disposable `srx-llm` (`Foundation`):**
  * **Never linked into `srxd`:** Enforced by `cargo tree` CI gates so idle daemon RSS stays `<50 MB` and GPU/Metal faults never crash live PTYs in `srx-pty`.
  * **Governed by the Resource Lease Broker:** Reserves unified memory / VRAM slots before model load and preempts `Batch` jobs behind `Interactive` and `Foreground` developer work.
  * **Paired with `llguidance` (~50 µs token masking):** Enforces dynamic JSON/schema grammar constraints during decoding so smaller local models emit valid tool calls reliably.
  * **Unified fallback via `LlmTransport`:** When a model architecture is unsupported by `mistral.rs` (e.g., day-zero releases), `srx-llm` switches routes to auto-discovered `llama-server`, `mlx-lm`, or `vLLM` endpoints behind the same trait.
  * **Offline weight manifest:** Pre-downloaded weights are verified by SHA-256 hash and tracked in Section 17.2 external attribution manifests; zero surprise downloads when `Airgap-Local` egress is active.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds inference weights, Metal/CUDA runtimes, or `mistral.rs` inside `srxd` or `srx-ui`.
* Never triggers implicit Hugging Face downloads without explicit user opt-in and egress permission.
* Never bundles model weights inside Sharbh's `MIT` release archives.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8A, Section 17.2, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

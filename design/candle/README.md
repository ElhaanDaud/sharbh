# Candle

* **Category:** Section 8A. Local LLM Inference Engines
* **Access & License:** Open-source, **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** tensor framework (Metal, CUDA, CPU, WASM backends)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Candle** (`huggingface/candle`)

---

## Core Concepts & Technical Mechanisms

Candle is a minimalist Rust ML tensor framework focused on compact, dependency-light inference binaries:

* **Backend portability:** Executes the same tensor graph across CPU (with SIMD/BLAS options), Apple Metal, NVIDIA CUDA, and WASM without shipping PyTorch or `libtorch`.
* **Focused model primitives:** Covers quantized matmul, rotary embeddings, safetensors loading, and lightweight encoder/decoder architectures suitable for **embeddings, rerankers, classifiers, and small specialized models**.
* **Single-binary deployment:** Compiles directly into Rust workspace workers without Python runtimes.

---

## Architectural Trade-offs & Limitations

* **Low-level tensor API:** Lacks built-in PagedAttention, continuous batching, or turnkey server routing; running large autoregressive LLMs requires significant KV-cache and serving plumbing (where `mistral.rs` or `llama-server` excel).
* **Kernel throughput ceiling:** On certain CUDA/AMD architectures, Candle trails heavily tuned C++/CUDA kernels (`llama.cpp`, `vLLM`) on large-batch token generation.
* **Compile & GPU driver isolation:** Metal/CUDA feature compilation adds build time and driver-crash surface if linked into a UI or core daemon process.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Dual `MIT OR Apache-2.0` license matches Sharbh's exact core license boundary.
* Ideal footprint for **non-chat auxiliary models**—dense embeddings, cross-encoder rerankers, secret/PII classifiers, and small local routing heads—inside a pure-Rust binary.

### How Sharbh Outperforms or Uses It
* **Linked exclusively inside `ade-index-worker` and/or `ade-llm-worker` (`Foundation`):**
  * Powers offline embeddings, rerankers, and lightweight classifiers alongside `fastembed-rs` / `ort` without pulling Python or PyTorch.
  * Isolated away from `ade-daemon` (`<50 MB` idle RSS) and `ade-pty-shim` so worker crashes or OOMs trigger clean respawn without dropping sessions.
  * Coordinated under Sharbh's **Resource Lease Broker**, releasing RAM/VRAM promptly when background indexing finishes so interactive chat or local builds reclaim memory.
* **Task-fit split:** Reserves Candle for small encoders/classifiers/rerankers while routing large generative decoding to `mistral.rs` or auto-discovered `llama-server` / `mlx-lm`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never links Candle tensor crates or GPU backends into `ade-daemon` or `ade-editor-core`.
* Never reimplements full PagedAttention chat serving over raw Candle tensors when `mistral.rs` and `llama-server` already exist.
* Never bundles third-party model weights with unverified licenses inside release archives.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8A, Section 17.1, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

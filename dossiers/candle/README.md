# Candle

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [huggingface/candle](https://github.com/huggingface/candle)
* **Access & License:** Open-source, **`MIT OR Apache-2.0`** (GitHub SPDX reports `Apache-2.0`)
* **Language / Stack:** **Rust** minimalist ML tensor framework (`candle-core`, `candle-nn`, `candle-transformers`, `candle-metal-kernels`, `candle-flash-attn`, **`safetensors`**, `NCCL`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Candle** (`huggingface/candle`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `huggingface/candle` | SPDX `Apache-2.0` | release `0.11.0` | stars `21,575` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Candle (`huggingface/candle`) is a minimalist pure-Rust tensor and inference framework built by Hugging Face to ship compact, Python-free ML binaries across `CPU`, **Metal**, **CUDA**, and **WASM**.

* **Multi-backend tensor core (`candle-core`):** Runs identical tensor graphs across SIMD/BLAS `CPU`, Apple Silicon `Metal`, NVIDIA `CUDA` (`Device::new_cuda(0)`), and browser/edge `WASM`.
* **Native Apple Silicon kernels (`candle-metal-kernels`):** Accelerates matmul, softmax, and attention operations directly on Apple Unified Memory without emulation.
* **CUDA + `NCCL` multi-GPU:** Supports high-throughput NVIDIA execution and distributed multi-GPU collectives through optional `NCCL` bindings.
* **Fused FlashAttention (`candle-flash-attn`):** Cuts VRAM usage and memory-bandwidth pressure on long-context transformer attention passes.
* **Zero-copy `safetensors` loading:** Memory-maps `.safetensors` weights directly onto CPU or GPU memory without Python `pickle` deserialization hazards.
* **Neural network layers (`candle-nn`):** Provides linear, norm, embedding, activation, and loss primitives for inference and compact fine-tuning workloads.
* **Model zoo (`candle-transformers`):** Ships ready-to-run Rust implementations of `BERT`, `Whisper`, `Llama`, `Mistral`, `Phi`, and vision/encoder architectures.
* **Auxiliary encoder fit:** Excels at dense embeddings, cross-encoder rerankers, secret/PII classifiers, and small specialized routing heads.
* **Zero Python / `libtorch` bloat:** Eliminates multi-gigabyte PyTorch dynamic libraries from local developer installations.
* **Single-binary static compilation:** Embeds directly into disposable Rust worker binaries rather than requiring sidecar Python servers.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Examples only | Ships runnable `candle-examples` binaries; primary artifact is a Rust crate workspace. |
| TUI | Not shipped | Library framework only. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | Not shipped | No editor extension. |
| Web | Supported (WASM) | Compiles lightweight models to `wasm32` for client-side browser inference. |
| Mobile | Indirect (Rust FFI) | Embedded CPU/Metal builds possible inside custom iOS/Android apps. |
| Tablet | Indirect (Rust FFI) | Same library embedding path as mobile. |
| TV | Not shipped | No TV target. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Cargo accelerator flags:** `--features cuda`, `--features metal`, `--features flash-attn`, `--features accelerate`, and `--features mkl` select hardware kernels at compile time.
* **Weight format:** Prefers `.safetensors` and quantized `GGUF` loaders pulled locally or from Hugging Face Hub caches (`HF_HOME`).
* **Downstream Rust wrappers:** Higher-level serving crates such as `mistral.rs` build PagedAttention, continuous batching, and OpenAI HTTP servers atop Candle kernels.

---

## Architecture

```mermaid
flowchart LR
    Worker["srx-index / srx-llm Disposable Worker"] --> Trait["Sharbh Embedding / Classifier Trait"]
    Trait --> Models["candle-transformers / candle-nn"]
    Models --> Core["candle-core + safetensors (Zero-Copy)"]
    Core --> CPU["CPU SIMD / BLAS / Accelerate"]
    Core --> Metal["candle-metal-kernels (Apple Silicon)"]
    Core --> CUDA["CUDA + candle-flash-attn + NCCL"]
    Core --> WASM["wasm32 Target"]
```

---

## Release Notes and Feature Evolution

* **`0.11.0` (verified `2026-12-17`, `21,575` stars):** Maintains a pure-Rust tensor workspace under dual `MIT OR Apache-2.0` terms with zero Python runtime requirements.
* **Hardware kernel split:** Isolates `candle-metal-kernels`, `candle-flash-attn`, and optional `NCCL` bindings behind Cargo feature gates so CPU builds stay light.
* **Zero-copy `safetensors` and `GGUF` loaders:** Maps model weights directly into host or GPU memory without `pickle` deserialization hazards.
* **Ecosystem foundation:** Supplies low-level tensor execution for higher-level Rust inference servers such as `mistral.rs`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--features cuda\|metal\|flash-attn` | Cargo build | Compiles NVIDIA CUDA, Apple Metal, or fused FlashAttention kernels | Enabled only in disposable `srx-llm` / `srx-index` workers |
| `--features accelerate\|mkl` | Cargo build | Links BLAS acceleration for CPU-only inference | Optional release profile flag per host target |
| `Device::new_cuda(0)` / Metal selector | Rust API | Chooses compute backend explicitly at worker startup | Configured by `ResourceLeaseBroker` device policy |
| `HF_HOME` | Environment | Sets local cache directory for downloaded weights | Overridden by explicit Sharbh cache path with SHA-256 check |
| `safetensors` / `GGUF` loaders | Weight format | Loads zero-copy tensors without Python `pickle` | Mandatory format rule; rejects `.pt` / `.pkl` weights |
| `candle-core` / `candle-nn` / `candle-transformers` | Crate split | Separates tensors, layers, and model architectures | Wrapped behind Sharbh embedding/classifier traits |

---

## Developer Workflow Analysis

1. **Embedding worker boot:** `srx-index` spawns a disposable worker with CPU/Metal Candle kernels to generate dense embeddings and reranker scores.
2. **Safe weight loading:** The worker maps pinned `.safetensors` weights from local cache after SHA-256 verification and skips all remote downloads.
3. **VRAM lease release:** After batch indexing completes, `ResourceLeaseBroker` terminates the worker so interactive builds and chat reclaim GPU RAM.
4. **Generative handoff:** Large chat decoding routes to `mistral.rs` or auto-discovered `llama-server` / `mlx-lm` instead of raw Candle loops.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `0.11.0` holds `21,575` GitHub stars with active commits pushed `2026-12-17`.
* **Measured runtime benchmarks:** Upstream publishes per-model example timings without standardized Sharbh embedding-throughput or idle-RSS baselines (`unmeasured` cross-encoder p95 inside `srx-index`).
* **Deployment advantage:** Eliminates Python and `libtorch` runtime dependencies, compiling auxiliary encoders into one Rust worker binary.

---

## Architectural Trade-offs, Security & User Pain Points

* **No turnkey chat-serving engine:** Lacks built-in PagedAttention, continuous batching, or OpenAI HTTP routing—leaving large generative LLM serving to `mistral.rs` or `llama-server`.
* **Kernel throughput gap on large CUDA batches:** Trails deeply tuned C++/CUDA runtimes (`llama.cpp`, `vLLM`) on certain high-batch generative decoding workloads.
* **Compile-time & GPU driver risk:** Enabling `metal`, `cuda`, or `flash-attn` adds substantial compile overhead and native driver crash surface if linked into `srxd`.
* **Separate model-weight licensing:** Code carries `MIT OR Apache-2.0`, while downloaded `.safetensors` weights carry distinct model licenses requiring explicit gating.
* **Safe `mmap` hygiene:** `safetensors` memory-mapping requires careful bounds/file-lifecycle handling so deleted weights cannot disrupt live workers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Dual `MIT OR Apache-2.0` pure-Rust tensor framework with native `Metal`, `CUDA`, `FlashAttention`, `WASM`, and zero-copy `safetensors` support.
* Eliminates Python and `libtorch` completely for small encoders, rerankers, classifiers, and `Whisper`-style utilities.

### How Sharbh Outperforms or Uses It

* **Worker-isolated `Foundation` (`srx-index` / `srx-llm`):** Sharbh wraps Candle strictly behind first-party Rust traits inside disposable worker binaries—keeping `srxd` (`<50 MB` idle RSS) and `srx-pty` free of GPU driver crashes.
* **Task-fit split:** Reserves Candle (alongside `fastembed-rs` / `ort`) for embeddings, rerankers, and classifiers while routing large generative decoding to `mistral.rs` or auto-discovered `llama-server` / `mlx-lm`.
* **Resource Lease Broker control:** Releases Candle RAM/VRAM immediately after indexing jobs complete so local builds and interactive chat reclaim memory.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking GPU tensor backends directly into `srxd` or `srx-editor`.
* Rebuilding PagedAttention chat serving over raw Candle tensors instead of reusing `mistral.rs` / `llama-server`.
* Bundling unverified third-party model weights inside Sharbh release archives.

---

## Primary Sources

* [huggingface/candle GitHub repository](https://github.com/huggingface/candle)
* [Candle official guide](https://huggingface.github.io/candle/)
* [candle-core API docs on docs.rs](https://docs.rs/candle-core)
* [safetensors format documentation](https://huggingface.co/docs/safetensors)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A, Section 17.1, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

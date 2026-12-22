# Candle

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [huggingface/candle](https://github.com/huggingface/candle)
* **Access & License:** Open-source, **`MIT OR Apache-2.0`** (GitHub SPDX reports `Apache-2.0`)
* **Language / Stack:** **Rust** minimalist ML tensor framework (`candle-core`, `candle-nn`, `candle-transformers`, `candle-metal-kernels`, `candle-flash-attn`, **`safetensors`**, `NCCL`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Candle** (`huggingface/candle`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `huggingface/candle` | SPDX `Apache-2.0` | release `0.11.0` | stars `21,584` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dual `MIT OR Apache-2.0` pure-Rust tensor core (`21,575` stars, `0.11.0`) with zero Python or `libtorch`. | No turnkey chat-serving engine — lacks built-in `PagedAttention`, continuous batching, or OpenAI HTTP routing. |
| Unified `CPU`, Apple `Metal`, `CUDA`/`NCCL`, `FlashAttention`, and `wasm32` backends with zero-copy `safetensors`. | Trails deeply tuned C++/CUDA runtimes (`llama.cpp`, `vLLM`) on certain high-batch decoding workloads. |
| Compact single-binary fit for embeddings, cross-encoder rerankers, PII classifiers, and `Whisper` utilities. | Enabling `metal`, `cuda`, or `flash-attn` adds heavy compile overhead and GPU driver crash surface. |
| Zero-copy `.safetensors` and `GGUF` loaders avoid Python `pickle` deserialization hazards. | Downloaded model weights carry separate licenses requiring explicit gating outside code SPDX checks. |

| Opportunities | Threats |
| :--- | :--- |
| Run Candle inside disposable `srx-index` workers for dense embeddings, rerankers, and secret/PII classifiers. | Linking GPU backends directly into `srxd` or `srx-editor` exposes core UI to native driver crashes. |
| Release RAM/VRAM immediately via `ResourceLeaseBroker` once batch indexing completes. | Unverified third-party `.safetensors` files or deleted `mmap` files disrupt live worker processes. |
| Compile compact models to `wasm32` where lightweight browser-side classification makes sense. | High-velocity LLM serving architectures shift fast, favoring `mistral.rs` / `llama-server` for chat. |
| Pair Candle encoders with `srx-index` AST/SCIP graphs for hybrid lexical + semantic code search. | Rebuilding chat serving atop raw Candle duplicates mature work inside `mistral.rs`. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Reserve Candle (`MIT OR Apache-2.0`) strictly for auxiliary encoders, rerankers, and classifiers inside disposable `srx-index` / `srx-llm` workers.
* **WO (Weaknesses + Opportunities):** Route large generative chat decoding to `mistral.rs` or auto-discovered `llama-server` / `mlx-lm` instead of raw Candle loops.
* **ST (Strengths + Threats):** Enforce `.safetensors` / `GGUF` only (reject `.pt` / `.pkl`) with SHA-256 verification and separate model-license tracking.
* **WT (Weaknesses + Threats):** Never link `cuda`, `metal`, or `flash-attn` crates into `<50 MB` `srxd` or `srx-editor`.

## Competitive Positioning and TCO

| Dimension | Candle (`0.11.0`) | Direct Rivals (`libtorch` / `ort` / `mistral.rs`) | Sharbh (`srx-index` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT OR Apache-2.0` Rust crates; \$0 license with zero Python ops cost. | `libtorch`: multi-GB runtime. `mistral.rs`: higher-level chat server. | `MIT` core wrapping Candle strictly inside disposable workers. |
| **Idle Footprint** | Cross-encoder p95 and idle RSS remain `unmeasured` inside `srx-index`. | `libtorch`: heavy dynamic libraries. | Zero bytes in `<50 MB` `srxd`; worker exits after batch lease. |
| **Offline / Air-Gap** | 100% offline once `.safetensors` cached locally. | All support offline execution once weights cached. | 100% air-gapped indexing with SHA-256 pinned cache paths. |
| **Extensibility** | `candle-core`, `candle-nn`, `candle-transformers`, `CUDA`, `Metal`, `WASM`. | `mistral.rs`: `PagedAttention` + HTTP API. | Sharbh Embedding / Classifier trait unifying Candle + `ort`. |
| **Governance / License** | `MIT OR Apache-2.0` (`huggingface/candle`, `21,575` stars). | Mixed C++/Python/Rust terms; weights licensed separately. | `MIT` core repo; separate manifest tracking model-weight licenses. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Code-Search Engineer** | Generate local embeddings and rerankers inside one Rust binary without Python/`libtorch`. | Must manage model-weight caching, `mmap` safety, and VRAM reclamation manually. | Low: `.safetensors` weights and trait wrappers swap cleanly with `ort`. | Disposable `srx-index` workers reclaiming RAM/VRAM right after indexing. |
| **Desktop / Apple Silicon User** | Accelerate small local classifiers and audio encoders natively on Apple Unified Memory. | Enabling `metal`/`cuda` crates lengthens builds and risks driver faults. | Low: Cargo feature flags select kernels strictly per worker target. | Feature-gated `candle-metal-kernels` isolated away from `srxd` and UI. |
| **Compliance Reviewer** | Avoid Python `pickle` RCE vectors and verify separate code vs. weight licenses. | Model weights carry distinct terms from Candle's `MIT OR Apache-2.0` code. | Low: reject `.pt`/`.pkl` outright in favor of `.safetensors`. | Mandatory SHA-256 + `.safetensors`-only gate with license metadata. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Candle | Current Mitigation (`0.11.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Poisoned `HF_HOME` cache substitutes an untrusted model binary. | Standard Hugging Face Hub cache layout. | Override `HF_HOME` with explicit Sharbh cache enforcing SHA-256 pins. |
| **Tampering** | Crafted `.pkl`/`.pt` weight executes arbitrary Python code on load. | Prefers `.safetensors` and `GGUF` zero-copy loaders. | Reject `.pt`/`.pkl` formats strictly; load verified `.safetensors` only. |
| **Repudiation** | Unversioned model swaps skew embedding indexes or PII classifier output. | Explicit crate versions in `Cargo.lock`. | Record model digest + crate version alongside `srx-index` snapshots. |
| **Information Disclosure** | Background weight fetch leaks private workspace requests to Hugging Face Hub. | Local cache supported via `HF_HOME`. | Disable implicit remote fetches; enforce `AirgapLocal` cache-only loads. |
| **Denial of Service** | Unreleased worker VRAM starves builds/chat or deleted `mmap` file crashes worker. | Direct manual device/memory management. | `ResourceLeaseBroker` terminates workers after batch and locks `mmap` paths. |
| **Elevation of Privilege** | Native CUDA/Metal kernel bug corrupts memory inside host daemon process. | Memory-safe Rust graph API over C/CUDA/Metal kernel bindings. | Run GPU workers out-of-process inside `Tier2OsSandbox` — never in `srxd`. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **GPU driver fault crashes embedding worker** | High | Medium | Indexing job drops; UI stays live if isolated. | Non-zero worker exit or Metal/CUDA error log. | Restart disposable worker cleanly or fall back to CPU SIMD backend. |
| **Deleted `mmap` weight disrupts active worker** | Medium | Low | Bus error / `SIGBUS` during tensor reads. | File-handle lock check or OS signal log. | Hold immutable file leases until worker exits; rebuild cache entry. |
| **Model weight license conflicts with policy** | Medium | Medium | Legal review blocks commercial/enterprise distribution. | License manifest check on downloaded model metadata. | Keep zero weights bundled; gate user downloads with license notice. |
| **Candle used for high-batch chat decoding** | Low | Medium | Poor throughput vs. `mistral.rs` / `llama-server` / `vLLM`. | High `TTFT` and low tok/s during benchmarks. | Route generative chat to `mistral.rs` or `llama-server` via trait. |
| **GPU features leak into `srxd` build** | Medium | Medium | Slow builds and broken headless CPU-only installs. | CI `srxd --no-default-features` check failure. | Restrict `cuda`/`metal`/`flash-attn` strictly to worker crates. |
| **Implicit Hub fetch violates offline mode** | High | Low | Unexpected network egress inside `AirgapLocal` session. | Egress proxy deny alert on Hugging Face domain. | Require explicit pre-cached SHA-256 weight paths with offline flag. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust ML infrastructure engineers, edge or `wasm32` builders, and inference framework authors (such as `mistral.rs`) shipping Python-free binaries. |
| **Positioning & Messaging** | Hugging Face positions `Candle` as a minimalist pure-Rust tensor framework that removes `Python` and `libtorch` overhead across CPU, `Metal`, `CUDA`, and `wasm32`. |
| **Distribution & Acquisition Channels** | Crates.io workspace (`candle-core`, `candle-nn`, `candle-transformers`), `huggingface/candle` GitHub (`21,584` stars, `0.11.0`), docs.rs, and Hugging Face Hub ecosystem pull. |
| **Pricing, Packaging & Monetization** | Open-source `MIT OR Apache-2.0` Cargo crates (`$0` software cost). Hugging Face monetizes adjacent Hub, enterprise, and compute offerings (`Undisclosed` Candle share). |
| **Sales Motion & Adoption Loop** | Rust developers enable `--features metal`, `cuda`, or `flash-attn`, map zero-copy `.safetensors` weights from `HF_HOME`, and embed models directly. |
| **Ecosystem, Partnerships & Moats** | Deep Hugging Face Hub and `safetensors` integration plus downstream frameworks like `mistral.rs` create strong Rust ML ecosystem adoption. |
| **Retention, Expansion & Risks** | Missing built-in `PagedAttention` chat serving and heavy GPU compile or driver surface push teams toward `mistral.rs` or `llama.cpp` for large decoding. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Wrap `candle-core`, `candle-nn`, and `candle-transformers` behind first-party Sharbh traits with explicit `MIT OR Apache-2.0` attribution inside disposable `srx-index` and `srx-llm` workers.
* **Permissive fallback hedge and supply-chain governance:** Keep `ort` and `fastembed-rs` swappable behind the same trait and enforce SHA-256 `.safetensors` loads under `AirgapLocal`. Reclaim GPU RAM via `ResourceLeaseBroker` inside `Tier2OsSandbox`.
* **Boundary messaging:** Wrap `Candle` strictly for embeddings, rerankers, and PII classifiers rather than forking tensor kernels or linking GPU crates into `<50 MB` `srxd`. Route chat decoding to `mistral.rs` or `llama-server`.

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

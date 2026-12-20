# `mistral.rs` (`EricLBuehler/mistral.rs`)

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [EricLBuehler/mistral.rs](https://github.com/EricLBuehler/mistral.rs)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (`Candle` backend, `mistralrs-core`, `mistralrs-audio`, `mistralrs-flash-attn`, `mistralrs-mcp`, Metal/CUDA/CPU, `ISQ`, `PagedAttention`)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `EricLBuehler/mistral.rs` | SPDX `MIT` | release `v0.9.5` | stars `7,954` | pushed `2026-12-04` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mistralrs serve` and interactive runner with OpenAI (`/v1/chat`, `/v1/responses`) and Anthropic (`/v1/messages`) endpoints. |
| **TUI** | Partial | Interactive CLI chat mode for local model testing. |
| **Desktop GUI** | None | Embeddable Rust SDK and headless inference server. |
| **IDE** | Indirect | Any IDE connects over local OpenAI/Anthropic-compatible HTTP endpoints. |
| **Web** | None | No browser `wasm32` runtime; server exposes HTTP/SSE APIs. |
| **Mobile** | Library | Rust library compiles for Metal/iOS targets within memory limits. |
| **Tablet** | Library | Same Metal/Apple Silicon unified-memory path. |
| **TV** | None | Headless compute engine only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Metal default (`v0.9.5`):** Enables `PagedAttention` by default on supported Metal models with automated unified-memory planning across CLI and SDK.
* **Anthropic Messages parity:** Serves `/v1/messages` and `/v1/messages/count_tokens` directly alongside `/v1/chat`, `/v1/responses`, and `/v1/skills`.
* **Built-in quantization formats:** Supports dynamic in-situ quantization (`ISQ`) across `GGUF`, `GPTQ`, `AWQ`, `HQQ`, `FP8`, and `bitsandbytes` (`Bnb`).
* **CUDA kernel builds:** `mistralrs-flash-attn` targets NVIDIA H100 SXM, B200, GB10, and CUDA 13.4 source builds.

---

## Core Concepts and Technical Mechanisms

* **Modular Rust workspace:** Splits core inference (`mistralrs-core`), speech pipelines (`mistralrs-audio`), FlashAttention-2 CUDA kernels (`mistralrs-flash-attn`), and MCP client/server hooks (`mistralrs-mcp`).
* **`Candle`-backed execution:** Runs pure-Rust tensor graphs with zero Python interpreter, avoiding PyTorch/CUDA wheel sprawl during inference.
* **In-Situ Quantization (`ISQ`):** Quantizes unquantized safetensors weights dynamically on load, trimming VRAM footprints without shipping separate pre-quantized artifacts on disk.
* **`PagedAttention` + prefix caching:** Cuts KV-cache fragmentation for long-context concurrent requests while chunked prefill lowers time-to-first-token (`TTFT`).
* **Interleaved multimodal pipelines:** Processes text, images, audio, and video streams inside one ordered transformer input stream.
* **Built-in constrained decoding:** Integrates `llguidance` natively for CFG and JSON Schema token masking with minimal CPU overhead.

```mermaid
flowchart LR
    Client["srx-agent / HTTP / SDK"] --> Api["OpenAI /v1/chat + Anthropic /v1/messages"]
    Api --> Core["mistralrs-core (Candle + PagedAttention)"]
    Core --> Isq["ISQ Quantizer (GGUF / AWQ / FP8 / HQQ)"]
    Core --> Llg["llguidance Grammar Masking"]
    Core --> Hw["Metal / CUDA FlashAttention-2 / CPU"]
    Core --> Mcp["mistralrs-mcp"]
```

---

## Release Notes and Feature Evolution

* **`v0.9.5` (`pushed 2026-12-04`, `7,954` stars, `MIT`):** Enabled `PagedAttention` by default on supported Metal models with automated unified-memory planning, added Anthropic `/v1/messages` and `/v1/messages/count_tokens` parity alongside OpenAI `/v1/chat`/`/v1/responses`/`/v1/skills`, and added CUDA 13.4 / H100 / B200 / GB10 FlashAttention-2 builds.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Format / Endpoint | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Serve CLI flags** | `mistralrs serve --isq <type> --port <port>` | `--isq` (`Q4_0`, `Q4_K_M`, `Q8_0`, `fp8`); local port | Lazy VRAM-leased `srx-llm` |
| **Quantization formats** | `ISQ`, `GGUF`, `GPTQ`, `AWQ`, `HQQ`, `FP8`, `Bnb` | Dynamic load-time quantization cuts VRAM | SHA-256 cached weights |
| **HTTP API endpoints** | `/v1/chat`, `/v1/responses`, `/v1/messages`, `/v1/messages/count_tokens`, `/v1/skills` | Dual OpenAI and Anthropic wire compatibility | `srx-llm` local endpoint |
| **Constrained decoding** | `llguidance` | Native CFG and JSON Schema token masking | `srx-llm` grammar gate |
| **Server tool safety** | Built-in Python/shell/web loop | Disabled in Sharbh so `Cedar` stays sole boundary | `AgentPolicyGate` |

---

## Developer Workflow Analysis

1. **Lazy worker launch:** Supervisor starts `mistralrs serve --isq Q4_K_M --port 1234` (or embeds `mistralrs-core`) under a VRAM lease with built-in server tools disabled.
2. **In-situ quantization:** Server quantizes safetensors weights dynamically on load to fit laptop unified memory or GPU VRAM.
3. **Prefix-cached decoding:** Agents hit `/v1/chat` or `/v1/messages` with `PagedAttention` prefix reuse and `llguidance` JSON Schema constraints.
4. **Clean eviction:** When idle or under memory pressure, the Resource Lease Broker unloads the worker cleanly.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `7,954` GitHub stars (`EricLBuehler/mistral.rs`, `v0.9.5`, pushed `2026-12-04`).
* **Tok/s and VRAM vs. `llama.cpp` / `mlx-lm`:** Exact model-specific decode throughput, `TTFT`, and unified-memory RSS inside Sharbh `srx-llm` remain `Unmeasured` until Checkpoint `0C` local inference benchmarks.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Note that `mistral.rs` ships an optional built-in agentic loop (Python code execution, shell execution, web search) inside its server mode. Sharbh disables built-in tool execution and uses pure inference behind `srx-llm` + `srx-sandbox`.
* **CVEs and advisories:** No major standalone NVD CVE disclosed for `EricLBuehler/mistral.rs` as of `2026-12-20`. Supply-chain audits must cover optional CUDA C/C++ kernels and downloaded Hugging Face weights (SHA-256 verification required).
* **Compile time and feature bloat (pain point):** Compiling CUDA/Metal kernels plus full multimodal crates inflates build times and binary size if linked directly into `srxd`.
* **Model parity lag (pain point):** Newly released model architectures occasionally land earlier in `llama.cpp` or `mlx-lm` before `Candle`/`mistral.rs` kernels catch up.

---

## Architectural Trade-offs and Limitations

* **Heavy compile-time footprint:** Must stay isolated inside lazy `srx-llm` worker binaries — never linked into minimal `<50 MB` `srxd`.
* **Built-in server tool surface:** Enabling `mistral.rs`'s optional Python/shell/search loop bypasses ADE `Cedar` gating unless disabled explicitly.
* **CUDA/Metal driver matrix:** Custom `mistralrs-flash-attn` kernels add GPU driver and toolchain pinning overhead outside pure CPU Cargo builds.
* **Weight provenance:** Requires external SHA-256 digest pinning and user-cache separation outside Sharbh's `MIT` release archive.

---

## How Sharbh Surpasses or Uses This

### What Makes `mistral.rs` Effective Today

* Eliminates Python/vLLM server overhead for local `MIT` Rust inference with `ISQ`, `PagedAttention`, Metal default support (`v0.9.5`), and native `llguidance` grammar masking.
* Speaks both OpenAI and Anthropic `/v1/messages` APIs directly out of process.

### How Sharbh Outperforms or Uses It

* **`Foundation` inference backend (`srx-llm`):** Runs strictly inside lazy, VRAM-leased `srx-llm` child processes (`ADR-0002`, `ADR-0004`, `FF-025`) behind Sharbh's `LocalInferenceBackend` trait alongside `llama-server` and `mlx-lm` (`Interop`).
* **Zero bundled weights & disabled server tools:** Fetches user-selected weights into cache with SHA-256 checks and strips `mistral.rs`'s built-in Python/shell loop so `AgentPolicyGate` + `Cedar` stay the sole tool boundary. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking heavy GPU/CUDA inference crates into the `<50 MB` `srxd` daemon.
* Running un-gated Python or shell tools inside the inference server process.
* Bundling external model weights directly inside Sharbh release archives.

---

## Primary Sources

* [mistral.rs GitHub Repository](https://github.com/EricLBuehler/mistral.rs)
* [mistral.rs Releases (`v0.9.5`)](https://github.com/EricLBuehler/mistral.rs/releases)
* [mistral.rs Crate Documentation](https://docs.rs/mistralrs)
* [Candle ML Framework](https://github.com/huggingface/candle)

---

## Cross-References

* [Candle Dossier](../candle/README.md)
* [llguidance Dossier](../llguidance/README.md)
* [llama.cpp Dossier](../llama-cpp/README.md)
* [MLX-LM Dossier](../mlx-lm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

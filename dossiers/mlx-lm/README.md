# `mlx-lm`

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [ml-explore/mlx-lm](https://github.com/ml-explore/mlx-lm)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Python** + Apple **MLX** unified-memory array framework (`Metal` kernels, `mlx_lm.server`, `mlx_lm.tuner` LoRA/QLoRA)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`mlx-lm`** (`ml-explore/mlx-lm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ml-explore/mlx-lm` | SPDX `MIT` | release `v0.32.2` | stars `8,024` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`mlx-lm` (`ml-explore/mlx-lm`) runs, serves, quantizes, and LoRA-fine-tunes open-weight LLMs natively on **Apple Silicon** using Apple's MLX framework and Unified Memory Architecture (`UMA`).

* **Apple Silicon UMA efficiency:** Eliminates host-to-GPU PCIe copies by reading quantized weights directly inside Apple Silicon unified memory via `Metal` kernels.
* **Built-in HTTP server (`mlx_lm.server`):** Exposes a lightweight OpenAI-compatible `/v1/chat/completions` endpoint consumable by coding agents and editors.
* **KV-cache quantization (`--kv-bits`):** Compresses 16-bit KV caches down to `4`-bit or `8`-bit precision so `32B+` models handle long codebase prompts on `32 GB`–`48 GB` Macs without swap crashes.
* **Bounded KV & prefill controls:** Exposes `--kv-group-size`, `--quantized-kv-start`, `--max-kv-size` (e.g., `8192`), and `--prefill-step-size 512` to cap peak prompt-ingestion memory.
* **Native LoRA & QLoRA tuning (`mlx_lm.tuner`):** Fine-tunes unquantized or 4-bit base models locally on Mac hardware without CUDA servers.
* **Quantization & Hub conversion:** Converts Hugging Face checkpoints into 4-bit/8-bit `mlx-community` safetensors bundles ready for offline loading.
* **Speculative & prompt-cache support:** Supports adapter swapping, KV reuse, and fast single-user decoding loops tuned for interactive coding.
* **Minimal server dependency graph:** Lighter than full `vLLM` setups when serving a single developer workstation on macOS.
* **Offline-ready local weights:** Runs entirely disconnected from the network once model weights live inside the local cache.
* **Clean `MIT` license:** Compatible for external optional interop and reference benchmarking on Apple Silicon hosts.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `mlx_lm.generate`, `mlx_lm.server`, `mlx_lm.lora`, and `mlx_lm.convert` Python entrypoints. |
| TUI | Not shipped | Command-line stdout and HTTP server logs only. |
| Desktop GUI | Not shipped | No native desktop app (wrapped externally by third-party macOS apps). |
| IDE | Client target | Connects via OpenAI-compatible HTTP from editors and agents. |
| Web | API-only | Local HTTP server (`/v1/chat/completions`); no browser IDE UI. |
| Mobile | Not shipped | Targets macOS Apple Silicon (iOS MLX lives in separate mobile packages). |
| Tablet | Not shipped | No tablet app inside `mlx-lm`. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **KV-cache flags:** `--kv-bits 4` (or `8`), `--kv-group-size`, `--quantized-kv-start`, `--max-kv-size 8192`, and `--prefill-step-size 512`.
* **Server & tuning commands:** `mlx_lm.server --model <id> --kv-bits 4 --max-kv-size 8192 --prefill-step-size 512` and `mlx_lm.lora` (`mlx_lm.tuner`).
* **Model ecosystem:** Pre-quantized safetensors publish under `mlx-community` on Hugging Face Hub (`HF_HOME`).

---

## Architecture

```mermaid
flowchart LR
    Agent["Sharbh srx-llm (macOS Apple Silicon)"] --> Proxy["Auto-Discover Local mlx_lm.server"]
    Proxy --> Server["mlx_lm.server (v0.32.2 OpenAI HTTP)"]
    Server --> KV["KV Quantization (--kv-bits / --max-kv-size)"]
    Server --> MLX["Apple MLX Runtime (Metal Kernels)"]
    MLX --> UMA["Apple Silicon Unified Memory (32GB-128GB)"]
    LoRA["mlx_lm.tuner (LoRA / QLoRA Adapters)"] --> MLX
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v0.32.2` holds `8,024` GitHub stars with active commits pushed `2026-12-17`.
* **Memory-cap parameters:** Standard `32B` 4-bit long-context recipes tune `--kv-bits 4`, `--max-kv-size 8192`, and `--prefill-step-size 512` to prevent macOS swap paging on `32 GB`–`48 GB` unified memory.
* **Measured cross-engine table:** Upstream publishes no standardized Sharbh head-to-head table against `mistral.rs` Metal or `llama.cpp` (`unmeasured` exact tokens/sec and RSS per quantization on M-series chips).

---

## Architectural Trade-offs, Security & User Pain Points

* **Apple Silicon-only lock-in:** Cannot run on Linux `x86-64`/`ARM64` developer workstations, CI runners, or NVIDIA GPU clusters.
* **Python runtime dependency:** Incompatible with embedding inside Sharbh's pure-Rust `srxd` binary or single-file release archives.
* **Non-fused quantized KV prefill:** Older quantized KV-cache attention paths trade prefill throughput for memory savings, requiring careful `--prefill-step-size` tuning.
* **Unified-memory contention:** Large `mlx_lm.server` allocations share physical RAM with `gpui` desktop rendering, `rustc` builds, and `srx-index` embeddings.
* **No built-in constrained-decoding parity:** Lacks native `llguidance` Rust integration inside `mlx_lm.server` relative to `srx-llm` workers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Leading `MIT`-licensed single-user tokens/sec and local LoRA/QLoRA fine-tuning on Apple Silicon unified memory, plus granular `--kv-bits` memory caps.

### How Sharbh Outperforms or Uses It

* **Auto-discovered macOS `Interop`:** `srx-llm` detects a running local `mlx_lm.server` on Apple Silicon and routes calls through its single `LlmTransport` facade with zero Python bundled inside Sharbh.
* **Unified Resource Lease Broker:** Coordinates unified-memory budgets across MLX, `srx-voice`, `srx-index`, and Cargo builds so macOS stays responsive under heavy load.
* **Cross-platform pure-Rust default:** Keeps core inference portable across Linux and macOS via `mistral.rs` and supervised `llama-server`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Coupling Sharbh's cross-platform Rust core to Python or macOS-only MLX dependencies.
* Running uncoordinated unified-memory allocations that trigger macOS swap thrashing during parallel builds.

---

## Primary Sources

* [ml-explore/mlx-lm GitHub repository](https://github.com/ml-explore/mlx-lm)
* [MLX official Apple documentation](https://ml-explore.github.io/mlx/)
* [mlx-lm server documentation](https://github.com/ml-explore/mlx-lm/blob/main/mlx_lm/SERVER.md)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A, Section 17.2)
* [Ollama Dossier](../ollama/README.md)
* [vLLM Dossier](../vllm/README.md)
* [Design Directory Index](../README.md)

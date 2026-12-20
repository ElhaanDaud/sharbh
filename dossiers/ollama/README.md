# Ollama

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [ollama/ollama](https://github.com/ollama/ollama)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Go** daemon (`ollama serve`) wrapping **`llama.cpp`** and Apple Silicon **MLX** engine + localhost OpenAI-compatible HTTP server (`127.0.0.1:11434`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ollama** (`ollama/ollama`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ollama/ollama` | SPDX `MIT` | release `v0.40.25` | stars `190,800` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Ollama (`ollama/ollama`) wraps `llama.cpp` and Apple Silicon **MLX** execution behind a Go background daemon (`ollama serve`), a `Modelfile` registry UX, and an OpenAI-compatible HTTP server on `127.0.0.1:11434`.

* **Dual-engine runtime (`llama.cpp` + MLX):** Runs GGUF models through `llama.cpp` cross-platform while driving Apple Silicon unified memory natively with MLX/Metal JIT kernels.
* **Go daemon scheduler (`ollama serve`):** Manages lazy model loading, TTL idle eviction, FIFO request queues, and GPU layer placement.
* **Parallel inference slots (`OLLAMA_NUM_PARALLEL`):** Auto-assigns `1`, `2`, `4`, or `8` parallel slots based on free memory (overridable via env var); each slot scales KV-cache RAM.
* **Bounded FIFO queue (`OLLAMA_MAX_QUEUE`):** Buffers excess requests up to `512` by default before returning HTTP `503 Overloaded`.
* **Declarative `Modelfile` packaging:** Bundles model weights, system prompts, parameters, chat templates, and LoRA adapters into pullable local artifacts.
* **Built-in model registry pulls:** Downloads quantized weights from `ollama.com` libraries with resumable blobs and content-addressed SHA manifests.
* **OpenAI-compatible REST endpoints:** Exposes `/v1/chat/completions`, `/v1/embeddings`, and `/v1/models` alongside native `/api/generate` and `/api/chat`.
* **Tool calling & structured outputs:** Supports JSON Schema `format` constraints and native tool-call envelopes on compatible open-weight models.
* **OS service wrappers:** Installs via macOS app launcher (`launchctl setenv`) or Linux `systemd` (`ollama.service`) binding `127.0.0.1:11434` by default.
* **Large developer ecosystem:** Broadest zero-friction local LLM install base for developers who already run Ollama before adopting Sharbh.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `ollama serve`, `run`, `pull`, `create`, `ps`, and `list` subcommands. |
| TUI | Basic REPL | Interactive terminal chat loop (`ollama run`); no full ADE multiplexer. |
| Desktop GUI | Supported (macOS/Win) | Lightweight tray/desktop wrapper managing daemon startup and local chat. |
| IDE | Client target | Consumed via OpenAI-compatible HTTP (`127.0.0.1:11434`) by editors/agents. |
| Web | API-only | Local REST API; third-party web UIs (e.g., Open WebUI) run separately. |
| Mobile | Not shipped | No official iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Core environment variables:** `OLLAMA_HOST` (default `127.0.0.1:11434`), `OLLAMA_NUM_PARALLEL` (slots `1`–`8`), `OLLAMA_MAX_QUEUE` (default `512`), `OLLAMA_KEEP_ALIVE`, and `OLLAMA_MODELS`.
* **macOS/Linux gotcha:** Shell `export` does not propagate to the macOS tray daemon; use `launchctl setenv` or Linux `systemd` unit `Environment=` directives.
* **Community wrappers:** Widely paired with Open WebUI, Continue, Cline, and `srx-llm`'s auto-discovery probe.

---

## Architecture

```mermaid
flowchart LR
    Agent["Sharbh srx-llm (LlmTransport)"] --> Probe["Auto-Discover 127.0.0.1:11434"]
    Probe --> Daemon["ollama serve (Go Daemon v0.40.25)"]
    Daemon --> Queue["FIFO Queue (OLLAMA_MAX_QUEUE=512)"]
    Queue --> Slots["Parallel Slots (OLLAMA_NUM_PARALLEL)"]
    Slots --> Llama["llama.cpp Runner (CUDA/Vulkan/CPU)"]
    Slots --> MLX["MLX Engine (Apple Silicon UMA)"]
```

---

## Release Notes and Feature Evolution

* **`v0.40.25` (`pushed 2026-12-19`, `190,800` stars, `MIT`):** Pairs dual `llama.cpp` and Apple Silicon MLX execution with an OpenAI-compatible `/v1/*` and `/api/*` server on `127.0.0.1:11434`, structured JSON Schema `format` outputs, and declarative `Modelfile` packaging.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Env Var / Command / File | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Bind address** | `OLLAMA_HOST` | `127.0.0.1:11434` (loopback default) | Auto-discovered `srx-llm` loopback |
| **Parallel slots** | `OLLAMA_NUM_PARALLEL` | Auto `1`, `2`, `4`, or `8` (scales KV RAM) | `ResourceLeaseBroker` slot cap |
| **Queue ceiling** | `OLLAMA_MAX_QUEUE` | `512` before HTTP `503 Overloaded` | Bounded `srx-llm` request queue |
| **Model eviction & dir** | `OLLAMA_KEEP_ALIVE`, `OLLAMA_MODELS` | Idle TTL unload and weights path | Shared `srx-llm` VRAM budget |
| **CLI subcommands** | `ollama serve`, `run`, `pull`, `create`, `ps`, `list` | Manages daemon, pulls, and loaded slots | `LlmTransport` facade |
| **Service env config** | macOS `launchctl setenv`, Linux `systemd` `Environment=` | Passes env vars to background daemon | Managed `.srx/config.toml` |

---

## Developer Workflow Analysis

1. **Start daemon:** Developer launches `ollama serve` (or OS tray service) bound to `127.0.0.1:11434`.
2. **Pull or package model:** Developer runs `ollama pull` or builds a custom `Modelfile` with `ollama create`.
3. **Attach `srx-llm`:** Sharbh probes loopback `127.0.0.1:11434` over `LlmTransport` using `/v1/chat/completions` and `/v1/embeddings`.
4. **Tune memory pressure:** Developer adjusts `OLLAMA_NUM_PARALLEL` and `OLLAMA_KEEP_ALIVE` so builds avoid VRAM contention.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v0.40.25` carries `190,800` GitHub stars with active commits pushed `2026-12-19`.
* **Queue & concurrency defaults:** Defaults to `OLLAMA_MAX_QUEUE=512` before HTTP `503` backpressure and auto-selects `1`, `2`, `4`, or `8` parallel slots scaled by free VRAM/RAM.
* **Measured ADE contention:** Upstream publishes no cross-process RSS or build-contention benchmarks alongside Rust IDEs (`unmeasured` exact Sharbh memory-pressure latency).

---

## Architectural Trade-offs, Security & User Pain Points

* **Duplicate daemon & VRAM contention:** Persistent Go background daemon allocates GPU/unified memory outside Sharbh's **Resource Lease Broker**, competing with builds and `srx-index`.
* **KV-cache multiplication:** Raising `OLLAMA_NUM_PARALLEL` multiplies KV-cache memory linearly across slots, causing silent swap thrashing on `32 GB`–`48 GB` laptops.
* **Implicit online blob pulls:** Pulling unpinned remote models conflicts with `Airgap-Local` mode unless weights are pre-staged and hash-verified.
* **LAN exposure misconfiguration:** Setting `OLLAMA_HOST=0.0.0.0:11434` exposes an unauthenticated local inference API to the network.
* **Go binary outside pure-Rust core:** Bundling Ollama would bloat release archives and violate Sharbh's pure-Rust default policy (`AGENTS.md` Section 17.2).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Unmatched zero-friction local model onboarding (`ollama run` / `Modelfile`) and dual `llama.cpp` + MLX acceleration across macOS and Linux.

### How Sharbh Outperforms or Uses It

* **Auto-discovered localhost `Interop`:** `srx-llm` probes `127.0.0.1:11434` automatically and routes traffic through its single `LlmTransport` trait—never bundling Go or Ollama binaries.
* **Coordinated memory pressure warnings:** Detects active Ollama model residency via `/api/ps` and warns when VRAM competes with `srx-index` or Cargo builds.
* **Native self-contained default:** Users without Ollama run local weights via `mistral.rs` or supervised `llama-server` governed directly by `srx-kernel`'s Resource Lease Broker and `Airgap-Local` policy.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring an always-on external Go daemon for local LLM execution.
* Unauthenticated `0.0.0.0:11434` network listeners or implicit online pulls during offline sessions.
* Allocating multi-slot KV caches outside a unified ADE memory broker.

---

## Primary Sources

* [ollama/ollama GitHub repository](https://github.com/ollama/ollama)
* [Ollama official documentation](https://docs.ollama.com)
* [Ollama API reference](https://github.com/ollama/ollama/blob/main/docs/api.md)
* [Ollama FAQ on environment variables and concurrency](https://github.com/ollama/ollama/blob/main/docs/faq.md)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A, Section 17.2)
* [vLLM Dossier](../vllm/README.md)
* [MLX-LM Dossier](../mlx-lm/README.md)
* [Design Directory Index](../README.md)

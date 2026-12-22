# `mlx-lm`

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [ml-explore/mlx-lm](https://github.com/ml-explore/mlx-lm)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Python** + Apple **MLX** unified-memory array framework (`Metal` kernels, `mlx_lm.server`, `mlx_lm.tuner` LoRA/QLoRA)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`mlx-lm`** (`ml-explore/mlx-lm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ml-explore/mlx-lm` | SPDX `MIT` | release `v0.32.2` | stars `8,039` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mlx_lm.generate`, `mlx_lm.server`, `mlx_lm.lora`, and `mlx_lm.convert` Python entrypoints. |
| **TUI** | None | Command-line stdout and HTTP server logs only. |
| **Desktop GUI** | None | No native desktop app (wrapped externally by third-party macOS apps). |
| **IDE** | Indirect | Connects through OpenAI-compatible HTTP from editors and coding agents. |
| **Web** | Partial | Local HTTP server (`/v1/chat/completions`); no browser IDE UI. |
| **Mobile** | None | Targets macOS Apple Silicon (iOS MLX lives in separate mobile packages). |
| **Tablet** | None | No tablet app inside `mlx-lm`. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **KV-cache flags:** `--kv-bits 4` (or `8`), `--kv-group-size`, `--quantized-kv-start`, `--max-kv-size 8192`, and `--prefill-step-size 512`.
* **Server and tuning commands:** `mlx_lm.server --model <id> --kv-bits 4 --max-kv-size 8192 --prefill-step-size 512` and `mlx_lm.lora` (`mlx_lm.tuner`).
* **Model ecosystem:** Pre-quantized safetensors publish under `mlx-community` on Hugging Face Hub (`HF_HOME`).
* **Local endpoint auto-discovery:** `srx-llm` checks for active local `mlx_lm.server` ports on Apple Silicon hosts before remote fallback.

---

## Core Concepts and Technical Mechanisms

`mlx-lm` (`v0.32.2`) runs, serves, quantizes, and LoRA-fine-tunes open-weight LLMs natively on Apple Silicon through Apple's `MLX` framework and Unified Memory Architecture (`UMA`).

* **Apple Silicon `UMA` efficiency:** Drops host-to-GPU PCIe copies by reading quantized weights straight from unified memory with `Metal` kernels.
* **Built-in `HTTP` server (`mlx_lm.server`):** Exposes a lightweight OpenAI-compatible `/v1/chat/completions` endpoint for editors and coding agents.
* **KV-cache quantization (`--kv-bits`):** Compresses `16`-bit KV caches to `4`-bit or `8`-bit precision so `32B+` models fit `32 GB-48 GB` Macs without swap crashes.
* **Bounded KV controls:** Offers `--kv-group-size`, `--quantized-kv-start`, and `--max-kv-size` (`8192`) to cap prompt-state memory.
* **Prefill chunk cap:** Sets `--prefill-step-size 512` to bound peak transient RAM during large prompt ingestion.
* **Native `LoRA` and `QLoRA` (`mlx_lm.tuner`):** Fine-tunes unquantized or `4`-bit base models locally on Mac hardware without CUDA nodes.
* **Checkpoint conversion (`mlx_lm.convert`):** Turns Hugging Face checkpoints into `4`-bit or `8`-bit `mlx-community` safetensors bundles for offline loading.
* **Prompt-cache and adapter swap:** Reuses KV state and swaps LoRA adapters quickly inside single-user coding loops.
* **Offline-ready weights:** Executes with zero network traffic once safetensors live under local `HF_HOME`.
* **Clean `MIT` license:** Supports optional external macOS `Interop` and reference benchmarking with zero copyleft risk.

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

## Release Notes and Feature Evolution

* **KV-cache quantization and tuner growth:** Added `--kv-bits`, `--max-kv-size`, `--prefill-step-size`, and `mlx_lm.tuner` `LoRA`/`QLoRA` pipelines.
* **`v0.32.2` (`8,024` stars, pushed `2026-12-17`):** Active `MIT` release supporting `mlx_lm.server`, safetensors conversion, and `mlx-community` models.
* **Sharbh intake status (verified `2026-12-20`):** Auto-discovered optional Apple Silicon `HTTP` **`Interop`** target behind `srx-llm`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--kv-bits 4` / `8` | CLI flag | Quantizes KV cache precision | Tuned via Resource Lease Broker |
| `--max-kv-size` | CLI flag | Caps KV cache length (`8192`) | Prevents macOS swap thrash |
| `--prefill-step-size` | CLI flag | Chunks prompt prefill (`512`) | Bounds peak RAM spikes |
| `HF_HOME` | Env var | Local safetensors weight cache | Offline `AirgapLocal` store |
| `mlx_lm.server` port | HTTP IPC | OpenAI-compatible local endpoint | Auto-discovered by `srx-llm` |

---

## Developer Workflow Analysis

1. **Convert or pull weights:** Developer fetches `mlx-community` `4`-bit safetensors into local `HF_HOME`.
2. **Start `mlx_lm.server`:** User launches server with bounded `--kv-bits 4`, `--max-kv-size 8192`, and `--prefill-step-size 512`.
3. **Auto-discover in `srx-llm`:** Sharbh routes Apple Silicon requests over its `LlmTransport` facade with zero bundled Python.
4. **Coordinate `UMA` leases:** Resource Lease Broker balances memory across `mlx_lm.server`, `srx-voice`, `srx-index`, and Cargo builds.
5. **Fallback cross-platform:** Linux and unconfigured hosts run pure-Rust `mistral.rs` or supervised `llama-server`.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Release `v0.32.2` holds `8,024` GitHub stars with active commits pushed `2026-12-17`.
* **Memory-cap parameters:** Typical `32B` `4`-bit recipes set `--kv-bits 4`, `--max-kv-size 8192`, and `--prefill-step-size 512` to prevent swap paging on `32 GB-48 GB` unified memory.
* **Measured cross-engine table:** Upstream publishes no standardized Sharbh head-to-head table against `mistral.rs` Metal or `llama.cpp` (`Unmeasured` exact tokens/sec and RSS per quantization on M-series chips).

---

## Security Posture, CVEs, and User Pain Points

* **Apple Silicon lock-in:** Cannot run on Linux `x86-64`/`ARM64` workstations, CI runners, or NVIDIA GPU clusters.
* **Python runtime dependency:** Cannot embed inside Sharbh's pure-Rust `srxd` binary or single-file release archives.
* **Non-fused quantized KV prefill:** Older quantized KV paths trade prefill speed for RAM savings, requiring careful `--prefill-step-size` tuning.
* **Unified-memory contention:** Large `mlx_lm.server` heaps share physical RAM with `gpui` rendering, `rustc` builds, and `srx-index` embeddings.
* **Constrained-decoding gap:** Lacks native `llguidance` Rust integration inside `mlx_lm.server` compared to `srx-llm` workers.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v0.32.2` as of `2026-12-20`; unauthenticated localhost HTTP access and weight provenance remain key risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Fast `MIT` single-user decode on Apple Silicon `UMA` (`8,024` stars, `v0.32.2`); `--kv-bits` caps; built-in `LoRA`/`QLoRA` tuning; offline safetensors. |
| **Weaknesses** | macOS Apple Silicon only; Python runtime; lacks native `llguidance` constrained decoding; competes for `UMA` with Cargo builds. |
| **Opportunities** | Auto-discovered local `Interop` server for Mac developers already running `mlx-community` weights (`FF-LLM-001`). |
| **Threats** | Swap thrashing under uncoordinated `UMA` pressure and unsafe unverified third-party weight downloads. |

### Strategic Takeaways

* **SO:** Auto-discover local `mlx_lm.server` endpoints on Apple Silicon behind `srx-llm`'s `LlmTransport` facade (`FF-LLM-001`).
* **WO:** Keep cross-platform pure-Rust defaults on `mistral.rs` and supervised `llama-server` with native `llguidance` (`ADR-0001`, `ADR-0002`).
* **ST:** Coordinate `UMA` budgets through the Resource Lease Broker so builds, `gpui`, and inference stay responsive (`ADR-0004`, `ADR-0008`).
* **WT:** Never bundle Python or macOS-only `MLX` packages inside `srxd` or Linux release builds.

---

## Competitive Positioning and TCO

| Dimension | `mlx-lm` (`MIT` `Interop`) | `vLLM` (CUDA Cluster) | `Sharbh mistral.rs` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` OSS) | `Apache-2.0` (GPU infra) | `MIT` core (`$0`) | Zero license fee |
| **Idle Footprint** | Python server + `UMA` weights | Multi-GPU CUDA server | Native Rust worker | `<50 MB` idle daemon |
| **Offline / Air-Gap** | Full offline (`HF_HOME`) | Local cluster possible | Full `AirgapLocal` | Local-first |
| **Platform Reach** | macOS Apple Silicon only | Linux NVIDIA/AMD GPUs | Linux + macOS portable | Cross-platform |
| **Sharbh Status** | Auto-discovered `Interop` | Separate `Interop` | Built-in Rust path | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Mac AI Developer** | Run `32B` `4`-bit models offline. | Swap thrash during parallel builds. | Zero; keep existing `mlx_lm.server`. | `srx-llm` + Lease Broker. |
| **ML Fine-Tuner** | Run local `QLoRA` on Apple Silicon. | Needs CUDA servers otherwise. | Low; export safetensors/adapters. | External tuner `Interop`. |
| **Linux / CI Engineer** | Keep one portable inference path. | `MLX` fails off macOS. | Zero; use `mistral.rs` default. | Cross-platform Rust core. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local process hijacks server port. | Bind to `127.0.0.1` loopback. | Verify auth token / PID in `srx-llm`. |
| **Tampering** | Modified Hugging Face safetensors. | Hub SHA checksums. | Pin digests inside SBOM manifest. |
| **Repudiation** | Disputed model/adapter output. | Server startup CLI logs. | Record model ID in `VerificationEnvelope`. |
| **Information Disclosure** | Other local user hits HTTP endpoint. | Loopback binding default. | Add local bearer token / UDS check. |
| **Denial of Service** | Unbounded prompt triggers macOS swap. | `--max-kv-size` + `--prefill-step-size`. | Coordinate RAM via Lease Broker. |
| **Elevation of Privilege** | Unsafe Python pickle checkpoint load. | Safetensors default format. | Refuse `.pkl` checkpoints outright. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **macOS swap thrash under load** | High | High | Frozen IDE and builds | Memory pressure alert | Enforce `--kv-bits 4` + Lease Broker. |
| **Missing `llguidance` grammar check** | Medium | High | Malformed tool-call JSON | Schema parse failure | Retry or route to `mistral.rs`. |
| **Cross-platform CI incompatibility** | Medium | High | Linux build/test failure | OS target check | Keep `MLX` optional macOS-only. |
| **Python venv breakage on update** | Medium | Medium | `mlx_lm.server` crash | Health probe fail | Fallback to pure-Rust worker. |
| **Malicious pickle model file** | Critical | Low | Local code execution | Format policy check | Allow safetensors only. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | macOS Apple Silicon (`32 GB` to `128 GB` UMA) AI developers and local ML researchers who serve or LoRA-tune open weights offline. |
| **Positioning & Messaging** | Apple's `MIT` unified-memory LLM inference and `LoRA`/`QLoRA` toolkit (`ml-explore/mlx-lm`, `v0.32.2`) that runs Metal kernels with zero PCIe copies. |
| **Distribution & Acquisition Channels** | Official Apple `ml-explore/mlx-lm` GitHub (`8,039` stars), PyPI (`mlx_lm.server`, `mlx_lm.lora`, `mlx_lm.convert`), `ml-explore.github.io/mlx/`, and `mlx-community` weights. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source Python/Metal toolkit (`$0`) for local Apple Silicon developer adoption with zero software fee (`Undisclosed` hardware pull-through). |
| **Sales Motion & Adoption Loop** | Mac users pull `4`-bit `mlx-community` safetensors into `HF_HOME`, launch `mlx_lm.server` with `--kv-bits 4`, and connect IDEs via `/v1/chat/completions`. |
| **Ecosystem, Partnerships & Moats** | First-party Apple `MLX` unified-memory integration, huge `mlx-community` pre-quantized catalog, and built-in `--kv-bits`/`--max-kv-size` memory caps. |
| **Retention, Expansion & Risks** | Strict macOS Apple Silicon lock-in (zero Linux/NVIDIA CI), Python dependency, missing `llguidance` grammar decoding, and `UMA` swap contention limit portability. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Auto-discover local `mlx_lm.server` ports on Apple Silicon behind `srx-llm`'s `LlmTransport` facade (`FF-LLM-001`) as an opt-in macOS `Interop` accelerator.
* **Zero-lock-in land-and-expand:** Coordinate `MLX` `UMA` budgets with `srx-voice`, `srx-index`, `gpui`, and Cargo via the Resource Lease Broker (`ADR-0004`, `ADR-0005`, `ADR-0008`). Enforce safetensors digests, and keep cross-platform defaults on `mistral.rs` (`llguidance`) and `llama-server` (`ADR-0001`–`ADR-0003`, `ADR-0006`, `ADR-0007`).
* **Boundary messaging:** Never bundle Python or macOS-only `MLX` packages inside `srxd`, so `mlx-lm` stays strictly optional for Mac users who run it locally.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Strong `MIT`-licensed single-user decode speed and local `LoRA`/`QLoRA` tuning on Apple Silicon unified memory, plus granular `--kv-bits` caps.

### How Sharbh Outperforms or Uses It

* **Auto-discovered macOS `Interop`:** `srx-llm` detects a local `mlx_lm.server` on Apple Silicon and routes calls through its `LlmTransport` facade with zero Python bundled inside Sharbh (`ADR-0001`, `ADR-0006`, `FF-LLM-001`).
* **Unified Resource Lease Broker:** Balances unified-memory budgets across `MLX`, `srx-voice`, `srx-index`, and Cargo builds so macOS stays responsive (`ADR-0004`, `ADR-0005`, `ADR-0008`).
* **Cross-platform pure-Rust default:** Keeps core inference portable across Linux and macOS through `mistral.rs` and supervised `llama-server` (`ADR-0002`, `ADR-0003`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Coupling Sharbh's cross-platform Rust core to Python or macOS-only `MLX` dependencies.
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

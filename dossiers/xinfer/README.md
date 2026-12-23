# xInfer

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [guoqingbao/xinfer](https://github.com/guoqingbao/xinfer) *(formerly `guoqingbao/vllm.rs`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (`Candle` backend, CUDA/Metal, `< 5,000`-line core scheduler/attention, optional PyO3 and `xinfer-ai` npm wrapper)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **xInfer** (`guoqingbao/xinfer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `guoqingbao/xinfer` | SPDX `MIT` | release `v0.14.8` | stars `364` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `xinfer` binary with model path, GPU selector (`--d 0,1`), KV cache flags, and speculative flags. |
| **TUI** | None | Console logs only; interactive chat runs in `--ui-server` web mode. |
| **Desktop GUI** | None | No standalone native desktop application. |
| **IDE** | Indirect | OpenAI and Anthropic HTTP endpoints on `:8000/v1/` serve external editors. |
| **Web** | Full | Optional `--ui-server` launches a built-in chat web UI on port `8001`. |
| **Mobile** | None | Targets GPU workstations and servers (Linux/Windows CUDA, macOS Metal). |
| **Tablet** | None | No native tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **KV cache compression:** `--kvcache-dtype fp8|turbo8|turbo4|turbo3` enables TurboQuant (`2.6x`–`4.7x` compression).
* **MoE expert offload:** `XINFER_MOE_OFFLOAD=0.2` (or `auto`) moves inactive CUDA MoE experts to host RAM.
* **Speculative decoding:** `--num-speculative-tokens` enables MTP heads; `--draft-model` pairs an external DFlash2 drafter.
* **API wrappers:** Ships optional Python (`xinfer.server`, `xinfer.chat`) and npm (`npm install -g xinfer-ai`) packages.

---

## Core Concepts and Technical Mechanisms

`xInfer` (`v0.14.8`, `MIT`, `364` stars) is a Rust LLM inference server with zero Python or PyTorch runtime dependencies.

* **Compact Rust core:** Keeps core request scheduling and attention dispatch under `5,000` lines of Rust using the `Candle` tensor backend (`--m` model path or Hugging Face ID).
* **Multi-backend execution:** Targets CUDA (`--d 0,1` with NCCL TP, FlashAttention, FlashInfer, and CUDA Graphs) on Linux/Windows and Metal on macOS.
* **TurboQuant KV cache:** Compresses KV cache tensors via `--kvcache-dtype` using `fp8` (`2x`), `turbo8` (`2.6x`), `turbo4` (`3.7x`), and `turbo3` (`4.7x`).
* **Legacy GPU NVFP4 path:** Runs NVFP4 weights and low-bit KV cache on NVIDIA V100 (`SM70+`) GPUs without hardware FP4 units.
* **Continuous batching and prefix reuse:** Shares KV prefix blocks across concurrent requests and supports PD disaggregation.
* **CUDA MoE expert offload:** Keeps a configured fraction of experts on GPU while host RAM stores remaining experts (`XINFER_MOE_OFFLOAD=0.2` or `auto`).
* **Multi-token prediction (MTP):** Supports built-in MTP heads (`--num-speculative-tokens`) and external DFlash2 draft models (`--draft-model`).
* **OpenAI and Anthropic APIs:** Serves chat, embeddings, tokenizer endpoints, structured outputs, and MCP tool calls on `:8000/v1/`.
* **Integrated web UI:** Exposes a browser chat interface on `:8001` when `--ui-server` is set.
* **Optional Python and npm wrappers:** Provides a PyO3 wheel (`xinfer.server`, `xinfer.chat`) and `xinfer-ai` npm package without requiring PyTorch in the hot path.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (http.rs)"] -.->|"OpenAI HTTP Interop (:8000/v1)"| Api["xInfer Server (v0.14.8)"]
    Api --> Ui["Optional --ui-server (:8001)"]
    Api --> Sched["Rust Scheduler (under 5,000 LOC)"]
    Sched --> Kv["TurboQuant KV (fp8 / turbo8 / turbo4 / turbo3)"]
    Sched --> Spec["MTP / DFlash2 Speculative Decode"]
    Sched --> Back["CUDA Graphs / FlashInfer | Metal"]
```

---

## Release Notes and Feature Evolution

* **`v0.14.8` (published `2026-12-12`, pushed `2026-12-22`, `364` stars, `MIT`):** Active release with TurboQuant (`fp8`/`turbo8`/`turbo4`/`turbo3`), V100 NVFP4 support, CUDA MoE expert offload, MTP/DFlash2, MCP tool calling, and built-in `--ui-server`.
* **Naming note:** Evolved from `guoqingbao/vllm.rs` into the unified `guoqingbao/xinfer` repository with npm and PyO3 wrappers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--m <id-or-path>` | CLI | Loads Hugging Face ID or local path | Local path only under airgap |
| `--d 0,1` | CLI | Selects CUDA GPU indices (NCCL TP) | Multi-GPU workstation target |
| `--kvcache-dtype` | CLI | Default `BF16`; `fp8`/`turbo8`/`turbo4`/`turbo3` | Benchmarks inform future `kv.rs` |
| `XINFER_MOE_OFFLOAD` | Env var | CUDA fraction (`0.2` or `auto`) | External MoE workstation option |
| `--num-speculative-tokens` | CLI | Enables MTP or DFlash2 drafting | Optional server-side acceleration |
| `--draft-model <path>` | CLI | External DFlash2 draft model | External server flag |
| `--ui-server` | CLI | Starts chat web UI on `:8001` | Not used inside Sharbh ADE |

---

## Developer Workflow Analysis

1. **Install or build:** Operator installs `xinfer-ai`, builds from Cargo source, or installs the PyO3 wheel.
2. **Select KV mode:** Engineer sets `--kvcache-dtype turbo4` to stretch context memory on 24–32 GB GPUs.
3. **Launch server:** Team runs `xinfer --m <model-path>` exposing OpenAI/Anthropic endpoints on `:8000/v1/`.
4. **Connect Sharbh:** Developer routes optional LAN/workstation requests over TLS `Interop` while keeping `srx-llm-local` as the pure-Rust local path.
5. **Tune MoE offload:** Workstation operators set `XINFER_MOE_OFFLOAD=auto` for large CUDA MoE checkpoints.

---

## Empirical Metrics and Benchmarks

* **Upstream self-reported CUDA decode (no MTP, V100/A100/Hopper/RTX 5090):** `197.29 tok/s` (`Qwen3-30B-A3B` NVFP4 on RTX 5090), `193.67 tok/s` (`Ministral-3-3B` ISQ), `161.60 tok/s` (`DeepSeek-R1-0528-Qwen3-8B` Q4_K_M), `133.10 tok/s` (`Llama-3.1-8B` ISQ), `55.65 tok/s` (`QwQ-32B` Q4_K_M).
* **Sharbh independent parity vs `srx-llm-local`:** `Unmeasured` inside Sharbh's 16 GiB Apple Silicon streaming harness.
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's benchmark suite.
* **GitHub traction:** `364` stars on `guoqingbao/xinfer` (`MIT`), release `v0.14.8`, pushed `2026-12-22`.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded as of `2026-12-23`.
* **Built-in web UI and MCP:** `--ui-server` (`:8001`) and built-in MCP tool loops expand attack surface if exposed beyond loopback.
* **Small maintainer scale:** `364` stars increases maintenance risk compared to `llama.cpp`, `vLLM`, or `mistral.rs`.
* **Unverified self-reports:** High headline tok/s numbers target discrete CUDA GPUs (up to RTX 5090) and need independent 16 GiB laptop checks.

---

## Architectural Trade-offs and Limitations

* **TurboQuant quality vs RAM:** Aggressive `turbo3` (`4.7x`) compression stretches context length but trades precision and adds GPU kernel complexity.
* **CUDA-first advanced features:** MoE expert offloading, FlashInfer, and `turbo3` target NVIDIA CUDA (`SM70+`), leaving Apple Silicon with a smaller subset.
* **Port `8000` overlap:** Default `:8000` collides with `vllm`, `oMLX`, and `uzu`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `MIT` Rust core (`< 5,000` LOC), zero Python runtime, TurboQuant KV compression, V100 NVFP4, MoE offload, and MTP/DFlash2. | Small community (`364` stars), CUDA-heavy optimization skew, bundled web UI/MCP surface, and unverified Apple Silicon laptop parity. |
| **Opportunities** | **Threats** |
| High value as a pure-Rust reference for quantized KV cache designs (`turbo4`/`turbo8`) inside `srx-llm`'s `kv.rs`. | `mistral.rs`, `vLLM`, `SGLang`, and `llama.cpp` hold larger contributor bases and production deployments. |

* **Strategic takeaway:** `xInfer` proves compact Rust serving with aggressive KV compression; Sharbh keeps `srx-llm-local` isolated and `#![forbid(unsafe_code)]` while treating `xInfer` as optional `Interop`.

---

## Competitive Positioning and TCO

| Dimension | `xInfer` (`v0.14.8`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Core runtime | Rust + CUDA/Metal kernels | Pure-Rust `Candle` + `gqa.rs` + `kv.rs` |
| KV compression | `fp8` / `turbo8` / `turbo4` / `turbo3` | Volatile `F16`/`F32` two-slot `KvArena` |
| Web UI / MCP | Bundled `:8001` UI + MCP loops | Headless worker (`Cedar` owns MCP) |
| Speculative decode | MTP + DFlash2 external drafter | Deferred pending Metal gate |
| 16 GiB parity | `Unmeasured` | Passed 60 s idle + 180 s active soak |

* **Operational TCO:** Keeping `xInfer` as external `Interop` avoids CUDA/NCCL build baggage inside Sharbh while preserving a clean upgrade path for multi-GPU workstations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Single-GPU workstation engineer:** Wants `30B` MoE models with long context on 24–32 GB NVIDIA GPUs without Python venvs.
* **Legacy V100 operator:** Needs NVFP4 and compressed KV cache on older `SM70` hardware.
* **Security-conscious ADE team:** Needs headless `#![forbid(unsafe_code)]` inference with zero bundled web admin UI or MCP tool loops.
* **Switching costs:** Low; OpenAI/Anthropic HTTP compatibility keeps migration friction low across `xInfer`, `mistral.rs`, and `srx-llm-local`.

---

## STRIDE Threat Model

| Category | Risk in `xInfer` (`v0.14.8`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue listener claims port `8000` | Require TLS pinning and keyring tokens |
| **Tampering** | Remote Hugging Face ID pull mutates model | Require local SHA-256 `WeightCasStore` paths |
| **Repudiation** | Missing link between request and KV mode | Log route, model, and cache metadata in `srx-audit.db` |
| **Information Disclosure** | Exposed `:8001` web UI leaks chat history | Disable `--ui-server` and reject LAN plaintext HTTP |
| **Denial of Service** | Unbounded batch or MoE offload thrashes RAM | Bound concurrency inside `srxd` leases |
| **Elevation of Privilege** | Server-side MCP loop bypasses ADE policy | Keep `Cedar` and `AgentPolicyGate` sole tool boundary |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| `turbo3` accuracy drop on code | Broken tool JSON | Medium | Eval failure | Fall back to `fp8` or `F16` KV |
| NCCL or CUDA version mismatch | Server fails to start | Medium | Startup error | Keep `xInfer` external `Interop` |
| Port `8000` collision | Misrouted traffic | Low | Probe check | Bind explicit non-colliding port |
| Pre-1.0 CLI flag churn (`v0.14.8`) | Wrapper breaks | Low | CI test | Target standard OpenAI/Anthropic REST |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual GPU engineers and small teams on NVIDIA V100/RTX 5090 workstations. |
| **Positioning & Messaging** | Delivers zero-Python Rust serving with TurboQuant KV compression and fast CUDA decode. |
| **Distribution & Acquisition Channels** | GitHub (`guoqingbao/xinfer`, `364` stars), npm (`xinfer-ai`), and optional PyO3 wheel. |
| **Pricing, Packaging & Monetization** | Free `MIT` open source (`$0`); commercial support is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve install paired with single-command `--ui-server` and published RTX 5090 speed tables. |
| **Ecosystem, Partnerships & Moats** | Compact `< 5,000`-line Rust core, TurboQuant KV support, and legacy V100 NVFP4 coverage. |
| **Retention, Expansion & Risks** | Modest community size (`364` stars) and rapid iteration against `vLLM`/`SGLang`/`mistral.rs`. |

### Sharbh Counter-GTM Playbook

* **Optional external `Interop`:** Connect user-managed `xInfer` servers over OpenAI/Anthropic HTTPS without adding CUDA/NCCL deps (`ADR-0011`).
* **Pure-Rust `#![forbid(unsafe_code)]` default:** Run `srx-llm-local` (`gqa.rs`, `kv.rs`) cleanly on 16 GiB laptops under `MIT` core (`ADR-0006`).
* **Policy-owned tool execution:** Refuse server-side MCP execution loops inside inference workers.

---

## How Sharbh Surpasses or Uses This

### What Makes `xInfer` Effective Today

* Reached `v0.14.8` (`364` stars, `MIT`) with a compact `< 5,000`-line Rust core, TurboQuant KV cache compression, legacy V100 NVFP4, CUDA MoE offloading, and MTP/DFlash2 decoding.

### How Sharbh Outperforms or Uses It

* **Optional workstation `Interop`:** Routes GPU workstation traffic over OpenAI-compatible HTTP/TLS without pulling CUDA toolchains into Sharbh (`ADR-0011`).
* **Clean-room KV roadmap reference:** TurboQuant informs future optional quantized KV cache experiments inside `crates/srx-llm/src/kv.rs` (`FF-LLM-001`).
* **Hard policy boundary:** Keeps `MIT` core governance (`ADR-0006`), `Cedar` tool control, and zero bundled web admin UIs.

### Structural Weaknesses Sharbh Refuses to Inherit

* Server-side MCP tool execution loops that bypass `AgentPolicyGate` and `Cedar`.
* Embedded `--ui-server` browser surfaces inside headless inference workers.
* CUDA-only optimization assumptions on 16 GiB unified-memory developer laptops.

---

## Primary Sources

* [guoqingbao/xinfer Repository (MIT)](https://github.com/guoqingbao/xinfer)
* [guoqingbao/xinfer Releases](https://github.com/guoqingbao/xinfer/releases)
* [guoqingbao/xinfer README](https://github.com/guoqingbao/xinfer/blob/main/README.md)

---

## Cross-References

* [uzu Dossier](../uzu/README.md)
* [Infire Dossier](../infire/README.md)
* [mistral.rs Dossier](../mistral-rs/README.md)
* [vLLM Dossier](../vllm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

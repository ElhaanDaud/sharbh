# vLLM

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [vllm-project/vllm](https://github.com/vllm-project/vllm)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Python** + **CUDA / ROCm** (**V1 engine**, **PagedAttention**, continuous batching, `xgrammar`, `llguidance`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **vLLM** (`vllm-project/vllm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vllm-project/vllm` | SPDX `Apache-2.0` | release `v0.35.0` | stars `99,253` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

vLLM (`vllm-project/vllm`) is the standard `Apache-2.0` high-throughput multi-GPU LLM serving engine combining the **V1 engine**, **PagedAttention** KV-cache virtualization, and continuous batching behind an OpenAI-compatible HTTP server (`vllm serve`).

* **V1 engine architecture (`v0.35.0`):** Optimizes prefill and decode scheduling across modern accelerators including NVIDIA Hopper/Blackwell and AMD `MI355X`.
* **PagedAttention KV virtualization:** Partitions KV caches into non-contiguous fixed-size memory blocks, cutting fragmentation and boosting parallel agent batch density.
* **Continuous batching:** Schedules incoming prompts and token decodes at iteration granularity rather than waiting for full request batches to drain.
* **Prefix caching:** Shares identical KV-cache blocks across requests sharing static system prompts or repository maps—ideal for multi-agent coding fleets.
* **Built-in structured decoding:** Enables constrained JSON Schema, regex, and grammar outputs by default via **`xgrammar`** and **`llguidance`** (`guidance`).
* **`v0.35.0` backend cleanup:** Removed legacy `lm-format-enforcer` in `v0.35.0`; configs using `--structured-outputs-config.backend` must target `auto`, `xgrammar`, or `guidance`.
* **Tensor & pipeline parallelism:** Shards large coding models cleanly across multi-GPU Linux nodes using `NCCL` collectives.
* **OpenAI-compatible API server (`vllm serve`):** Exposes `/v1/chat/completions`, `/v1/completions`, `response_format` (`json_schema`), and tool calling out of the box.
* **Quantization ecosystem:** Runs `FP8`, `AWQ`, `GPTQ`, `INT4`, and quantized KV caches to fit larger models on shared team servers.
* **Wide hardware targeting:** Supports NVIDIA `CUDA`, AMD `ROCm` (`MI355X`), and specialized cluster accelerators beyond single-user laptops.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `vllm serve <model>` and benchmark/eval CLI utilities. |
| TUI | Not shipped | Server logs and Prometheus metrics only. |
| Desktop GUI | Not shipped | Data-center/LAN GPU server engine. |
| IDE | Client target | Editors and agents connect via OpenAI-compatible HTTP URLs. |
| Web | API / metrics | OpenAI HTTP server and `/metrics` Prometheus endpoint; no built-in IDE UI. |
| Mobile | Not shipped | No mobile client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Structured-output flags:** `--structured-outputs-config.backend` (values `auto`, `xgrammar`, `guidance`; `lm-format-enforcer` removed in `v0.35.0`) and legacy `--guided-decoding-backend`.
* **Payload constraints:** Accepts standard `response_format` (`json_schema`) plus extended `guided_json`, `guided_regex`, `guided_choice`, and `guided_grammar`.
* **Scaling flags:** `--tensor-parallel-size`, `--max-model-len`, `--gpu-memory-utilization`, and `--enable-prefix-caching`.

---

## Architecture

```mermaid
flowchart LR
    Fleet["Sharbh Team / Burst Agents (srx-llm)"] --> Proxy["Host Egress Proxy (LAN/VPN-Mesh)"]
    Proxy --> API["vllm serve (OpenAI HTTP v0.35.0)"]
    API --> V1["V1 Engine Scheduler & Prefix Cache"]
    V1 --> PA["PagedAttention KV Block Manager"]
    V1 --> SD["Structured Decoding (xgrammar / llguidance)"]
    PA --> GPUs["Multi-GPU CUDA (Hopper/Blackwell) / ROCm (MI355X)"]
```

---

## Release Notes and Feature Evolution

* **`v0.35.0` (`pushed 2026-12-20`, `99,175` stars, `Apache-2.0`):** Advances the V1 engine for Hopper/Blackwell and AMD `MI355X`, optimizes PagedAttention prefix caching, and removes legacy `lm-format-enforcer` in favor of `auto`, `xgrammar`, and `guidance` (`llguidance`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Endpoint | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Server startup** | `vllm serve <model>` | OpenAI-compatible HTTP server | `LAN/VPN-Mesh` `LlmTransport` |
| **Structured backend** | `--structured-outputs-config.backend` | `auto`, `xgrammar`, `guidance` (`lm-format-enforcer` removed) | Constrained tool-call decoding |
| **Parallelism & context** | `--tensor-parallel-size`, `--max-model-len`, `--gpu-memory-utilization` | Scales KV blocks across cluster GPUs | Team burst pool capacity |
| **Prefix caching** | `--enable-prefix-caching` | Shares static system/repo-map KV blocks | Monotonic prompt prefix pinning |
| **Auth & telemetry** | `--api-key`, `/metrics` | Bearer auth and Prometheus scrape endpoint | Host egress proxy secret injection |

---

## Developer Workflow Analysis

1. **Launch cluster node:** Operator runs `vllm serve` on multi-GPU Linux hardware with `--enable-prefix-caching` and `--api-key`.
2. **Route burst traffic:** Sharbh sends team requests over `LlmTransport` through the host egress proxy.
3. **Constrain outputs:** Requests apply `response_format` JSON schemas backed by `xgrammar` or `llguidance`.
4. **Watch KV saturation:** Operator tracks queue depth and KV block utilization through `/metrics`.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v0.35.0` holds `99,175` GitHub stars with daily commits pushed `2026-12-20`.
* **Measured throughput note:** vLLM V1 publishes accelerator-specific prefill/decode curves for Hopper/Blackwell and `MI355X`; Sharbh records exact cluster tokens/sec per deployment (`unmeasured` single-laptop baseline since vLLM targets dedicated GPU servers).
* **Migration milestone:** `v0.35.0` removed `lm-format-enforcer` (`0` support remaining), consolidating strictly on `xgrammar` and `llguidance`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy Python/CUDA server footprint:** Multi-gigabyte container images and dedicated Linux GPU drivers make vLLM unsuitable for solo laptops or macOS Apple Silicon.
* **Fast breaking flag churn:** CLI flags and structured-decoding backends shift rapidly (e.g., `lm-format-enforcer` removal in `v0.35.0`).
* **Startup & compilation delay:** Model weight loading and CUDA graph capture add tens of seconds to minutes of cold boot latency.
* **Auth & network exposure:** Default HTTP servers require explicit `--api-key` or reverse-proxy mTLS inside team LAN/VPN segments.
* **Cluster operations overhead:** Shared multi-GPU deployments require Prometheus monitoring, capacity planning, and container upgrades.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-source `Apache-2.0` engine (`v0.35.0`, `99,175` stars), V1 scheduler, `PagedAttention`, prefix caching, `NCCL` multi-GPU sharding, and built-in `xgrammar`/`llguidance`. |
| **Weaknesses** | Heavy Python/CUDA container footprint, long cold-boot CUDA graph capture, fast breaking flag churn (`lm-format-enforcer` removed in `v0.35.0`), and cluster ops overhead. |
| **Opportunities** | Connect team burst pools over `LAN/VPN-Mesh` via `LlmTransport` while pinned Sharbh prompt prefixes maximize vLLM prefix-cache reuse. |
| **Threats** | Rapid CLI churn breaks hardcoded scripts; unauthenticated server ports expose shared cluster GPUs when deployed without `--api-key` or mTLS. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`vLLM`** | `Apache-2.0` (`$0` software license) | Shared multi-GPU team servers (`CUDA`, `ROCm`, `MI355X`) and parallel agent fleets. | Dedicated Linux GPU infrastructure, containers, and Prometheus ops (`Undisclosed` cloud bill). |
| **`llama.cpp` (`llama-server`)** | `MIT` (`$0` software license) | Consumer laptop `GGUF` inference across `Metal`, `Vulkan`, `CUDA`, and CPU. | Lower multi-tenant cluster throughput than `PagedAttention`. |
| **`Ollama`** | `MIT` (`$0` software license) | Fast local developer onboarding with `Modelfile` UX. | Single-node daemon without `NCCL` multi-GPU sharding. |
| **Cloud Frontier APIs** | Proprietary (per-token billing) | Zero GPU operations and peak reasoning quality. | Recurring egress cost and source-code transmission outside private LAN. |

* **Infrastructure TCO:** Software is free (`Apache-2.0`), while hardware costs depend on dedicated Hopper/Blackwell or `MI355X` nodes (`Undisclosed` cluster pricing). Single-laptop throughput remains `Unmeasured` because vLLM targets servers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / ML Ops Engineer:** Operates `vllm serve` on multi-GPU Linux nodes with `--tensor-parallel-size`, `--api-key`, and `/metrics` Prometheus alerts.
* **Parallel Agent Fleet Operator:** Shares identical system prompts and repo maps across agents via `--enable-prefix-caching`.
* **Enterprise Privacy Team:** Keeps proprietary coding traffic inside private `LAN/VPN-Mesh` segments rather than public cloud APIs.
* **Switching costs:** Low for Sharbh client configs via OpenAI-compatible `LlmTransport`; moderate for cluster operators migrating flags across releases (`v0.35.0` removed `lm-format-enforcer`).

---

## STRIDE Threat Model

| Threat | Mechanism in `vLLM` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue LAN host impersonates the team `vllm serve` URL. | Require mTLS or verified reverse-proxy endpoints inside the host egress proxy. |
| **Tampering** | Malicious prompt payload exploits legacy guided-decoding parsers or altered weights. | Restrict `--structured-outputs-config.backend` to `auto`, `xgrammar`, or `guidance` and pin server images. |
| **Repudiation** | Shared API key obscures which agent or user exhausted cluster tokens. | Tag outbound requests at Sharbh's credential-injecting host egress proxy. |
| **Information Disclosure** | Missing `--api-key` exposes open inference endpoints across team LANs. | Require bearer auth injection through the egress proxy; never embed raw keys in worktrees. |
| **Denial of Service** | Oversized `--max-model-len` prompts starve `PagedAttention` KV blocks for peer agents. | Apply per-agent token budgets and monitor queue saturation on `/metrics`. |
| **Elevation of Privilege** | Container escape or untrusted Python model code (`trust_remote_code`) runs on GPU nodes. | Treat vLLM as external `Interop`; never run unvetted Python model loaders inside Sharbh hosts. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Startup failure from removed `lm-format-enforcer` flag** | Medium | Medium | Config validation and server exit log | Migrate `--structured-outputs-config.backend` to `auto`, `xgrammar`, or `guidance`. |
| **KV-block exhaustion under burst fleet load** | High | Medium | `/metrics` queue depth and KV utilization alerts | Throttle concurrent `srx-llm` requests and pin static prompt prefixes for cache reuse. |
| **Cold-boot delay during CUDA graph capture** | Medium | High | Health-check timeout in `LlmTransport` | Keep warm server pools running independently of local ADE restarts. |
| **Unauthenticated LAN endpoint exposure** | High | Low | Operator audit and proxy policy check | Mandate `--api-key` plus reverse-proxy mTLS on every `LAN/VPN-Mesh` node. |
| **Client expects vLLM on macOS Apple Silicon** | Low | Medium | `srx doctor` platform probe | Route solo local workloads to `mistral.rs`, `llama-server`, or `mlx-lm`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, ML Ops teams, and enterprise privacy groups who operate shared multi-GPU Linux inference clusters (`CUDA` and `ROCm`). |
| **Positioning & Messaging** | Positions `vLLM` (`v0.35.0`, `99,253` stars) as the `Apache-2.0` high-throughput serving engine for parallel agent fleets via V1 scheduling and `PagedAttention`. |
| **Distribution & Acquisition Channels** | Distributes via `vllm-project/vllm`, container images, and PyPI behind an OpenAI-compatible `vllm serve` HTTP API and `/metrics` Prometheus endpoint. |
| **Pricing, Packaging & Monetization** | Ships free under `Apache-2.0`; total cost stems from dedicated Hopper, Blackwell, or `MI355X` GPU server infrastructure (`Undisclosed` cluster bill). |
| **Sales Motion & Adoption Loop** | Lands via drop-in `/v1/chat/completions` compatibility, then expands across team fleets via `--enable-prefix-caching` and `xgrammar`/`llguidance` schemas. |
| **Ecosystem, Partnerships & Moats** | Anchors an open ecosystem across NVIDIA `CUDA`, AMD `ROCm` (`MI355X`), `NCCL` multi-GPU sharding, and default structured-output grammar backends. |
| **Retention, Expansion & Risks** | Retains fleets via KV prefix-cache density; risks include heavy containers, cold-boot delays, breaking flag churn (`lm-format-enforcer` removal), and open LAN ports. |

### Sharbh Counter-GTM Playbook

* Expose `vllm serve` strictly as an optional `LAN/VPN-Mesh` `Interop` burst target behind `srx-llm` and `LlmTransport` rather than bundling Python or CUDA stacks into Sharbh.
* Let solo laptops run zero-bloat local inference on `mistral.rs`, `llama-server`, or `mlx-lm`, while teams route burst workloads to `vllm` with pinned prompt prefixes for cache hits.
* Require `--api-key`, reverse-proxy mTLS, and host egress secret injection on every `vLLM` endpoint while keeping unvetted Python model loaders outside `MIT` Sharbh hosts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Industry-standard `Apache-2.0` high-throughput serving engine maximizing parallel multi-agent token density via `PagedAttention`, prefix caching, and `xgrammar`/`llguidance`.

### How Sharbh Outperforms or Uses It

* **Optional `LAN/VPN-Mesh` `Interop`:** `srx-llm` routes team burst workloads to operator-managed `vllm serve` endpoints behind Sharbh's single `LlmTransport` facade and credential-injecting proxy.
* **Shared prefix-cache discipline:** Sharbh pins static repo maps and rules in prompt prefixes specifically to maximize vLLM prefix-cache reuse.
* **Zero laptop bloat:** Solo offline laptops run `mistral.rs`, `llama-server`, or `mlx-lm` with zero Python/CUDA server footprint.

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding Python/CUDA serving stacks inside local desktop release archives.
* Assuming dedicated NVIDIA/AMD GPU servers for single-developer offline ADE workflows.

---

## Primary Sources

* [vllm-project/vllm GitHub repository](https://github.com/vllm-project/vllm)
* [vLLM official documentation](https://docs.vllm.ai)
* [vLLM structured outputs documentation](https://docs.vllm.ai/en/latest/features/structured_outputs.html)
* [vLLM v0.35.0 release notes](https://github.com/vllm-project/vllm/releases/tag/v0.35.0)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A, Section 17.2)
* [XGrammar Dossier](../xgrammar/README.md)
* [llguidance Dossier](../llguidance/README.md)
* [Design Directory Index](../README.md)

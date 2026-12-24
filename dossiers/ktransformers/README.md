# KTransformers

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [kvcache-ai/ktransformers](https://github.com/kvcache-ai/ktransformers) *(`ktransformers.net`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python + C++/CUDA** heterogeneous CPU/GPU MoE inference & SFT/LoRA engine (**AVX-512 / AMX**, **SGLang** integration)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KTransformers** (`kvcache-ai/ktransformers`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kvcache-ai/ktransformers` | SPDX `Apache-2.0` | release `v0.7.3` | stars `19,809` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Python CLI and `config.yaml`-driven serving scripts (`pip install "ktransformers[sft]"` for training). |
| **TUI** | None | Logs output to stdout only. |
| **Desktop GUI** | None | Headless workstation/server runtime. |
| **IDE** | Indirect | Editors and agents connect over OpenAI-compatible HTTP endpoints (default port `10002`). |
| **Web** | Partial | Local HTTP API server; no standalone browser IDE client. |
| **Mobile** | None | Requires high-memory x86/GPU workstation or server hardware. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Long-context mode:** `mode: "long_context"` in `config.yaml` enables extended context execution up to large window limits.
* **Prefill chunking:** `chunk_size` (example `4096`) bounds transient memory spikes during long prompt ingestion.
* **GPU window pin:** `local_windows_len` restricts how much KV cache stays strictly on GPU VRAM while older state spills to host RAM.
* **CPU thread tuning:** `threads_num` pins host CPU execution workers across `AVX-512` and Intel `AMX` cores.
* **Fine-tuning extra:** `pip install "ktransformers[sft]"` pulls optional `LlamaFactory` integration for low-VRAM SFT/LoRA runs.

---

## Core Concepts and Technical Mechanisms

* **Heterogeneous CPU/GPU MoE split:** Places cold Mixture-of-Experts (`MoE`) weights in high-capacity host DRAM while keeping hot MLA/KV layers and prefill on GPU VRAM.
* **Frontier local models:** Targets massive open-weight architectures including `DeepSeek-V3`, `DeepSeek-R1`, `Qwen`, and `GLM` on single-node GPU workstations.
* **Intel `AMX` and `AVX-512` kernels:** Executes quantized CPU experts with symmetric group-wise quantization and cache-line-aligned sub-matrix layouts.
* **SGLang prefill integration:** Pairs with `SGLang` for fast GPU prefill phases while CPU kernels compute sparse routed experts.
* **Long-context sliding KV:** Manages `max_seq_len` and `local_windows_len` to run large contexts under finite GPU VRAM.
* **Prefill chunk control:** Splits long inputs with `chunk_size` (example `4096`) to cap intermediate activation memory.
* **Native SFT and LoRA:** Supports low-VRAM fine-tuning alongside inference through optional `LlamaFactory` backend extras (`ktransformers[sft]`).
* **OpenAI-compatible serving:** Exposes HTTP endpoints on default port `10002` for agent and editor integration.
* **YAML configuration schema:** Centralizes engine mode, thread count, sequence limits, and cache sizing in `config.yaml`.
* **Why Sharbh uses it as Interop:** Workstation and cluster teams serving `DeepSeek-V3`/`R1` over `10002` connect optionally via `probe.rs` while Sharbh keeps laptop defaults pure Rust.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (probe.rs / http.rs)"] -.->|"Port 10002 HTTP Interop"| Api["KTransformers API (:10002)"]
    Api --> Cfg["config.yaml (long_context / chunk_size / threads_num)"]
    Cfg --> Gpu["GPU VRAM (MLA / KV / SGLang Prefill)"]
    Cfg --> Cpu["Host RAM + CPU (AVX-512 / AMX MoE Experts)"]
    Gpu --> Out["Frontier MoE (DeepSeek-V3/R1 / Qwen / GLM)"]
    Cpu --> Out
```

---

## Release Notes and Feature Evolution

* **`v0.7.3` (pushed `2026-12-22`, verified `2026-12-23`, `19,809` stars, `Apache-2.0`):** Active pre-1.0 heterogeneous MoE serving and fine-tuning release delivering `AVX-512`/`AMX` CPU kernels, `SGLang` integration, `long_context` KV splitting, and `ktransformers[sft]` LoRA support.
* **Heterogeneous hardware focus:** Tracks rapid adoption of sparse MoE coding models that exceed consumer GPU VRAM capacity.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `mode: "long_context"` | `config.yaml` | Enables extended context execution | External server profile |
| `chunk_size` | `config.yaml` | Prefill chunk tokens (e.g. `4096`) | Mirrors `srx-llm` chunked prefill |
| `max_seq_len` | `config.yaml` | Maximum KV cache sequence length | External capacity metadata |
| `local_windows_len` | `config.yaml` | KV portion pinned in GPU VRAM | External workstation setting |
| `threads_num` | `config.yaml` | Dedicated CPU worker threads | External NUMA/CPU tuning |
| Default port `10002` | HTTP API | OpenAI-compatible listener | Fingerprinted by `probe.rs` |
| `pip install "ktransformers[sft]"` | Package extra | Enables `LlamaFactory` SFT/LoRA | Outside Sharbh runtime scope |

---

## Developer Workflow Analysis

1. **Provision workstation:** Engineer prepares an x86 host with `AVX-512`/`AMX`, large host DRAM, and one or more CUDA GPUs.
2. **Configure YAML:** Operator writes `config.yaml` setting `mode`, `chunk_size`, `max_seq_len`, `local_windows_len`, and `threads_num`.
3. **Launch server:** Team starts KTransformers exposing port `10002` (optionally paired with `SGLang` prefill).
4. **Auto-discover in Sharbh:** `crates/srx-llm/src/probe.rs` probes port `10002` and `http.rs` routes via `EngineKind::Ktransformers`.
5. **Fallback on laptops:** Mobile machines without `AVX-512`/huge RAM run pure-Rust `srx-llm-local` (`ADR-0011`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's benchmark harness (designed for multi-hundred-GB MoE host DRAM workstations).
* **GitHub traction:** `19,809` stars on `kvcache-ai/ktransformers` (`Apache-2.0`), release `v0.7.3`, pushed `2026-12-22`.
* **MoE decode throughput:** Depends strongly on host DRAM channels, `AVX-512`/`AMX` availability, and GPU VRAM ratio; `Unmeasured` in Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded at verification date (`2026-12-23`); track upstream `kvcache-ai/ktransformers`, PyTorch, CUDA, and `SGLang` advisories.
* **Heavy native build chain:** Custom C++/CUDA/Python kernels expand the supply-chain attack surface relative to pure-Rust crates.
* **LAN exposure risk:** Shared workstation servers on port `10002` require TLS and bearer authentication outside localhost.
* **User pain points:** Steep hardware requirements (high DRAM bandwidth, `AVX-512`/`AMX`), fragile CUDA/PyTorch compilation, and pre-1.0 config drift.

---

## Architectural Trade-offs and Limitations

* **Workstation specialization:** Excels at `671B`-class MoE on server CPUs + GPUs, yet offers minimal value on `16 GB`-`32 GB` developer laptops.
* **Python + CUDA + C++ footprint:** Far too heavy to embed inside a lightweight ADE binary or cross-platform installer.
* **Pre-1.0 stability:** Release `v0.7.3` evolves rapidly alongside new `DeepSeek`/`Qwen`/`GLM` architectures.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Major OSS traction (`19,809` stars, `v0.7.3`, `Apache-2.0`), `AVX-512`/`AMX` MoE kernels, `SGLang` prefill pairing, and built-in SFT/LoRA extras. | Requires large DRAM/x86 workstation hardware, complex Python/CUDA/C++ builds, and cannot run on standard laptops. |
| **Opportunities** | **Threats** |
| Become the standard on-prem workstation runtime for frontier open-weight MoE coding models (`DeepSeek-V3`/`R1`). | `ik_llama.cpp`, `SGLang`, and `vLLM` compete tightly on heterogeneous CPU/GPU quantization and MLA offload. |

* **Strategic takeaway:** `KTransformers` unlocks giant MoE models on single-node workstations; Sharbh treats it purely as an optional `Interop` endpoint behind `probe.rs` and `EngineKind::Ktransformers`.

---

## Competitive Positioning and TCO

| Dimension | KTransformers (`v0.7.3`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python + C++/CUDA + `AVX-512`/`AMX` | Pure-Rust `Candle` + `gqa.rs` + `kv.rs` |
| Target hardware | x86 server DRAM + CUDA GPU | Developer laptops (Metal / CPU / CUDA) |
| Sweet-spot models | Giant MoE (`DeepSeek-V3`/`R1`) | Compact/mid coding models (`3B`-`32B`) |
| Default listen port | `10002` | Internal IPC or configured loopback |
| Training support | Optional `ktransformers[sft]` | Inference-only runtime |

* **Operational TCO:** Routing optional workstation requests to `KTransformers` gives teams frontier MoE access without forcing PyTorch/CUDA onto every developer laptop.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **AI workstation engineer:** Wants to run `DeepSeek-V3`/`R1`-scale MoE models locally on one server node without an eight-GPU rack.
* **Enterprise on-prem team:** Exposes a shared `KTransformers` endpoint over TLS for developer coding sessions.
* **Solo laptop developer:** Needs zero-CUDA fast local completions and stays on `srx-llm-local`.
* **Switching costs:** Low; Sharbh consumes `KTransformers` over OpenAI-compatible HTTP, making it swappable with `SGLang`, `vLLM`, or `ik_llama.cpp`.

---

## STRIDE Threat Model

| Category | Risk in KTransformers (`v0.7.3`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue LAN server mimics port `10002` | Require TLS pinning + keyring API token |
| **Tampering** | Compromised PyTorch/CUDA wheel or model weight | Keep `KTransformers` outside Sharbh binary builds |
| **Repudiation** | Shared server loses per-developer request audit | Record endpoint, model, and usage in `srx-audit.db` |
| **Information Disclosure** | Prompts sent plaintext over port `10002` LAN | Reject non-loopback plaintext HTTP in `srx-llm` |
| **Denial of Service** | Massive `max_seq_len` starves shared node DRAM | Enforce client-side token and concurrency caps |
| **Elevation of Privilege** | Unsafe Python/remote-code execution on server | Never toggle remote-code flags from `srx` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Host lacks `AVX-512` / `AMX` | Severe decode slowdown | Medium | Low `tok/s` telemetry | Restrict `KTransformers` to capable servers |
| Shared port `10002` unreachable | Remote request fails | Low | Probe timeout | Fall back cleanly to `srx-llm-local` |
| Unencrypted LAN traffic | Source code exposure | High | TLS policy gate | Require HTTPS outside loopback |
| CUDA/PyTorch build mismatch | Worker crash on startup | High | Health check failure | Pin container image externally |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Research labs, on-prem engineering teams, and prosumer builders running frontier MoE models on high-RAM x86 + GPU nodes. |
| **Positioning & Messaging** | Cuts hardware cost for `DeepSeek-V3`/`R1` serving by combining `AVX-512`/`AMX` CPU experts with GPU KV offload. |
| **Distribution & Acquisition Channels** | Distributed via `kvcache-ai/ktransformers` (`19,809` stars, `v0.7.3`, `Apache-2.0`), `ktransformers.net`, and PyPI wheels. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source project (`$0`); enterprise services or revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Viral community benchmarks whenever new massive open-weight MoE models drop, scaling to internal lab clusters. |
| **Ecosystem, Partnerships & Moats** | Specialized Intel `AMX`/`AVX-512` CPU kernels and `SGLang` integration; fierce rivalry with `ik_llama.cpp` and `vLLM`. |
| **Retention, Expansion & Risks** | Hardware-specific build fragility and high DRAM costs limit mainstream laptop adoption. |

### Sharbh Counter-GTM Playbook

* **Optional frontier-MoE bridge:** Auto-discover port `10002` via `crates/srx-llm/src/probe.rs` and route via `EngineKind::Ktransformers` (`ADR-0011`).
* **Lean laptop default:** Keep Sharbh `Apache-2.0` core (`ADR-0006`) free of PyTorch, CUDA, and multi-hundred-GB workstation prerequisites.
* **Zero plaintext LAN traffic:** Mandate TLS outside loopback and apply client-side request budgets inside `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes KTransformers Effective Today

* Reached `19,809` stars (`v0.7.3`, `Apache-2.0`) by running giant MoE models (`DeepSeek-V3`/`R1`, `Qwen`, `GLM`) across `AVX-512`/`AMX` CPU memory and GPU VRAM with `SGLang` prefill integration.

### How Sharbh Outperforms or Uses It

* **Dedicated port `10002` discovery:** `crates/srx-llm/src/probe.rs` detects active instances as `RuntimeClass::DiscoveredBestEffort`, and `crates/srx-llm/src/http.rs` routes via `EngineKind::Ktransformers`.
* **Laptop-first pure-Rust runtime:** Runs `srx-llm-local` (`gqa.rs`, `kv.rs`) cleanly on ordinary developer laptops with zero Python/CUDA installs (`ADR-0011`).
* **Fail-closed transport policy:** Protects `MIT` core boundaries (`ADR-0006`) and refuses non-loopback plaintext HTTP.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python/CUDA/C++ compilation fragility inside the core ADE runtime.
* Extreme host DRAM and `AVX-512`/`AMX` prerequisites for basic local inference.
* Unauthenticated shared workstation endpoints exposing developer code on port `10002`.

---

## Primary Sources

* [kvcache-ai/ktransformers Repository (Apache-2.0)](https://github.com/kvcache-ai/ktransformers)
* [KTransformers Website](https://ktransformers.net/)

---

## Cross-References

* [SGLang Dossier](../sglang/README.md)
* [vLLM Dossier](../vllm/README.md)
* [llama.cpp Dossier](../llama-cpp/README.md)
* [ik_llama.cpp Dossier](../ik-llama-cpp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

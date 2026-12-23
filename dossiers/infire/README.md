# Infire

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [cloudflareresearch/infire](https://github.com/cloudflareresearch/infire)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** + **CUDA `13.0+`** kernels (`infire-server`, optional `disagg-pd` Mooncake/RDMA, optional Python `3.13+` bindings)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Infire** (`cloudflareresearch/infire`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cloudflareresearch/infire` | SPDX `Apache-2.0` | release `none` | stars `185` | pushed `2026-12-10` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `cargo run -p infire-server --bin infire-server -- --model-path <dir>`. |
| **TUI** | None | Headless server logs only. |
| **Desktop GUI** | None | No desktop application. |
| **IDE** | Indirect | OpenAI-compatible HTTP on `127.0.0.1:3000` serves external clients. |
| **Web** | API-only | Exposes `/v1/chat/completions` and completions endpoints; no web UI. |
| **Mobile** | None | Datacenter NVIDIA CUDA `13.0+` target only. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Disaggregated feature gate:** `--features disagg-pd` splits prefill and decode across separate servers over Mooncake and RDMA.
* **Model path flag:** `--model-path /path/to/model` loads a local directory containing config, tokenizer, and weights.
* **Python `3.13+` API:** `infire.LLM.load`, `chat()`, `generate()`, and `poll()` take raw text without applying chat templates.
* **Default listen address:** Binds `127.0.0.1:3000` for OpenAI-compatible chat and completion requests.

---

## Core Concepts and Technical Mechanisms

`Infire` (`Apache-2.0`, `185` stars) is Cloudflare's Rust and CUDA `13.0+` research reference inference engine.

* **Research reference status:** Upstream states explicitly that `Infire` is not production-ready and does not track every new model.
* **Rust scheduler plus CUDA kernels:** Pairs a Rust serving runtime with custom CUDA `13.0+` kernels for batching and generation.
* **Disaggregated prefill/decode:** Supports multi-server prefill and decode separation through Mooncake and RDMA on private networks.
* **Multi-GPU parallelism:** Implements tensor parallelism (TP) and pipeline parallelism (PP) across datacenter GPU nodes.
* **Focused model coverage:** Supports Llama 3.1, experimental Llama 4, and Kimi K2 text models (documented on 8x H200 per server).
* **OpenAI-compatible server:** Runs `infire-server` on `127.0.0.1:3000` for `/v1/chat/completions`.
* **Streaming Python API:** Exposes `generate()` and `poll()` token streaming for Python `3.13+` scripts.
* **Zero bundled weights:** Requires operators to supply local model directories containing config, tokenizer, and weight files.
* **Permissive license:** Publishes source under `Apache-2.0` with `THIRD_PARTY_NOTICES.md`.
* **Cluster-only posture:** Targets datacenter NVIDIA clusters rather than 16 GiB consumer laptops.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (http.rs)"] -.->|"TLS Cluster Interop (:3000)"| Srv["infire-server (Rust + CUDA 13+)"]
    Srv --> Prefill["Prefill Pool (Mooncake / RDMA)"]
    Prefill -->|"disagg-pd KV Stream"| Decode["Decode Pool (TP / PP Multi-GPU)"]
    Decode --> Models["Llama 3.1 | Exp. Llama 4 | Kimi K2"]
```

---

## Release Notes and Feature Evolution

* **Source snapshot (pushed `2026-12-10`, `185` stars, `Apache-2.0`):** No formal GitHub release tag published; README describes reference status, CUDA `13.0+` baseline, Llama 3.1 / experimental Llama 4 / Kimi K2 support, and `disagg-pd` Mooncake/RDMA setup.
* **Maintenance scope:** Upstream explicitly scopes the repo as an educational reference rather than a full production runtime.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--model-path <dir>` | CLI | Local dir with config, tokenizer, weights | External cluster config |
| `--features disagg-pd` | Cargo build | Enables Mooncake + RDMA PD split | Datacenter cluster only |
| `127.0.0.1:3000` | Listen addr | Default HTTP endpoint | Wrap behind TLS for LAN |
| `infire.LLM.load` | Python `3.13+` | Loads local model without chat template | Not embedded in Sharbh |

---

## Developer Workflow Analysis

1. **Provision CUDA node:** Cluster operator installs NVIDIA driver, CUDA toolkit `13.0+`, and Rust toolchain.
2. **Stage model directory:** Team prepares local config, tokenizer, and weights for Llama 3.1, Llama 4, or Kimi K2.
3. **Run server:** Engineer launches `cargo run -p infire-server --bin infire-server -- --model-path <dir>`.
4. **Optional PD split:** Infra team builds `--features disagg-pd` on a private RDMA network with Mooncake.
5. **Connect Sharbh:** Developers point optional cluster `Interop` routes behind TLS at `infire-server`.

---

## Empirical Metrics and Benchmarks

* **Sharbh local benchmark:** `Unmeasured` (requires NVIDIA CUDA `13.0+` datacenter GPUs; does not run on 16 GiB Apple Silicon).
* **Idle RSS and cold start:** `Unmeasured`.
* **GitHub traction:** `185` stars on `cloudflareresearch/infire` (`Apache-2.0`), pushed `2026-12-10`, no release tag.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded as of `2026-12-23`.
* **Reference-only support:** Upstream warns the engine is not production-ready, leaving security patches and new model fixes unguaranteed.
* **RDMA network risk:** `disagg-pd` requires private trusted networks because Mooncake KV transfers assume isolated fabric.
* **High hardware barrier:** Requires CUDA `13.0+` (and documented `8x H200` per server for Kimi K2.7 Code), excluding laptops.

---

## Architectural Trade-offs and Limitations

* **Datacenter vs laptop:** Disaggregated TP/PP over RDMA maximizes cluster GPU utilization, not single-user 16 GiB unified memory.
* **Narrow model matrix:** Supports only three model families compared to `llama.cpp`, `vLLM`, or `SGLang`.
* **No production SLA:** Open-sourced as a study artifact rather than a maintained drop-in serving platform.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `Apache-2.0` Rust + CUDA `13.0+` design from Cloudflare showing real `disagg-pd` Mooncake/RDMA architecture. | Explicitly non-production, no release tags, narrow model list (`Llama 3.1/4`, `Kimi K2`), CUDA `13.0+` only, and `185` stars. |
| **Opportunities** | **Threats** |
| High architectural reference value for studying Rust schedulers and disaggregated prefill/decode KV transport. | `SGLang` and `vLLM` dominate production multi-GPU serving with far wider model support. |

* **Strategic takeaway:** `Infire` is a valuable Rust systems reference for datacenter serving; Sharbh keeps it strictly as optional cluster `Interop` and architecture study material.

---

## Competitive Positioning and TCO

| Dimension | `Infire` (`main`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Target hardware | NVIDIA CUDA `13.0+` / H200 clusters | 16 GiB laptops (CPU + Apple Metal) |
| Model formats | Local safetensors dir (3 families) | Portable GGUF (`llama`/`qwen2`/`qwen3`/`mistral`) |
| Disaggregation | Mooncake + RDMA (`disagg-pd`) | Single-process two-slot `KvArena` |
| Production status | Research reference only | Gated pure-Rust Phase 2 worker |
| Idle RSS | `Unmeasured` | `<= 4.5 GiB` active-build lease cap |

* **Operational TCO:** Adopting `Infire` directly as a laptop runtime would incur unsustainable CUDA and model-porting cost; external `Interop` costs nothing inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Inference systems engineer:** Studies Rust batching, custom CUDA `13.0+` kernels, and Mooncake/RDMA KV transfer.
* **Cluster platform team:** Tests disaggregated prefill/decode layouts on private H200 fabrics.
* **Laptop ADE operator:** Runs `srx-llm-local` or `llama-server` offline on unified memory instead.
* **Switching costs:** High to fork or maintain model families internally; low at the HTTP boundary (`POST /v1/chat/completions`) to reduce migration friction.

---

## STRIDE Threat Model

| Category | Risk in `Infire` (`main`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue node joins RDMA/HTTP pool | Isolate RDMA privately; require TLS pinning |
| **Tampering** | Corrupted local `--model-path` weights | Verify SHA-256 digests before loading |
| **Repudiation** | Missing request audit across PD nodes | Record route and usage in `srx-audit.db` |
| **Information Disclosure** | Unencrypted KV tensors over LAN | Keep `disagg-pd` on private fabrics only |
| **Denial of Service** | Unbounded batch exhausts GPU memory | Cap client concurrency and request timeouts |
| **Elevation of Privilege** | Unsafe custom CUDA kernel fault | Keep `srx-llm-local` `#![forbid(unsafe_code)]` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Missing CUDA `13.0+` toolkit | Build fails | Medium | Compiler error | Keep `Infire` external `Interop` |
| Unsupported model architecture | Load rejected | High | Startup error | Route to `vLLM`/`SGLang`/`llama-server` |
| RDMA link drop in `disagg-pd` | Request stalls | High | Request timeout | Fall back to monolithic node or cloud |
| Upstream archive or drift | Unpatched bug | Medium | Repo audit | Treat strictly as reference / optional target |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Inference researchers and datacenter GPU teams operating NVIDIA clusters. |
| **Positioning & Messaging** | Open-source Cloudflare research artifact illustrating Rust + CUDA disaggregated serving. |
| **Distribution & Acquisition Channels** | GitHub (`cloudflareresearch/infire`, `185` stars) and Cloudflare engineering blog posts. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` source release (`$0`); no standalone commercial SKU disclosed. |
| **Sales Motion & Adoption Loop** | Developer curiosity and reference study rather than commercial funnel. |
| **Ecosystem, Partnerships & Moats** | Cloudflare Research pedigree and clean Mooncake/RDMA reference code. |
| **Retention, Expansion & Risks** | Explicit non-production scope limits long-term adoption against `vLLM`/`SGLang`. |

### Sharbh Counter-GTM Playbook

* **Optional cluster `Interop`:** Route optional cluster endpoints over TLS OpenAI-compatible HTTP (`ADR-0011`).
* **Local-first laptop core:** Keep `srx-llm-local` portable, `#![forbid(unsafe_code)]`, and `MIT` licensed (`ADR-0006`).
* **Reference-only inspiration:** Study Rust scheduling patterns without taking on custom CUDA kernel maintenance.

---

## How Sharbh Surpasses or Uses This

### What Makes `Infire` Effective Today

* Demonstrates clean `Apache-2.0` Rust serving with custom CUDA `13.0+` kernels, TP/PP parallelism, and Mooncake/RDMA disaggregated prefill/decode.

### How Sharbh Outperforms or Uses It

* **Optional datacenter `Interop`:** Reaches `infire-server` over TLS OpenAI-compatible HTTP for teams testing remote clusters (`ADR-0011`).
* **Single-node laptop efficiency:** Ships `srx-llm-local` (`gqa.rs`, `kv.rs`, `#![forbid(unsafe_code)]`) for 16 GiB CPU/Metal hosts under `MIT` core (`ADR-0006`, `FF-LLM-001`).
* **Broad portable model support:** Handles standard GGUF models (`llama`, `qwen2`, `qwen3`, `mistral`) without custom CUDA `13.0+` builds.

### Structural Weaknesses Sharbh Refuses to Inherit

* Datacenter-only CUDA `13.0+` and `8x H200` RDMA assumptions inside a developer ADE.
* Non-production maintenance posture with no release tags and narrow model coverage.
* Unisolated unsafe CUDA kernel dependencies inside core Rust crates.

---

## Primary Sources

* [cloudflareresearch/infire Repository (Apache-2.0)](https://github.com/cloudflareresearch/infire)
* [cloudflareresearch/infire Disaggregated PD Doc](https://github.com/cloudflareresearch/infire/blob/main/docs/disagg-pd.md)
* [cloudflareresearch/infire Python API Doc](https://github.com/cloudflareresearch/infire/blob/main/docs/PYTHON_API.md)

---

## Cross-References

* [hipfire Dossier](../hipfire/README.md)
* [xInfer Dossier](../xinfer/README.md)
* [SGLang Dossier](../sglang/README.md)
* [vLLM Dossier](../vllm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

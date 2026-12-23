# SGLang

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [sgl-project/sglang](https://github.com/sgl-project/sglang) *(`sglang.io`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python + Rust (`rust/`, `sgl-router/`)** high-performance LLM/VLM/diffusion serving framework (`CUDA 13.4`, Docker `lmsysorg/sglang:latest`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SGLang** (`sgl-project/sglang`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sgl-project/sglang` | SPDX `Apache-2.0` | release `v1.0.0` | stars `40,078` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Python server CLI (`uv pip install --prerelease=allow sglang`) and Docker (`lmsysorg/sglang:latest`). |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | Headless serving engine. |
| **IDE** | None | Exposes OpenAI-compatible API consumed by external editors and ADEs; repo includes `.agents`, `.claude`. |
| **Web** | Partial | Docs (`docs.sglang.io`), cookbooks (`cookbook.sglang.io`), and HTTP inference endpoints. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Rust router component:** Monorepo ships dedicated `rust/` and `sgl-router/` directories alongside Python, `proto/`, `benchmark/`, and `3rdparty/`.
* **CUDA version skew note:** Root README explicitly warns `uv pip install` pulls PyTorch's CUDA `13.2` build from PyPI, while SGLang is built and tested against CUDA `13.4`.
* **Built-in Diffusion engine:** `SGLang Diffusion` adds image, video, audio, and action generation inside the same `sglang` repository and Python package.
* **Broad accelerator matrix:** Supports NVIDIA (`B200`/`B300`/`GB200`/`H100`/`A100`/`RTX 30–50`/`DGX Spark`/`Jetson Orin`), AMD (`MI300X`–`MI355X`), Google TPU, NPUs, CPUs, and Apple Silicon.

---

## Core Concepts and Technical Mechanisms

* **Prefix-aware KV cache:** `RadixAttention` stores KV cache blocks in a radix tree so multi-turn `SGLang` requests share common prefixes.
* **Python GPU runtime:** The `python/` package executes GPU model forward passes and reinforcement-learning rollouts inside the `SGLang` runtime (`SRT`).
* **HTTP server entrypoint:** Operators start an OpenAI-compatible HTTP endpoint with `sglang.launch_server` and flags such as `--model-path`, `--host`, and `--port`.
* **Rust gateway router:** The `rust/` and `sgl-router/` crates route requests, balance worker pools, and coordinate disaggregated prefill and decode nodes.
* **gRPC schema definitions:** Protocol buffers in `proto/` define typed worker-to-router control planes and health checks across distributed cluster nodes.
* **Frontend Python DSL:** Programs use `@sgl.function` and `sgl.gen` to express multi-call prompts and constrained `regex` or JSON outputs.
* **Multimodal diffusion suite:** The repository bundles `SGLang Diffusion` under `docs.sglang.io/docs/sglang-diffusion` for image, video, audio, and action generation.
* **Containerized CUDA baseline:** Official `lmsysorg/sglang:latest` images in `docker/` pin tested `CUDA 13.4` toolchains to avoid PyPI `CUDA 13.2` wheel skew.
* **Cross-vendor accelerator backends:** The execution engine targets NVIDIA `B200` and `H100`, AMD `MI300X`–`MI355X`, `TPU`, `Jetson Orin`, and Apple Silicon.
* **OpenAI-compatible REST API:** Worker endpoints expose standard chat and completion routes consumed by `srx-llm` and external coding tools.
* **Benchmark and test harnesses:** Dedicated suites under `benchmark/` and `test/` validate throughput, latency, and kernel parity across hardware targets.
* **Sharbh Interop boundary:** Sharbh keeps local inference on `mistral.rs`, `Candle`, and `llguidance`, and treats `SGLang` as an optional TLS `Interop` route via `srxd`.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (Pure Rust)"] --> Local["Default: Local mistral.rs / Candle / llguidance"]
    Srx -.->|"Optional Interop (HTTP)"| Router["sgl-router (Rust)"]
    Router --> Sgl["SGLang v1.0.0 Engine (Python / CUDA 13.4)"]
    Sgl --> Hw["NVIDIA / AMD MI300 / TPU / Apple Silicon"]
```

---

## Release Notes and Feature Evolution

* **`v1.0.0` (`2026-12-04`, pushed `2026-12-21`, `40,078` stars, `11,823` forks, `Apache-2.0`):** Landmark `1.0` milestone uniting LLM/VLM serving, RL rollouts, `SGLang Diffusion`, `sgl-router` in Rust, and wide Blackwell/AMD/TPU hardware support.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Organizes `python/`, `rust/`, `sgl-router/`, `proto/`, `3rdparty/`, `benchmark/`, `docker/`, `docs/`, `examples/`, `scripts/`, `test/`, `tools/`, `.agents/`, `.claude/`, and `.devcontainer/`.

---

## Developer Workflow Analysis

1. **Pull container or install:** Operator pulls `lmsysorg/sglang:latest` (recommended to match CUDA `13.4`) or installs via `uv pip install --prerelease=allow sglang`.
2. **Select hardware recipe:** Engineer picks a model/hardware launch command from `cookbook.sglang.io`.
3. **Start server + router:** Deployment launches SGLang workers behind `sgl-router` exposing OpenAI-compatible HTTP endpoints.
4. **Connect Sharbh `srx-llm`:** Developers point Sharbh's optional LAN/cluster `Interop` route at the server URL with keyring-scoped API auth.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (multi-GB GPU serving container; repo ships `benchmark/` suite).
* **GitHub traction:** `40,078` stars, `11,823` forks, and `9,489` open issues on `sgl-project/sglang` (`Apache-2.0`), release `v1.0.0`.

---

## Security Posture, CVEs, and User Pain Points

* **CUDA/PyTorch wheel skew:** Installing `sglang` via PyPI pulls CUDA `13.2` PyTorch wheels instead of tested CUDA `13.4`, risking subtle kernel crashes or mismatched security fixes.
* **Unauthenticated LAN endpoint risk:** Self-hosted serving containers must enforce API-key authentication and TLS when exposed beyond localhost or trusted cluster VLANs.
* **CVEs and advisories:** Track PyTorch, tokenizer, multimodal image/video decoder, and `sglang` HTTP server advisories in NVD.
* **User pain points:** `9,489` open issues (very high churn across fast-moving hardware backends); massive container image size; Python/CUDA install fragility.

---

## SWOT Analysis

* **Strengths:** Top-tier `Apache-2.0` GPU serving (`40,078` stars, `11,823` forks, `v1.0.0`), Rust `sgl-router`, broad hardware support (Blackwell, AMD MI355X, TPU), and `SGLang Diffusion`.
* **Weaknesses:** Extremely high issue backlog (`9,489` open), multi-GB CUDA/PyTorch dependency weight, and CUDA `13.2` vs `13.4` pip install skew.
* **Opportunities:** Clean `Interop` peer to `vLLM` for teams serving frontier open-weights coding models on internal GPU clusters behind `srx-llm`.
* **Threats:** `vLLM` and native pure-Rust inference crates (`mistral.rs`, `Candle`) compete sharply across cluster and laptop deployment tiers respectively.

---

## Competitive Positioning and TCO

| Dimension | SGLang (`v1.0.0`) | Sharbh `srx-llm` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python + CUDA `13.4` + Rust `sgl-router` | Pure-Rust `mistral.rs` / `Candle` / `llguidance` |
| Deployment | Cluster / Docker (`lmsysorg/sglang:latest`) | Local-first single binary + optional `Interop` |
| Hardware sweet spot | Multi-GPU (`B200`/`H100`/`MI355X`/TPU) | Developer laptop CPU/Metal/Vulkan |
| Issue backlog | `9,489` open issues | First-party audited Rust crate |
| Secret custody | Operator-managed HTTP bearer key | OS keyring + `ByoProxyInjected` |

* **Operational TCO:** Treating SGLang strictly as an optional LAN/cluster `Interop` backend lets teams use heavy datacenter GPUs without bloating Sharbh's developer-laptop installation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Inference platform engineer:** Wants peak throughput on Blackwell/Hopper/AMD/TPU fleets for coding agents, VLMs, and RL rollouts.
* **Enterprise Sharbh team:** Wants to point developer workstations at an internal SGLang `v1.0.0` cluster using OpenAI-compatible HTTP endpoints.
* **Solo laptop developer:** Wants zero-CUDA local inference without managing `lmsysorg/sglang` Docker images.
* **Switching costs:** Low; Sharbh consumes SGLang over standard OpenAI-compatible HTTP APIs, making it trivially swappable with `vLLM`, `LM Studio`, or local `srx-llm`.

---

## STRIDE Threat Model

| Category | Risk in SGLang (`v1.0.0`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| --- | --- | --- |
| **Spoofing** | Rogue LAN server mimics internal SGLang endpoint | Require TLS pinning + keyring API token |
| **Tampering** | Altered model weights served silently on cluster | Verify model name/digest metadata in receipts |
| **Repudiation** | Missing link between request and model version | Record endpoint, model, and usage in `srx-audit.db` |
| **Information Disclosure** | Prompts sent unencrypted over plain HTTP LAN | Require TLS for non-loopback `Interop` URLs |
| **Denial of Service** | Heavy agent batch stalls shared GPU pool | Enforce client-side concurrency and token caps |
| **Elevation of Privilege** | Unsafe remote code execution (`trust_remote_code`) | Never toggle remote-code flags from `srx` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| PyPI CUDA `13.2` vs `13.4` mismatch | Worker crash / kernel error | Medium | Health check | Prefer pinned `lmsysorg/sglang` container |
| Internal cluster unreachable | Remote completions fail | Low | Timeout probe | Fall back cleanly to local `srx-llm` route |
| Unencrypted HTTP exposes repo code | Source code eavesdropping | High | TLS policy gate | Reject non-loopback plaintext HTTP endpoints |
| Unbounded prompt floods shared KV cache | Cluster DoS | Medium | Token budget cap | Enforce client-side request limits in `srxd` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Inference platform engineers, ML infra teams, and enterprises serving LLMs, VLMs, RL rollouts, and diffusion models on multi-GPU clusters. |
| **Positioning & Messaging** | Markets `v1.0.0` high-throughput serving across NVIDIA Blackwell, AMD `MI300X`–`MI355X`, TPUs, and Apple Silicon with Rust `sgl-router` and `SGLang Diffusion`. |
| **Distribution & Acquisition Channels** | Distributed via `sgl-project/sglang` (`40,078` stars, `11,823` forks, `v1.0.0`), Docker Hub `lmsysorg/sglang:latest`, PyPI (`uv pip`), `docs.sglang.io`, and `cookbook.sglang.io`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source serving engine (`$0`). Managed hosting, enterprise support contracts, and revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up ML-team adoption via hardware cookbook recipes and OpenAI-compatible endpoints, scaling into production multi-GPU cluster fleets. |
| **Ecosystem, Partnerships & Moats** | Strong hardware vendor breadth (`B200`/`GB200`, `MI355X`, TPU, Jetson) plus Rust `sgl-router`; intense rivalry with `vLLM` limits exclusive lock-in. |
| **Retention, Expansion & Risks** | Very high `9,489` open-issue churn, multi-GB CUDA images, and PyPI CUDA `13.2` vs tested `13.4` wheel skew raise ops maintenance costs. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Expose enterprise SGLang `v1.0.0` OpenAI-compatible endpoints strictly as optional LAN/cluster `Interop` backends inside `srx-llm`.
* **Zero-lock-in land-and-expand path:** Keep developer laptops lean on pure-Rust `mistral.rs`, `Candle`, and `llguidance` defaults while routing heavy batch requests to internal SGLang clusters over TLS under `MIT` core (`ADR-0006`).
* **Boundary messaging:** Reject non-loopback plaintext HTTP endpoints, never pass `trust_remote_code` flags from `srx`, and keep multi-GB CUDA/PyTorch containers off solo workstations.

---

## How Sharbh Surpasses or Uses This

### What Makes SGLang Effective Today

* Reached `v1.0.0` (`40,078` stars, `11,823` forks, `Apache-2.0`) as a premier cluster serving engine uniting LLM/VLM/RL workloads, `SGLang Diffusion`, a Rust `sgl-router`, and broad NVIDIA/AMD/TPU support.

### How Sharbh Outperforms or Uses It

* **Optional cluster `Interop` backend:** Routes `srx-llm` requests to an enterprise's existing SGLang OpenAI-compatible endpoint over TLS with keyring-backed bearer auth.
* **Zero-CUDA laptop default:** Keeps everyday Sharbh installs lean with pure-Rust `mistral.rs`, `Candle`, and `llguidance` rather than shipping Python/PyTorch/CUDA `13.4` stacks.
* **Client-side safety guardrails:** Rejects non-loopback plaintext HTTP and enforces request/token ceilings from `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Multi-gigabyte CUDA/PyTorch container overhead on developer laptops.
* CUDA `13.2` vs `13.4` wheel skew and `9,489`-issue churn inside the core ADE runtime.
* Unauthenticated or unencrypted LAN inference traffic.

---

## Primary Sources

* [sgl-project/sglang Repository (Apache-2.0)](https://github.com/sgl-project/sglang)
* [SGLang Official Documentation](https://docs.sglang.io/)
* [SGLang GitHub Releases](https://github.com/sgl-project/sglang/releases)
* [SGLang Cookbooks](https://cookbook.sglang.io/)
* [SGLang Website](https://sglang.io/)

---

## Cross-References

* [vLLM Dossier](../vllm/README.md)
* [LM Studio Dossier](../lm-studio/README.md)
* [llguidance Dossier](../llguidance/README.md)
* [LM Evaluation Harness Dossier](../lm-eval-harness/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

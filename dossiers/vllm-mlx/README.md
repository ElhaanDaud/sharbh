# vllm-mlx

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [waybarrios/vllm-mlx](https://github.com/waybarrios/vllm-mlx)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** Apple **MLX** serving engine (vLLM-style paged KV cache, continuous batching, OpenAI HTTP API)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **vllm-mlx** (`waybarrios/vllm-mlx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `waybarrios/vllm-mlx` | SPDX `Apache-2.0` | release `v0.7.0` | stars `1,680` | pushed `2026-12-20` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `vllm-mlx serve <model-name-or-path> --port 8000` launches the HTTP serving engine. |
| **TUI** | None | Logs output to stdout only. |
| **Desktop GUI** | None | Headless local serving process. |
| **IDE** | Indirect | Editors and agents connect via OpenAI-compatible HTTP endpoints. |
| **Web** | Partial | Local HTTP inference endpoints only; no browser UI client. |
| **Mobile** | None | Targets macOS Apple Silicon hosts. |
| **Tablet** | None | No iPadOS client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Default server port:** `--port 8000` matches common `mlx-lm` and `vLLM` client defaults, so `probe.rs` relies on payload fingerprinting.
* **Bounded KV controls:** Upstream MLX serving extensions respect memory-bounding flags such as `--kv-bits` and `--max-kv-size` to avoid unified-memory swap thrash.
* **Model path flexibility:** Accepts either a Hugging Face model ID or a local safetensors directory path.
* **Foundation link:** Serves as a foundational paged-KV MLX serving pattern cited by downstream Apple Silicon server wrappers such as `oMLX`.

---

## Core Concepts and Technical Mechanisms

* **vLLM-style paged KV caching:** Partitions Key-Value tensors into fixed memory blocks modeled on `vLLM` to cut allocation waste on Apple Silicon unified memory (`UMA`).
* **Continuous request batching:** Combines concurrent client prompts into dynamic execution batches over `Python`, Apple `MLX`, and `Metal` compute kernels.
* **Unified memory weight reads:** Reads quantized `safetensors` weights directly from `HF_HOME` or local paths without host-to-GPU PCIe transfers.
* **OpenAI-compatible HTTP routes:** Serves `/v1/models` and `/v1/chat/completions` endpoints on `--port 8000` for drop-in agent integration.
* **Prefix KV reuse primitives:** Retains shared prompt KV blocks across repeated agent turns to reduce Time-to-First-Token (`TTFT`).
* **Quantized KV cache flags:** Accepts `--kv-bits` to compress KV state and fit longer context windows inside `16 GB` to `48 GB` unified memory.
* **Bounded KV ceiling:** Uses `--max-kv-size` caps so large agent prompts cannot exhaust macOS memory and trigger swap thrash.
* **Single-command server launch:** Starts `v0.7.0` (`waybarrios/vllm-mlx`, `Apache-2.0`) via `vllm-mlx serve <model-name-or-path> --port 8000`.
* **Ecosystem pattern influence:** Establishes open `Apache-2.0` paged-KV `MLX` patterns referenced by downstream macOS servers such as `oMLX` and `mlx-lm`.
* **Endpoint fingerprinting in Sharbh:** Detects `vllm-mlx` among port `8000` peers in `crates/srx-llm/src/probe.rs` via `owned_by` fields and tags `RuntimeClass::DiscoveredBestEffort`.
* **Typed HTTP Interop routing:** Routes loopback requests through `EngineKind::VllmMlx` in `crates/srx-llm/src/http.rs` while rejecting `trust_remote_code` flags.
* **Cross-platform pure-Rust default:** Runs `srx-llm-local` (`gqa.rs`, `kv.rs`, `KvArena`, `AirgapLocal`) via `srxd` under `ADR-0011` and `ADR-0006`.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (probe.rs / http.rs)"] -.->|"Loopback HTTP Interop"| Api["vllm-mlx serve (:8000 OpenAI HTTP)"]
    Api --> Sched["Continuous Batching Scheduler"]
    Sched --> Paged["Paged KV Block Manager (--kv-bits / --max-kv-size)"]
    Paged --> Mlx["Apple MLX Runtime (Metal Kernels)"]
    Mlx --> Uma["Apple Silicon Unified Memory"]
```

---

## Release Notes and Feature Evolution

* **`v0.7.0` (pushed `2026-12-20`, verified `2026-12-23`, `1,680` stars, `Apache-2.0`):** Active pre-1.0 serving release implementing paged KV caching, continuous batching, and OpenAI-compatible HTTP serving on Apple Silicon MLX.
* **Architecture focus:** Adapts core `vLLM` serving primitives to unified-memory macOS hardware without requiring CUDA.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `<model-name-or-path>` | CLI positional | HF model ID or local safetensors path | Matched via `/v1/models` probe |
| `--port 8000` | CLI flag | Local HTTP listen port | Fingerprinted by `probe.rs` |
| `--kv-bits` | CLI flag | Quantized KV cache bit width | Bounded in `srx-llm` profile |
| `--max-kv-size` | CLI flag | Caps total KV cache token capacity | Enforced by `KvArena` budget |
| `HF_HOME` | Env var | Local Hugging Face weight cache | Offline `AirgapLocal` store |

---

## Developer Workflow Analysis

1. **Install Python package:** Developer installs `vllm-mlx` inside an Apple Silicon Python environment with `MLX`.
2. **Start server:** Developer runs `vllm-mlx serve <model-name-or-path> --port 8000`.
3. **Send batched agent calls:** Multiple local coding tools send OpenAI-compatible chat requests concurrently.
4. **Auto-discover in Sharbh:** `crates/srx-llm/src/probe.rs` identifies the running endpoint and `http.rs` routes via `EngineKind::VllmMlx`.
5. **Fallback on non-Mac hosts:** Linux and Windows workstations run pure-Rust `srx-llm-local` (`ADR-0011`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's benchmark harness.
* **GitHub traction:** `1,680` stars on `waybarrios/vllm-mlx` (`Apache-2.0`), release `v0.7.0`, pushed `2026-12-20`.
* **Throughput parity:** Head-to-head decode and TTFT comparisons against `srx-llm-local` and `llama-server` remain `Unmeasured` in Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded at verification date (`2026-12-23`); monitor upstream `waybarrios/vllm-mlx` advisories.
* **Unauthenticated HTTP default:** Binding port `8000` without authentication exposes local inference to other same-host processes or LAN peers if re-bound.
* **Pre-1.0 churn:** Release `v0.7.0` signals active API and flag evolution alongside fast-moving upstream `MLX` versions.
* **User pain points:** Port `8000` collisions with `mlx-lm` and `oMLX`, Python environment fragility, and macOS-only platform support.

---

## Architectural Trade-offs and Limitations

* **Apple Silicon dependency:** Tied to Apple `MLX` and `Metal` frameworks; zero support for CUDA, ROCm, or Vulkan desktops.
* **Python GIL and runtime weight:** Adds Python memory overhead and dependency upgrades compared to native Rust binaries.
* **No built-in UI or lease broker:** Leaves model discovery, download hygiene, and Cargo-build memory backpressure to external callers.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `Apache-2.0` adaptation of `vLLM` paged KV caching and continuous batching for Apple Silicon MLX (`v0.7.0`). | Pre-1.0 ecosystem scale (`1,680` stars), Python overhead, macOS-only support, and port `8000` ambiguity with peer MLX servers. |
| **Opportunities** | **Threats** |
| Serve lightweight concurrent local agent swarms on unified-memory Mac Studio and MacBook Pro hosts. | Larger projects (`oMLX`, `mlx-lm`) and native Rust engines (`srx-llm-local`, `mistral.rs`) absorb overlapping user demand. |

* **Strategic takeaway:** `vllm-mlx` brings useful paged-KV scheduling ideas to MLX; Sharbh connects optionally over HTTP as `Interop` while keeping its primary runtime pure Rust.

---

## Competitive Positioning and TCO

| Dimension | vllm-mlx (`v0.7.0`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python + Apple MLX | Pure-Rust `Candle` + `gqa.rs` + `kv.rs` |
| KV strategy | Paged KV + continuous batching | Volatile two-slot `KvArena` with LCP reuse |
| Platform support | macOS Apple Silicon only | Cross-platform target (Metal / CPU / CUDA) |
| Packaging | Python package environment | Single Rust binary (`srx-llm-local`) |
| Memory coordination | Server-internal KV cap | Integrated with `srxd` Resource Lease Broker |

* **Operational TCO:** Keeping `vllm-mlx` outside the core install avoids Python environment maintenance on developer machines while preserving compatibility for existing MLX users.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Apple Silicon power user:** Wants `vLLM`-like batching across multiple parallel local agent sessions on a Mac.
* **MLX researcher:** Experiments with paged KV allocation and quantization parameters without CUDA servers.
* **Cross-platform team:** Needs one local engine across macOS, Linux, and Windows and selects `srx-llm-local`.
* **Switching costs:** Low; standard OpenAI-compatible HTTP lets teams swap `vllm-mlx`, `oMLX`, `mlx-lm`, or `srx-llm-local` freely.

---

## STRIDE Threat Model

| Category | Risk in vllm-mlx (`v0.7.0`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Port `8000` conflict misidentifies peer MLX server | Fingerprint JSON `owned_by` fields in `probe.rs` |
| **Tampering** | Malicious safetensors checkpoint loaded from hub | Restrict auto-discovery to trusted loopback endpoints |
| **Repudiation** | Missing trace of served model version per request | Record endpoint, model, and usage in `srx-audit.db` |
| **Information Disclosure** | Server re-bound to LAN sends prompts in plaintext | Reject non-loopback plaintext HTTP in `srx-llm` |
| **Denial of Service** | Unbounded concurrent batch exhausts unified RAM | Cap client concurrency and active `srxd` leases |
| **Elevation of Privilege** | Unsafe remote code in Python model loader | Never pass `trust_remote_code` flags from `srx` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Port `8000` busy with `mlx-lm` or `oMLX` | Misrouted backend | Low | `probe.rs` JSON check | Match distinct server fingerprints |
| Pre-1.0 CLI flag drift | Launch script breaks | Medium | Startup error | Keep `srx` integration HTTP-only |
| Excess batch triggers macOS swap | System lag | High | RSS/swap telemetry | Enforce client token and concurrency caps |
| Python/MLX upgrade mismatch | Server fails to start | Medium | Health probe timeout | Fall back cleanly to `srx-llm-local` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Apple Silicon developers and ML engineers running concurrent OpenAI-compatible agent workloads locally on MLX. |
| **Positioning & Messaging** | Brings `vLLM`-style paged KV caching and continuous batching directly to unified-memory Macs with one CLI command. |
| **Distribution & Acquisition Channels** | Distributed via `waybarrios/vllm-mlx` (`1,680` stars, `v0.7.0`, `Apache-2.0`) and Python package installs. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source package (`$0`); commercial support or revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-source GitHub adoption fueled by downstream integrations (such as `oMLX`) and MLX community benchmarks. |
| **Ecosystem, Partnerships & Moats** | Early mover on paged KV scheduling in MLX; thin moat against larger servers (`oMLX`, `mlx-lm`) and Rust engines. |
| **Retention, Expansion & Risks** | Smaller maintainer base (`1,680` stars), Python packaging friction, and macOS-only scope limit broad enterprise reach. |

### Sharbh Counter-GTM Playbook

* **Zero-friction loopback discovery:** Detect running `vllm-mlx` servers in `crates/srx-llm/src/probe.rs` and route via `EngineKind::VllmMlx` in `http.rs` (`ADR-0011`).
* **Pure-Rust native default:** Deliver cross-platform unified GQA decoding and two-slot volatile KV reuse inside `srx-llm-local` under `MIT` core (`ADR-0006`).
* **Strict transport hygiene:** Reject non-loopback plaintext HTTP and never invoke Python or `trust_remote_code` from `srx`.

---

## How Sharbh Surpasses or Uses This

### What Makes vllm-mlx Effective Today

* Adapts `vLLM`-style paged KV caching and continuous batching to Apple Silicon `MLX` under `Apache-2.0` (`v0.7.0`, `1,680` stars), influencing downstream macOS servers.

### How Sharbh Outperforms or Uses It

* **Optional loopback `Interop`:** `crates/srx-llm/src/probe.rs` tags active instances as `RuntimeClass::DiscoveredBestEffort`, and `crates/srx-llm/src/http.rs` routes via `EngineKind::VllmMlx`.
* **Cross-platform pure-Rust engine:** `crates/srx-llm/src/gqa.rs` and `kv.rs` run native Metal/CPU inference without Python or macOS-only lock-in (`ADR-0011`).
* **Fail-closed core:** Preserves `MIT` core licensing (`ADR-0006`) and refuses remote-code flags or unencrypted LAN traffic.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python runtime overhead and dependency skew across macOS updates.
* Apple Silicon-only execution that leaves Linux and Windows developers unsupported.
* Pre-1.0 CLI instability embedded inside the primary ADE control path.

---

## Primary Sources

* [waybarrios/vllm-mlx Repository (Apache-2.0)](https://github.com/waybarrios/vllm-mlx)
* [waybarrios/vllm-mlx Releases](https://github.com/waybarrios/vllm-mlx/releases)
* [waybarrios/vllm-mlx Issues](https://github.com/waybarrios/vllm-mlx/issues)
* [waybarrios/vllm-mlx README](https://github.com/waybarrios/vllm-mlx/blob/main/README.md)

---

## Cross-References

* [oMLX Dossier](../omlx/README.md)
* [mlx-lm Dossier](../mlx-lm/README.md)
* [vLLM Dossier](../vllm/README.md)
* [SGLang Dossier](../sglang/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

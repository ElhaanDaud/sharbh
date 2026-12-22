# `llama.cpp` (`llama-server`)

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** C and C++ (`ggml` tensor library with `Metal`, `CUDA`, `Vulkan`, `ROCm`, `SYCL`, and SIMD CPU backends) plus OpenAI-compatible HTTP server (`llama-server`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`llama.cpp` (`llama-server`)** (`ggml-org/llama.cpp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ggml-org/llama.cpp` | SPDX `MIT` | release `v1.2.0` | stars `140,053` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `llama-cli`, `llama-server`, and `llama-quantize` cover inference, serving, and GGUF quantization. |
| **TUI** | None | Interactive stdin/stdout prompt mode exists; no full ADE multiplexer or editor ships. |
| **Desktop GUI** | Indirect | Built-in localhost web chat UI served by `llama-server`; no standalone native desktop app. |
| **IDE** | Client target | Consumed over loopback OpenAI-compatible HTTP (`127.0.0.1:8080`). |
| **Web** | Partial | Embedded browser chat frontend hosted by `llama-server` for chat and prompt inspection. |
| **Mobile** | Library | C/C++ `ggml` embeds through third-party community bindings on iOS and Android. |
| **Tablet** | Library | Same embedded `ggml` runtime path or local LAN browser sessions against `llama-server`. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Core server flags:** `llama-server -m <model.gguf> --host 127.0.0.1 --port 8080 --ctx-size <N|0> --parallel <N|-1> --n-gpu-layers <N|auto|all> --jinja` configures model, binding, slots, offload, and chat templates.
* **Context and batching:** `--ctx-size 0` reads default context length from GGUF metadata; `--parallel -1` selects automatic slot batching.
* **Grammar constraints:** `--grammar` or `--grammar-file` loads `GBNF` grammars; built-in `GBNF` and `llguidance` samplers restrict token output directly inside the decoding loop.
* **Speculative draft flag:** `--model-draft` pairs a compact draft `GGUF` model with a target model during decoding.
* **Community wrappers:** Tools such as `Ollama`, `LM Studio`, and language-binding crates wrap `llama.cpp` kernels or `llama-server` binaries.

---

## Core Concepts & Technical Mechanisms

`llama.cpp` (`v1.2.0`) is the widely adopted C/C++ runtime for quantized local `GGUF` inference across consumer laptops and workstations.

* **Day-zero model coverage:** New open-weight releases frequently receive `GGUF` quantization and tensor kernel support in `llama.cpp` before other local serving stacks.
* **Cross-vendor hardware backends:** Executes via `Apple Metal`, `CUDA`, `Vulkan`, `ROCm`, `SYCL`, and SIMD CPU paths using memory-mapped weight loading.
* **Constrained decoding (`GBNF` / `llguidance`):** Applies grammar-guided token masking directly inside the sampler loop for reliable structured JSON and tool-call output.
* **OpenAI-compatible `llama-server`:** Serves `/v1/chat/completions`, `/v1/embeddings`, slot-based KV caching, continuous batching, speculative decoding, and a built-in Web UI over localhost HTTP.
* **Continuous batching and templates:** Shares context memory across `--parallel` slots and applies embedded `GGUF` Jinja templates when started with `--jinja`.
* **`GGUF` quantization family:** Supports Q4 through Q8, K-quants, and IQ-quants so developers fit large weights inside bounded laptop RAM or VRAM.
* **Strict loopback posture:** Operates offline with no outbound network access once `GGUF` model weights reside on local storage.
* **CLI and quantization suite:** Pairs `llama-cli` for prompt runs and `llama-quantize` for offline `GGUF` compression next to `llama-server`.
* **Context and GPU offload tuning:** Uses `--ctx-size` (`0` reads metadata) and `--n-gpu-layers` (`auto` or `all`) to fit RAM or VRAM limits.
* **Speculative draft decoding:** Accepts `--model-draft` to pair a small draft `GGUF` file with a larger target model.
* **Supervised `LlmTransport` facade:** Connects to Sharbh over `127.0.0.1:8080` through `LlmTransport` while `ResourceLeaseBroker` governs idle slots inside `Airgap-Local` mode.

```mermaid
flowchart LR
    Agent["Sharbh srx-llm (LlmTransport)"] --> Broker["ResourceLeaseBroker (VRAM Budget)"]
    Broker --> Server["Crash-Isolated llama-server (127.0.0.1:8080)"]
    Server --> Slots["Continuous Batching (--parallel / --ctx-size)"]
    Slots --> Sampler["GBNF / llguidance Sampler + --jinja"]
    Sampler --> Back["ggml (Metal / Vulkan / CUDA / ROCm / SYCL / CPU)"]
```

---

## Release Notes and Feature Evolution

* **`v1.2.0` (`pushed 2026-12-20`, `139,924` stars, `MIT`):** Active local GGUF inference release uniting `ggml` Metal/Vulkan/CUDA/ROCm/SYCL/CPU kernels, OpenAI-compatible `llama-server`, `--jinja` template parsing, speculative decoding, and `GBNF`/`llguidance` constrained decoding.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag (Alias) | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Model path** | `-m <path.gguf>` | Loads quantized local GGUF weights | `Airgap-Local` weights registry |
| **Bind host & port** | `--host`, `--port` | `127.0.0.1` safe bind; default port `8080` | Loopback-only `LlmTransport` |
| **Context window** | `--ctx-size` (`-c`) | `0` reads GGUF metadata length | Per-task token budget |
| **Parallel slots** | `--parallel` (`-np`) | Enables continuous batching (`-1` auto) | `ResourceLeaseBroker` slot cap |
| **GPU layer offload** | `--n-gpu-layers` (`-ngl`) | Integer, `auto`, or `all` | Dynamic memory-pressure tuning |
| **Chat template** | `--jinja` | Parses model-embedded Jinja template | Accurate tool-call framing |

---

## Developer Workflow Analysis

1. **Discover binary:** `srx doctor` finds a user-installed `llama-server` or active loopback endpoint without linking C++ FFI.
2. **Start supervised server:** `srx-llm` launches `llama-server` bound to `127.0.0.1` with explicit `--ctx-size`, `--parallel`, and `-ngl all`.
3. **Constrain tool calls:** Requests pass through `--jinja` templates and `GBNF`/`llguidance` grammar masks for valid JSON output.
4. **Yield memory to builds:** `ResourceLeaseBroker` pauses or unloads idle slots before heavy `cargo check` or browser QA runs.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `139,924` GitHub stars (`ggml-org/llama.cpp`, release `v1.2.0`, pushed `2026-12-20`, SPDX license `MIT`).
* **Quantization coverage:** Supports Q4 through Q8, K-quants, and IQ-quants across Apple Metal, Vulkan, CUDA, ROCm, SYCL, and CPU SIMD.
* **Head-to-head parity:** Exact throughput and VRAM contention metrics against `mistral.rs` remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **C/C++ crash blast radius:** Linking `ggml` via FFI risks segfaults or aborts taking down `srxd`; Sharbh isolates it out-of-process.
* **Untrusted `GGUF` parsing risk:** Parsing complex binary model metadata in C/C++ expands memory-corruption exposure when loading unverified third-party weight files.
* **LAN exposure hazard:** Passing `--host 0.0.0.0` exposes unauthenticated local inference across untrusted networks.
* **VRAM OOM contention (pain point):** Unmanaged `llama-server` slots compete directly with Rust builds and headless browsers for unified memory.
* **Binary packaging policy:** Sharbh keeps `llama-server` outside its core `MIT` Rust release archive to avoid shipping platform-specific CUDA/Vulkan/Metal C++ binaries.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-source `MIT` C/C++ runtime with `139,924` stars (`v1.2.0`), day-zero `GGUF` coverage, `Metal`/`CUDA`/`Vulkan`/`ROCm`/`SYCL`/SIMD backends, `GBNF`/`llguidance` samplers, and offline `llama-server`. |
| **Weaknesses** | C/C++ `ggml` memory-corruption exposure on untrusted `GGUF` files, platform-specific GPU binary weight, and no built-in cross-process VRAM lease broker. |
| **Opportunities** | Supervise user-installed `llama-server` out-of-process behind `LlmTransport` and `ResourceLeaseBroker` for crash-isolated `Airgap-Local` inference across consumer hardware. |
| **Threats** | Native Rust stacks such as `mistral.rs` narrow the deployment gap on standard models, while OS OOM kills degrade local IDE responsiveness under unmanaged slot growth. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`llama.cpp` (`llama-server`)** | `MIT` (`$0` software license) | Broadest day-zero `GGUF` compatibility across consumer GPUs and CPUs. | External C/C++ binary management; `Unmeasured` VRAM contention vs. `mistral.rs`. |
| **`Ollama`** | `MIT` (`$0` software license) | Zero-friction `Modelfile` registry UX wrapping `llama.cpp` and `MLX`. | Extra Go daemon layer outside Sharbh memory governance. |
| **`mistral.rs`** | Permissive Rust OSS (`$0` software) | Default embedded pure-Rust inference inside Sharbh without C++ FFI. | Newer model architectures may lag `llama.cpp` day-zero `GGUF` support. |
| **`vLLM`** | `Apache-2.0` (`$0` software license) | Multi-GPU team cluster throughput (`PagedAttention`, `FP8`, `NCCL`). | Heavy Python/CUDA stack unsuitable for solo offline laptops. |

* **Hardware and energy TCO:** Exact tokens per watt and RAM-pressure latency versus `mistral.rs` remain `Unmeasured` inside Sharbh CI. Users pay only for local hardware and storage (`$0` per-token API fees).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Offline Solo Developer:** Runs quantized `GGUF` models locally inside `Airgap-Local` mode with zero cloud egress and strict `127.0.0.1` loopback binding.
* **Early-Adopter ML Engineer:** Tests new open-weight releases on day zero via `llama-quantize` and `--grammar-file` before other runtimes add kernels.
* **ADE Systems Integrator:** Routes Sharbh `srx-llm` traffic to `llama-server` through `LlmTransport` without C/C++ FFI linkage inside `srxd`.
* **Switching costs:** Low on Sharbh because `LlmTransport` abstracts `/v1/chat/completions` and `/v1/embeddings`; moderate for custom `GBNF` scripts or model-specific `--jinja` templates.

---

## STRIDE Threat Model

| Threat | Mechanism in `llama.cpp` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Local process binds `127.0.0.1:8080` ahead of `llama-server` or impersonates the endpoint. | `srx-llm` spawns supervised child processes on explicit loopback ports and validates `/v1/models` readiness. |
| **Tampering** | Malicious `GGUF` metadata corrupts C/C++ `ggml` parsers or alters output templates. | Run `llama-server` out-of-process inside `srx-sandbox` with zero FFI linkage into `srxd`. |
| **Repudiation** | Unlogged prompt calls obscure which local model produced an automated patch. | Record local model ID, endpoint hash, and slot parameters in `srx-llm` execution logs. |
| **Information Disclosure** | `--host 0.0.0.0` exposes unauthenticated inference endpoints to local networks. | Reject non-loopback `--host` defaults in `srx doctor` and enforce `Airgap-Local` loopback checks. |
| **Denial of Service** | Unbounded `--parallel` slots or `--ctx-size` allocations trigger OS OOM kills during builds. | `ResourceLeaseBroker` caps active slots and unloads idle processes before heavy build tasks. |
| **Elevation of Privilege** | Memory-corruption bug in C/C++ tensor parsing executes arbitrary code in the host process. | Process isolation keeps crash and exploit blast radius outside `srxd`, `srx-pty`, and `srx-ui`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **`llama-server` segfault on malformed `GGUF`** | High | Low | Child exit code monitor in `srx-llm` | Crash-isolate out-of-process; surface diagnostic error and fall back to `mistral.rs` or explicit user prompt. |
| **VRAM OOM during parallel `cargo check`** | High | Medium | `ResourceLeaseBroker` memory-pressure probe | Cap `--parallel` slots and unload idle weights before builds or browser QA tasks. |
| **Malformed JSON tool call from template mismatch** | Medium | Medium | Sampler schema validation failure | Enable `--jinja` with `GBNF` or `llguidance` grammar constraints inside the decode loop. |
| **Accidental `0.0.0.0` LAN bind** | High | Low | `srx doctor` socket-bind audit | Warn and refuse managed launch with non-loopback `--host` values. |
| **Missing user-installed `llama-server` binary** | Low | Medium | `srx doctor` `PATH` check | Report optional `Interop` absence cleanly and keep native `mistral.rs` available. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Local AI developers, hardware enthusiasts, and privacy engineers who run quantized `GGUF` open-weight models offline across consumer CPUs and GPUs. |
| **Positioning & Messaging** | Serves as the day-zero `MIT` local inference engine (`v1.2.0`) that unites `ggml` (`Metal`, `CUDA`, `Vulkan`, `ROCm`, `SYCL`, SIMD) with `llama-server` and `GBNF`/`llguidance`. |
| **Distribution & Acquisition Channels** | Dominant organic reach with `140,053` GitHub stars on `ggml-org/llama.cpp`, `llama-cli`/`llama-server`/`llama-quantize` binaries, Hugging Face `GGUF` models, and wrappers (`Ollama`, `LM Studio`). |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source C/C++ software; commercial monetization or paid licenses are `Undisclosed` (none documented), so users pay hardware and electricity costs only. |
| **Sales Motion & Adoption Loop** | New open-weight models ship `GGUF` quants on day zero, pulling developers to run `llama-server` locally on `127.0.0.1:8080` or connect IDE clients via `/v1/chat/completions`. |
| **Ecosystem, Partnerships & Moats** | Unmatched `140,053`-star `GGUF` format gravity, cross-vendor GPU kernel coverage, `--jinja` templates, speculative draft decoding, and downstream wrapper adoption. |
| **Retention, Expansion & Risks** | C/C++ `ggml` memory-corruption risk on untrusted `GGUF` files, platform-specific GPU binary weight, `--host 0.0.0.0` LAN hazards, and unmanaged VRAM OOMs against builds drive out-of-process supervision. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position `llama.cpp` (`llama-server` `v1.2.0`) as an out-of-process `Interop` engine discovered by `srx doctor`. Call it over `127.0.0.1` loopback via `srx-llm`'s `LlmTransport` trait.
* **Zero-lock-in land-and-expand path:** Default native pure-Rust inference to `mistral.rs` with zero C++ FFI. Supervise user-installed `llama-server` inside `srx-sandbox` under `ResourceLeaseBroker` slot caps, `--jinja` + `GBNF`/`llguidance` checks, and `Airgap-Local` loopback rules.
* **Boundary messaging:** Never link C/C++ `ggml` into `srxd`, `srx-pty`, or `srx-ui` or ship CUDA/Vulkan/Metal binaries in Sharbh's `MIT` archive. Keep `llama.cpp` crash-isolated and cleanly swappable.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Broadest day-zero `GGUF` architecture coverage, mature quantization matrix, and portable GPU backends across consumer developer hardware.
* Mature loopback OpenAI-compatible HTTP server (`llama-server`) with built-in `GBNF` grammars, continuous batching, and speculative decoding.

### How Sharbh Outperforms or Uses It
* **Crash-isolated `Interop` process:** `srx doctor` discovers user-installed `llama-server` binaries and running localhost endpoints; `srx-llm` supervises `llama-server` out-of-process with zero C/C++ FFI linked into Sharbh.
* **Unified `LlmTransport` facade:** Calls `llama-server` over `127.0.0.1` HTTP via the same trait used for `mistral.rs`, `Ollama`, `mlx-lm`, `vLLM`, and cloud endpoints.
* **Resource Lease Broker:** Tracks `llama-server` RAM and VRAM budgets, pausing or unloading idle slots under pressure so builds and tests avoid OS OOM kills.
* **Strict `MIT` core and `Airgap-Local` mode:** Keeps Sharbh core `MIT` with zero bundled GPU C++ binaries, binding strictly to loopback for offline work.

### Structural Weaknesses Sharbh Refuses to Inherit
* No C/C++ `ggml` or `llama.cpp` FFI linked directly into `srxd`, `srx-pty`, or `srx-ui`.
* No heavy `CUDA`, `Metal`, `Vulkan`, or `ROCm` server binaries bundled inside core Sharbh release archives.
* No unmanaged background model processes holding unified memory during active builds or test suites.

---

## Primary Sources

* [ggml-org/llama.cpp GitHub repository](https://github.com/ggml-org/llama.cpp)
* [`llama.cpp` Releases (`v1.2.0`)](https://github.com/ggml-org/llama.cpp/releases)
* [`llama-server` HTTP documentation](https://github.com/ggml-org/llama.cpp/tree/master/tools/server)
* [GGUF format specification](https://github.com/ggml-org/ggml/blob/master/docs/gguf.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 8A, 17.2, 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# `mistral.rs` (`EricLBuehler/mistral.rs`)

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [EricLBuehler/mistral.rs](https://github.com/EricLBuehler/mistral.rs)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (`Candle` backend, `mistralrs-core`, `mistralrs-audio`, `mistralrs-flash-attn`, `mistralrs-mcp`, Metal/CUDA/CPU, `ISQ`, `PagedAttention`)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `EricLBuehler/mistral.rs` | SPDX `MIT` | release `v0.9.5` | stars `7,958` | pushed `2026-12-04` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mistralrs serve` and interactive runner with OpenAI (`/v1/chat`, `/v1/responses`) and Anthropic (`/v1/messages`) endpoints. |
| **TUI** | Partial | Interactive CLI chat mode for local model testing. |
| **Desktop GUI** | None | Embeddable Rust SDK and headless inference server. |
| **IDE** | Indirect | Any IDE connects over local OpenAI/Anthropic-compatible HTTP endpoints. |
| **Web** | None | No browser `wasm32` runtime; server exposes HTTP/SSE APIs. |
| **Mobile** | Library | Rust library compiles for Metal/iOS targets within memory limits. |
| **Tablet** | Library | Same Metal/Apple Silicon unified-memory path. |
| **TV** | None | Headless compute engine only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Metal default (`v0.9.5`):** Enables `PagedAttention` by default on supported Metal models with automated unified-memory planning across CLI and SDK.
* **Anthropic Messages parity:** Serves `/v1/messages` and `/v1/messages/count_tokens` directly alongside `/v1/chat`, `/v1/responses`, and `/v1/skills`.
* **Built-in quantization formats:** Supports dynamic in-situ quantization (`ISQ`) across `GGUF`, `GPTQ`, `AWQ`, `HQQ`, `FP8`, and `bitsandbytes` (`Bnb`).
* **CUDA kernel builds:** `mistralrs-flash-attn` targets NVIDIA H100 SXM, B200, GB10, and CUDA 13.4 source builds.

---

## Core Concepts and Technical Mechanisms

* **Modular Rust workspace:** Splits core inference (`mistralrs-core`), speech pipelines (`mistralrs-audio`), FlashAttention-2 CUDA kernels (`mistralrs-flash-attn`), and MCP client/server hooks (`mistralrs-mcp`).
* **`Candle`-backed execution:** Runs pure-Rust tensor graphs with zero Python interpreter, avoiding PyTorch/CUDA wheel sprawl during inference.
* **In-Situ Quantization (`ISQ`):** Quantizes unquantized safetensors weights dynamically on load, trimming VRAM footprints without shipping separate pre-quantized artifacts on disk.
* **`PagedAttention` + prefix caching:** Cuts KV-cache fragmentation for long-context concurrent requests while chunked prefill lowers time-to-first-token (`TTFT`).
* **Interleaved multimodal pipelines:** Processes text, images, audio, and video streams inside one ordered transformer input stream.
* **Built-in constrained decoding:** Integrates `llguidance` natively for CFG and JSON Schema token masking with minimal CPU overhead.
* **Anthropic and OpenAI API parity:** Serves `/v1/messages`, `/v1/messages/count_tokens`, `/v1/chat`, `/v1/responses`, and `/v1/skills` from one Rust binary.
* **Metal `PagedAttention` default (`v0.9.5`):** Enables `PagedAttention` with automated unified-memory planning on supported Apple Silicon models across CLI and SDK.
* **Multi-format quantization matrix:** Supports `ISQ` across `GGUF`, `GPTQ`, `AWQ`, `HQQ`, `FP8`, and `bitsandbytes` (`Bnb`) using `--isq` flags (`Q4_0`, `Q4_K_M`, `Q8_0`, `fp8`).
* **Server tool isolation rule:** Ships optional built-in Python/shell/web loops that Sharbh disables explicitly so `AgentPolicyGate` and `Cedar` stay the sole tool boundary.

```mermaid
flowchart LR
    Client["srx-agent / HTTP / SDK"] --> Api["OpenAI /v1/chat + Anthropic /v1/messages"]
    Api --> Core["mistralrs-core (Candle + PagedAttention)"]
    Core --> Isq["ISQ Quantizer (GGUF / AWQ / FP8 / HQQ)"]
    Core --> Llg["llguidance Grammar Masking"]
    Core --> Hw["Metal / CUDA FlashAttention-2 / CPU"]
    Core --> Mcp["mistralrs-mcp"]
```

---

## Release Notes and Feature Evolution

* **`v0.9.5` (`pushed 2026-12-04`, `7,954` stars, `MIT`):** Enabled `PagedAttention` by default on supported Metal models with automated unified-memory planning, added Anthropic `/v1/messages` and `/v1/messages/count_tokens` parity alongside OpenAI `/v1/chat`/`/v1/responses`/`/v1/skills`, and added CUDA 13.4 / H100 / B200 / GB10 FlashAttention-2 builds.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Format / Endpoint | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Serve CLI flags** | `mistralrs serve --isq <type> --port <port>` | `--isq` (`Q4_0`, `Q4_K_M`, `Q8_0`, `fp8`); local port | Lazy VRAM-leased `srx-llm` |
| **Quantization formats** | `ISQ`, `GGUF`, `GPTQ`, `AWQ`, `HQQ`, `FP8`, `Bnb` | Dynamic load-time quantization cuts VRAM | SHA-256 cached weights |
| **HTTP API endpoints** | `/v1/chat`, `/v1/responses`, `/v1/messages`, `/v1/messages/count_tokens`, `/v1/skills` | Dual OpenAI and Anthropic wire compatibility | `srx-llm` local endpoint |
| **Constrained decoding** | `llguidance` | Native CFG and JSON Schema token masking | `srx-llm` grammar gate |
| **Server tool safety** | Built-in Python/shell/web loop | Disabled in Sharbh so `Cedar` stays sole boundary | `AgentPolicyGate` |

---

## Developer Workflow Analysis

1. **Lazy worker launch:** Supervisor starts `mistralrs serve --isq Q4_K_M --port 1234` (or embeds `mistralrs-core`) under a VRAM lease with built-in server tools disabled.
2. **In-situ quantization:** Server quantizes safetensors weights dynamically on load to fit laptop unified memory or GPU VRAM.
3. **Prefix-cached decoding:** Agents hit `/v1/chat` or `/v1/messages` with `PagedAttention` prefix reuse and `llguidance` JSON Schema constraints.
4. **Clean eviction:** When idle or under memory pressure, the Resource Lease Broker unloads the worker cleanly.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `7,954` GitHub stars (`EricLBuehler/mistral.rs`, `v0.9.5`, pushed `2026-12-04`).
* **Tok/s and VRAM vs. `llama.cpp` / `mlx-lm`:** Exact model-specific decode throughput, `TTFT`, and unified-memory RSS inside Sharbh `srx-llm` remain `Unmeasured` until Checkpoint `0C` local inference benchmarks.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Note that `mistral.rs` ships an optional built-in agentic loop (Python code execution, shell execution, web search) inside its server mode. Sharbh disables built-in tool execution and uses pure inference behind `srx-llm` + `srx-sandbox`.
* **CVEs and advisories:** No major standalone NVD CVE disclosed for `EricLBuehler/mistral.rs` as of `2026-12-20`. Supply-chain audits must cover optional CUDA C/C++ kernels and downloaded Hugging Face weights (SHA-256 verification required).
* **Compile time and feature bloat (pain point):** Compiling CUDA/Metal kernels plus full multimodal crates inflates build times and binary size if linked directly into `srxd`.
* **Model parity lag (pain point):** Newly released model architectures occasionally land earlier in `llama.cpp` or `mlx-lm` before `Candle`/`mistral.rs` kernels catch up.

---

## Architectural Trade-offs and Limitations

* **Heavy compile-time footprint:** Must stay isolated inside lazy `srx-llm` worker binaries — never linked into minimal `<50 MB` `srxd`.
* **Built-in server tool surface:** Enabling `mistral.rs`'s optional Python/shell/search loop bypasses ADE `Cedar` gating unless disabled explicitly.
* **CUDA/Metal driver matrix:** Custom `mistralrs-flash-attn` kernels add GPU driver and toolchain pinning overhead outside pure CPU Cargo builds.
* **Weight provenance:** Requires external SHA-256 digest pinning and user-cache separation outside Sharbh's `MIT` release archive.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Pure-Rust `MIT` inference server (`7,954` stars, `v0.9.5`) avoiding Python/PyTorch/vLLM runtime sprawl. | Compiling CUDA/Metal kernels plus multimodal crates inflates build times and binary size inside core daemons. |
| `ISQ`, `PagedAttention` default on Metal (`v0.9.5`), prefix caching, and native `llguidance` grammar masking. | Optional built-in server loop (Python/shell/web) bypasses ADE `Cedar` gating unless disabled explicitly. |
| Serves OpenAI (`/v1/chat`, `/v1/responses`) and Anthropic (`/v1/messages`, `count_tokens`) APIs natively. | Newly released model architectures sometimes land earlier in `llama.cpp` or `mlx-lm`. |
| Supports `GGUF`, `GPTQ`, `AWQ`, `HQQ`, `FP8`, and `Bnb` quantization plus CUDA 13.4 FlashAttention-2. | Downloaded Hugging Face weights need external SHA-256 verification and separate license review. |

| Opportunities | Threats |
| :--- | :--- |
| Run `mistral.rs` strictly inside lazy VRAM-leased `srx-llm` child processes behind `LocalInferenceBackend`. | CUDA C/C++ kernels (`mistralrs-flash-attn`) expand driver crash and native build-chain surface. |
| Pair dynamic `ISQ` load-time quantization with `ResourceLeaseBroker` to fit laptop unified memory cleanly. | Unpinned or malicious downloaded weights pose deserialization and supply-chain risks. |
| Combine `mistral.rs`, `llama-server`, and `mlx-lm` (`Interop`) so users always get day-one model support. | Linking heavy multimodal inference crates into `srxd` destroys `<50 MB` idle RSS targets. |
| Enforce `llguidance` JSON Schema decoding directly on local small-model routing and structured edits. | Rapid CUDA/Metal driver updates require continuous toolchain pinning and CI matrix checks. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Deploy `mistral.rs` (`MIT`) as Sharbh's `Foundation` Rust backend inside lazy VRAM-leased `srx-llm` workers (`ADR-0002`, `ADR-0004`).
* **WO (Weaknesses + Opportunities):** Disable built-in server tools completely and keep `mistralrs-core` out of `<50 MB` `srxd` while pairing with `llama-server`/`mlx-lm`.
* **ST (Strengths + Threats):** Keep pure-Rust `llguidance` decoding and `PagedAttention` while enforcing SHA-256 digest pinning on every cached weight file.
* **WT (Weaknesses + Threats):** Never bundle external model weights in release archives or run un-gated Python/shell loops inside inference processes.

## Competitive Positioning and TCO

| Dimension | `mistral.rs` (`v0.9.5`) | Direct Rivals (`llama.cpp` / `vLLM`) | Sharbh (`srx-llm` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` pure-Rust crate/server; \$0 license with zero cloud API fees. | `llama.cpp`: `MIT` C++. `vLLM`: `Apache-2.0` Python/CUDA. | `MIT` core spawning lazy `srx-llm` (`mistral.rs` + `Interop` peers). |
| **Idle Footprint** | Tok/s, `TTFT`, and RSS remain `Unmeasured` until Checkpoint `0C` benchmarks. | `llama.cpp`: lean C++ server. `vLLM`: multi-GB Python/PyTorch. | Zero idle VRAM; `ResourceLeaseBroker` unloads worker when idle. |
| **Offline / Air-Gap** | 100% offline once weights cached locally with SHA-256 check. | Both run offline with local weights. | 100% air-gapped local inference with zero bundled weights. |
| **Extensibility** | `/v1/chat`, `/v1/responses`, `/v1/messages`, `/v1/skills`, `ISQ`, `llguidance`, `MCP`. | `llama.cpp`: OpenAI server + GGUF. `vLLM`: high-batch serving. | `LocalInferenceBackend` unifying `mistral.rs`, `llama-server`, `mlx-lm`. |
| **Governance / License** | `MIT` (`EricLBuehler/mistral.rs`, `7,954` stars). | `llama.cpp`: `MIT`. `vLLM`: `Apache-2.0`. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Local-First Developer** | Run quantized LLMs on Apple Silicon or NVIDIA laptops with zero Python/vLLM setup. | Compile times grow fast with CUDA/Metal kernels; new architectures can lag `llama.cpp`. | Low: OpenAI and Anthropic HTTP endpoints swap cleanly across engines. | Prebuilt lazy `srx-llm` worker with `ISQ`, `PagedAttention`, and `llama-server` fallback. |
| **Structured-Output Builder** | Enforce exact JSON Schema and CFG tool-call shapes locally with minimal CPU latency. | External Python grammar wrappers add serialization overhead and latency. | Low: standard JSON Schema / CFG constraints port cleanly. | Built-in `llguidance` decoding directly inside `srx-llm`. |
| **Security-Conscious Team** | Serve local inference inside air-gapped machines without un-gated server-side tools. | Built-in Python/shell/web loop bypasses ADE policy rules if left enabled. | Low: simple config flag disables built-in server tools cleanly. | `srx-llm` strips server tools so `Cedar` + `srx-sandbox` stay sole boundary. |

## STRIDE Threat Model

| Threat Category | Attack Vector in `mistral.rs` | Current Mitigation (`v0.9.5`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious local process binds or hijacks inference HTTP port `1234`. | Configurable port binding; pure inference server mode. | Bind strictly to loopback/permissioned `UDS` inside `srx-llm` supervisor. |
| **Tampering** | Tampered Hugging Face weight file alters outputs or triggers parser bug. | Supports `safetensors` / `ISQ` without pickle execution. | Verify pinned SHA-256 digests on every cached weight file before load. |
| **Repudiation** | Local model invocations bypass token/cost telemetry and audit trails. | Standard HTTP API logs; no built-in hash-chained ledger. | Record model ID, digest, tokens, and `TTFT` inside `srx-audit` + `OTLP`. |
| **Information Disclosure** | Optional built-in web/Python tool sends local repo context off-machine. | Optional feature/mode inside `mistralrs serve`. | Disable built-in Python/shell/web tools strictly; enforce `AirgapLocal` egress. |
| **Denial of Service** | Concurrent long contexts exhaust laptop unified memory or GPU VRAM. | `PagedAttention`, prefix caching, and Metal memory planning. | `ResourceLeaseBroker` caps concurrency and evicts idle workers cleanly. |
| **Elevation of Privilege** | Built-in Python/shell execution loop runs arbitrary commands bypassing `Cedar`. | Disabled when running pure inference server mode. | Isolate `srx-llm` inside `Tier2OsSandbox` with zero tool execution rights. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Built-in server tool loop left enabled** | Critical | Medium | Agent invokes Python/shell bypassing `AgentPolicyGate`. | Config startup check auditing disabled tool flags. | Force pure-inference flags; route all tool calls through `Cedar`. |
| **GPU driver/kernel crash aborts inference worker** | High | Medium | Active completion drops if linked inside `srxd`. | Non-zero exit or CUDA/Metal fault in worker log. | Keep `srx-llm` out of process; restart worker cleanly or fall back to CPU. |
| **New model architecture unsupported in `v0.9.5`** | Low | High | User cannot load newly released local weights day one. | Model architecture load error at startup. | Fall back transparently via `LocalInferenceBackend` to `llama-server`/`mlx-lm`. |
| **Large `ISQ` load exhausts laptop unified memory** | Medium | Medium | OS swap storm or OOM kill during model initialization. | `ResourceLeaseBroker` free-RAM preflight check. | Select smaller quantization (`Q4_K_M`) or refuse load with clear guidance. |
| **Weight file tampered or corrupted in cache** | High | Low | Bad outputs or load crash on untrusted cache entry. | SHA-256 digest verification mismatch before mmap. | Quarantine bad file, abort load fail-closed, and re-fetch explicitly. |
| **CUDA/Metal crates linked into `srxd` binary** | Medium | Medium | Bloats core daemon and breaks pure-CPU Cargo builds. | CI `srxd --no-default-features` build matrix check. | Confine `mistralrs-core` strictly to optional `srx-llm` worker binary. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust systems builders, Apple Silicon laptop developers, and GPU workstation teams who serve local quantized LLMs without Python or PyTorch. |
| **Positioning & Messaging** | Pure-Rust `MIT` inference engine (`EricLBuehler/mistral.rs`, `v0.9.5`) over `Candle` with `ISQ`, Metal `PagedAttention`, `llguidance`, and OpenAI/Anthropic API parity. |
| **Distribution & Acquisition Channels** | GitHub (`7,958` stars), `docs.rs/mistralrs` crate ecosystem (`mistralrs-core`, `mistralrs-audio`, `mistralrs-flash-attn`, `mistralrs-mcp`), and Hugging Face weight pipelines. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source Rust crates and CLI server (`$0`) with zero SaaS lock-in (`Undisclosed` sponsorship revenue). |
| **Sales Motion & Adoption Loop** | Developers launch `mistralrs serve --isq` for local `/v1/chat` or `/v1/messages` endpoints, then embed `mistralrs-core` directly into Rust apps. |
| **Ecosystem, Partnerships & Moats** | Zero-Python `Candle` runtime, dynamic `ISQ` (`GGUF`, `GPTQ`, `AWQ`, `HQQ`, `FP8`, `Bnb`), CUDA 13.4 FlashAttention-2 (H100/B200/GB10), and native `llguidance`. |
| **Retention, Expansion & Risks** | Heavy GPU kernel compile times, model lag behind `llama.cpp`/`mlx-lm`, optional un-gated server tools, and weight SHA checks pose risks. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution:** Adopt `mistral.rs` (`MIT`) as Sharbh's `Foundation` pure-Rust backend behind `LocalInferenceBackend` inside lazy VRAM-leased `srx-llm` child workers (`ADR-0002`, `ADR-0004`, `FF-025`), with full `MIT` attribution.
* **Permissive fallback and governance:** Strip built-in Python/shell/web server tools so `AgentPolicyGate` + `Cedar` remain sole boundaries. Enforce SHA-256 weight digests in `Tier2OsSandbox`, manage memory via `ResourceLeaseBroker`, and keep `llama-server` + `mlx-lm` (`Interop`) ready.
* **Boundary messaging:** Wrap `mistral.rs` behind `LocalInferenceBackend` in an isolated worker binary instead of an early fork or heavy CUDA links in `srxd`.

---

## How Sharbh Surpasses or Uses This

### What Makes `mistral.rs` Effective Today

* Eliminates Python/vLLM server overhead for local `MIT` Rust inference with `ISQ`, `PagedAttention`, Metal default support (`v0.9.5`), and native `llguidance` grammar masking.
* Speaks both OpenAI and Anthropic `/v1/messages` APIs directly out of process.

### How Sharbh Outperforms or Uses It

* **`Foundation` inference backend (`srx-llm`):** Runs strictly inside lazy, VRAM-leased `srx-llm` child processes (`ADR-0002`, `ADR-0004`, `FF-025`) behind Sharbh's `LocalInferenceBackend` trait alongside `llama-server` and `mlx-lm` (`Interop`).
* **Zero bundled weights & disabled server tools:** Fetches user-selected weights into cache with SHA-256 checks and strips `mistral.rs`'s built-in Python/shell loop so `AgentPolicyGate` + `Cedar` stay the sole tool boundary. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking heavy GPU/CUDA inference crates into the `<50 MB` `srxd` daemon.
* Running un-gated Python or shell tools inside the inference server process.
* Bundling external model weights directly inside Sharbh release archives.

---

## Primary Sources

* [mistral.rs GitHub Repository](https://github.com/EricLBuehler/mistral.rs)
* [mistral.rs Releases (`v0.9.5`)](https://github.com/EricLBuehler/mistral.rs/releases)
* [mistral.rs Crate Documentation](https://docs.rs/mistralrs)
* [Candle ML Framework](https://github.com/huggingface/candle)

---

## Cross-References

* [Candle Dossier](../candle/README.md)
* [llguidance Dossier](../llguidance/README.md)
* [llama.cpp Dossier](../llama-cpp/README.md)
* [MLX-LM Dossier](../mlx-lm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

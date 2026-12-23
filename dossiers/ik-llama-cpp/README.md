# ik_llama.cpp

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [ikawrakow/ik_llama.cpp](https://github.com/ikawrakow/ik_llama.cpp)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **C / C++** research fork of `llama.cpp` (`IQ_K` / trellis quants, CPU/CUDA FlashAttention, MLA, tensor offload)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ik_llama.cpp** (`ikawrakow/ik_llama.cpp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ikawrakow/ik_llama.cpp` | SPDX `MIT` | release `t0002` | stars `3,639` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `llama-server` and CLI binaries with specialized quantization, FlashAttention, MLA, and tensor-offload flags. |
| **TUI** | None | Console logs and stdout only. |
| **Desktop GUI** | None | Headless C/C++ inference engine. |
| **IDE** | Indirect | Editors and agents connect via OpenAI-compatible HTTP endpoints. |
| **Web** | Partial | Ships built-in HTTP server endpoints compatible with `llama.cpp` clients. |
| **Mobile** | None | Focused on desktop CPU/hybrid and multi-GPU workstation tuning. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **FlashAttention switch:** `-fa <0|1>` / `--flash-attn` toggles specialized CPU and CUDA FlashAttention paths.
* **MLA execution modes:** `-mla <0|1|2|3>` / `--mla-attn` tunes Multi-Head Latent Attention paths for architectures such as DeepSeek.
* **Per-tensor device rules:** `-ot "blk.X.ffn=CUDA#"` assigns individual FFN/MoE tensors across heterogeneous GPUs (e.g. mixed RTX boards) and CPU.
* **CUDA quantization:** `--cuda-quantize` encodes and repacks quantized tensors directly on CUDA hardware.
* **Peak memory slab cap:** `--slab-size N` limits temporary quantization memory to `N` MiB segments.
* **CMake toggles:** `-DGGML_CUDA=ON`, `-DGGML_BLAS=OFF`, `-DGGML_LLAMAFILE=OFF` (or `GGML_NO_LLAMAFILE=1` in Make).

---

## Core Concepts and Technical Mechanisms

* **`IQ_K` quantization family:** Introduces `IQ2_K`, `IQ3_K`, `IQ4_K`, and `IQ5_K` formats tuned for better quality-per-bit than standard GGUF quants.
* **Trellis-coded quants:** Implements `IQ1_KT` through `IQ4_KT` trellis quantization formats for aggressive low-bit compression.
* **On-the-fly tensor repacking:** Repacks quantized weights for SIMD cache efficiency during load rather than requiring offline conversions.
* **Analytical importance matrices:** Supports estimated/analytical `imatrix` generation without always needing a separate long calibration pass.
* **CPU and CUDA FlashAttention:** Exposes `-fa <0|1>` optimized kernels across both hybrid CPU and GPU attention workloads.
* **Multi-Head Latent Attention (`MLA`):** Ships `-mla <0|1|2|3>` fast paths critical for compressed KV caches in `DeepSeek`-family models.
* **Granular tensor offloading:** `-ot "blk.X.ffn=CUDA#"` lets operators mix disparate GPUs and host CPU RAM on a per-layer basis.
* **Slab-bounded quantization:** `--slab-size N` caps peak RAM consumption during large model encoding runs.
* **CUDA-native encoding:** `--cuda-quantize` accelerates quant creation on NVIDIA GPUs.
* **Why Sharbh uses it as Interop:** Advanced operators needing `IQ_K`/trellis quants or mixed-GPU `-ot` rules run `ik_llama.cpp` externally while Sharbh keeps memory-safe pure-Rust defaults in `srx-llm-local`.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (http.rs)"] -.->|"parse_slug(ik-llama-cpp) Interop"| Api["ik_llama.cpp HTTP Server"]
    Api --> Quant["IQ_K / Trellis Quants (IQ2_K-IQ5_K, IQ1_KT-IQ4_KT)"]
    Api --> Attn["FlashAttention (-fa) & MLA (-mla 0..3)"]
    Attn --> Split["Granular Tensor Offload (-ot blk.X.ffn=CUDA#)"]
    Split --> Hw["Mixed Multi-GPU + SIMD CPU RAM"]
```

---

## Release Notes and Feature Evolution

* **Tag `t0002` (pushed `2026-12-22`, verified `2026-12-23`, `3,639` stars, `MIT`):** Active research fork of `llama.cpp` maintained by Iwan Kawrakow with continuous updates to `IQ_K`, trellis quants, `MLA`, CPU FlashAttention, and heterogeneous `-ot` rules.
* **Divergence from upstream:** Ships experimental quantization types and kernel paths that may not remain wire- or file-compatible with stock `llama.cpp`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `-fa <0|1>`, `--flash-attn` | CLI flag | Toggles CPU/CUDA FlashAttention | External server launch flag |
| `-mla <0|1|2|3>`, `--mla-attn` | CLI flag | Selects MLA attention kernel mode | External DeepSeek optimization |
| `--cuda-quantize` | CLI flag | Encodes/repacks quants on GPU | Offline model prep tool |
| `-ot "blk.X.ffn=CUDA#"` | CLI flag | Per-tensor heterogeneous GPU offload | External multi-GPU tuning |
| `--slab-size N` | CLI flag | Caps quantization RAM slab (`N` MiB) | Offline quant memory guard |
| `-DGGML_LLAMAFILE=OFF` | CMake flag | Disables `llamafile` kernel bundle | Build-time flag only |
| `ik-llama-cpp` / `ik_llama.cpp` | Slug alias | Maps external endpoint in `http.rs` | `parse_slug` in `crates/srx-llm/src/http.rs` |

---

## Developer Workflow Analysis

1. **Build specialized binary:** Operator compiles `ik_llama.cpp` with `-DGGML_CUDA=ON -DGGML_BLAS=OFF -DGGML_LLAMAFILE=OFF`.
2. **Prepare or load `IQ_K` quant:** Engineer runs `--cuda-quantize` with `--slab-size N` or loads an `IQ3_K`/`IQ4_KT` GGUF file.
3. **Tune hybrid offload:** User sets `-fa 1`, `-mla`, and `-ot "blk.X.ffn=CUDA#"` to match available GPUs and host DRAM.
4. **Connect Sharbh `srx-llm`:** Developer configures the loopback URL with engine slug `ik-llama-cpp` (or `ik_llama.cpp`) in `crates/srx-llm/src/http.rs`.
5. **Fallback safely:** Workstations using stock GGUF files run pure-Rust `srx-llm-local` (`ADR-0011`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's benchmark harness.
* **GitHub traction:** `3,639` stars on `ikawrakow/ik_llama.cpp` (`MIT`), release tag `t0002`, pushed `2026-12-22`.
* **Quantization speed and perplexity:** Upstream documents improved quality-per-bit for `IQ_K` and trellis formats; exact comparative benchmarks inside Sharbh remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded at verification date (`2026-12-23`); track upstream `ikawrakow/ik_llama.cpp` and `llama.cpp` memory-safety advisories.
* **Unsafe C/C++ parser surface:** Fork inherits native C/C++ GGUF parsing and SIMD kernel exposure outside Rust memory-safety guarantees.
* **Format compatibility risk:** Custom `IQ_K` and trellis quants often fail to load in stock `llama.cpp`, `Candle`, or other GGUF runners.
* **User pain points:** Source-only CMake build tuning, sparse semantic release tags (`t0002`), and complex manual `-ot` flag syntax.

---

## Architectural Trade-offs and Limitations

* **Power-user complexity:** Requires manual compiler flags, quant format selection, and per-tensor device maps.
* **Ecosystem fragmentation:** Custom quantization types create file lock-in to the `ik_llama.cpp` binary.
* **Memory-unsafe runtime:** C/C++ codebase cannot satisfy Sharbh's `#![forbid(unsafe_code)]` pure-Rust core rule.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `MIT` license (`3,639` stars), specialized `IQ_K` and trellis quants, `-mla` kernels, CPU FlashAttention, and granular `-ot` tensor offload. | Source-build complexity, sparse tagged releases (`t0002`), C/C++ unsafe surface, and custom quant format incompatibility with stock GGUF tools. |
| **Opportunities** | **Threats** |
| Serve enthusiasts running giant MoE models on mixed home GPUs + DDR5 systems at peak quality-per-bit. | Upstream `llama.cpp` merges competing optimizations while pure-Rust engines (`srx-llm-local`, `mistral.rs`) simplify deployment. |

* **Strategic takeaway:** `ik_llama.cpp` pushes the frontier of low-bit CPU/hybrid quantization; Sharbh routes to it optionally as `Interop` via `parse_slug("ik-llama-cpp")` while keeping pure Rust as default.

---

## Competitive Positioning and TCO

| Dimension | ik_llama.cpp (`t0002`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | C / C++ (`ggml` fork) | Pure-Rust `Candle` + `gqa.rs` + `kv.rs` |
| Memory safety | Native C/C++ (unsafe surface) | `#![forbid(unsafe_code)]` Rust crate |
| Quant formats | `IQ_K`, trellis `IQ1_KT`-`IQ4_KT`, GGUF | Standard portable GGUF (`Q4_K_M` etc.) |
| Multi-GPU split | Manual `-ot "blk.X.ffn=CUDA#"` rules | Single-host lease-managed runtime |
| Setup effort | Manual CMake + flag tuning | Zero-config built-in binary |

* **Operational TCO:** Optional `Interop` lets enthusiasts use custom `IQ_K` quants without adding C++ compilation or unsafe parsers to Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Local quantization researcher:** Experiments with `IQ_K` and trellis-coded formats (`IQ1_KT`-`IQ4_KT`) and analytical `imatrix` pipelines.
* **Mixed-GPU homelab engineer:** Uses `-ot` rules to combine disparate cards (e.g. `RTX 5090` + `RTX 4090`) with host CPU RAM.
* **Enterprise developer team:** Standardizes on portable GGUF and memory-safe pure-Rust `srx-llm-local`.
* **Switching costs:** Medium for stored weights (custom `IQ_K`/trellis quants tie users to `ik_llama.cpp`), low for API clients via HTTP `Interop`.

---

## STRIDE Threat Model

| Category | Risk in ik_llama.cpp (`t0002`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Local server shares port with stock `llama-server` | Track explicit `ik-llama-cpp` slug override in `http.rs` |
| **Tampering** | Malformed GGUF exploits C/C++ tensor parser | Isolate external binary outside `srx-llm-local` |
| **Repudiation** | Missing link between request and custom quant type | Log endpoint, model, and usage in `srx-audit.db` |
| **Information Disclosure** | Non-loopback plaintext HTTP exposes prompts | Reject non-loopback plaintext HTTP in `srx-llm` |
| **Denial of Service** | Misconfigured `--slab-size` or `-ot` causes OOM | Run external process outside `srxd` memory-critical path |
| **Elevation of Privilege** | Memory-corruption bug in native C/C++ backend | Keep `srx-llm-local` `#![forbid(unsafe_code)]` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Custom `IQ_K` / trellis file loaded in stock runner | Load failure | Medium | Model parser error | Use standard GGUF for portable fallback |
| Bad `-ot` regex rule | Crash or slow CPU fallback | Medium | Startup error / `tok/s` drop | Document fallback to `srx-llm-local` |
| CMake build breaks across CUDA updates | Upgrade blocked | Low | Build failure | Decouple `srx` from C/C++ builds |
| Unsafe parser bug on untrusted GGUF | Memory corruption / crash | High | Crash / advisory monitor | Treat external GGUF as untrusted input |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Quantization researchers, local-LLM enthusiasts, and homelab operators squeezing maximum quality out of mixed GPU + CPU hardware. |
| **Positioning & Messaging** | Delivers research-grade `IQ_K`/trellis quants, fast CPU/hybrid FlashAttention, and granular tensor offloading beyond stock `llama.cpp`. |
| **Distribution & Acquisition Channels** | Distributed strictly via source builds on `ikawrakow/ik_llama.cpp` (`3,639` stars, `t0002`, `MIT`) and community tuning guides. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source fork (`$0`); commercial support or revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Word-of-mouth adoption on local-LLM forums whenever new MoE or low-bit quantization benchmarks circulate. |
| **Ecosystem, Partnerships & Moats** | Deep technical authorship by Iwan Kawrakow; limited mainstream moat due to manual builds and custom quant lock-in. |
| **Retention, Expansion & Risks** | Upstream `llama.cpp` convergence, sparse tagging (`t0002`), and high user configuration burden cap enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Optional slug compatibility:** Accept `ik-llama-cpp` and `ik_llama.cpp` in `crates/srx-llm/src/http.rs` (`parse_slug`) for power users running custom local builds (`ADR-0011`).
* **Memory-safe zero-config default:** Ship pure-Rust `#![forbid(unsafe_code)]` `srx-llm-local` (`gqa.rs`, `kv.rs`) under `MIT` core (`ADR-0006`).
* **Portable weight baseline:** Keep default recommendations in `fit.rs` on widely portable GGUF quantizations.

---

## How Sharbh Surpasses or Uses This

### What Makes ik_llama.cpp Effective Today

* Reached `3,639` stars (`t0002`, `MIT`) by advancing `IQ_K` and trellis quantization (`IQ1_KT`-`IQ4_KT`), CPU/CUDA FlashAttention (`-fa`), `-mla`, and granular `-ot` tensor offload.

### How Sharbh Outperforms or Uses It

* **Explicit `Interop` routing:** `crates/srx-llm/src/http.rs` recognizes `parse_slug("ik-llama-cpp" | "ik_llama.cpp")` for OpenAI-compatible loopback or TLS endpoints.
* **Memory-safe pure-Rust default:** Keeps core local execution inside `#![forbid(unsafe_code)]` Rust (`srx-llm-local`, `gqa.rs`, `kv.rs`) with zero CMake builds (`ADR-0011`).
* **Clean `MIT` governance:** Preserves `MIT` core boundaries (`ADR-0006`) without inheriting custom quant lock-in or unsafe C/C++ parsing.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unsafe C/C++ GGUF parsing and SIMD kernel execution inside the primary ADE binary.
* Custom `IQ_K`/trellis weight formats incompatible with portable runtimes.
* Manual CMake compilation and complex per-tensor CLI flags for baseline local coding.

---

## Primary Sources

* [ikawrakow/ik_llama.cpp Repository (MIT)](https://github.com/ikawrakow/ik_llama.cpp)

---

## Cross-References

* [llama.cpp Dossier](../llama-cpp/README.md)
* [KTransformers Dossier](../ktransformers/README.md)
* [Ollama Dossier](../ollama/README.md)
* [SGLang Dossier](../sglang/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

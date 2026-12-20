# `llama.cpp` (`llama-server`)

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **C / C++** (`ggml`, Metal, Vulkan, CUDA, CPU) exposing OpenAI-compatible HTTP server (`llama-server`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`llama.cpp` (`llama-server`)** (`ggml-org/llama.cpp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ggml-org/llama.cpp` | SPDX `MIT` | release `v1.2.0` | stars `139,924` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `llama-cli`, `llama-server`, and `llama-quantize` cover inference, serving, and GGUF quantization. |
| **TUI** | None | No full ADE multiplexer or editor ships. |
| **Desktop GUI** | Indirect | Built-in localhost web chat UI served by `llama-server`. |
| **IDE** | Client target | Consumed over loopback OpenAI-compatible HTTP (`127.0.0.1:8080`). |
| **Web** | Partial | Embedded browser chat frontend hosted by `llama-server`. |
| **Mobile** | Library | C/C++ `ggml` embeds through third-party bindings. |
| **Tablet** | Library | Same embedded `ggml` runtime path. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Core server flags:** `llama-server -m <model.gguf> --host 127.0.0.1 --port 8080 --ctx-size <N|0> --parallel <N|-1> --n-gpu-layers <N|auto|all> --jinja` configures model, binding, slots, offload, and chat templates.
* **Context and batching:** `--ctx-size 0` reads default context length from GGUF metadata; `--parallel -1` selects automatic slot batching.
* **Grammar constraints:** Built-in `GBNF` and `llguidance` samplers restrict token output directly inside the decoding loop.

---

## Core Concepts & Technical Mechanisms

`llama.cpp` is the de facto baseline runtime for quantized local GGUF inference across consumer laptops and workstations:

* **Day-zero model architecture coverage:** Nearly every major open-weight release lands GGUF quantization and kernel support in `llama.cpp` first, often weeks ahead of Rust or specialized serving engines.
* **Broad hardware acceleration:** Runs across Apple Metal, Vulkan, CUDA, ROCm, and SIMD CPU paths with minimal setup and predictable memory-mapped loading.
* **Constrained decoding (`GBNF` / `llguidance`):** Supports grammar-guided token masking natively inside the sampler loop for reliable structured JSON and tool-call generation.
* **OpenAI-compatible `llama-server`:** Serves `/v1/chat/completions`, embeddings, slot-based KV caching, and speculative decoding over localhost HTTP.
* **Continuous batching and templates:** Shares context memory across `--parallel` slots and applies embedded GGUF Jinja templates when started with `--jinja`.

```mermaid
flowchart LR
    Agent["Sharbh srx-llm (LlmTransport)"] --> Broker["ResourceLeaseBroker (VRAM Budget)"]
    Broker --> Server["Crash-Isolated llama-server (127.0.0.1:8080)"]
    Server --> Slots["Continuous Batching (--parallel / --ctx-size)"]
    Slots --> Sampler["GBNF / llguidance Sampler + --jinja"]
    Sampler --> Back["ggml (Metal / Vulkan / CUDA / ROCm / CPU)"]
```

---

## Release Notes and Feature Evolution

* **`v1.2.0` (`pushed 2026-12-20`, `139,924` stars, `MIT`):** Active local GGUF inference release uniting `ggml` Metal/Vulkan/CUDA/ROCm/CPU kernels, OpenAI-compatible `llama-server`, `--jinja` template parsing, and `GBNF`/`llguidance` constrained decoding.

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

* **Adoption snapshot:** `139,924` GitHub stars (`ggml-org/llama.cpp`, release `v1.2.0`, pushed `2026-12-20`).
* **Quantization coverage:** Supports Q4–Q8, K-quants, and IQ-quants across Apple Metal, Vulkan, CUDA, ROCm, and CPU SIMD.
* **Head-to-head parity:** Exact throughput and VRAM contention metrics against `mistral.rs` remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **C/C++ crash blast radius:** Linking `ggml` via FFI risks segfaults or aborts taking down `srxd`; Sharbh isolates it out-of-process.
* **LAN exposure hazard:** Passing `--host 0.0.0.0` exposes unauthenticated local inference across untrusted networks.
* **VRAM OOM contention (pain point):** Unmanaged `llama-server` slots compete directly with Rust builds and headless browsers for unified memory.

---

## Architectural Trade-offs & Limitations

* **C/C++ build & FFI surface:** Linking `llama.cpp` via C++ FFI crates inside Sharbh's Rust workspace introduces C++ compiler toolchains, cross-compile friction, and memory-safety hazards (segfaults/aborts taking down the hosting Rust worker).
* **Binary packaging policy:** Per Section 17.2, Sharbh keeps `llama-server` outside its core `MIT` Rust release archive to avoid shipping platform-specific CUDA/Vulkan/Metal C++ binaries.
* **Single-user memory contention:** Running an unmanaged `llama-server` alongside Rust builds, browsers, and tests can exhaust unified memory or VRAM unless coordinated.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Unmatched day-zero GGUF architecture compatibility, mature quantization matrix (Q4–Q8, K-quants, IQ-quants), and reliable Metal/Vulkan/CUDA acceleration on commodity developer hardware.
* Clean localhost OpenAI-compatible HTTP API with built-in grammar constraints.

### How Sharbh Outperforms or Uses It
* **Auto-discovered / supervised out-of-process `Interop` server:**
  * `srx doctor` discovers user-installed `llama-server` binaries and running localhost endpoints; when supervised by Sharbh, `srx-llm` launches `llama-server` in its own crash-isolated OS process (zero C++ FFI linked into Sharbh).
  * **Resource Lease Broker integration:** Tracks `llama-server` VRAM / unified memory budgets explicitly, pausing or unloading idle slots under memory pressure so local `cargo check` or browser verification never triggers OS OOM kills.
  * **Single `LlmTransport` facade:** Calls `llama-server` over localhost `127.0.0.1` HTTP using the exact same `LlmTransport` trait used for `mistral.rs`, `Ollama`, `mlx-lm`, `vLLM`, and cloud providers—enabling automatic fallback without duplicating SDK code.
  * **Strict `Airgap-Local` compatibility:** Bound to loopback with no outbound network access needed once GGUF weights reside locally.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never links C/C++ `ggml` / `llama.cpp` FFI directly into `srxd`, `srx-pty`, or `srx-ui`.
* Never bundles heavy CUDA/Metal/Vulkan `llama-server` binaries inside Sharbh's core release archives (Section 17.2).
* Never leaves unmanaged background model processes squatting on unified memory during builds or test runs.

---

## Primary Sources

* [ggml-org/llama.cpp GitHub Repository](https://github.com/ggml-org/llama.cpp)
* [`llama.cpp` Releases (`v1.2.0`)](https://github.com/ggml-org/llama.cpp/releases)
* [`llama-server` Documentation](https://github.com/ggml-org/llama.cpp/tree/master/tools/server)

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8A, Section 17.2, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

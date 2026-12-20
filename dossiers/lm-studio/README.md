# LM Studio (`llmster` / `lms` CLI)

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [LM Studio](https://lmstudio.ai) | [LM Studio Headless Docs](https://lmstudio.ai/docs/cli)
* **Access & License:** **Proprietary** closed-source desktop GUI, `llmster` daemon, and `lms` CLI (free for workplace use; commercial redistribution restricted)
* **Language / Stack:** Electron desktop shell plus headless `llmster` service wrapping `llama.cpp` and Apple MLX engines, exposing an OpenAI-compatible HTTP server (`127.0.0.1:1234`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LM Studio**
<!-- srx:research:start -->
* **Verified Snapshot:** source `lmstudio.ai` (desktop GUI + `llmster` daemon + `lms` CLI) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `lms` controls daemon lifecycle (`daemon up`), downloads (`get`), loading (`load`), and server start. |
| **TUI** | Partial | Interactive status and chat commands run in terminal sessions. |
| **Desktop GUI** | Full | Primary Electron desktop model browser, hardware-fit estimator, chat UI, and server toggle. |
| **IDE** | Indirect | IDEs connect over localhost OpenAI-compatible APIs (`http://127.0.0.1:1234/v1`). |
| **Web** | None | Localhost API service only; no hosted browser studio ships. |
| **Mobile** | Indirect | Remote LAN clients can point at `--bind 0.0.0.0` endpoints when explicitly enabled. |
| **Tablet** | None | Same remote API access only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Headless daemon (`llmster`):** Installs via official script (`lmstudio.ai/install.sh` / `.ps1`) to run LM Studio without a desktop display under `systemd` or launchd.
* **`lms` lifecycle commands:** `lms daemon up`, `lms get <model-id>`, `lms load <model-id>`, and `lms server start --bind 0.0.0.0` manage JIT model loading and LAN serving.
* **OpenAI-compat upstream plugin:** Community/ecosystem plugins (`openai-compat-endpoint`) bridge LM Studio UI chats to external routers such as OpenRouter (`https://openrouter.ai/api/v1`).
* **Local default port:** Listens on `http://127.0.0.1:1234` with OpenAI-compatible chat and embedding endpoints.

---

## Core Concepts and Technical Mechanisms

* **Dual inference backend wrapper:** Abstracts `llama.cpp` (GGUF on CUDA/Metal/Vulkan/CPU) and Apple MLX behind one model downloader and HTTP server.
* **Hardware-fit estimation:** Warns users before download whether quantized weights fit available system RAM and VRAM budgets.
* **JIT model loading (`llmster`):** Loads weights on demand and unloads idle models without requiring a persistent Electron GUI window.
* **Zero-config localhost API:** Provides an instant OpenAI-compatible endpoint already pre-installed on many developer workstations.

```mermaid
flowchart LR
    User["lms CLI or Electron GUI"] --> Daemon["llmster Headless Daemon (Proprietary)"]
    Daemon --> Llama["llama.cpp Backend (GGUF)"]
    Daemon --> Mlx["Apple MLX Backend"]
    Daemon --> Http["127.0.0.1:1234/v1 (OpenAI-Compat)"]
    Http --> Srx["srx-llm Optional Interop Client"]
```

---

## Empirical Metrics and Benchmarks

* **Decode throughput vs. `mistral.rs`:** Because `llmster` wraps `llama.cpp` and MLX, raw tok/s stays close to upstream engines; exact side-by-side scores against Sharbh's `srx-llm` (`mistral.rs`) remain `Unmeasured`.
* **Duplicate GUI idle RSS:** Running Electron LM Studio alongside an IDE adds browser-engine RAM overhead outside Sharbh's Resource Lease Broker (`Unmeasured`).
* **Model load latency:** Cold-load timings depend on NVMe bandwidth and quantization size (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **No source auditability:** Closed-source binaries prevent inspecting telemetry, update signing internals, or HTTP middleware behavior.
* **Redistribution restriction:** Proprietary terms forbid bundling LM Studio inside Sharbh's `MIT` installer or commercial packages.
* **LAN exposure hazard (`--bind 0.0.0.0`):** Binding the unauthenticated HTTP server beyond loopback exposes local inference compute to untrusted network peers.
* **Unmanaged VRAM contention:** Running LM Studio outside Sharbh's Resource Lease Broker causes OOM crashes when parallel builds and local models compete for unified memory.
* **Desktop RAM duplication:** Keeping the Electron GUI open consumes extra RAM compared to native headless inference.

---

## Architectural Trade-offs and Limitations

* **Closed wrapper over open engines:** Charges zero runtime uniqueness over direct `mistral.rs` / `llama.cpp` integration while sacrificing `MIT` auditability.
* **External lifecycle dependency:** Requires separate installation, updates, and daemon supervision outside `srxd`.
* **Unbounded parallel memory:** Lacks coordination with Sharbh's `Interactive > Foreground > Batch` priority scheduler.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Turnkey model discovery, quantization sizing, and instant localhost OpenAI-compatible serving already present on many laptops.
* Headless `llmster` daemon and `lms` CLI allow scripted boot-time serving without opening the Electron UI.

### How Sharbh Outperforms or Uses It

* **Auto-discovered optional localhost `Interop`:** Connects to a user-running `http://127.0.0.1:1234` endpoint through `srx-llm`'s single `LlmTransport` facade (`ADR-0001`, `ADR-0002`, `FF-LLM-001`).
* **First-party pure-Rust local inference (`mistral.rs`):** Ships native model download, hardware-fit checks, `ISQ`, and `PagedAttention` directly inside `srx-llm` with zero Electron shell (`ADR-0005`, `ADR-0006`).
* **Resource Lease Broker protection:** Arbitrates VRAM and unified memory explicitly across compiles and local models, keeping loopback egress strictly scoped inside `srx-sandbox` (`ADR-0003`, `ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never depend on a closed-source Electron GUI or proprietary daemon for core local inference.
* Never redistribute LM Studio binaries inside Sharbh packages.
* Never bind local inference servers to `0.0.0.0` without explicit authentication and user opt-in.

---

## Primary Sources

* [LM Studio Official Site](https://lmstudio.ai)
* [LM Studio `lms` CLI Documentation](https://lmstudio.ai/docs/cli)
* [LM Studio `llmster` Headless Guide](https://lmstudio.ai/docs/developer/core/server)
* [mistral.rs Dossier](../mistral-rs/README.md)

---

## Cross-References

* [mistral.rs Dossier](../mistral-rs/README.md)
* [OpenRouter Dossier](../openrouter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

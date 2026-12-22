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
| **CLI** | Full | `lms` drives daemon lifecycle (`daemon up`), downloads (`get`), loading (`load`), and server start. |
| **TUI** | Partial | Interactive status and chat commands run in terminal sessions. |
| **Desktop GUI** | Full | Primary `Electron` model browser, hardware-fit estimator, chat UI, and server toggle. |
| **IDE** | Indirect | IDEs attach to localhost OpenAI-compat APIs (`http://127.0.0.1:1234/v1`). |
| **Web** | None | Localhost API service only; no hosted browser studio ships. |
| **Mobile** | Indirect | Remote LAN clients connect only when `--bind 0.0.0.0` is enabled. |
| **Tablet** | None | Same remote API access only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Headless daemon (`llmster`):** Installs via `lmstudio.ai/install.sh` / `.ps1` to run under `systemd` or `launchd` with no display.
* **`lms` lifecycle commands:** `lms daemon up`, `lms get <model-id>`, `lms load <model-id>`, and `lms server start --bind 0.0.0.0`.
* **Upstream bridge plugin:** `openai-compat-endpoint` connects `LM Studio` chats to routers such as `OpenRouter` (`https://openrouter.ai/api/v1`).
* **Local default port:** Serves OpenAI-compatible chat and embedding routes at `http://127.0.0.1:1234`.

---

## Core Concepts and Technical Mechanisms

`LM Studio` (`Proprietary`, commercial redistribution restricted) wraps `llama.cpp` and `Apple MLX` behind an `Electron` GUI, headless `llmster` daemon, `lms` CLI, and localhost OpenAI-compatible `HTTP` server (`127.0.0.1:1234`).

* **Dual backend wrapper:** Abstracts `llama.cpp` (`GGUF` on `CUDA`/`Metal`/`Vulkan`/`CPU`) and `Apple MLX` behind one model manager.
* **Hardware-fit estimator:** Warns before download whether quantized weights fit system `RAM` and `VRAM`.
* **JIT loading (`llmster`):** Loads models on demand and unloads idle weights without an open `Electron` window.
* **Headless `lms` CLI:** Scripts `daemon up`, `get`, `load`, and `server start` under `systemd` or `launchd`.
* **Zero-config localhost API:** Serves OpenAI-compatible `/v1` endpoints on `127.0.0.1:1234` for quick tool attachment.
* **LAN bind flag (`--bind 0.0.0.0`):** Exposes inference across local networks when enabled (unauthenticated hazard).
* **Upstream router plugin:** Bridges chats via `openai-compat-endpoint` to remote routers like `OpenRouter`.
* **Closed binary wrapper:** Adds zero novel inference kernels over upstream `llama.cpp`/`MLX` while hiding source code.
* **Proprietary terms:** Free for workplace use, yet forbids commercial redistribution inside `Sharbh` installers.
* **Unmanaged `VRAM` risk:** Runs outside Sharbh's `Resource Lease Broker`, risking `OOM` contention with parallel builds.

```mermaid
flowchart LR
    User["lms CLI or Electron GUI"] --> Daemon["llmster Headless Daemon (Proprietary)"]
    Daemon --> Llama["llama.cpp Backend (GGUF)"]
    Daemon --> Mlx["Apple MLX Backend"]
    Daemon --> Http["127.0.0.1:1234/v1 (OpenAI-Compat)"]
    Http --> Srx["srx-llm Optional Interop Client"]
```

---

## Release Notes and Feature Evolution

* **Headless `llmster` + `lms` split:** Added display-free daemon lifecycle commands so servers run under `systemd` or `launchd`.
* **Dual `llama.cpp` + `MLX` serving:** Unified `GGUF` and Apple Silicon `MLX` downloads behind `127.0.0.1:1234/v1`.
* **Sharbh intake status (verified `2026-12-20`):** Optional auto-discovered localhost **`Interop`** only; native inference uses pure-Rust `mistral.rs`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Cmd | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `http://127.0.0.1:1234/v1` | Loopback URL | OpenAI-compatible local API | Auto-discovered by `srx-llm` |
| `lms daemon up` / `load` | CLI cmd | Starts headless `llmster` + weights | External user lifecycle |
| `--bind 0.0.0.0` | CLI flag | Exposes server to LAN | Blocked by default policy |
| `openai-compat-endpoint` | Plugin | Bridges to `OpenRouter` / remote | Bypassed under `AirgapLocal` |
| Redistribution terms | Legal | Proprietary; no bundling | Zero binaries in `srx` |

---

## Developer Workflow Analysis

1. **Auto-discover local server:** If a user already runs `127.0.0.1:1234`, `srx-llm` connects through its `LlmTransport` facade.
2. **Scope loopback egress:** `srx-sandbox` allows only explicit loopback inference routes under `AirgapLocal`.
3. **Prefer pure-Rust native path:** New installs use `srx-llm` (`mistral.rs`, `ISQ`, `PagedAttention`) with zero `Electron` shell.
4. **Coordinate memory leases:** `Resource Lease Broker` prevents `OOM` races between compiles and local models.
5. **Keep LAN bind off:** Never expose unauthenticated `0.0.0.0:1234` ports on untrusted networks.

---

## Empirical Metrics and Benchmarks

* **Decode throughput vs. `mistral.rs`:** Wrapping `llama.cpp`/`MLX` keeps raw tok/s near upstream; side-by-side scores against `srx-llm` (`mistral.rs`) stay `Unmeasured`.
* **Duplicate GUI idle RSS:** Running `Electron` `LM Studio` beside an IDE adds browser RAM overhead outside Sharbh's Lease Broker (`Unmeasured`).
* **Model load latency:** Cold-load timing depends on NVMe speed and quantization size (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **No source auditability:** Closed binaries block inspecting telemetry, updater signing, or HTTP middleware.
* **Redistribution ban:** Proprietary terms forbid bundling `LM Studio` in Sharbh's `MIT` installer.
* **LAN exposure hazard (`--bind 0.0.0.0`):** Unauthenticated LAN binding lets peers consume local GPU compute or probe endpoints.
* **Unmanaged `VRAM` contention:** Runs outside Sharbh's Lease Broker, causing `OOM` crashes during parallel Cargo builds.
* **Duplicate desktop RAM:** Open `Electron` windows waste memory versus headless native inference.
* **CVEs and advisories:** Proprietary closed software; no specific NVD CVE identifier is verified as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Turnkey model browser, hardware-fit estimator, headless `llmster`/`lms`, and instant `127.0.0.1:1234` OpenAI-compat API. |
| **Weaknesses** | Closed proprietary wrapper; redistribution banned; `Electron` RAM tax; unauthenticated `--bind 0.0.0.0` risk; no Lease Broker. |
| **Opportunities** | Auto-discover existing `127.0.0.1:1234` servers inside `srx-llm` so laptop users switch directly (`FF-LLM-001`). |
| **Threats** | Accidental `0.0.0.0` exposure, un-auditable updater behavior, and `UMA`/`VRAM` `OOM` thrash during builds. |

### Strategic Takeaways

* **SO:** Auto-discover user-running `127.0.0.1:1234` endpoints behind `srx-llm`'s `LlmTransport` facade (`FF-LLM-001`).
* **WO:** Ship native download, hardware-fit checks, `ISQ`, and `PagedAttention` inside pure-Rust `mistral.rs` (`ADR-0001`, `ADR-0002`, `ADR-0005`).
* **ST:** Arbitrate `VRAM`/`UMA` via the Resource Lease Broker and keep loopback scoped inside `srx-sandbox` (`ADR-0003`, `ADR-0004`, `ADR-0007`).
* **WT:** Never bundle proprietary `LM Studio` binaries or bind local inference to `0.0.0.0` unauthenticated (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `LM Studio` (`Proprietary` `Interop`) | `mlx-lm` (`MIT` `Interop`) | `Sharbh mistral.rs` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Proprietary (no redistribution) | `MIT` (`$0` OSS) | `MIT` core (`$0`) | Redistributable `MIT` |
| **Idle Footprint** | `Electron` GUI or `llmster` | Python HTTP server | Native Rust worker | `<50 MB` idle daemon |
| **Offline / Air-Gap** | Local once downloaded | Full offline (`HF_HOME`) | Full `AirgapLocal` | Local-first |
| **Memory Coordination** | Unmanaged external heap | Unmanaged Python heap | Resource Lease Broker | Zero swap thrash |
| **Sharbh Status** | Auto-discovered `Interop` | Mac `Interop` | Built-in Rust path | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Laptop AI User** | Reuse pre-downloaded `GGUF`s. | Re-downloading wastes disk. | Zero; point to `127.0.0.1:1234`. | Auto-discovered `Interop`. |
| **OSS Distributor** | Ship clean redistributable ADE. | Proprietary license bans bundle. | Zero; default to `mistral.rs`. | Pure-Rust `MIT` stack. |
| **Security Engineer** | Audit local inference binaries. | Closed binaries block review. | Low; swap to `mistral.rs`. | Full source auditability. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue process binds port `1234`. | Loopback default binding. | Confirm target endpoint inside `srx-llm`. |
| **Tampering** | Compromised closed auto-updater. | Vendor signing only. | Keep outside `MIT` core installs. |
| **Repudiation** | Disputed local model output. | Server request logs. | Record model ID in `VerificationEnvelope`. |
| **Information Disclosure** | `--bind 0.0.0.0` exposes compute. | Loopback default. | Block non-loopback unauth binds. |
| **Denial of Service** | Model + Cargo build trigger `OOM`. | Manual unload commands. | Enforce Resource Lease Broker caps. |
| **Elevation of Privilege** | Upstream plugin routes off-host. | Explicit plugin install. | Enforce `AirgapLocal` egress gate. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unauthenticated `0.0.0.0:1234`** | High | Medium | LAN compute/prompt exposure | Net policy check | Bind `127.0.0.1` loopback only. |
| **`VRAM` `OOM` during parallel builds** | High | High | Crashed model or `rustc` | Lease Broker monitor | Unload idle model or lower batch. |
| **Proprietary binary bundled** | Critical | Low | Redistribution breach | Release audit CI | Keep strictly external `Interop`. |
| **Closed-updater outage/drift** | Medium | Medium | Broken local server flags | Health probe check | Fallback to built-in `mistral.rs`. |
| **`Electron` GUI idle RAM bloat** | Low | High | Reduced free laptop RAM | `srx diag top` | Use headless `llmster` or `srx-llm`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual laptop AI developers and local workstation operators who want turnkey `GGUF` and `Apple MLX` model discovery without CLI compilation. |
| **Positioning & Messaging** | LM Studio markets a polished `Electron` desktop GUI and headless `llmster`/`lms` service (`127.0.0.1:1234/v1`) with hardware-fit checks across `llama.cpp` and `MLX`. |
| **Distribution & Acquisition Channels** | Acquires users via `lmstudio.ai` direct desktop downloads and `lmstudio.ai/install.sh` or `.ps1` headless installers; download counts and stars remain `Undisclosed`. |
| **Pricing, Packaging & Monetization** | Offers `Proprietary` closed-source binaries free for personal and workplace use while restricting commercial redistribution; enterprise licensing pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | User downloads quantized weights via the hardware-fit estimator, toggles the `127.0.0.1:1234/v1` server (or runs `lms daemon up` and `lms load`), and connects local IDEs. |
| **Ecosystem, Partnerships & Moats** | Dual `llama.cpp` plus `Apple MLX` support, JIT model unloading in `llmster`, and the `openai-compat-endpoint` bridge (`OpenRouter`) drive sticky desktop convenience. |
| **Retention, Expansion & Risks** | Closed binaries block security audits, redistribution bans prevent third-party bundling, `--bind 0.0.0.0` exposes LAN compute, and unmanaged `VRAM` causes `OOM` build crashes (`Undisclosed` churn). |

### Sharbh Counter-GTM Playbook

* Position `LM Studio` as an optional auto-discovered `Interop` endpoint (`http://127.0.0.1:1234/v1`) behind `srx-llm`'s `LlmTransport` facade (`FF-LLM-001`) so users reuse local `GGUF` caches immediately.
* Expand users onto Sharbh's native `mistral.rs` path (`ADR-0001`, `ADR-0002`, `ADR-0005`), adding `ISQ`, `PagedAttention`, hardware-fit checks, and `Resource Lease Broker` arbitrage.
* Enforce clean licensing and network boundaries: never bundle proprietary `LM Studio` binaries inside `MIT` Sharbh packages and block unauthenticated `--bind 0.0.0.0` exposure in `srx-sandbox` (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Turnkey model discovery, quantization sizing, and instant localhost OpenAI-compatible serving already installed on many laptops.
* Headless `llmster` daemon and `lms` CLI enable scripted boot-time serving without the `Electron` UI.

### How Sharbh Outperforms or Uses It

* **Auto-discovered optional localhost `Interop`:** Connects to a user-running `http://127.0.0.1:1234` endpoint through `srx-llm`'s `LlmTransport` facade (`ADR-0001`, `ADR-0002`, `FF-LLM-001`).
* **First-party pure-Rust local inference (`mistral.rs`):** Ships native download, hardware-fit checks, `ISQ`, and `PagedAttention` inside `srx-llm` with zero `Electron` shell (`ADR-0005`, `ADR-0006`).
* **Resource Lease Broker protection:** Arbitrates `VRAM` and `UMA` across compiles and local models, keeping loopback egress scoped in `srx-sandbox` (`ADR-0003`, `ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never depend on a closed-source `Electron` GUI or proprietary daemon for core local inference.
* Never redistribute `LM Studio` binaries inside Sharbh packages.
* Never bind local inference servers to `0.0.0.0` without explicit authentication and opt-in.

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

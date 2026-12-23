# uzu

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [trymirai/uzu](https://github.com/trymirai/uzu)
* **Access & License:** Open-source, **MIT** (`Copyright (c) 2025 Mirai Tech Inc.`)
* **Language / Stack:** **Rust** engine with **Metal** backend (`mirai` CLI and `mirai server`, Apple Silicon macOS 27 Golden Gate+)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **uzu** (`trymirai/uzu`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `trymirai/uzu` | SPDX `MIT` | release `0.7.16` | stars `3,694` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mirai` CLI downloads, selects, and runs local models (`--model`, `--seed`). |
| **TUI** | Partial | Interactive terminal chat through `mirai`; no full multiplexer or ADE. |
| **Desktop GUI** | Full | Mirai desktop app installed via Homebrew cask `mirai`. |
| **IDE** | Indirect | Editors connect over OpenAI-compatible HTTP (`127.0.0.1:8000/v1`). |
| **Web** | API-only | Exposes HTTP/SSE REST endpoints; no built-in browser IDE. |
| **Mobile** | None | Desktop Apple Silicon macOS 27 Golden Gate+ target documented in README. |
| **Tablet** | None | No tablet client documented. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Server bind flags:** `mirai server --model <id> --host <addr> --port <port>` defaults to `127.0.0.1:8000`.
* **Root and `/v1` routes:** Serves chat and model endpoints both at root and under `/v1`.
* **Sampling controls:** Honors `temperature`, `top_p`, `top_k`, `max_tokens`, and deterministic `--seed`.
* **Multimodal inputs:** Accepts base64 data URLs (`image_url`) inside user message content arrays.
* **Companion exporter:** Exports checkpoints to the `uzu` format via [trymirai/lalamo](https://github.com/trymirai/lalamo).

---

## Core Concepts and Technical Mechanisms

`uzu` (`0.7.16`, `MIT`, `3,694` stars) is a Rust and Metal local inference engine from Mirai Tech Inc. for Apple Silicon.

* **Hardware-tuned quantization:** Uses Mirai quantization formats (`Mirai-S`, `Mirai-M`, `Mirai-L`) that trade rate-distortion margins for fast decode.
* **External checkpoint exporter:** Converts model weights into the `uzu` format through `trymirai/lalamo` instead of GGUF.
* **Single-binary CLI and server:** Ships `mirai` for interactive chat and `mirai server` for OpenAI-compatible HTTP serving.
* **Streaming chat API:** Serves `POST /v1/chat/completions` with SSE `stream: true` and `GET /v1/models`.
* **Decision model API:** Exposes `POST /v1/systemone` (alias `/v1/decisions`) for typed `choice`, `noul`, and `score` questions.
* **Structured probability outputs:** Returns per-option probabilities, confidence values, and expected score indices for decision models.
* **Zero Python hot path:** Runs request dispatch and Metal model execution in Rust without a Python interpreter.
* **Automatic model download:** Downloads missing models from Hugging Face collections on startup (`--model <repo-id>`).
* **OS floor requirement:** Requires Apple Silicon hardware with macOS 27 Golden Gate or newer per the Homebrew cask docs.
* **Sharbh integration posture:** Connects optionally as an external `Interop` target while Sharbh keeps pure-Rust GGUF inside `srx-llm-local`.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (http.rs)"] -.->|"OpenAI HTTP Interop (127.0.0.1:8000)"| Srv["mirai server (uzu 0.7.16)"]
    Srv --> Chat["/v1/chat/completions + /v1/models"]
    Srv --> Dec["/v1/systemone (choice / noul / score)"]
    Srv -->Fmt["Mirai Quantization (lalamo Export)"]
    Fmt --> Metal["Apple Silicon Metal (macOS 27+)"]
```

---

## Release Notes and Feature Evolution

* **`0.7.16` (published `2026-12-21`, pushed `2026-12-23`, `3,694` stars, `MIT`):** Active pre-1.0 release with Mirai-S/M/L checkpoints, OpenAI-compatible HTTP serving, multimodal `image_url` support, and TypeSafe System One decision endpoints.
* **Release cadence:** Rapid patch tags (`0.7.14`, `0.7.15`, `0.7.16`) show active Apple Silicon engineering ahead of `1.0`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `brew install --cask mirai` | Install | Installs Mirai app and `mirai` CLI | Optional host install |
| `mirai --model <id>` | CLI | Preselects and downloads model | External model cache |
| `mirai server --host` | CLI | Default `127.0.0.1` | Loopback only for local `Interop` |
| `mirai server --port` | CLI | Default `8000` | Shared with `vllm`/`omlx` port |
| `--seed` | CLI / API | Overrides random request seed | Optional replay parameter |
| `POST /v1/systemone` | REST API | Serves decision models (`choice`/`noul`/`score`) | Optional structured router |

---

## Developer Workflow Analysis

1. **Install runtime:** Developer runs `brew install --cask mirai` on macOS 27 Golden Gate or newer.
2. **Fetch checkpoint:** Operator starts `mirai --model trymirai/Qwen3.8-27B-M` to download Mirai-format weights.
3. **Launch server:** Engineer runs `mirai server --model <id>` on `127.0.0.1:8000` (avoid `--host 0.0.0.0` on untrusted networks).
4. **Route requests:** Sharbh sends OpenAI-compatible requests over HTTP `Interop` while keeping `AirgapLocal` walls intact.
5. **Use decision models:** Teams call `POST /v1/systemone` for typed classification without custom JSON prompt schemas.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's benchmark suite.
* **GitHub traction:** `3,694` stars on `trymirai/uzu` (`MIT`), release `0.7.16`, pushed `2026-12-23`.
* **Decode parity vs `srx-llm-local`:** `Unmeasured` inside Sharbh's matched 16 GiB streaming parity suite (upstream publishes chart images at `trymirai.com/metrics`).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded as of `2026-12-23`.
* **Auto-download egress:** Startup downloads from Hugging Face violate strict airgap policies unless weights are pre-staged offline.
* **LAN exposure flag:** Passing `--host 0.0.0.0` exposes unauthenticated plaintext HTTP inference on local networks.
* **OS and format lock:** macOS 27+ floor and custom `lalamo`-exported checkpoints exclude Linux, Windows, and standard GGUF files.

---

## Architectural Trade-offs and Limitations

* **Custom format vs GGUF:** Mirai checkpoints optimize Metal decode speed, yet users lose portability across `llama.cpp` and `srx-llm-local`.
* **Apple Silicon specialization:** Deep macOS 27 Metal optimization limits cross-platform ADE coverage.
* **Port `8000` collision:** Default port `8000` overlaps `vllm`, `oMLX`, and `vllm-mlx` listeners.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `MIT` license (`3,694` stars), fast Rust + Metal stack, zero Python, multimodal support, and typed `/v1/systemone` API. | macOS 27+ Apple Silicon requirement, custom `lalamo` weight format, auto-download default, and no Linux or Windows parity. |
| **Opportunities** | **Threats** |
| Strong fit for macOS teams that want typed decision endpoints and fast local decode without Python. | Pure-Rust cross-platform GGUF engines (`srx-llm-local`, `mistral.rs`) and `mlx-lm`/`oMLX` compete for the same Mac hosts. |

* **Strategic takeaway:** `uzu` shows Rust + Metal speed and typed decision APIs; Sharbh keeps `srx-llm-local` portable across GGUF and OS targets under `ADR-0011`.

---

## Competitive Positioning and TCO

| Dimension | `uzu` (`0.7.16`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Platform support | Apple Silicon macOS 27+ | Cross-platform CPU + Apple Metal |
| Model format | Mirai format (`lalamo` export) | Standard portable GGUF |
| Decision API | Built-in `/v1/systemone` | `llguidance` grammar constraints |
| Offline airgap | Requires pre-staged weights | `srxd` sandbox + zero network crates |
| Idle RSS | `Unmeasured` | `<= 4.5 GiB` active-build lease cap |

* **Operational TCO:** External `Interop` lets macOS operators evaluate `uzu` with zero maintenance burden inside Sharbh's `44`-crate workspace.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Apple Silicon engineer:** Needs fast local Metal decode and Homebrew setup without Python virtual environments.
* **Classification team:** Wants typed `choice`, `noul`, and `score` responses from `/v1/systemone` with probabilities.
* **Security operator:** Requires strict offline execution and portable GGUF checksums inside `WeightCasStore`.
* **Switching costs and lock-in:** Medium for custom `lalamo` checkpoints; low at the HTTP boundary because OpenAI `/v1/chat/completions` eases migration and limits friction.

---

## STRIDE Threat Model

| Category | Risk in `uzu` (`0.7.16`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue listener claims port `8000` | Fingerprint endpoint and bind loopback only |
| **Tampering** | Unverified remote weight download | Stage GGUF weights via `WeightCasStore` SHA-256 |
| **Repudiation** | Missing audit link on local calls | Log route, model, and usage in `srx-audit.db` |
| **Information Disclosure** | `--host 0.0.0.0` exposes plaintext prompts | Reject non-loopback plaintext HTTP in `srx-llm` |
| **Denial of Service** | Large checkpoint exhausts 16 GiB RAM | Keep `uzu` outside `AirgapLocal`; cap `srxd` leases |
| **Elevation of Privilege** | Desktop cask runs outside `srx-sandbox` | Isolate `srx-llm-local` with `#![forbid(unsafe_code)]` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Port `8000` collision with `vllm`/`oMLX` | Wrong engine receives calls | Medium | Probe mismatch | Override `--port` explicitly |
| Missing pre-staged model offline | Startup download fails | Medium | HTTP error log | Pre-download weights or use `srx-llm-local` |
| Older macOS below 27 Golden Gate | Binary refuses to launch | High | OS check | Fall back to `srx-llm-local` or `llama-server` |
| Pre-1.0 flag or schema drift (`0.7.16`) | Client parse error | Low | Integration test | Rely on standard `/v1/chat/completions` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual Mac engineers and AI product teams on recent Apple Silicon hardware. |
| **Positioning & Messaging** | Delivers fast Rust + Metal local inference with Mirai quantization and typed decision APIs. |
| **Distribution & Acquisition Channels** | Homebrew cask (`mirai`), GitHub (`trymirai/uzu`, `3,694` stars), Hugging Face collections, and `trymirai.com/metrics`. |
| **Pricing, Packaging & Monetization** | Engine is free `MIT` open source (`$0`); Mirai commercial plans are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve cask install, automatic model download, and public Mac benchmark charts. |
| **Ecosystem, Partnerships & Moats** | Tight `lalamo` quantization pipeline and custom Mirai Hugging Face checkpoints. |
| **Retention, Expansion & Risks** | macOS 27+ floor and custom weight format reduce reach relative to portable GGUF engines. |

### Sharbh Counter-GTM Playbook

* **Optional OpenAI-compatible bridge:** Route user-run `mirai server` endpoints over loopback `Interop` (`ADR-0011`).
* **Cross-platform pure-Rust default:** Ship `#![forbid(unsafe_code)]` `srx-llm-local` (`Candle`, `gqa.rs`, `kv.rs`) with portable GGUF under `MIT` core (`ADR-0006`).
* **Zero-egress contract discipline:** Enforce `llguidance` grammar schemas locally with zero runtime Hugging Face fetches.

---

## How Sharbh Surpasses or Uses This

### What Makes `uzu` Effective Today

* Reached `0.7.16` (`3,694` stars, `MIT`) with a pure-Rust + Metal stack, Mirai quantization (`lalamo`), multimodal input, and typed `/v1/systemone` decision endpoints.

### How Sharbh Outperforms or Uses It

* **Optional external `Interop`:** Calls user-managed `mirai server` endpoints over OpenAI-compatible HTTP without linking external crates (`ADR-0011`).
* **Portable pure-Rust core:** Runs GGUF models on CPU and Metal inside `srx-llm-local` (`#![forbid(unsafe_code)]`) under `MIT` core (`ADR-0006`, `FF-LLM-001`).
* **Strict airgap governance:** Enforces `WeightCasStore` SHA-256 verification and `ResourceLeaseBroker` caps across active Rust builds.

### Structural Weaknesses Sharbh Refuses to Inherit

* macOS 27+ Apple Silicon hardware lock-out that drops Linux and Windows users.
* Proprietary-to-ecosystem weight format conversions instead of standard GGUF.
* Automatic runtime model downloads that violate fail-closed `AirgapLocal` guarantees.

---

## Primary Sources

* [trymirai/uzu Repository (MIT)](https://github.com/trymirai/uzu)
* [trymirai/uzu Releases](https://github.com/trymirai/uzu/releases)
* [trymirai/lalamo Exporter](https://github.com/trymirai/lalamo)
* [Mirai Metrics](https://trymirai.com/metrics)

---

## Cross-References

* [xInfer Dossier](../xinfer/README.md)
* [oMLX Dossier](../omlx/README.md)
* [mlxcel Dossier](../mlxcel/README.md)
* [mlx-lm Dossier](../mlx-lm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

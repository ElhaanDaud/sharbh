# mlxcel

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [lablup/mlxcel](https://github.com/lablup/mlxcel)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** engine/server + **MLX C++ FFI** bridge (`metal,accelerate`, `cuda`, `rocm`; optional `--webui`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **mlxcel** (`lablup/mlxcel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `lablup/mlxcel` | SPDX `Apache-2.0` | release `v0.9.0` | stars `512` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Rust binary with model serving, model surgery, MTP drafter pairing, and `mlxcel tune`. |
| **TUI** | None | Logs output to stdout only. |
| **Desktop GUI** | None | Browser-based `--webui` serves local chat and library management instead of a native GUI. |
| **IDE** | Indirect | Editors and agents connect over OpenAI-compatible HTTP or Unix-domain sockets. |
| **Web** | Full | Optional `--webui` flag exposes an integrated local model library and chat UI. |
| **Mobile** | None | Targets desktop and server hosts (macOS, Linux NVIDIA/AMD). |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Kernel autotuner:** `mlxcel tune` caches optimal backend kernel tactics; controlled via `MLXCEL_AUTOTUNE=cache`.
* **Cargo backend features:** Build with `--features metal,accelerate` (macOS), `--features cuda` (NVIDIA), or `--features rocm` (AMD).
* **Unix socket listener:** `--host /path/to/socket.sock` binds inference IPC over a local Unix-domain socket instead of TCP.
* **Dynamic settings route:** `--settings` enables `/v1/settings`, protected by API keys on non-loopback interfaces.
* **TLS and CORS flags:** Exposes `--allowed-origins`, `--ssl-cert-file`, `--ssl-key-file`, and `--api-prefix`.

---

## Core Concepts and Technical Mechanisms

* **Zero-Python serving path:** Implements HTTP request routing, `OpenAI`-compatible endpoints, and `CLI` orchestration in `Rust` to remove `Python` runtime overhead.
* **MLX C++ FFI bridge:** Links Apple's `C++` `MLX` library directly from `Rust` (`lablup/mlxcel`, `v0.9.0`, `Apache-2.0`) rather than rewriting tensor kernels.
* **Multi-backend Cargo builds:** Compiles hardware backends with `Cargo` flags `--features metal,accelerate` (macOS), `--features cuda` (NVIDIA), and `--features rocm` (AMD).
* **Multi-modal model scope:** Serves `LLM`, `VLM`, embeddings, rerankers, and audio `safetensors` checkpoints inside a single binary.
* **Model surgery and MTP:** Includes utilities inside `mlxcel` to split model weights and pair multi-token prediction (`MTP`) drafters.
* **Hardware kernel autotuner:** Runs `mlxcel tune` with `MLXCEL_AUTOTUNE=cache` to profile and store fast kernel tactics (analogous to `CalibrationStore` v2).
* **Integrated browser `--webui`:** Bundles an optional local chat and model library UI into the `mlxcel` server binary via `--webui`.
* **Unix-domain socket transport:** Binds local `IPC` with `--host /path/to/socket.sock` to avoid `TCP` port exposure for same-host clients.
* **Authenticated settings API:** Exposes dynamic `/v1/settings` configuration routes via `--settings`, protected by API keys on non-loopback interfaces.
* **TLS and origin controls:** Configures `HTTPS` certificates and `CORS` headers through `--ssl-cert-file`, `--ssl-key-file`, `--allowed-origins`, and `--api-prefix`.
* **Pure-Rust Sharbh default:** Keeps `srx-llm-local` (`Candle`, `gqa.rs`, `kv.rs`) `#![forbid(unsafe_code)]` under `ADR-0011` and `ADR-0006`.
* **External Interop integration:** Connects `srx-llm` (`http.rs`) to user-managed `mlxcel` servers over `TLS` or loopback without linking `C++ FFI`.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (http.rs)"] -.->|"OpenAI HTTP / TLS Interop"| Api["mlxcel Server (v0.9.0)"]
    Api --> Web["Optional --webui / /v1/settings"]
    Api --> Tune["mlxcel tune (MLXCEL_AUTOTUNE=cache)"]
    Api --> Ffi["MLX C++ FFI Bridge"]
    Ffi --> Backends["Metal/Accelerate | CUDA | ROCm"]
```

---

## Release Notes and Feature Evolution

* **`v0.9.0` (pushed `2026-12-23`, verified `2026-12-23`, `512` stars, `Apache-2.0`):** Active pre-1.0 release from Lablup supporting Rust serving over MLX C++ FFI, `metal`/`cuda`/`rocm` Cargo features, `mlxcel tune`, `--webui`, Unix sockets, TLS flags, and authenticated `/v1/settings`.
* **Rapid iteration:** Commit push date (`2026-12-23`) reflects active pre-1.0 engineering toward `1.0`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `--features metal,accelerate` | Cargo build | Apple Silicon backend | External binary build option |
| `--features cuda` / `rocm` | Cargo build | Linux GPU backends | External binary build option |
| `mlxcel tune` | CLI subcommand | Profiles host kernel tactics | Mirrors `CalibrationStore` v2 |
| `MLXCEL_AUTOTUNE=cache` | Env var | Reuses cached tuning tactics | External runtime tuning |
| `--webui` | CLI flag | Launches local browser chat UI | Not bundled in `srx-llm-local` |
| `--settings` | CLI flag | Exposes `/v1/settings` (API-key gated) | External admin endpoint |
| `--host /path/to/socket.sock` | CLI flag | Unix-domain socket listener | Matches Sharbh IPC posture |
| `--ssl-cert-file` / `--ssl-key-file` | CLI flags | Enables TLS serving | Required for LAN `Interop` |

---

## Developer Workflow Analysis

1. **Compile or install:** Operator builds `mlxcel` with `--features metal,accelerate` (or `cuda` / `rocm`).
2. **Autotune host:** Developer runs `mlxcel tune` once with `MLXCEL_AUTOTUNE=cache` to populate local tactic cache.
3. **Start server:** Engineer launches `mlxcel` on loopback, Unix socket, or TLS TCP with `--api-prefix` and optional `--webui`.
4. **Connect Sharbh `srx-llm`:** Developer configures `mlxcel` as an optional OpenAI-compatible `Interop` target over TLS or loopback.
5. **Fallback to pure Rust:** Machines needing zero C++ FFI run `srx-llm-local` directly (`ADR-0011`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's benchmark harness.
* **GitHub traction:** `512` stars on `lablup/mlxcel` (`Apache-2.0`), release `v0.9.0`, pushed `2026-12-23`.
* **Decode parity vs `srx-llm-local`:** `Unmeasured` inside Sharbh's streaming benchmark harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded at verification date (`2026-12-23`); track upstream `lablup/mlxcel` and C++ `MLX` advisories.
* **C++ FFI boundary:** Bridging Rust to C++ `MLX` introduces unsafe memory boundaries absent from pure-Rust `#![forbid(unsafe_code)]` crates.
* **Web admin surface:** `--webui` and `--settings` (`/v1/settings`) expand HTTP attack surface if bound beyond loopback without strict API keys and `--allowed-origins`.
* **User pain points:** Early community scale (`512` stars), pre-1.0 flag churn, and heavy C++ toolchain requirements for source builds.

---

## Architectural Trade-offs and Limitations

* **FFI vs pure Rust:** C++ `MLX` bindings unlock Apple Silicon MLX kernels faster, yet they break pure-Rust builds and single-toolchain packaging.
* **Embedded web UI weight:** Shipping `--webui` inside the inference binary widens the security and maintenance surface.
* **Experimental Linux parity:** `cuda` and `rocm` pipelines target the MLX ecosystem, which remains secondary compared to Apple Silicon.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `Apache-2.0` Rust server (`v0.9.0`), zero Python overhead, multi-modal scope, `mlxcel tune`, Unix sockets, TLS, and authenticated `/v1/settings`. | Small community (`512` stars), relies on C++ `MLX` FFI (not pure Rust), includes `--webui` surface, and secondary CUDA/ROCm maturity. |
| **Opportunities** | **Threats** |
| Appeal to macOS and Lablup users seeking one Python-free binary for MLX LLMs, VLMs, embeddings, and audio. | Pure-Rust `srx-llm-local` / `mistral.rs` and mature Python MLX servers (`oMLX`, `mlx-lm`) squeeze its niche. |

* **Strategic takeaway:** `mlxcel` validates Rust serving over MLX formats; Sharbh connects optionally as `Interop` while refusing C++ FFI and embedded web admin UIs inside `srx-llm-local`.

---

## Competitive Positioning and TCO

| Dimension | mlxcel (`v0.9.0`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Rust + MLX C++ FFI | Pure-Rust `Candle` + `gqa.rs` + `kv.rs` |
| Memory safety | Rust host + unsafe C++ FFI | `#![forbid(unsafe_code)]` Rust crate |
| Web UI bundled | Optional `--webui` + `/v1/settings` | Headless worker (ADE owns UI) |
| IPC transport | TCP / TLS / Unix socket | Internal IPC / loopback HTTP |
| Model formats | MLX safetensors (+ VLM/audio) | Portable GGUF (`llama`/`qwen2`/`qwen3`/`mistral`) |

* **Operational TCO:** Treating `mlxcel` as optional `Interop` avoids maintaining C++ MLX FFI toolchains while giving existing MLX checkpoint users an easy bridge.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Apple Silicon Rust engineer:** Wants a Python-free server that runs MLX checkpoints with Unix sockets and TLS.
* **Lablup / Backend.AI team:** Integrates multi-modal `mlxcel` endpoints (LLM, VLM, embeddings, audio) into existing workflows.
* **Security-first ADE developer:** Needs pure-Rust `#![forbid(unsafe_code)]` inference without embedded web admin routes and selects `srx-llm-local`.
* **Switching costs:** Low; OpenAI-compatible HTTP lets teams swap `mlxcel`, `oMLX`, `mlx-lm`, and `srx-llm-local` cleanly.

---

## STRIDE Threat Model

| Category | Risk in mlxcel (`v0.9.0`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue listener mimics OpenAI endpoint | Require TLS pinning + keyring API token |
| **Tampering** | Compromised `/v1/settings` mutation | Never expose or toggle `/v1/settings` from `srx` |
| **Repudiation** | Missing link between request and autotune/model state | Record endpoint, model, and usage in `srx-audit.db` |
| **Information Disclosure** | Permissive `--allowed-origins` or plaintext LAN HTTP | Reject non-loopback plaintext HTTP in `srx-llm` |
| **Denial of Service** | Unbounded multi-modal request exhausts unified RAM | Cap client concurrency and tokens via `srxd` |
| **Elevation of Privilege** | Memory bug across Rust-to-C++ `MLX` FFI | Keep `srx-llm-local` `#![forbid(unsafe_code)]` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| C++ `MLX` SDK version mismatch | Build fails | Medium | Compile error | Keep `mlxcel` strictly external `Interop` |
| Stale `MLXCEL_AUTOTUNE` cache | Suboptimal decode speed | Low | `tok/s` telemetry | Re-run `mlxcel tune` or fall back |
| Misconfigured `--allowed-origins` | Browser CSRF/data leak | High | Config audit | Do not enable `--webui` inside `srx` |
| Pre-1.0 CLI/API drift (`v0.9.0`) | Client break | Low | Probe failure | Rely on standard OpenAI HTTP schema |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Lablup ecosystem users, Apple Silicon teams, and developers seeking Python-free serving for MLX multi-modal checkpoints. |
| **Positioning & Messaging** | Delivers Rust-speed, Python-free MLX serving with built-in `--webui`, autotuning, model surgery, and multi-modal support. |
| **Distribution & Acquisition Channels** | Distributed via `lablup/mlxcel` (`512` stars, `v0.9.0`, `Apache-2.0`) and Cargo source builds. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source project (`$0`); Lablup commercial enterprise ties/revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Early OSS adoption backed by Lablup engineering and Apple Silicon benchmark curiosity. |
| **Ecosystem, Partnerships & Moats** | Backing from Lablup (`Backend.AI`) and multi-modal MLX breadth; modest adoption (`512` stars) limits moat. |
| **Retention, Expansion & Risks** | Pre-1.0 maturity, C++ FFI build overhead, and direct rivalry with `oMLX`, `mlx-lm`, and `mistral.rs` challenge retention. |

### Sharbh Counter-GTM Playbook

* **Optional OpenAI-compatible bridge:** Route existing `mlxcel` endpoints cleanly via `srx-llm` HTTP `Interop` (`ADR-0011`).
* **Zero-FFI pure-Rust default:** Ship `#![forbid(unsafe_code)]` `srx-llm-local` (`Candle`, `gqa.rs`, `kv.rs`) under `MIT` core (`ADR-0006`).
* **No embedded admin web server:** Keep UI strictly inside Sharbh's native ADE surfaces with zero `/v1/settings` exposure.

---

## How Sharbh Surpasses or Uses This

### What Makes mlxcel Effective Today

* Reached `v0.9.0` (`512` stars, `Apache-2.0`) by pairing Rust request serving with a C++ `MLX` FFI bridge, `mlxcel tune`, Unix-domain sockets, TLS, and multi-modal checkpoint support.

### How Sharbh Outperforms or Uses It

* **Optional external `Interop`:** Connects to user-managed `mlxcel` servers over OpenAI-compatible HTTPS or loopback HTTP without pulling C++ `MLX` FFI into Sharbh.
* **Pure-Rust `#![forbid(unsafe_code)]` core:** Runs `srx-llm-local` (`gqa.rs`, `kv.rs`) cleanly across targets with zero C++ toolchain coupling (`ADR-0011`).
* **Minimal attack surface:** Preserves `MIT` core governance (`ADR-0006`) without bundling `--webui` or dynamic `/v1/settings` endpoints.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unsafe C++ `MLX` FFI dependencies inside the core pure-Rust ADE runtime.
* Bundled `--webui` and `/v1/settings` admin surfaces inside the local inference worker.
* Pre-1.0 secondary CUDA/ROCm pipelines replacing mature cross-platform Rust defaults.

---

## Primary Sources

* [lablup/mlxcel Repository (Apache-2.0)](https://github.com/lablup/mlxcel)
* [lablup/mlxcel Releases](https://github.com/lablup/mlxcel/releases)
* [lablup/mlxcel Issues](https://github.com/lablup/mlxcel/issues)
* [lablup/mlxcel README](https://github.com/lablup/mlxcel/blob/main/README.md)

---

## Cross-References

* [oMLX Dossier](../omlx/README.md)
* [vllm-mlx Dossier](../vllm-mlx/README.md)
* [mlx-lm Dossier](../mlx-lm/README.md)
* [SGLang Dossier](../sglang/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

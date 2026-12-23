# hipfire

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [warpfront/hipfire](https://github.com/warpfront/hipfire)
* **Access & License:** Open-source, **Apache-2.0** (per `LICENSE`, individual files preserve **MIT** SPDX headers)
* **Language / Stack:** **Rust** + **HIP** + Redline (AMD RDNA/CDNA GPUs, dynamic ROCm loader, zero Python/PyTorch)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **hipfire** (`warpfront/hipfire`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `warpfront/hipfire` | SPDX `Apache-2.0` | release `v0.4.8` | stars `886` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `hipfire pull`, `run`, `chat`, `serve`, `bench`, and `quantize` subcommands. |
| **TUI** | Partial | Interactive `hipfire chat` terminal loop; no full ADE multiplexer. |
| **Desktop GUI** | None | Headless CLI and HTTP daemon. |
| **IDE** | Indirect | OpenAI-compatible HTTP daemon (`hipfire serve <model> -d`). |
| **Web** | API-only | Local OpenAI-compatible HTTP API; no bundled web IDE. |
| **Mobile** | None | Targets AMD RDNA/CDNA desktop GPUs and Strix Halo APUs. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Daemon flag:** `hipfire serve <model> -d` starts an OpenAI-compatible HTTP daemon.
* **Quantization formats:** Ships custom `MQ3`–`MQ6`, `MQ4R`, and `MFP4` formats plus `hipfire quantize`.
* **Split MoE sidecars:** Resolves `qwen3.8:flash-next` into a base (`70.9 GB`), shared per-token-embedding (PLE) sidecar (`29.1 GB` q4 / `54.4 GB` q8), and `gfx1201` expert hot-set file.
* **Dynamic ROCm loader:** Loads ROCm libraries dynamically at runtime with no Python, PyTorch, or CUDA translation layer.

---

## Core Concepts and Technical Mechanisms

`hipfire` (`v0.4.8`, `Apache-2.0` + per-file `MIT`, `886` stars) is an AMD RDNA-native LLM inference engine in Rust and HIP.

* **Native Rust + HIP path:** Executes typed kernel dispatch directly over HIP kernels on AMD RDNA and CDNA GPUs.
* **Zero Python hot path:** Drops Python, PyTorch, CUDA translation layers, and third-party inference engines completely.
* **Dynamic ROCm loading:** Loads host ROCm shared libraries dynamically to ease cross-driver deployment.
* **Custom quantization suite:** Supports `MQ3`–`MQ6`, `MQ4R`, and `MFP4` weight formats with a `hipfire quantize` tool.
* **Curated model registry:** Bundles `94` curated registry entries (`pull`, `run`, `chat`, `serve`, `bench`).
* **Speculative decoding:** Supports DFlash draft models and native multi-token prediction (MTP) heads.
* **Multi-GPU parallelism:** Implements expert and tensor parallelism across AMD GPU cards.
* **Redline replay path:** Ships the Redline replay execution path for low-overhead kernel dispatch.
* **Split MoE checkpoints:** Pairs base MoE weights with PLE sidecars and `gfx1201` expert hot-set metadata for `128 GB` Strix Halo hosts.
* **Sharbh integration posture:** Serves AMD GPU owners as external `Interop` while keeping `srx-llm-local` portable and `#![forbid(unsafe_code)]`.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (http.rs)"] -.->|"OpenAI HTTP Interop"| Daemon["hipfire serve (v0.4.8)"]
    Daemon --> Reg["94-Entry Registry (MQ3-MQ6 / MQ4R / MFP4)"]
    Daemon --> Spec["DFlash / Native MTP + Redline Replay"]
    Daemon --> Rocm["Dynamic ROCm Loader + HIP Kernels"]
    Rocm --> Gpu["AMD RDNA / CDNA / Strix Halo"]
```

---

## Release Notes and Feature Evolution

* **`v0.4.8` (published `2026-11-25`, pushed `2026-12-23`, `886` stars, `Apache-2.0`):** Active pre-1.0 release with `94` curated model entries, `MQ3`–`MQ6`/`MQ4R`/`MFP4` quantization, DFlash/MTP speculative decoding, multi-GPU expert/tensor parallelism, Redline replay, and split `qwen3.8:flash-next` MoE sidecars.
* **License note:** GitHub reports `NOASSERTION` because `LICENSE` combines `Apache-2.0` for the work with per-file `MIT` SPDX headers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `hipfire pull <tag>` | CLI | Fetches curated registry model | Pre-stage outside airgap |
| `hipfire serve <tag> -d` | CLI | Starts OpenAI HTTP daemon | Optional AMD `Interop` target |
| `hipfire run <tag> <prompt>` | CLI | One-shot local inference | Manual operator check |
| `hipfire bench` / `quantize` | CLI | Measures speed and quantizes weights | External tooling only |

---

## Developer Workflow Analysis

1. **Pull registry model:** AMD GPU operator runs `hipfire pull qwen3.5:4b` (or `qwen3.8:27b-mq4-xts` on 24+ GB cards).
2. **Start daemon:** Engineer executes `hipfire serve <model> -d` to expose OpenAI-compatible HTTP.
3. **Verify hardware fit:** Team consults upstream `PICK-A-MODEL.md` to size VRAM across discrete cards and Strix Halo APUs.
4. **Connect Sharbh:** Developer routes optional OpenAI-compatible requests over HTTP `Interop` while keeping `srx-llm-local` isolated.
5. **Run large MoE:** `128 GB` Strix Halo users pull split `qwen3.8:flash-next` base plus PLE sidecar checkpoints.

---

## Empirical Metrics and Benchmarks

* **Sharbh local benchmark:** `Unmeasured` (requires AMD RDNA/CDNA hardware with ROCm; current test host is Apple M5 Max).
* **Idle RSS and cold start:** `Unmeasured`.
* **GitHub traction:** `886` stars on `warpfront/hipfire` (`Apache-2.0` + per-file `MIT`), release `v0.4.8`, pushed `2026-12-23`.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded as of `2026-12-23`.
* **Dynamic native library load:** Runtime ROCm loading and custom HIP kernels cross unsafe FFI boundaries absent from `#![forbid(unsafe_code)]` Rust crates.
* **Custom checkpoint supply chain:** Curated `MQ*` formats rely on upstream registry artifacts outside standard GGUF tooling.
* **Pre-1.0 churn:** Release `v0.4.8` iterates rapidly across model tags and split monolith layouts.

---

## Architectural Trade-offs and Limitations

* **AMD-only hardware focus:** Excels on RDNA/CDNA/Strix Halo, leaving Apple Silicon and NVIDIA hosts unsupported.
* **Custom quantization ecosystem:** `MQ3`–`MQ6`, `MQ4R`, and `MFP4` trade compatibility with GGUF for AMD kernel speed.
* **Mixed license header tracking:** GitHub SPDX shows `NOASSERTION` due to `Apache-2.0` plus per-file `MIT` notices, requiring careful compliance review before vendoring.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Native Rust + HIP engine (`886` stars), zero Python/CUDA translation, dynamic ROCm, `94` curated entries, DFlash/MTP, and Strix Halo MoE support. | AMD-only target, custom `MQ*` weight formats, pre-1.0 (`v0.4.8`) churn, and unsafe HIP/ROCm FFI boundaries. |
| **Opportunities** | **Threats** |
| Strong fit for AMD RDNA and Strix Halo developers who want first-class Rust local inference without ROCm Python pain. | Upstream `llama.cpp` Vulkan/ROCm and `mlxcel` ROCm backends compete with simpler cross-platform formats. |

* **Strategic takeaway:** `hipfire` fills a real AMD RDNA gap in Rust; Sharbh integrates it strictly as optional `Interop` without taking on HIP/ROCm FFI dependencies.

---

## Competitive Positioning and TCO

| Dimension | `hipfire` (`v0.4.8`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `Apache-2.0` (+ per-file `MIT`) | Clean-room `MIT` core |
| Hardware target | AMD RDNA / CDNA / Strix Halo | Cross-platform CPU + Apple Metal |
| Model format | Custom `MQ3`–`MQ6`/`MQ4R`/`MFP4` | Standard portable GGUF |
| Memory safety | Rust host + unsafe HIP/ROCm FFI | `#![forbid(unsafe_code)]` Rust crate |
| Speculative decode | DFlash + native MTP heads | Deferred pending Metal gate |
| 16 GiB parity | `Unmeasured` | Passed 60 s idle + 180 s active soak |

* **Operational TCO:** External `Interop` lets AMD GPU owners run `hipfire` with zero ROCm build burden inside Sharbh's `44`-crate workspace.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **AMD RDNA / Strix Halo engineer:** Wants native local LLM speed without Python PyTorch or CUDA translation overhead.
* **MoE workstation team:** Runs split `qwen3.8:flash-next` checkpoints on `128 GB` unified AMD systems.
* **Cross-platform ADE operator:** Needs portable GGUF and `#![forbid(unsafe_code)]` execution across macOS, Linux, and Windows.
* **Switching costs and lock-in:** Medium for custom `MQ*` checkpoints; low at the HTTP boundary because OpenAI-compatible serving lowers migration friction.

---

## STRIDE Threat Model

| Category | Risk in `hipfire` (`v0.4.8`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue listener mimics daemon endpoint | Bind loopback only and verify endpoint |
| **Tampering** | Altered `MQ*` registry artifact | Verify checksums offline before staging |
| **Repudiation** | Missing audit trail across daemon calls | Record route and usage in `srx-audit.db` |
| **Information Disclosure** | Plaintext LAN HTTP exposure | Reject non-loopback plaintext HTTP in `srx-llm` |
| **Denial of Service** | Oversized split MoE exhausts VRAM | Keep `hipfire` external; enforce `srxd` leases |
| **Elevation of Privilege** | Unsafe HIP kernel or ROCm library bug | Isolate `srx-llm-local` (`#![forbid(unsafe_code)]`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Host ROCm driver mismatch | Dynamic load fails | Medium | Startup error | Keep `hipfire` external `Interop` |
| Insufficient VRAM for 27B/MoE | OOM or swap thrash | High | VRAM check | Follow `PICK-A-MODEL.md` or use `srx-llm-local` |
| Pre-1.0 tag rename (`flash-next`) | Script break | Low | Pull error | Pin explicit model tags |
| Missing AMD hardware | Engine unusable | High | Hardware probe | Default to `srx-llm-local` / `llama-server` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AMD RDNA desktop GPU owners and `128 GB` Strix Halo workstation teams. |
| **Positioning & Messaging** | Delivers native Rust + HIP LLM inference tuned specifically for AMD GPUs with zero Python. |
| **Distribution & Acquisition Channels** | GitHub (`warpfront/hipfire`, `886` stars), Discord community, and curated `94`-entry registry. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` / per-file `MIT` open source (`$0`); commercial ties are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Simple `pull` / `serve` / `chat` CLI UX modeled on developer-friendly registry workflows. |
| **Ecosystem, Partnerships & Moats** | Deep AMD RDNA/gfx1201 tuning, custom `MQ*` formats, and Strix Halo MoE sidecar packaging. |
| **Retention, Expansion & Risks** | Hardware lock to AMD GPUs and fast iteration (`v0.4.8`) against `llama.cpp` Vulkan/ROCm. |

### Sharbh Counter-GTM Playbook

* **Optional AMD `Interop`:** Connect user-managed `hipfire serve` daemons over loopback OpenAI HTTP (`ADR-0011`).
* **Portable pure-Rust core:** Keep `#![forbid(unsafe_code)]` `srx-llm-local` (`Candle`, `gqa.rs`, `kv.rs`) under `MIT` core (`ADR-0006`).
* **Clean standard weights:** Stay on portable GGUF verified by `WeightCasStore` SHA-256 checksums.

---

## How Sharbh Surpasses or Uses This

### What Makes `hipfire` Effective Today

* Reached `v0.4.8` (`886` stars, `Apache-2.0` + per-file `MIT`) with native Rust + HIP kernels, dynamic ROCm loading, `MQ3`–`MQ6`/`MQ4R`/`MFP4` quantization, DFlash/MTP, Redline replay, and `94` registry entries.

### How Sharbh Outperforms or Uses It

* **Optional AMD workstation `Interop`:** Calls user-run `hipfire serve` endpoints over OpenAI-compatible HTTP without bundling ROCm or HIP (`ADR-0011`).
* **Cross-platform safe default:** Ships `#![forbid(unsafe_code)]` `srx-llm-local` under `MIT` core (`ADR-0006`, `FF-LLM-001`).
* **Standard GGUF portability:** Avoids vendor-specific weight formats for baseline 16 GiB developer machines.

### Structural Weaknesses Sharbh Refuses to Inherit

* Vendor-locked AMD HIP/ROCm FFI dependencies inside the core pure-Rust workspace.
* Custom non-GGUF quantization formats as a mandatory default.
* Runtime dynamic loading of unmanaged native driver libraries inside `srx-llm`.

---

## Primary Sources

* [warpfront/hipfire Repository (Apache-2.0 / per-file MIT)](https://github.com/warpfront/hipfire)
* [warpfront/hipfire Releases](https://github.com/warpfront/hipfire/releases)
* [warpfront/hipfire LICENSE](https://github.com/warpfront/hipfire/blob/main/LICENSE)
* [warpfront/hipfire Models Registry](https://github.com/warpfront/hipfire/blob/main/docs/MODELS.md)

---

## Cross-References

* [Infire Dossier](../infire/README.md)
* [xInfer Dossier](../xinfer/README.md)
* [uzu Dossier](../uzu/README.md)
* [mlxcel Dossier](../mlxcel/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

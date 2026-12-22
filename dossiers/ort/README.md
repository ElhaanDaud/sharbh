# ort

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [pykeio/ort](https://github.com/pykeio/ort)
* **Access & License:** Open-source, **MIT** or **Apache-2.0** (`pykeio/ort` unofficial Rust wrapper over Microsoft's `MIT`-licensed ONNX Runtime)
* **Language / Stack:** **Rust** (`v2.0.0-rc.15`, `ort::session::Session`, `ort::value::Tensor`, multiversioned `api-*` C API flags spanning ONNX Runtime `1.17–1.31+`; upstream `microsoft/onnxruntime` `v1.32.0`) with CPU, `CUDA`, `TensorRT`, `CoreML`, and `DirectML` providers
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`ort`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pykeio/ort` | SPDX `Apache-2.0` | release `v2.0.0-rc.15` | stars `2,661` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`ort` (`v2.0.0-rc.15`) is the primary permissive Rust binding over Microsoft's ONNX Runtime, powering Sharbh's non-LLM neural workloads: embeddings/rerankers (`fastembed-rs`), `Silero VAD`, optional local STT/TTS graphs, and lightweight routing classifiers.

* **Safe typed Rust wrappers:** Exposes `ort::session::Session`, `ort::value::Tensor`, and custom `ThreadManager` APIs over the C `libonnxruntime` ABI.
* **`api-*` C API multiversioning:** Gates ONNX Runtime C API bindings across `api-17` through `api-24` (matching ORT `1.17` through `1.31+`) so compiled binaries match the target shared library version exactly.
* **Dynamic loading (`load-dynamic` + `ORT_DYLIB_PATH`):** Loads `libonnxruntime.so` or `.dylib` at runtime via `dlopen()`, avoiding static-link clashes and letting operators swap CPU, `CoreML`, or `CUDA` libraries cleanly.
* **Opt-in `download-binaries` build mode:** Lets `ort-sys` fetch precompiled ONNX Runtime archives during dev builds — must remain **disabled** inside reproducible offline/air-gapped CI.
* **System library strategy:** Default when `download-binaries` is off; locates pre-installed `libonnxruntime` via OS paths or explicit env vars.
* **Multi-provider execution:** Targets CPU, `CUDA`, `TensorRT`, `CoreML`, and `DirectML` behind one graph API.
* **Shared workspace pin:** Pinned once inside `srx-onnx` so `srx-index`, `srx-llm`, and `srx-voice` share one ABI and escape duplicate `2.0.0-rc.*` churn.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | None | Library crate wrapped inside `srx-onnx`. |
| TUI | None | Library crate; consumed by headless indexing, routing, and voice workers. |
| Desktop GUI | None | No built-in GUI. |
| IDE | None | Powers IDE features indirectly (`fastembed-rs` search, `Silero VAD`, classifiers). |
| Web | None | Native shared-library runtime; not a browser IDE UI. |
| Mobile | Partial | Cross-compiles to iOS/Android when paired with target `libonnxruntime` builds and `CoreML`/`NNAPI`. |
| Tablet | Partial | Same mobile cross-compile path. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Runtime library override:** `ORT_DYLIB_PATH=/path/to/libonnxruntime.{so,dylib}` directs `load-dynamic` builds to the exact audited shared library.
* **Offline Cargo setup:** Set `default-features = false` and declare explicit `api-*` plus `std`, `ndarray`, and `load-dynamic` — never `download-binaries` in air-gapped CI.
* **Feature mismatch trap:** Omitting the matching `api-*` feature when disabling defaults causes immediate runtime ABI load errors.
* **Execution provider conflicts:** Pairing `ort` with `sherpa-onnx` in one process collides if both bundle divergent static `libonnxruntime` copies.

---

## Architecture

```mermaid
flowchart LR
  Idx["srx-index (fastembed-rs)"] --> Pin["srx-onnx (Single Pinned ort v2.0.0-rc.15)"]
  LLM["srx-llm (Routing Classifiers)"] --> Pin
  Voice["srx-voice (Silero VAD / Kokoro ONNX)"] --> Pin
  Pin --> Dyn["load-dynamic + ORT_DYLIB_PATH (No download-binaries)"]
  Dyn --> EP["CPU / CoreML / CUDA / TensorRT / DirectML"]
  Sherpa["sherpa-onnx (If Enabled)"] --> Iso["Separate Process or Shared Dylib"]
```

* Centralizing `ort` inside `srx-onnx` eliminates conflicting release-candidate pins and isolates `sherpa-onnx` ABI collisions across process boundaries.

---

## Release Notes and Feature Evolution

* **`v2.0.0-rc.15` (verified `2026-12-20`, `2,661` stars):** Continues the active `2.0.0-rc.*` line under `MIT OR Apache-2.0`, aligned to upstream `microsoft/onnxruntime` (`v1.32.0`).
* **Multiversion `api-*` gating (`rc.12+`):** Separates C API surface (`api-17` through `api-24`) from default feature sets so hosts match installed runtime versions explicitly.
* **Dynamic shared-library strategy:** Standardizes `load-dynamic` plus `ORT_DYLIB_PATH` for clean GPU provider swaps without static linker conflicts.
* **Custom `ThreadManager` hooks:** Exposes host-controlled thread dispatch for latency-sensitive audio and indexing workers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `api-17` .. `api-24` | Cargo feature | Gates ONNX Runtime C API symbols (`ORT 1.17–1.31+`) | Pinned once inside `srx-onnx/Cargo.toml` |
| `download-binaries` | Cargo feature | Downloads prebuilt binaries in `build.rs` | Disabled in offline CI and release builds |
| `load-dynamic` | Cargo feature | Calls `dlopen()` on system `libonnxruntime` | Default strategy inside `srx-onnx` |
| `ORT_DYLIB_PATH` | Environment | Overrides shared-library path at runtime | Set per worker profile by `ResourceLeaseBroker` |
| Execution providers | Runtime config | Selects CPU, CoreML, CUDA, TensorRT, or DirectML | Chosen by hardware probe in `srx-onnx` |

---

## Developer Workflow Analysis

1. **Offline CI build:** Release pipelines disable `download-binaries` and verify the matching `api-*` flag against the audited `libonnxruntime` artifact.
2. **Dynamic worker boot:** When indexing or voice dictation starts, `srx-onnx` loads `ORT_DYLIB_PATH` inside a disposable worker process.
3. **Shared model execution:** `fastembed-rs`, `Silero VAD`, and lightweight routing heads reuse one `ort` pin instead of duplicating C++ runtimes.
4. **Clean eviction:** When jobs end, `ResourceLeaseBroker` stops the worker so `srxd` keeps idle RSS below `50 MB`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,661` GitHub stars, release `v2.0.0-rc.15`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`pykeio/ort`).
* **ABI span:** Supports ONNX Runtime `1.17` through `1.31+` via `api-*` flags (upstream `microsoft/onnxruntime` reached `v1.32.0` in Nov 2026).
* **Benchmark note:** Sharbh contains no measured inference latency comparison between `CoreML` and CPU `libonnxruntime` execution providers on `Silero VAD` or `fastembed-rs`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Pre-release `2.0.0-rc.*` churn:** API builders and feature flags occasionally break between release candidates relative to `1.x`.
* **Native binary bloat:** Bundling `CUDA`, `TensorRT`, or `CoreML` provider binaries inflates installer size and cross-compilation friction.
* **`sherpa-onnx` symbol clash:** Loading `sherpa-onnx`'s embedded C++ ONNX Runtime inside the same process as `ort` triggers duplicate symbol or ABI crashes.
* **Offline build breakage:** Enabling `download-binaries` breaks air-gapped CI builds and introduces unverified network fetches at compile time.
* **Runtime ABI mismatch:** Shipping an `api-*` compile flag newer than the user's installed `libonnxruntime` causes hard startup failures.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Permissive `MIT OR Apache-2.0` Rust API; multiversion `api-17..api-24` feature gating; `load-dynamic` + `ORT_DYLIB_PATH` avoids static symbol collisions; broad CPU/CUDA/TensorRT/CoreML/DirectML provider coverage (`2,661` stars, `v2.0.0-rc.15`). |
| **Weaknesses** | Pre-release `2.0.0-rc.*` API churn; `download-binaries` breaks offline builds when left enabled; C++ `libonnxruntime` sits outside `cargo-deny` inspection. |
| **Opportunities** | Consolidates `fastembed-rs`, `Silero VAD`, `Kokoro-82M`, and routing classifiers behind one dynamic runtime inside `srx-onnx`. |
| **Threats** | ABI/symbol collisions when paired in-process with `sherpa-onnx`; upstream `onnxruntime` C++ security advisories; pure-Rust alternatives (`burn`, `candle`) reducing ONNX dependence over time. |

### Strategic Takeaways

* **SO:** Pin `ort` once inside `srx-onnx` with `load-dynamic` so every non-LLM model shares one hardware-accelerated runtime.
* **WO:** Disable `download-binaries` in CI and stage SHA-256-verified `libonnxruntime` builds to eliminate offline build failures.
* **ST:** Isolate `ort` inside disposable worker processes so `sherpa-onnx` never shares a process address space with conflicting symbols.
* **WT:** Wrap `Session` and `Tensor` behind first-party Sharbh traits (`ADR-0002`) so future `2.0` changes or `candle` swaps stay contained.

---

## Competitive Positioning and TCO

| Dimension | `ort` (`pykeio/ort`) | Alternatives (`candle`, `tract`, Python `onnxruntime`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT OR Apache-2.0`) | Free OSS; Python adds venv/runtime maintenance cost | Zero runtime license fee |
| **Idle Footprint** | Heavy if linked into `srxd` (`Unmeasured` worker RSS) | `candle` pure Rust; Python adds high RSS overhead | `0 MB` in idle `srxd`; lazy `srx-onnx` worker |
| **Offline / Air-Gap** | Full once `download-binaries` is disabled | `candle`/`tract` compile offline natively | `AirgapLocal` with pinned `ORT_DYLIB_PATH` |
| **Extensibility** | CPU, CoreML, CUDA, TensorRT, DirectML | `candle` CPU/Metal/CUDA/WASM; `tract` CPU-centric | Unified `srx-onnx` trait behind `ResourceLeaseBroker` |
| **Governance / License** | `MIT OR Apache-2.0` (MS `MIT` runtime) | Permissive `MIT`/`Apache-2.0` | `MIT` core + non-Cargo SBOM for `libonnxruntime` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **ADE Runtime Engineer** | Run embeddings, VAD, and classifiers without Python | `2.0.0-rc.*` churn and `api-*` mismatch errors | Low behind `srx-onnx` wrapper trait | Single pinned crate shared across 3 workers |
| **Air-Gapped Build Engineer** | Compile reproducible offline binaries in CI | Hidden `download-binaries` fetches in `build.rs` | Low once system `ORT_DYLIB_PATH` is staged | Fail-closed offline profile + SBOM check |
| **Voice & Search Operator** | Swap CPU/CoreML/CUDA providers per workstation | Static archive bloat and `sherpa-onnx` collisions | Medium if C++ symbols collide in-process | Dynamic `dlopen()` loader + process isolation |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious `libonnxruntime` swapped via `ORT_DYLIB_PATH` | Explicit allowlisted path and SHA-256 verification | Local user root/env tampering |
| **Tampering** | Poisoned `.onnx` weights loaded from cache | SHA-256 digest pin before session load | Compromised upstream model card |
| **Repudiation** | Unlogged hardware provider or model-version switches | `srx-audit.db` logs model hash and provider | Missing telemetry in external scripts |
| **Information Disclosure** | Prompt or code chunks leaked by telemetry or crashes | Pure local inference; zero outbound egress | Core dumps holding sensitive tensors |
| **Denial of Service** | Crafted `.onnx` graph exhausts RAM or GPU VRAM | Disposable `srx-onnx` worker + `ResourceLeaseBroker` | Transient worker restart latency |
| **Elevation of Privilege** | C++ memory-safety bug inside `libonnxruntime` parser | Separate low-privilege worker process (`srx-sandbox`) | Kernel exploit if sandbox bypassed |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`api-*` symbol mismatch on load** | High | Medium | `srx-onnx` worker boot | Startup `dlopen()` error check | Pin `api-*` in CI matrix; fall back to FTS5 |
| **Duplicate symbol crash with `sherpa-onnx`** | Critical | Low | Shared worker process | Crash exit / dynamic loader check | Separate processes or shared `ORT_DYLIB_PATH` |
| **Offline CI fails on `download-binaries`** | Medium | High | Release build pipeline | CI `--offline` Cargo gate | Disable feature; stage audited native lib |
| **OOM during concurrent LLM + ONNX load** | High | Medium | Local GPU/RAM budget | `ResourceLeaseBroker` ceiling | Evict idle worker and downgrade to CPU |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust runtime engineers, air-gapped CI builders, and voice/embedding crate authors needing safe ONNX Runtime bindings without Python. |
| **Positioning & Messaging** | Positions as the primary permissive Rust wrapper (`MIT` or `Apache-2.0`) over Microsoft's `MIT` ONNX Runtime (`v1.32.0`) with `api-17` through `api-24` gating. |
| **Distribution & Acquisition Channels** | Distributes `v2.0.0-rc.15` (`2,661` stars) via `pykeio/ort`, `crates.io`, `docs.rs`, and downstream ecosystem crates such as `fastembed-rs`. |
| **Pricing, Packaging & Monetization** | Free open-source Rust crate (`MIT` or `Apache-2.0`) with no paid commercial tier (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Library-first Cargo adoption: select matching `api-*` features or `load-dynamic` + `ORT_DYLIB_PATH`, disable `download-binaries` for CI, and bind CPU/CoreML/CUDA/TensorRT/DirectML. |
| **Ecosystem, Partnerships & Moats** | De facto Rust ONNX Runtime ecosystem hub supporting `fastembed-rs`, `Silero VAD`, `Kokoro-82M`, and custom `ThreadManager` dispatch hooks. |
| **Retention, Expansion & Risks** | Broad hardware provider support retains users, while `2.0.0-rc.*` API churn, `sherpa-onnx` C++ symbol clashes, and `Unmeasured` CoreML vs CPU benchmarks challenge stability. |

### Sharbh Counter-GTM Playbook

* Consume `pykeio/ort` (`v2.0.0-rc.15`) as an attributed `Foundation` dependency isolated inside one workspace crate (`srx-onnx`, `ADR-0002`), serving `srx-index`, `srx-llm`, and `srx-voice`.
* Hedge upstream `2.0.0-rc.*` churn and `sherpa-onnx` symbol collisions with `load-dynamic` plus SHA-256-verified `ORT_DYLIB_PATH`, disabled `download-binaries` in CI, and `ResourceLeaseBroker` worker eviction.
* Keep Sharbh's core `MIT` and wrap `Session` plus `Tensor` inside `srx-onnx` instead of forking prematurely, preserving clean swap paths to `candle` or `burn`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Permissive `MIT` / `Apache-2.0` safe Rust API covering CPU, `CUDA`, `TensorRT`, `CoreML`, and `DirectML` through one runtime.
* `api-*` multiversioning plus `load-dynamic` and `ORT_DYLIB_PATH` decouple Rust binaries cleanly from heavy native execution-provider blobs.

### How Sharbh Outperforms or Uses It
* **Single `Foundation` pin (`srx-onnx`):** Shared across `srx-index`, `srx-llm`, and `srx-voice` so `2.0.0-rc.*` API churn stays inside one crate.
* **Offline-safe Cargo config:** Disables `download-binaries` in reproducible CI, pins the exact `api-*` flag matched to the audited `libonnxruntime` version, and uses `load-dynamic` + `ORT_DYLIB_PATH`.
* **Process boundary vs `sherpa-onnx`:** Runs `sherpa-onnx` either in a separate worker process or linked against the identical `ORT_DYLIB_PATH` shared library.

### Structural Weaknesses Sharbh Refuses to Inherit
* No conflicting `ort` RC versions pinned across multiple workspace crates.
* No silent `download-binaries` network fetches inside offline CI builds.
* No competing static `libonnxruntime` copies linked into `srxd`.

---

## Primary Sources

* [pykeio/ort GitHub repository](https://github.com/pykeio/ort)
* [ort crate documentation on docs.rs](https://docs.rs/ort/latest/ort/)
* [Microsoft ONNX Runtime repository](https://github.com/microsoft/onnxruntime)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

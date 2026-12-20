# ort

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [pykeio/ort](https://github.com/pykeio/ort)
* **Access & License:** Open-source, **MIT** or **Apache-2.0** (`pykeio/ort` unofficial Rust wrapper over Microsoft's `MIT`-licensed ONNX Runtime)
* **Language / Stack:** **Rust** (`v2.0.0-rc.15`, `ort::session::Session`, `ort::value::Tensor`, multiversioned `api-*` C API flags spanning ONNX Runtime `1.17–1.31+`; upstream `microsoft/onnxruntime` `v1.32.0`) with CPU, `CUDA`, `TensorRT`, `CoreML`, and `DirectML` providers
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`ort`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pykeio/ort` | SPDX `Apache-2.0` | release `v2.0.0-rc.15` | stars `2,661` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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

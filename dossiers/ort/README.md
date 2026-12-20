# ort

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [pykeio/ort](https://github.com/pykeio/ort)
* **Access & License:** **MIT OR Apache-2.0** (`pykeio/ort`, unofficial Rust wrapper over Microsoft's MIT-licensed ONNX Runtime)
* **Language / Stack:** **Rust** (`2.0.0-rc.12+` supporting ONNX Runtime `1.17–1.31+` via `api-*` feature flags; upstream `microsoft/onnxruntime` reached `v1.32.0` in Nov 2026); CPU, CUDA, TensorRT, CoreML, and DirectML execution providers
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`ort`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pykeio/ort` | SPDX `Apache-2.0` | release `v2.0.0-rc.15` | stars `2,661` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`ort` (`pykeio/ort`) is the primary permissive Rust binding over Microsoft's **ONNX Runtime** (`ort::session::Session`, `ort::value::Tensor`, custom `ThreadManager`). In Sharbh, it underpins every non-LLM neural component across the workspace: embeddings and cross-encoder rerankers (`fastembed-rs`), voice activity detection (`Silero VAD`), optional local STT/TTS graphs, and small on-device routing/classification models.

### `ort 2.0.0-rc.12+` Provisioning & `api-*` Feature Flags

Starting in the `2.0.0-rc.12+` series, `ort` adopted **multiversioning** and explicit native-library strategies that govern both offline builds and runtime symbol compatibility:

* **`api-*` minimum-version flags (e.g., `api-17` through `api-24`):** Gate ONNX Runtime C API function bindings to match the target runtime library version (spanning ORT `1.17` through `1.31+`). When setting `default-features = false`, crates must explicitly pick the matching `api-*` flag (for example, `features = ["api-24", "std", "ndarray"]`) so compiled calls match the installed `libonnxruntime`.
* **`download-binaries` (opt-in network build):** Tells `ort-sys` to download precompiled platform ONNX Runtime binaries automatically during Cargo build. Convenient for dev laptops, **must be disabled in air-gapped/offline CI builds**.
* **System strategy (default when `download-binaries` is off):** Expects a pre-installed `libonnxruntime` located via system paths or environment variables.
* **`load-dynamic` + `ORT_DYLIB_PATH`:** Loads the ONNX Runtime shared library dynamically at runtime (`dlopen()`), avoiding static-link symbol collisions and letting operators swap CPU/CUDA/CoreML runtimes cleanly via **`ORT_DYLIB_PATH`** (e.g., `/path/to/libonnxruntime.so` or `.dylib`).

---

## Architectural Trade-offs & Limitations

* **Pre-release `2.0.0-rc.*` API churn:** The `2.0.0-rc` line carries breaking changes relative to `1.x` and occasionally shifts feature/builder APIs between release candidates.
* **Native binary & provider packaging:** Bundling CUDA, TensorRT, or CoreML execution providers increases installer size and platform build complexity; mismatches between the compile-time `api-*` flag and a user's system `libonnxruntime` cause runtime load failures.
* **Symbol collision risk with `sherpa-onnx`:** `sherpa-onnx` ships its own C++ ONNX Runtime build; loading both inside one OS process risks duplicate symbols or incompatible ABI versions.
* **Licensing & supply-chain posture:** **MIT OR Apache-2.0**. Any precompiled native `libonnxruntime` artifacts remain gated under Section 17.2 non-Cargo SBOM verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **MIT OR Apache-2.0** safe Rust API covering CPU, CUDA, TensorRT, CoreML, and DirectML through one inference runtime.
* **`api-*` multiversioning** plus **`load-dynamic` + `ORT_DYLIB_PATH`** let Sharbh ship clean dynamic-loading builds without hardcoding static provider blobs into every crate.
* Single runtime foundation serving embeddings (`fastembed-rs`), `Silero VAD`, `Kokoro-82M` ONNX, and lightweight routing classifiers.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation` (single pin):** Pinned **exactly once** inside **`srx-onnx`**, shared by `srx-index`, `srx-llm`, and `srx-voice`. Upstream `2.0.0-rc.*` API churn never spreads across workspace crates.
* **Offline-safe Cargo configuration:** Disables `download-binaries` in reproducible/offline CI profiles, pins the exact `api-*` feature flag matched to Sharbh's audited `libonnxruntime` version, and uses **`load-dynamic` + `ORT_DYLIB_PATH`** so hardware execution providers (CPU/CoreML/CUDA) load cleanly per worker without static linker hell.
* **Process boundary against `sherpa-onnx`:** Any backend bringing its own embedded `libonnxruntime` (such as `sherpa-onnx` static archives) runs in a separate worker process or links against the same dynamic `ORT_DYLIB_PATH` library to eliminate ABI collisions.

### Structural Weaknesses Sharbh Refuses to Inherit
* Allowing multiple workspace crates to pin conflicting `ort` release candidates or trigger silent `download-binaries` fetches during offline Cargo builds.
* Using `default-features = false` without explicitly declaring and CI-checking the target `api-*` feature against the shipped `libonnxruntime` version.
* Linking competing static `libonnxruntime` copies into `srxd`.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

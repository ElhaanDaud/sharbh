# `whisper-rs` and `whisper.cpp` (`tazz4843/whisper-rs`, Archived on GitHub)

* **Category:** Section 13. Voice-First, Dictation & Audio Agent Interfaces
* **Source / Distribution:** [tazz4843/whisper-rs](https://github.com/tazz4843/whisper-rs) *(ARCHIVED on GitHub `2025-07-30`; migrated to Codeberg)* | [ggml-org/whisper.cpp](https://github.com/ggml-org/whisper.cpp)
* **Access & License:** Open-source, **Unlicense** (`whisper-rs`) / **MIT** (`whisper.cpp`)
* **Language / Stack:** **Rust** FFI wrapper over C/C++ **`whisper.cpp` (`ggml`)** with Metal, CUDA, Vulkan, and CoreML backends
* **Sharbh Verdict:** **Foundation** *(archived GitHub mirror — evaluate `sherpa-onnx` and `transcribe-rs` as primary active STT paths)*
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tazz4843/whisper-rs` | SPDX `Unlicense` | stars `941` | pushed `2025-07-30` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Embeddable Rust library; `whisper.cpp` ships standalone CLI binaries. |
| **TUI** | Library | Powers offline voice-to-prompt pipelines in terminal/daemon hosts (`srx-voice`). |
| **Desktop GUI** | Library | Runs locally via Metal, Vulkan, CUDA, or CPU threads. |
| **IDE** | Library | Feeds local dictation transcripts directly into editor/chat prompts. |
| **Web** | None | `whisper.cpp` offers WASM builds separately; `whisper-rs` targets native FFI. |
| **Mobile** | Library | Compiles for iOS (CoreML/Metal) and Android (CPU/Vulkan) via C/C++ cross-builds. |
| **Tablet** | Library | Shares mobile builds. |
| **TV** | None | Voice-input engine only. |

### Hidden Flags, Environment Variables, and Wrappers

* **GitHub archival status:** `tazz4843/whisper-rs` archived on GitHub (`2025-07-30`) and migrated upstream maintenance to Codeberg.
* **Active Rust successors (2026):** **`sherpa-onnx`** (`k2-fsa/sherpa-onnx`, `v2.0.4`, Apache-2.0) and **`transcribe-rs`** (multi-engine Rust trait covering Whisper, Parakeet ONNX, Moonshine, and SenseVoice).
* **Hardware Cargo features:** Exposes `metal`, `cuda`, `vulkan`, `coreml`, and `openblas` feature gates wrapping `whisper.cpp` CMake flags.

---

## Core Concepts and Technical Mechanisms

* **Zero-Python local ASR (`whisper.cpp`):** Runs OpenAI Whisper encoder-decoder transformer weights inside C/C++ `ggml` quantized tensors (`q5_0`, `q8_0`, `f16`) on CPU, Apple Silicon Metal, Vulkan, or CUDA without PyTorch.
* **Safe Rust lifetime wrapper (`WhisperContext` / `WhisperState`):** Separates immutable loaded model weights (`WhisperContext`) from mutable per-stream decoding buffers (`WhisperState`) so concurrent audio streams avoid duplicating model weights in RAM.
* **Streaming VAD gating:** Pair with **Silero VAD** (`~2 MB` ONNX) before invoking Whisper decoding to skip silence and avoid hallucinated filler phrases on quiet audio.
* **Single-maintainer FFI coupling:** Wraps fast-moving `whisper.cpp` C headers via `bindgen` / `cmake`, leaving downstream apps exposed when upstream API signatures shift.

```mermaid
flowchart LR
    Mic["16 kHz Mono PCM Audio"] --> Vad["Silero VAD (Skip Silence)"]
    Vad --> Ctx["WhisperContext (ggml Weights)"]
    Ctx --> State["WhisperState (whisper.cpp FFI)"]
    State --> Text["Local Dictation Transcript (srx-voice)"]
```

---

## Empirical Metrics and Benchmarks

* **GitHub mirror state:** `941` stars (`tazz4843/whisper-rs`, **ARCHIVED** `2025-07-30`, `Unlicense`).
* **Speed vs. newer Parakeet/Zipformer:** Community 2026 benchmarks report quantized **Parakeet-TDT 0.6B** (`~600 MB` int8) matches or beats Whisper large-v3 WER on European languages at multiple-times faster `RTFx` throughput.
* **Sharbh latency:** Exact transcription RTF and VRAM/RSS inside `srx-voice` remain `Unmeasured` until Checkpoint `0C` benchmarks compare `whisper.cpp` vs. `sherpa-onnx` (`Parakeet`/`Moonshine`/`Zipformer`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Local native FFI library decoding audio buffers inside C/C++ `ggml` — keep inside an isolated lazy `srx-voice` worker process so any malformed media/tensor bug cannot crash `srxd`.
* **CVEs and advisories:** Track memory-safety bugs in bundled `whisper.cpp` / `ggml` C/C++ parsers (`non-Cargo` SBOM gate required). Archival of the GitHub mirror (`2025-07-30`) increases supply-chain staleness risk if pinned blindly.
* **Build toolchain pain point:** Requires C/C++ compiler, `cmake`, `bindgen`/`libclang`, and platform GPU SDKs (`CUDA`/`Vulkan`/`Metal`).
* **Whisper silence hallucination (pain point):** Running Whisper without VAD emits phantom phrases on silence or keyboard noise.

---

## Architectural Trade-offs and Limitations

* **Archived GitHub mirror:** Pinning `tazz4843/whisper-rs` risks missing `whisper.cpp` fixes and Rust/LLVM updates unless tracking the Codeberg fork or migrating to active crates.
* **C/C++ build weight:** Adds `cmake` + `bindgen` + `ggml` outside pure-Cargo `cargo-deny` inspection.
* **Non-streaming architecture:** Native 30-second windowing trails streaming `Zipformer` / `Parakeet` / `Moonshine` models for snappy partial transcripts.

---

## How Sharbh Surpasses or Uses This

### What Makes `whisper-rs` / `whisper.cpp` Effective Today

* Proved local quantized Whisper transcription runs fast on Apple Silicon Metal and CPUs with zero Python or cloud audio uploads.
* Clean `WhisperContext` vs. `WhisperState` separation avoids duplicating weights across concurrent streams.

### How Sharbh Outperforms or Uses It

* **Trait-abstracted `SttEngine` (`srx-voice`):** Keeps `whisper.cpp` strictly optional behind `SttEngine` (`ADR-0002`, `FF-028`) and prefers actively maintained **`sherpa-onnx` (`v2.0.4`)** + **`Parakeet-TDT 0.6B`** / **`Moonshine`** / **`transcribe-rs`** so GitHub archival of `tazz4843/whisper-rs` never blocks Sharbh builds.
* **Lazy worker isolation:** Runs speech inference out of process inside `srx-voice` (zero C++ `ggml` linked into `srxd`) behind `Silero VAD` gating. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Hard dependency on an archived single-maintainer GitHub FFI mirror.
* Linking `cmake`/`bindgen`/`ggml` directly into the core `<50 MB` `srxd` daemon.
* Sending raw developer dictation audio to third-party cloud APIs by default.

---

## Primary Sources

* [whisper-rs GitHub Mirror (ARCHIVED)](https://github.com/tazz4843/whisper-rs)
* [whisper.cpp GitHub Repository](https://github.com/ggml-org/whisper.cpp)
* [transcribe-rs Multi-Engine Crate](https://crates.io/crates/transcribe-rs)
* [sherpa-onnx GitHub Repository](https://github.com/k2-fsa/sherpa-onnx)

---

## Cross-References

* [sherpa-onnx Dossier](../sherpa-onnx/README.md)
* [Silero VAD Dossier](../silero-vad/README.md)
* [Parakeet TDT 0.6B ONNX Dossier](../parakeet-tdt-0-6b-onnx/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

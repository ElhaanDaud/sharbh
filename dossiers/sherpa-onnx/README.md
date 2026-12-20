# `sherpa-onnx` (`k2-fsa/sherpa-onnx`)

* **Category:** Section 13. Voice-First, Dictation & Audio Agent Interfaces
* **Source / Distribution:** [k2-fsa/sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx)
* **Access & License:** Open-source, **Apache-2.0** *(note: audit optional TTS G2P archives to keep GPL `espeak-ng` excluded)*
* **Language / Stack:** **C++** ONNX Runtime core + stable **C API** + official **Rust bindings** (`sherpa-rs` / `rust-api-examples`) across CPU, CoreML, CUDA, TensorRT, OpenVINO, and NNAPI
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k2-fsa/sherpa-onnx` | SPDX `Apache-2.0` | release `v2.0.4` | stars `16,727` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships offline/streaming STT, TTS, VAD, diarization, and keyword-spotting CLIs. |
| **TUI** | Library | Embeds inside voice-enabled CLI/TUI agents (`srx-voice`). |
| **Desktop GUI** | Library | Runs natively on macOS (CoreML), Linux (CPU/CUDA/OpenVINO), and Windows. |
| **IDE** | Library | Powers offline dictation and spoken response loops inside ADEs. |
| **Web** | Partial | Supports WASM compilation for browser offline speech demos. |
| **Mobile** | Full | First-class iOS and Android NNAPI/GPU/CPU prebuilt targets. |
| **Tablet** | Full | Shares mobile builds. |
| **TV** | Partial | Runs lightweight keyword spotting and voice command triggers on edge ARM boards. |

### Hidden Flags, Environment Variables, and Wrappers

* **Unified model zoo:** Single C/Rust API runs **Zipformer**, **Moonshine**, **SenseVoice**, **Paraformer**, **NeMo CTC**, **NVIDIA Parakeet-TDT**, **Whisper** (STT), **Kokoro**, **VITS**, **Matcha**, **Kitten** (TTS), and **Silero VAD**.
* **Hardware Execution Providers:** Selects CPU, CUDA, TensorRT, OpenVINO (Intel NPUs), Apple CoreML, or Android NNAPI via provider config strings.
* **Official Rust examples:** Maintained under `rust-api-examples/` inside the upstream repository alongside community `sherpa-rs` crates.

---

## Core Concepts and Technical Mechanisms

* **100% offline speech swiss-army knife:** Unifies STT/ASR, TTS, VAD, speaker diarization, punctuation, and keyword spotting atop one **ONNX Runtime** C API — eliminating separate Python servers for each voice stage.
* **True streaming + offline ASR:** Runs streaming **Zipformer** for instant partial hypotheses with negligible CPU load alongside offline **Parakeet-TDT 0.6B** / **Moonshine (int8)** / **SenseVoice** for high-accuracy final transcripts.
* **Integrated `Silero VAD` segmentation:** Chops continuous `16 kHz` mono PCM audio into speech segments before ASR decoding, dropping silence cleanly.
* **Neural TTS backends:** Executes **Kokoro-82M**, **Matcha**, and **VITS** locally with zero cloud synthesis APIs or billing.
* **Cross-platform embedded reach:** Compiles cleanly on Raspberry Pi 5, RK3588 NPUs, Intel NPUs, Apple Silicon, desktops, and phones.

```mermaid
flowchart LR
    Pcm["16 kHz PCM Audio"] --> Vad["Silero VAD Segmenter"]
    Vad --> Stt["STT (Parakeet-TDT / Zipformer / Moonshine)"]
    Stt --> Agent["srx-agent / Prompt Input"]
    Agent --> Tts["TTS (Kokoro / Matcha / VITS)"]
    Core["sherpa-onnx C API + ONNX Runtime (CoreML / CPU / CUDA)"] --- Stt
    Core --- Tts
```

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `16,727` GitHub stars (`k2-fsa/sherpa-onnx`, `v2.0.4`, pushed `2026-12-20`).
* **Footprint and TTFW:** Quantized `Moonshine` (`base-en-int8`) and `Zipformer` stream with fast Time-To-First-Word on standard x86/ARM CPUs and low RAM; exact `srx-voice` RTF and RSS benchmarks remain `Unmeasured` until Checkpoint `0C`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Native C++ ONNX Runtime decoding local audio streams and model archives — run strictly inside an isolated lazy `srx-voice` worker process so audio/ONNX faults cannot affect `srxd`.
* **CVEs and advisories:** No major critical NVD CVE entries disclosed directly for `k2-fsa/sherpa-onnx` as of `2026-12-20`. Monitor bundled **ONNX Runtime** advisories and verify downloaded model SHA-256 digests.
* **GPL `espeak-ng` hazard (pain point):** Some prebuilt TTS archives bundle statically linked `espeak-ng` (**GPL-3.0**) — Sharbh must strictly exclude `espeak-ng` archives to keep distribution `MIT`-clean.
* **Prebuilt archive size (pain point):** Full ONNX Runtime dynamic libs add tens of MB if bundled unconditionally; keep `srx-voice` optional/lazy.

---

## Architectural Trade-offs and Limitations

* **Non-Cargo C++/ONNX Runtime stack:** Sits outside `cargo-deny` inspection and requires non-Cargo SBOM verification.
* **Static `espeak-ng` licensing trap:** Default TTS bundles require careful license vetting to strip `GPL-3.0` phonemizers.
* **Model download UX:** Voice weights live outside the base binary and require verified digest fetching into local user cache.

---

## How Sharbh Surpasses or Uses This

### What Makes `sherpa-onnx` Effective Today

* One actively maintained `Apache-2.0` (`16.7k+` stars, `v2.0.4`) C/Rust runtime covering STT, TTS, VAD, diarization, and keyword spotting across desktop, mobile, and edge NPUs.
* Cleanly replaces archived `tazz4843/whisper-rs` with faster streaming `Zipformer`, `Moonshine`, and `Parakeet-TDT` models.

### How Sharbh Outperforms or Uses It

* **Primary `Foundation` voice backend (`srx-voice`):** Wraps `sherpa-onnx` inside a lazy, crash-isolated `srx-voice` worker (`ADR-0002`, `FF-028`) with explicit non-GPL phonemizer builds (zero `espeak-ng`), SHA-256 model digest checks, and `ResourceLeaseBroker` RAM/NPU limits. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling prebuilt TTS archives containing statically linked `GPL-3.0` `espeak-ng`.
* Loading ONNX Runtime into the core `<50 MB` `srxd` process at startup.
* Relying on cloud speech APIs for private voice dictation.

---

## Primary Sources

* [sherpa-onnx GitHub Repository](https://github.com/k2-fsa/sherpa-onnx)
* [sherpa-onnx Rust API Examples](https://github.com/k2-fsa/sherpa-onnx/tree/master/rust-api-examples)
* [sherpa-onnx Official Docs](https://k2-fsa.github.io/sherpa/onnx/)
* [sherpa-onnx Releases (`v2.0.4`)](https://github.com/k2-fsa/sherpa-onnx/releases)

---

## Cross-References

* [whisper-rs Dossier](../whisper-rs/README.md)
* [Silero VAD Dossier](../silero-vad/README.md)
* [Kokoro-82M TTS Dossier](../kokoro-82m-tts/README.md)
* [Parakeet TDT 0.6B ONNX Dossier](../parakeet-tdt-0-6b-onnx/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Silero VAD (`snakers4/silero-vad`)

* **Category:** Section 13. Voice-First, Dictation & Audio Agent Interfaces
* **Source / Distribution:** [snakers4/silero-vad](https://github.com/snakers4/silero-vad)
* **Access & License:** Open-source, **MIT** (code and `.onnx` model weights)
* **Language / Stack:** **ONNX** (`~2 MB` neural VAD model, `8 kHz` / `16 kHz` mono) + Rust `ort` / `silero-vad-rs` / `sherpa-onnx` integrations
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `snakers4/silero-vad` | SPDX `MIT` | release `v6.3` | stars `10,936` | pushed `2026-11-26` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Embedded as the speech-gating front stage inside voice CLIs and daemons. |
| **TUI** | Library | Gates push-to-talk and hands-free microphone input inside `srx-voice`. |
| **Desktop GUI** | Library | Single-CPU-thread ONNX execution runs across macOS, Linux, and Windows. |
| **IDE** | Library | Trims silence before local STT dictation into editor/chat prompts. |
| **Web** | Partial | Runs inside browser WASM/ONNX Runtime Web pipelines. |
| **Mobile** | Full | `~2 MB` footprint runs comfortably on iOS and Android CPUs. |
| **Tablet** | Full | Shares mobile path. |
| **TV** | Partial | Suitable for low-power always-listening wake/speech gating. |

### Hidden Flags, Environment Variables, and Wrappers

* **Simplified `v6.3` ONNX graph:** Stripped complex control-flow `If` nodes in `v6.3`, improving compatibility across ONNX Runtime, OpenVINO, and lightweight runtimes.
* **Window sizing:** Standard `16 kHz` frame size is **`512` samples (`32 ms`)** (or `256` samples at `8 kHz`).
* **State iterator:** `VADIterator` keeps hidden LSTM recurrent state across consecutive frames with minimal allocation overhead.

---

## Core Concepts and Technical Mechanisms

* **Compact enterprise-grade neural VAD:** Trained on large multilingual noise/speech corpora into a **`~2 MB`** `.onnx` model requiring zero GPU acceleration.
* **Single-thread synchronous design:** Runs each `32 ms` audio chunk on a single CPU thread, avoiding thread-pool contention inside real-time audio callback paths.
* **Noise robustness (`v5` -> `v6.3`):** `v5` cut execution time `~10%`; `v6` / `v6.3` substantially reduced false triggers on non-stationary background noise (keyboards, fans, traffic) and simplified ONNX graph operators.
* **Speech-probability hysteresis:** Uses separate start (`threshold`) and end (`min_silence_duration_ms`) thresholds plus padding (`speech_pad_ms`) to prevent clipped word starts/ends.
* **Zero cloud telemetry:** Runs 100% locally on PCM frames before STT transcription.

```mermaid
flowchart LR
    Mic["16 kHz PCM (512 samples / 32 ms)"] --> Ort["Silero VAD v6.3 ONNX (~2 MB, 1 CPU thread)"]
    Ort --> Hyst["Hysteresis Gate (start / end / pad)"]
    Hyst -->|"Speech Chunk"| Stt["srx-voice STT (sherpa-onnx / Parakeet)"]
    Hyst -->|"Silence"| Drop["Drop Frame (Zero STT Cost)"]
```

---

## Release Notes and Feature Evolution

* **`v6.3` (verified `2026-11-26`, `10,936` stars):** Simplifies the ONNX graph by stripping complex control-flow `If` nodes for broader runtime compatibility.
* **`v5` to `v6.3` accuracy gains:** Reduces inference time by `~10%` in `v5` and cuts false triggers from keyboards, fans, and traffic in `v6.x`.
* **Fixed window framing:** Standardizes `16 kHz` frames at `512` samples (`32 ms`) and `8 kHz` frames at `256` samples for deterministic streaming.
* **Lightweight LSTM state:** `VADIterator` preserves recurrent hidden state across consecutive frames with minimal heap allocation.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Model artifact (`~2 MB` `.onnx`) | Cache | `MIT`-licensed neural VAD graph for `8`/`16 kHz` mono PCM | SHA-256 pinned inside `srx-voice` model cache |
| Window size (`512` / `256` samples) | Audio frame | `32 ms` chunks at `16 kHz` or `8 kHz` sample rate | Fixed resampler output inside `srx-voice` |
| `threshold` | `VADIterator` | Probability cutoff that marks speech start | `.srx/voice.yaml` `vad_start_threshold` |
| `min_silence_duration_ms` | `VADIterator` | Trailing silence duration before speech end fires | `.srx/voice.yaml` `vad_end_silence_ms` |
| `speech_pad_ms` | `VADIterator` | Audio margin kept around speech boundaries | Prevents clipped first and last syllables |
| Single CPU thread | Execution | Runs synchronously without thread-pool contention | Dedicated audio gate inside lazy `srx-voice` |

---

## Developer Workflow Analysis

1. **Microphone framing:** `srx-voice` resamples live `44.1`/`48 kHz` mic input to `16 kHz` mono PCM in `32 ms` (`512`-sample) chunks.
2. **Local silence drop:** Silero VAD scores each chunk in `~180–240 µs` (`150x–165x` real time) and drops silence before STT runs.
3. **Barge-in interruption:** When a user speaks during TTS playback, hysteresis triggers cancel active speech synthesis immediately.
4. **Shared runtime reuse:** Silero shares the single `sherpa-onnx` / `ort` runtime inside `srx-voice` to avoid duplicate ONNX binaries.

---

## Empirical Metrics and Benchmarks

* **Model size:** **`~2 MB`** `.onnx` artifact covering `8 kHz` and `16 kHz`.
* **Chunk latency:** **`~180–240 µs` (`0.18–0.24 ms`)** per `32 ms` audio chunk on a single CPU thread (`150x–165x` faster than real time).
* **Adoption:** `10,936` GitHub stars (`snakers4/silero-vad`, `v6.3`, pushed `2026-11-26`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure in-memory mathematical inference on `f32` PCM arrays; zero network, shell, or filesystem side effects during inference. Pin `.onnx` model SHA-256 digests at download time.
* **CVEs and advisories:** No major NVD CVE entries disclosed for `snakers4/silero-vad` as of `2026-12-20`.
* **ONNX Runtime dependency weight (pain point):** Linking `ort` purely for a `2 MB` VAD model pulls heavyweight ONNX Runtime binaries unless shared with `sherpa-onnx` or `fastembed-rs`.
* **Hyperparameter tuning (pain point):** Default silence thresholds can chop soft trailing syllables or trigger on loud mechanical switches without per-mic calibration.

---

## Architectural Trade-offs and Limitations

* **Speech detection only (no speaker ID / wake word):** Needs downstream `sherpa-onnx` diarization or keyword spotting if multi-speaker tracking is needed.
* **Requires ONNX Runtime (`ort` / `sherpa-onnx`):** Pure-Rust dependency-free alternatives exist experimentally, though Silero `.onnx` remains the reliability standard.
* **Fixed `8`/`16 kHz` rates:** Host audio pipeline must resample `44.1`/`48 kHz` microphone streams cleanly.

---

## How Sharbh Surpasses or Uses This

### What Makes Silero VAD Effective Today

* `MIT`-licensed `~2 MB` model running `150x–165x` faster than real time (`~0.2 ms` per `32 ms` chunk) on a single CPU thread.
* Eliminates wasted STT compute and prevents Whisper silence hallucinations automatically.

### How Sharbh Outperforms or Uses It

* **`Foundation` VAD gate (`srx-voice`):** Shares the single `sherpa-onnx` / `ort` runtime inside the lazy `srx-voice` worker (`ADR-0002`, `FF-028`) with pinned `v6.3` `.onnx` SHA-256 verification and configurable push-to-talk / barge-in hysteresis. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Spawning a duplicate ONNX Runtime just for VAD instead of sharing `srx-voice`'s runtime.
* Streaming raw microphone audio continuously to cloud STT APIs without local silence gating.

---

## Primary Sources

* [Silero VAD GitHub Repository](https://github.com/snakers4/silero-vad)
* [Silero VAD Releases (`v6.3`)](https://github.com/snakers4/silero-vad/releases)
* [silero-vad-rs Crate Docs](https://docs.rs/silero-vad-rs)
* [Cekura — Silero VAD Latency & v5/v6 Comparison](https://www.cekura.ai)

---

## Cross-References

* [sherpa-onnx Dossier](../sherpa-onnx/README.md)
* [whisper-rs Dossier](../whisper-rs/README.md)
* [Kokoro-82M TTS Dossier](../kokoro-82m-tts/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

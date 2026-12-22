# Silero VAD (`snakers4/silero-vad`)

* **Category:** Section 13. Voice-First, Dictation & Audio Agent Interfaces
* **Source / Distribution:** [snakers4/silero-vad](https://github.com/snakers4/silero-vad)
* **Access & License:** Open-source, **MIT** (code and `.onnx` model weights)
* **Language / Stack:** **ONNX** (`~2 MB` neural VAD model, `8 kHz` / `16 kHz` mono) + Rust `ort` / `silero-vad-rs` / `sherpa-onnx` integrations
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `snakers4/silero-vad` | SPDX `MIT` | release `v6.3` | stars `10,944` | pushed `2026-11-26` | verified `2026-12-21` (`github-api`)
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
* **Simplified `v6.3` ONNX graph:** Stripped complex control-flow `If` nodes to widen compatibility across ONNX Runtime, OpenVINO, and lightweight runtimes.
* **Deterministic frame windows:** Processes fixed `512`-sample (`32 ms`) chunks at `16 kHz` or `256`-sample chunks at `8 kHz` for consistent streaming behavior.
* **Stateful `VADIterator` loop:** Carries hidden LSTM recurrent state across consecutive frames with minimal heap allocation overhead.
* **Barge-in interruption trigger:** Fires speech-start hysteresis immediately when a user speaks during TTS playback to cancel active synthesis cleanly.
* **Shared runtime discipline:** Reuses `sherpa-onnx`'s single ONNX Runtime instance inside `srx-voice` instead of bundling duplicate native runtimes.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `MIT` code and `.onnx` weights (`10,936` stars, `v6.3`) at only `~2 MB` disk footprint. | Speech detection only — omits speaker diarization, wake words, and keyword spotting. |
| `~180–240 µs` (`150x–165x` real time) per `32 ms` chunk on one CPU thread with zero GPU needed. | Pulling `ort` solely for a `2 MB` model adds heavy ONNX Runtime binaries unless shared. |
| Simplified `v6.3` graph (no `If` nodes) cuts false triggers on keyboards, fans, and traffic. | Default silence thresholds clip soft trailing syllables or trigger on loud switches until tuned. |
| Start/end hysteresis plus `speech_pad_ms` prevents clipped syllables and stops silence hallucinations. | Fixed `8`/`16 kHz` mono inputs require clean resampling from `44.1`/`48 kHz` microphones. |

| Opportunities | Threats |
| :--- | :--- |
| Share `sherpa-onnx`'s single ONNX Runtime inside lazy `srx-voice` for zero extra runtime bloat. | Duplicate ONNX Runtime bundling inflates installer size needlessly across crates. |
| Gate continuous mic streams locally before ASR to save CPU and enable instant TTS barge-in. | Untuned default mic thresholds frustrate users on mechanical keyboards or noisy rooms. |
| Pin `v6.3` `.onnx` SHA-256 digests in user cache for reproducible offline deployments. | Experimental pure-Rust VADs may reduce ONNX deps long-term if noise robustness matches. |
| Reuse the same `~2 MB` model cleanly across Desktop, Mobile, Tablet, and low-power TV targets. | Streaming raw mic audio straight to cloud STT skips local privacy and cost savings. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Deploy `Silero VAD v6.3` (`MIT`) inside `srx-voice` sharing `sherpa-onnx`'s single ONNX Runtime (`ADR-0002`, `FF-028`).
* **WO (Weaknesses + Opportunities):** Expose simple `.srx/voice.yaml` hysteresis presets and reuse `sherpa-onnx` for diarization or keyword spotting when needed.
* **ST (Strengths + Threats):** Keep 100% local silence gating ahead of ASR so raw silence and background noise never trigger cloud or CPU transcription.
* **WT (Weaknesses + Threats):** Never link a second standalone ONNX Runtime just for VAD or ship unpinned `.onnx` weights without SHA-256 verification.

## Competitive Positioning and TCO

| Dimension | Silero VAD (`v6.3`) | Direct Rivals (energy RMS / cloud VAD) | Sharbh (`srx-voice` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` code and `.onnx` weights; \$0 license, tiny `~2 MB` model. | Energy RMS: high false triggers. Cloud: egress/API cost. | `MIT` core running `Silero v6.3` inside shared `srx-voice`. |
| **Idle Footprint** | `~180–240 µs` per `32 ms` chunk (`150x–165x` RT) on 1 CPU thread. | Energy RMS: negligible, poor noise rejection. | Zero idle bytes when `srx-voice` is stopped; shared runtime. |
| **Offline / Air-Gap** | 100% offline local PCM scoring (zero network calls). | Cloud VAD requires continuous mic upload. | 100% air-gapped local gating ahead of STT. |
| **Extensibility** | `threshold`, `min_silence_duration_ms`, `speech_pad_ms`, `VADIterator`. | Cloud APIs add vendor lock-in. | Configurable `.srx/voice.yaml` presets + barge-in cancel. |
| **Governance / License** | `MIT` (`snakers4/silero-vad`, `10,936` stars). | Mixed/proprietary alternatives. | `MIT` core repository with pinned SHA-256 model digest. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Voice Pipeline Builder** | Drop silence and prevent Whisper hallucinations with minimal CPU load. | Linking `ort` solely for VAD bloats installers unnecessarily. | Low: standard `.onnx` graph runs in `sherpa-onnx` or `ort`. | Pre-integrated inside `srx-voice` sharing `sherpa-onnx`'s runtime. |
| **Noisy-Office Developer** | Dictate prompts near mechanical keyboards and fans without false triggers. | Default thresholds need calibration per microphone environment. | Low: plain YAML threshold values adjust cleanly anytime. | Calibrated `.srx/voice.yaml` presets + push-to-talk default. |
| **Mobile / Edge Engineer** | Gate speech continuously on battery-constrained iOS, Android, or TV hardware. | Must resample `44.1`/`48 kHz` mics cleanly to `16 kHz` mono. | Low: `~2 MB` `MIT` model fits every mobile/edge target. | Unified `srx-voice` resampler + `v6.3` graph across surfaces. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Silero VAD | Current Mitigation (`v6.3`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Substituted `.onnx` file manipulates speech detection or crashes worker. | Open `MIT` release artifacts on GitHub. | Verify pinned SHA-256 digest before loading model into runtime. |
| **Tampering** | Crafted PCM input or `NaN` floats perturb LSTM hidden state. | Bounded synchronous `f32` inference on fixed `512`-sample frames. | Clamp/sanitize resampled PCM frames and reset `VADIterator` on error. |
| **Repudiation** | Silent clipping drops words from dictated command without notice. | Configurable `speech_pad_ms` boundary margin. | Show live waveform/transcript preview before submitting prompt. |
| **Information Disclosure** | Background mic audio streams continuously off-device during silence. | 100% local offline scoring; zero network I/O. | Push-to-talk default, local-only silence drop, zero egress in `srx-voice`. |
| **Denial of Service** | Loud fan/keyboard loops keep downstream STT firing continuously. | `v6.3` cuts non-stationary noise false triggers sharply. | Hysteresis + max utterance cap + `ResourceLeaseBroker` CPU limit. |
| **Elevation of Privilege** | Malformed `.onnx` graph exploits ONNX Runtime C++ parser bug. | Pure math graph; `v6.3` removed complex `If` nodes. | Execute inside sandboxed out-of-process `srx-voice` worker only. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Duplicate ONNX Runtime bloats package size** | Low | Medium | Tens of MB wasted on duplicate native libraries. | CI binary/installer artifact size check. | Share `sherpa-onnx`'s single runtime instance inside `srx-voice`. |
| **Mechanical keyboard triggers false speech** | Low | High | Wasted STT decode cycles and stray partial words. | High false-start rate during quiet typing. | Raise `vad_start_threshold` or use push-to-talk preset. |
| **Soft trailing syllable clipped too early** | Low | Medium | Truncated final word in dictated prompts. | Missing word endings in final transcript. | Increase `min_silence_duration_ms` and `speech_pad_ms` in YAML. |
| **Wrong mic sample rate garbles VAD scores** | Medium | Medium | Missed speech detection on `44.1`/`48 kHz` mics. | Audio stream metadata mismatch check. | Resample strictly to `16 kHz` mono `512`-sample chunks first. |
| **Corrupted `.onnx` file breaks worker boot** | Medium | Low | Dictation unavailable until cache refreshes. | SHA-256 checksum failure on worker start. | Quarantine bad file and re-fetch verified `v6.3` artifact. |
| **Speech overlaps TTS playback causing echo** | Low | Medium | Agent transcribes its own spoken summary aloud. | Barge-in echo loop detection. | Apply echo suppression or mute VAD during non-barge-in TTS. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Voice-pipeline builders, mobile/edge engineers, and local dictation developers preventing silence hallucinations ahead of STT models (`10,944` stars). |
| **Positioning & Messaging** | Compact `~2 MB` `MIT` neural speech-gating model (`v6.3`) processing `32 ms` chunks in `~180–240 µs` on one CPU thread. |
| **Distribution & Acquisition Channels** | GitHub releases (`snakers4/silero-vad`), PyPI/TorchHub weights, `silero-vad-rs` crate, and native integration inside `sherpa-onnx` and `ort`. |
| **Pricing, Packaging & Monetization** | Permissive `MIT` license covering both code and `.onnx` model weights (`$0` royalty-free); commercial enterprise support metrics are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-friction library embedding drops the `~2 MB` `.onnx` file into `8`/`16 kHz` audio pipelines to cut downstream ASR compute immediately. |
| **Ecosystem, Partnerships & Moats** | Simplified `v6.3` graph (free of complex `If` nodes) and strong keyboard/fan noise rejection make Silero the default local VAD across runtimes. |
| **Retention, Expansion & Risks** | Linking `ort` solely for VAD bloats binaries, loud mechanical switches need threshold tuning, and Silero omits diarization or wake-word spotting. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution story:** Embed `snakers4/silero-vad` (`MIT`, `v6.3`) inside lazy `srx-voice` (`ADR-0002`, `FF-028`), sharing `sherpa-onnx`'s single `ONNX Runtime` instance for zero duplicate runtime bloat.
* **Permissive fallback and supply-chain governance:** Verify pinned `.onnx` SHA-256 checksums on worker boot, ship calibrated `.srx/voice.yaml` hysteresis presets with push-to-talk defaults, and bound CPU via `ResourceLeaseBroker`.
* **Boundary messaging:** Reuse the proven `~2 MB` `MIT` `v6.3` model behind `VoiceEngine` instead of building a premature custom Rust VAD, keeping mic gating 100% local.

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

# `sherpa-onnx` (`k2-fsa/sherpa-onnx`)

* **Category:** Section 13. Voice-First, Dictation & Audio Agent Interfaces
* **Source / Distribution:** [k2-fsa/sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx)
* **Access & License:** Open-source, **Apache-2.0** *(note: audit optional TTS G2P archives to keep GPL `espeak-ng` excluded)*
* **Language / Stack:** **C++** ONNX Runtime core + stable **C API** + official **Rust bindings** (`sherpa-rs` / `rust-api-examples`) across CPU, CoreML, CUDA, TensorRT, OpenVINO, and NNAPI
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k2-fsa/sherpa-onnx` | SPDX `Apache-2.0` | release `v2.0.4` | stars `16,752` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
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
* **Hardware execution providers:** Routes inference graphs across `cpu`, `coreml`, `cuda`, `tensorrt`, `openvino`, and `nnapi` via runtime config strings.
* **Official Rust API wrappers:** Exposes stable C ABI consumed by `rust-api-examples/` and `sherpa-rs` behind Sharbh's `VoiceEngine` trait.
* **Lazy worker isolation:** Runs strictly inside on-demand `srx-voice` workers so core `srxd` stays under `50 MB` idle RSS when voice sits unused.
* **Non-GPL packaging boundary:** Strips prebuilt TTS archives bundling statically linked `GPL-3.0` `espeak-ng` so Sharbh distributions remain `MIT`-clean.
* **Digest-pinned weight cache:** Stores external STT/TTS/VAD models outside base binaries with mandatory SHA-256 verification before ONNX load.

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

## Release Notes and Feature Evolution

* **`v2.0.4` (verified `2026-12-20`, `16,727` stars):** Consolidates offline/streaming STT, TTS, VAD, diarization, and keyword spotting under one `Apache-2.0` C/Rust API.
* **Unified model zoo:** Adds broad support for `Zipformer`, `Moonshine`, `Parakeet-TDT`, `SenseVoice`, `Whisper`, `Kokoro`, `Matcha`, `VITS`, and `Silero VAD`.
* **Execution-provider expansion:** Routes graphs across `cpu`, `coreml`, `cuda`, `tensorrt`, `openvino`, and `nnapi` via runtime config strings.
* **Rust binding coverage:** Maintains official `rust-api-examples/` alongside community `sherpa-rs` crates for Python-free voice workers.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Provider (`cpu`/`coreml`/`cuda`/`tensorrt`/`openvino`/`nnapi`) | Runtime config | Selects hardware execution provider per session | Auto-selected by `ResourceLeaseBroker` |
| STT engine (`Zipformer`/`Moonshine`/`Parakeet-TDT`/`SenseVoice`/`Whisper`) | Pipeline | Picks streaming partial or high-accuracy offline ASR | `.srx/voice.yaml` `stt_model` selector |
| TTS engine (`Kokoro`/`Matcha`/`VITS`/`Kitten`) | Pipeline | Picks local neural speech synthesis model | `.srx/voice.yaml` `tts_model` (no `espeak-ng`) |
| `Silero VAD` segmenter | Front stage | Cuts continuous audio into speech segments | Shares the same ONNX Runtime instance |
| `rust-api-examples` / `sherpa-rs` | Rust API | Wraps stable C API for safe worker embedding | Confined behind `VoiceEngine` trait in `srx-voice` |
| Non-GPL build filter | Packaging | Excludes statically linked `GPL-3.0` `espeak-ng` archives | Enforced by non-Cargo SBOM gate in CI |

---

## Developer Workflow Analysis

1. **Lazy voice worker boot:** `srx-voice` starts only when push-to-talk or dictation begins, keeping core `srxd` under `50 MB` idle RSS.
2. **Low-latency partial dictation:** Streaming `Zipformer` emits live draft text while `Silero VAD` trims silence frames locally.
3. **High-accuracy final pass:** Offline `Parakeet-TDT` or `Moonshine` (`int8`) finalizes transcripts before prompt insertion into editor or agent panes.
4. **Local spoken readout:** Optional `Kokoro` or `Matcha` synthesis reads concise agent summaries back with zero cloud billing.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Unified `Apache-2.0` C/Rust voice runtime (`16,727` stars, `v2.0.4`) covering STT, TTS, VAD, diarization, and KWS. | Non-Cargo C++/ONNX Runtime stack sits outside `cargo-deny` and needs non-Cargo SBOM verification. |
| Supports streaming `Zipformer`, offline `Parakeet-TDT`/`Moonshine`/`SenseVoice`, `Kokoro`, `Matcha`, `VITS`, and `Silero VAD`. | Prebuilt TTS archives sometimes bundle statically linked `GPL-3.0` `espeak-ng`, risking license contamination. |
| Hardware providers span `cpu`, `coreml`, `cuda`, `tensorrt`, `openvino`, and `nnapi` across desktop, mobile, and NPUs. | Full ONNX Runtime dynamic libs add tens of MB if bundled unconditionally inside core installers. |
| Cleanly replaces archived `whisper-rs` with Python-free streaming ASR and local speech synthesis. | External model weights live outside base binaries and require verified SHA-256 cache downloads. |

| Opportunities | Threats |
| :--- | :--- |
| Deploy `sherpa-onnx` as Sharbh's primary `Foundation` voice backend inside lazy, crash-isolated `srx-voice`. | Accidentally bundling `GPL-3.0` `espeak-ng` phonemizers violates Sharbh's permissive `MIT` distribution. |
| Share one ONNX Runtime instance across `Zipformer`, `Parakeet-TDT`, `Silero VAD`, and `Kokoro-82M` TTS. | Bundled ONNX Runtime CVEs require tracking separate C++ advisories outside `Cargo.lock`. |
| Schedule voice RAM/NPU budgets cleanly under `ResourceLeaseBroker` and exit cleanly when idle. | Loading ONNX Runtime into `<50 MB` `srxd` startup breaks idle RSS and cold-start targets. |
| Serve private voice dictation and spoken summaries offline across Desktop, Mobile, Tablet, and TV. | Cloud speech APIs compete on zero-install UX despite latency, cost, and privacy downsides. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Wrap `sherpa-onnx` (`v2.0.4`) behind `VoiceEngine` inside lazy `srx-voice` (`ADR-0002`, `FF-028`) sharing one ONNX Runtime across STT/VAD/TTS.
* **WO (Weaknesses + Opportunities):** Enforce non-GPL builds (zero `espeak-ng`), non-Cargo SBOM checks, and digest-pinned user-cache weight downloads.
* **ST (Strengths + Threats):** Keep all voice decoding 100% offline locally so private microphone audio and summaries never touch cloud SaaS APIs.
* **WT (Weaknesses + Threats):** Never link ONNX Runtime into core `srxd` or distribute unvetted prebuilt TTS archives without license scanning.

## Competitive Positioning and TCO

| Dimension | `sherpa-onnx` (`v2.0.4`) | Direct Rivals (`whisper-rs` / cloud STT APIs) | Sharbh (`srx-voice` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` C/Rust runtime; \$0 license with zero per-minute audio billing. | Cloud STT/TTS: recurring per-minute fees. `whisper-rs`: archived/narrower. | `MIT` core spawning lazy `srx-voice` (`sherpa-onnx`, zero `espeak-ng`). |
| **Idle Footprint** | `srx-voice` RTF and RSS remain `Unmeasured` until Checkpoint `0C`. | Cloud: zero local RAM, network RTT. | Zero bytes in `<50 MB` `srxd`; lazy worker exits when idle. |
| **Offline / Air-Gap** | 100% offline streaming/offline ASR, VAD, TTS, diarization, and KWS. | Cloud APIs require internet and upload audio. | 100% air-gapped dictation and spoken summaries locally. |
| **Extensibility** | `Zipformer`, `Moonshine`, `Parakeet-TDT`, `Kokoro`, `Silero`, 6 EPs. | Narrower single-model libraries. | Unified `VoiceEngine` trait + `.srx/voice.yaml` selectors. |
| **Governance / License** | `Apache-2.0` (`k2-fsa/sherpa-onnx`, `16,727` stars; strip `espeak-ng`). | Mixed archived/proprietary licenses. | `MIT` core repo with non-Cargo SBOM check excluding GPL. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Privacy-First Developer** | Dictate prompts and hear concise agent readouts with zero audio leaving laptop. | Managing model downloads, SHA-256 checks, and large ONNX libs manually. | Low: open ONNX models and `.srx/voice.yaml` stay portable. | One-toggle lazy `srx-voice` running `Zipformer` + `Parakeet-TDT` + `Kokoro`. |
| **Mobile / Edge Builder** | Run fast streaming voice triggers across iOS, Android, and ARM NPU boards. | Separate Python voice stacks fail mobile and edge memory targets. | Low: stable C ABI / `sherpa-rs` compiles across 6 execution providers. | Shared `srx-voice` backend across Desktop, Mobile, Tablet, and TV. |
| **License Compliance Lead** | Ship local TTS/STT cleanly under `MIT` without hidden `GPL-3.0` linkage. | Prebuilt TTS bundles occasionally link `espeak-ng` statically. | Low: explicit non-GPL phonemizer filter strips `espeak-ng`. | CI non-Cargo SBOM gate blocking `GPL-3.0` `espeak-ng` archives. |

## STRIDE Threat Model

| Threat Category | Attack Vector in `sherpa-onnx` | Current Mitigation (`v2.0.4`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Tampered ONNX model archive substitutes malicious graph weights. | Official release archives and model cards. | Mandatory SHA-256 digest pinning before loading any cached model. |
| **Tampering** | Crafted audio frame or malformed model triggers C++/ONNX bug. | Active upstream maintenance (`v2.0.4`) and bounds checks. | Run inside disposable `Tier2OsSandbox` `srx-voice` worker — never `srxd`. |
| **Repudiation** | Dictated prompt triggers unintended agent command without review trail. | Live transcript output before downstream execution. | Confirm dictated text in editor/prompt; log executed tool spans in `srx-audit`. |
| **Information Disclosure** | Continuous mic capture or accidental cloud fallback leaks sensitive speech. | 100% local offline inference; zero cloud API calls. | Push-to-talk default, `Silero VAD` gating, and zero egress inside `srx-voice`. |
| **Denial of Service** | Unbounded ASR decoding or large TTS buffer exhausts RAM/NPU. | Streaming `Zipformer` and `Silero VAD` silence trimming. | `ResourceLeaseBroker` caps RAM/NPU, sets timeouts, and unloads idle worker. |
| **Elevation of Privilege** | C++ ONNX Runtime memory flaw runs inside privileged main daemon. | Separate library API with zero shell execution. | Out-of-process `srx-voice` sandboxed with zero secrets or `srxd` sockets. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prebuilt TTS archive bundles `GPL-3.0` `espeak-ng`** | Critical | Medium | Violates `MIT` redistribution compliance across releases. | CI non-Cargo SBOM license check failure. | Strip `espeak-ng` archive immediately; use permissive G2P or user-supplied path. |
| **ONNX Runtime crash faults voice worker** | Medium | Low | Active dictation stops; core IDE/daemon keeps running. | Non-zero exit code from `srx-voice` worker. | Restart lazy worker cleanly and fall back to keyboard input directly. |
| **Base installer bloats from bundled ONNX libs** | Low | High | Larger downloads for users who never use voice. | CI installer artifact size budget check. | Ship `srx-voice` and model weights as optional lazy downloads. |
| **Tampered model file fails load or alters text** | High | Low | Corrupted transcripts or worker crash on startup. | SHA-256 checksum mismatch before `ort` load. | Quarantine bad cache entry and re-fetch verified digest explicitly. |
| **Wrong execution provider stalls on laptop** | Low | Medium | High latency or failed NPU init on unsupported GPU. | Provider initialization error in worker logs. | Fall back cleanly from `coreml`/`cuda`/`openvino` to CPU provider. |
| **Noisy mic triggers continuous ASR decoding** | Low | Medium | Wasted CPU and garbage partial transcripts. | High false-positive VAD rate warning. | Tune `Silero VAD` hysteresis thresholds in `.srx/voice.yaml`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Embedded, mobile, desktop, and ADE builders needing 100% offline streaming STT, TTS, VAD, diarization, and keyword spotting (`16,752` stars). |
| **Positioning & Messaging** | Next-gen Kaldi (`k2-fsa`) unified `ONNX Runtime` speech toolkit (`v2.0.4`) eliminating Python server dependencies across desktop, phone, and NPU targets. |
| **Distribution & Acquisition Channels** | GitHub releases (`k2-fsa/sherpa-onnx`), official docs (`k2-fsa.github.io/sherpa/onnx/`), `rust-api-examples/`, `sherpa-rs`, and prebuilt model zoos. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` C/C++ core and Rust wrappers (`$0` runtime cost; exclude `GPL-3.0` `espeak-ng` TTS bundles); commercial revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer-led adoption swaps fragmented `whisper-rs` or cloud speech SDKs for one C ABI supporting `Zipformer`, `Moonshine`, `Parakeet-TDT`, and `Kokoro`. |
| **Ecosystem, Partnerships & Moats** | Six hardware execution providers (`cpu`, `coreml`, `cuda`, `tensorrt`, `openvino`, `nnapi`) plus integrated `Silero VAD` build a broad hardware moat. |
| **Retention, Expansion & Risks** | Non-Cargo C++ ONNX Runtime requires separate SBOM tracking, prebuilt TTS `espeak-ng` risks `GPL-3.0` taint, and external weights need SHA-256 checks. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution story:** Standardize on `k2-fsa/sherpa-onnx` (`Apache-2.0`, `v2.0.4`) as Sharbh's primary offline `Foundation` voice backend behind `VoiceEngine` inside lazy `srx-voice` (`ADR-0002`, `FF-028`).
* **Permissive fallback and supply-chain governance:** Strip `GPL-3.0` `espeak-ng` phonemizer archives via CI non-Cargo SBOM checks, pin model SHA-256 digests, and isolate ONNX Runtime inside `Tier2OsSandbox` under `ResourceLeaseBroker`.
* **Boundary messaging:** Wrap `sherpa-onnx` out-of-process rather than forking or linking C++ libs into `MIT` `srxd` (`<50 MB`), preserving zero idle RSS and air-gapped audio privacy.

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

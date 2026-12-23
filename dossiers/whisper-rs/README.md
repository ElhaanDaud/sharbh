# `whisper-rs` and `whisper.cpp` (`tazz4843/whisper-rs`, Archived on GitHub)

* **Category:** Section 13. Voice-First, Dictation & Audio Agent Interfaces
* **Source / Distribution:** [tazz4843/whisper-rs](https://github.com/tazz4843/whisper-rs) *(ARCHIVED on GitHub `2025-07-30`; migrated to Codeberg)* | [ggml-org/whisper.cpp](https://github.com/ggml-org/whisper.cpp)
* **Access & License:** Open-source, **Unlicense** (`whisper-rs`) / **MIT** (`whisper.cpp`)
* **Language / Stack:** **Rust** FFI wrapper over C/C++ **`whisper.cpp` (`ggml`)** with Metal, CUDA, Vulkan, and CoreML backends
* **Sharbh Verdict:** **Foundation** *(archived GitHub mirror — evaluate `sherpa-onnx` and `transcribe-rs` as primary active STT paths)*
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tazz4843/whisper-rs` | SPDX `Unlicense` | stars `941` | pushed `2025-07-30` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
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

* **Zero-Python `whisper.cpp` runtime:** Executes OpenAI Whisper encoder-decoder weights inside C/C++ `ggml` tensors with no Python or PyTorch runtime dependency.
* **Quantized `ggml` weight formats:** Supports `q5_0`, `q8_0`, and `f16` model files to trade memory footprint against transcription accuracy.
* **Shared `WhisperContext` weights:** Loads immutable transformer parameters once in `WhisperContext` so concurrent audio streams avoid duplicate RAM allocations.
* **Isolated `WhisperState` buffers:** Allocates mutable per-stream decoder state inside `WhisperState` across parallel local dictation sessions.
* **Hardware Cargo feature gates:** Exposes `metal`, `cuda`, `vulkan`, `coreml`, and `openblas` features mapped directly onto `whisper.cpp` `cmake` flags.
* **Native `bindgen` FFI toolchain:** Generates Rust bindings from `whisper.cpp` headers through `cmake`, `bindgen`, and `libclang` during local builds.
* **30-second window constraint:** Processes `16 kHz` mono `PCM` chunks in fixed 30-second windows and lags behind native stream models on partial latency.
* **Pre-decode `Silero VAD` gate:** Filters quiet segments via a compact `ONNX` voice detector to prevent phantom silence phrases.
* **Cache `SHA-256` verification:** Validates downloaded model weights by `SHA-256` digest in external user caches for `AirgapLocal` safety.
* **Out-of-process `srx-voice` worker:** Runs C/C++ `ggml` inference inside a lazy `srx-voice` process so parser bugs cannot crash `srxd`.
* **Unified `SttEngine` trait:** Decouples `srx-voice` from the archived `tazz4843/whisper-rs` GitHub mirror and logs active engines in `srx-audit.db`.
* **Active 2026 Rust successors:** Routes default dictation to `sherpa-onnx` (`v2.0.4`) or `transcribe-rs` for `Parakeet-TDT 0.6B`, `Moonshine`, `Zipformer`, and `SenseVoice`.

```mermaid
flowchart LR
    Mic["16 kHz Mono PCM Audio"] --> Vad["Silero VAD (Skip Silence)"]
    Vad --> Ctx["WhisperContext (ggml Weights)"]
    Ctx --> State["WhisperState (whisper.cpp FFI)"]
    State --> Text["Local Dictation Transcript (srx-voice)"]
```

---

## Release Notes and Feature Evolution

* **GitHub archival (`2025-07-30`, `941` stars, `Unlicense`):** `tazz4843/whisper-rs` archived its GitHub mirror and migrated upstream maintenance to Codeberg.
* **Active 2026 Rust successors:** `sherpa-onnx` (`v2.0.4`, `Apache-2.0`) and `transcribe-rs` replace archived single-maintainer Whisper FFI paths.
* **Hardware backend gates:** Exposes `metal`, `cuda`, `vulkan`, `coreml`, and `openblas` Cargo features wrapping `whisper.cpp` CMake flags.
* **Context/State split:** Separates read-only `WhisperContext` weights from mutable `WhisperState` buffers to avoid duplicating RAM across streams.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Cargo features `metal\|cuda\|vulkan\|coreml\|openblas` | Build config | Wraps `whisper.cpp` CMake GPU options | Isolated inside optional `srx-voice` build |
| `WhisperContext` / `WhisperState` | Rust API | Shares weights across concurrent audio streams | Wrapped behind `SttEngine` trait |
| Quantized weights (`q5_0`, `q8_0`, `f16`) | Model cache | Balances WER against RAM/VRAM size | External user cache with SHA-256 check |
| `Silero VAD` pre-gate | Pipeline | Drops silence before 30s Whisper window | Stops phantom silence hallucinations |
| Primary successor (`sherpa-onnx` / `Parakeet-TDT`) | Default | Active maintained non-archived STT path | Default inside `srx-voice` (`FF-028`) |

---

## Developer Workflow Analysis

1. **Trait-level decoupling:** `srx-voice` targets `SttEngine`, so archived `tazz4843/whisper-rs` never blocks builds or upgrades.
2. **VAD-gated decoding:** `Silero VAD` trims quiet segments before `whisper.cpp` runs, preventing silence hallucinations and wasted CPU.
3. **Out-of-process isolation:** C/C++ `ggml` inference stays inside a lazy `srx-voice` worker with zero native code linked into `srxd`.
4. **Successor migration:** New installations default to `sherpa-onnx` (`Parakeet-TDT 0.6B`, `Moonshine`, or `Zipformer`) for faster streaming throughput.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Permissive `Unlicense` / `MIT` stack; proved local quantized Whisper runs offline on Metal/CPU; clean `WhisperContext`/`WhisperState` memory sharing. |
| **Weaknesses** | GitHub mirror **ARCHIVED** (`2025-07-30`); heavy `cmake`/`bindgen`/`libclang`/`ggml` build outside `cargo-deny`; non-streaming 30s windows; silence hallucinations without VAD. |
| **Opportunities** | Preserved as an optional compatibility backend behind `SttEngine` (`ADR-0002`, `FF-028`) while `sherpa-onnx` leads default UX. |
| **Threats** | Supply-chain staleness if pinned blindly to archived mirror; C/C++ `ggml` parsing bugs; slower `RTFx` than `Parakeet-TDT 0.6B`. |

### Strategic Takeaways

* **SO:** Keep `WhisperContext` concepts behind `SttEngine` (`ADR-0002`, `FF-028`) while routing default dictation to active `sherpa-onnx` (`v2.0.4`).
* **WO:** Gate every Whisper run behind `Silero VAD` to eliminate 30-second window silence hallucinations.
* **ST:** Isolate `ggml`/`whisper.cpp` strictly inside lazy `srx-voice` worker processes and non-Cargo SBOM checks.
* **WT:** Never hard-depend on an archived single-maintainer GitHub FFI mirror in default workspace builds.

---

## Competitive Positioning and TCO

| Dimension | `whisper-rs` (`ARCHIVED`) | Alternatives (`sherpa-onnx`, `Parakeet-TDT`, Cloud STT) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free (`Unlicense`/`MIT`); high build upkeep | `sherpa-onnx` active `Apache-2.0`; cloud bills/min | Zero fee; `sherpa-onnx` default |
| **Idle Footprint** | `0 MB` in `srxd` (lazy `srx-voice` worker) | `Parakeet` INT8 `~1.5–2.0 GB` active | Lazy worker + TTL eviction |
| **Offline / Air-Gap** | `100%` offline after weight download | Same for `sherpa-onnx`; cloud fails offline | `AirgapLocal` default |
| **Extensibility** | Batch 30s window only | `Zipformer`/`Moonshine` true streaming | `SttEngine` multi-backend trait |
| **Governance / License** | `ARCHIVED` GitHub mirror (`Unlicense`) | Active `k2-fsa/sherpa-onnx` (`Apache-2.0`) | Optional legacy backend only |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Offline Dictation User** | Transcribe speech locally on Metal/CPU | Archived FFI breaks on LLVM/Rust bumps | Low behind `SttEngine` trait | Direct move to `sherpa-onnx` |
| **Maintainer / Packager** | Avoid `cmake`/`bindgen`/`libclang` breakages | Heavy native C++ toolchain on 3 OSes | Low; disabled in default build | Optional lazy worker feature |
| **Security Auditor** | Eliminate unmaintained C++ FFI dependencies | `2025-07-30` archival leaves CVEs stale | Low; swap via `SttEngine` | Non-Cargo SBOM + active default |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered model weights impersonate Whisper | SHA-256 digest pin on cache load | Host filesystem tampering |
| **Tampering** | Crafted audio triggers `ggml` memory bug | Isolated lazy `srx-voice` worker | Sandbox escape if OS flaw |
| **Repudiation** | Unrecorded backend switch hides stale mirror | Log `SttEngine` backend in `srx-audit.db` | External standalone CLI runs |
| **Information Disclosure** | Audio sent to cloud APIs accidentally | Strictly local inference; zero egress | Local PCM temp buffer spill |
| **Denial of Service** | Continuous noise loops 30s Whisper passes | `Silero VAD` silence gate + timeout | Heavy speech load on CPU |
| **Elevation of Privilege** | Unpatched C++ bug in archived FFI wrapper | Default to active `sherpa-onnx`; isolate | Opt-in user enables old build |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Archived crate fails new Rust/LLVM** | High | High | Optional voice build | CI compile check | Use `sherpa-onnx` / `transcribe-rs` |
| **Phantom text on silence** | Low | High | Noisy prompt input | `Silero VAD` gate | Drop silence chunks before ASR |
| **C++ `ggml` crash during decode** | Medium | Low | `srx-voice` worker only | Worker exit monitor | Restart worker; `srxd` unaffected |
| **Missing `cmake`/`libclang` on build** | Medium | High | Local opt-in build | `srx doctor` check | Default to prebuilt/active backend |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust desktop, voice-tool, and embedded developers seeking offline Whisper speech-to-text across Metal, CUDA, Vulkan, and CoreML without Python. |
| **Positioning & Messaging** | Positioned (`941` stars on archived GitHub mirror) as a safe Rust `WhisperContext`/`WhisperState` wrapper over `ggml-org/whisper.cpp` quantized models. |
| **Distribution & Acquisition Channels** | Distributed via `crates.io` and `tazz4843/whisper-rs` (archived on GitHub `2025-07-30`, migrated to Codeberg) with `metal`, `cuda`, `vulkan`, and `coreml` Cargo features. |
| **Pricing, Packaging & Monetization** | Ships free under `Unlicense` (`whisper-rs`) and `MIT` (`whisper.cpp`) with `$0` license or per-minute cloud API cost. |
| **Sales Motion & Adoption Loop** | Adopts bottom-up via `cargo add` for offline dictation prototypes before teams hit CMake/`libclang` build friction and 30-second non-streaming latency ceilings. |
| **Ecosystem, Partnerships & Moats** | Built atop `ggml-org/whisper.cpp` hardware acceleration (`q5_0`, `q8_0`, `f16`) and shared immutable `WhisperContext` memory layouts. |
| **Retention, Expansion & Risks** | Risks include GitHub archival staleness (`2025-07-30`), C/C++ `ggml` memory-safety CVEs outside `cargo-deny`, silence hallucinations without VAD, and faster `Parakeet-TDT 0.6B` successors. |

### Sharbh Counter-GTM Playbook

* Attribute `whisper.cpp` (`MIT`) and `whisper-rs` (`Unlicense`) behind Sharbh's `SttEngine` trait inside `srx-voice` (`ADR-0002`, `FF-028`) as an optional compatibility backend.
* Hedge GitHub archival and `ggml` CVE risks by defaulting `srx-voice` to active `sherpa-onnx` (`v2.0.4`, `Apache-2.0`), `Parakeet-TDT 0.6B`, `Moonshine`, and `transcribe-rs`. Isolate speech inference in lazy workers gated by `Silero VAD` and non-Cargo SBOM checks.
* Wrap `SttEngine` rather than forking `whisper-rs` or linking `cmake`/`bindgen`/`ggml` into `<50 MB` `srxd`, keeping core Sharbh releases pure `MIT` Rust.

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

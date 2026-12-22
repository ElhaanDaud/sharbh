# faster-whisper

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [SYSTRAN/faster-whisper](https://github.com/SYSTRAN/faster-whisper)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** speech-to-text wrapper over **`CTranslate2`** and **`PyAV`** (bundled FFmpeg, CUDA/CPU INT8 quantization)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **faster-whisper** (`SYSTRAN/faster-whisper`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `SYSTRAN/faster-whisper` | SPDX `MIT` | release `v1.2.1` | stars `27,681` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Python library (`pip install faster-whisper`); scripts/benchmarks only. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Embedded downstream inside voice/dictation IDE tools. |
| **Web** | None | No web UI. |
| **Mobile** | None | No mobile client (requires Python `>=3.9` + `CTranslate2`). |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Bundled FFmpeg via `PyAV`:** Avoids requiring a system `ffmpeg` install by pulling FFmpeg shared libraries directly inside the `PyAV` Python wheel.
* **Quantized `CTranslate2` runtime:** Supports 8-bit (`int8`) and `fp16`/`fp32` inference with configurable `beam_size` and `batch_size` across CPU and NVIDIA CUDA GPUs.
* **External model conversion script:** Includes `requirements.conversion.txt` to convert Hugging Face Whisper checkpoints into `CTranslate2` binary weights.
* **Downstream benchmark reference:** Root README compares directly against `openai/whisper`, `whisper.cpp`, and `transformers` (SDPA) across 13-minute audio clips.

---

## Core Concepts and Technical Mechanisms

* **`CTranslate2` Transformer engine:** Reimplements OpenAI's Whisper architecture over `CTranslate2` (`OpenNMT/CTranslate2`), delivering up to `4x` faster transcription with lower VRAM than stock `openai/whisper`.
* **INT8 quantization across CPU and GPU:** Cuts memory dramatically — `Large-v2` drops from `4525 MB` (`fp16`) to `2926 MB` (`int8`) on RTX 3070 Ti while maintaining near-identical accuracy.
* **Batched decoding throughput:** Adding `batch_size=8` shrinks 13-minute `Large-v2` GPU transcription from `59s` to `16s` (`int8`, `4500 MB` VRAM).
* **Self-contained audio decoding:** Uses `PyAV` wheels to bundle FFmpeg decoding libraries without demanding global OS package installs.
* **Distilled model support:** Benchmarks `distil-whisper-large-v3` (`batch_size=16`, `fp16`: `25m50s`, WER `13.527` vs `transformers` SDPA `46m12s`, WER `14.801`).
* **Why Sharbh supersedes it:** Pure-Rust `srx-voice` avoids Python `>=3.9`, `CTranslate2` C++ wheels, and bundled `PyAV`/FFmpeg binary bloat by targeting native pure-Rust on-device speech pipelines (`Candle`/`mistral.rs`/native quantized audio).

```mermaid
flowchart LR
    Audio["Raw Audio / Dictation Stream"] --> Pyav["PyAV (Bundled FFmpeg Wheel)"]
    Pyav --> Ct2["CTranslate2 Engine (int8 / fp16)"]
    Ct2 --> Model["Whisper / distil-whisper Weights"]
    Model --> Text["Timestamped Transcript"]
```

---

## Release Notes and Feature Evolution

* **`v1.2.1` (`2025-10-31`, pushed `2026-12-21`, `27,681` stars, `2,434` forks, `MIT`):** Mature, low-issue (`48` open) `CTranslate2` Whisper engine with active maintenance commits into late 2026.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Houses Python source in `faster_whisper/`, benchmarks in `benchmark/`, container assets in `docker/`, tests in `tests/`, `setup.py`, `setup.cfg`, `requirements.txt`, and `requirements.conversion.txt`.

---

## Developer Workflow Analysis

1. **Install library:** Developer installs `faster-whisper` on Python `>=3.9` (plus NVIDIA CUDA libraries when using GPU mode).
2. **Download or convert weights:** Runtime fetches `CTranslate2`-formatted Whisper or `distil-whisper` checkpoints.
3. **Decode audio:** `PyAV` decodes input audio formats in-process without system `ffmpeg`.
4. **Transcribe with quantization:** Caller selects `int8`/`fp16`, `beam_size=5`, and optional `batch_size` to emit timestamped text.

---

## Empirical Metrics and Benchmarks

* **Verified upstream README benchmarks (13-minute audio clip; `Unmeasured` inside Sharbh's harness):**
  * `Large-v2` GPU (RTX 3070 Ti 8GB, CUDA 12.4, `beam_size=5`): `faster-whisper` `fp16` `1m03s` (`4525 MB` VRAM); `int8` `59s` (`2926 MB`); `int8` `batch_size=8` `16s` (`4500 MB`); vs `whisper.cpp` Flash Attention `fp16` `1m05s` (`4127 MB`).
  * `Small` CPU (Core i7-12700K, 8 threads, `beam_size=5`): `faster-whisper` `int8` `1m42s` (`1477 MB` RAM); `int8` `batch_size=8` `51s` (`3608 MB`); vs `whisper.cpp` `fp32` `2m05s` (`1049 MB`).
* **GitHub traction:** `27,681` stars, `2,434` forks, and `48` open issues on `SYSTRAN/faster-whisper` (`MIT`), release `v1.2.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Bundled FFmpeg binary surface (`PyAV`):** Embedding FFmpeg shared libraries inside Python wheels inherits FFmpeg audio/container-demuxer CVEs and license nuances (LGPL/GPL codecs depending on wheel build flags).
* **CUDA wheel sprawl:** GPU execution requires matching host/wheel NVIDIA runtime libraries (`cuBLAS`/`cuDNN`).
* **CVEs and advisories:** Track `PyAV`/FFmpeg and `CTranslate2` advisories in NVD when transcribing untrusted uploaded audio files.
* **User pain points:** `48` open issues (very mature); Python-only API; higher CPU RAM usage (`1477 MB` `int8`) than `whisper.cpp` (`1049 MB` `fp32`); lacks streaming duplex UX compared to newer native audio models like `Moshi`.

---

## SWOT Analysis

* **Strengths:** Dominant `MIT` local STT benchmark (`27,681` stars, `48` open issues), huge `4x` speedup and VRAM savings via `CTranslate2` `int8`, zero system-`ffmpeg` requirement, and strong published benchmarks.
* **Weaknesses:** Python `>=3.9` runtime, bundled `PyAV`/FFmpeg wheel license/CVE surface, NVIDIA CUDA library coupling, and non-streaming batch bias.
* **Opportunities:** Validates offering `int8` quantized local STT targets and clear audio-latency/VRAM benchmark tables inside Sharbh's `srx-voice` crate.
* **Threats:** Pure-Rust inference engines (`Candle`, `Moshi`/`rustymimi`) and `whisper.cpp` serve single-binary cross-OS apps with zero Python or `PyAV` wheels.

---

## Competitive Positioning and TCO

| Dimension | faster-whisper (`v1.2.1`) | Sharbh `srx-voice` Target |
| --- | --- | --- |
| Primary license | `MIT` *(watch `PyAV` FFmpeg wheel flags)* | Clean-room `MIT` core |
| Runtime stack | Python `>=3.9` + `CTranslate2` + `PyAV` | Pure-Rust audio pipeline (`srx-voice`) |
| Audio decoding | Bundled FFmpeg via `PyAV` | Minimal pure-Rust PCM/codec decoders |
| Quantization | `int8` / `fp16` / `fp32` | Quantized local weights via `srx-llm` |
| CPU RAM (`Small`) | `1477 MB` (`int8`) | Target compact Rust footprint |
| Distribution | Python wheel + CUDA DLLs | Single static cross-OS binary |

* **Operational TCO:** Eliminating Python, `CTranslate2`, and `PyAV`/FFmpeg wheels cuts installer size, avoids codec-license auditing surprises, and keeps voice dictation 100% local and offline.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Voice-first developer:** Wants fast, accurate, offline speech-to-text on CPU or GPU without paying cloud transcription fees.
* **ML engineer:** Wants reproducible `int8`/`fp16` speed, VRAM, and WER comparisons across Whisper and `distil-whisper` models.
* **Sharbh maintainer:** Wants `srx-voice` dictation shipped inside a single Rust binary without bundled `PyAV`/FFmpeg wheel license traps.
* **Switching costs:** Low; `srx-voice` targets standard Whisper/audio-model vocabularies and local WAV/PCM microphone capture cleanly.

---

## STRIDE Threat Model

| Category | Risk in faster-whisper (`v1.2.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Adversarial audio triggers forged voice commands | Require confirmation before destructive actions |
| **Tampering** | Malicious media file exploits bundled FFmpeg demuxer | Restrict mic/WAV inputs to pure-Rust decoder |
| **Repudiation** | Transcribed voice command lacks source audit | Record transcript hash + intent in `srx-audit.db` |
| **Information Disclosure** | Ambient room audio recorded or uploaded unexpectedly | Explicit push-to-talk + 100% local offline STT |
| **Denial of Service** | Long/corrupt audio file saturates GPU/RAM | Bound utterance length and buffer size in `srx-voice` |
| **Elevation of Privilege** | Voice transcript fed directly to shell tool | Enforce `Cedar` `srx-policy` confirmation gate |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Codec wheel pulls GPL/LGPL FFmpeg build | License allowlist violation | High | Binary/SBOM audit | Use pure-Rust MIT audio decoders in `srx-voice` |
| Hallucinated silence triggers unintended edit | Wrong workspace command | Medium | VAD + push-to-talk | Require explicit review before side-effect tools |
| CUDA library mismatch on user host | Runtime crash | Medium | Backend probe | Graceful CPU/Metal fallback via `srx-llm` |
| Malformed audio crashes demuxer | Dictation DoS | Medium | Fuzzing + bounds | Fuzz pure-Rust decoder and enforce duration caps |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Voice-first developers, dictation tool builders, and ML engineers who want fast offline Whisper transcription (`int8`/`fp16`) without cloud STT API fees. |
| **Positioning & Messaging** | Markets `faster-whisper` (`SYSTRAN/faster-whisper`, `v1.2.1`) as a `MIT` `CTranslate2` drop-in replacement delivering `4x` speedups and steep VRAM cuts (`2926 MB` `int8` vs `4525 MB` `fp16` on `Large-v2`). |
| **Distribution & Acquisition Channels** | Distributes via PyPI (`pip install faster-whisper`), Docker assets, and GitHub (`27,681` stars, `2,434` forks, `48` open issues, pushed `2026-12-21`). |
| **Pricing, Packaging & Monetization** | Ships free `MIT` open-source Python library software (`$0`; commercial SYSTRAN enterprise services remain `Undisclosed` in the repo). |
| **Sales Motion & Adoption Loop** | Library-led adoption: install via `pip` with zero system `ffmpeg` needed (`PyAV` bundles FFmpeg wheels), download `CTranslate2` weights, and tune `beam_size` or `batch_size`. |
| **Ecosystem, Partnerships & Moats** | Anchors on `OpenNMT/CTranslate2`, `PyAV` wheels, `distil-whisper-large-v3`, and NVIDIA CUDA `int8` benchmarks against `openai/whisper`, `whisper.cpp`, and `transformers` SDPA. |
| **Retention, Expansion & Risks** | Python `>=3.9` and `cuBLAS`/`cuDNN` wheel friction, `PyAV` bundled FFmpeg demuxer CVEs and GPL/LGPL codec-flag risks, and non-streaming batch bias push native apps toward pure Rust. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Target voice-first IDE builders and desktop maintainers blocked by Python `>=3.9` runtime size, CUDA DLL mismatch, or `PyAV` bundled FFmpeg GPL/LGPL codec-license audits.
* **Migration & proof-of-value:** Replace Python and `CTranslate2` pipelines with static pure-Rust `srx-voice` (`MIT`) and pure-Rust PCM/WAV decoders. Pair `srx-llm` quantized weights with `Cedar` `srx-policy` gates in `srx-audit.db` (`ADR-0008`).
* **Counter-messaging:** Deliver local push-to-talk dictation inside one static binary with zero Python wheels, zero FFmpeg demuxer CVEs, and mandatory confirmation before voice transcripts trigger tools.

---

## How Sharbh Surpasses or Uses This

### What Makes faster-whisper Effective Today

* Sets the practical standard for fast, `MIT`-licensed local Whisper transcription (`27,681` stars, `48` open issues, `v1.2.1`), delivering `4x` speedups and steep VRAM reductions via `CTranslate2` `int8` quantization and batched decoding.

### How Sharbh Outperforms or Uses It

* **Pure-Rust single-binary voice:** Builds `srx-voice` natively in Rust without Python `>=3.9`, `CTranslate2`, or bundled `PyAV`/FFmpeg binary wheels.
* **Codec license hygiene:** Uses minimal pure-Rust PCM/WAV capture and strict cargo license allowlists instead of inheriting FFmpeg wheel build flags.
* **Push-to-talk safety:** Pairs offline quantized transcription with explicit `Cedar` confirmation before any voice command runs destructive tools.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python interpreter and `CTranslate2`/CUDA wheel deployment friction.
* Bundled FFmpeg demuxer CVE and GPL/LGPL codec-license risk inside `PyAV`.
* Unconfirmed voice-to-shell command execution.

---

## Primary Sources

* [SYSTRAN/faster-whisper Repository (MIT)](https://github.com/SYSTRAN/faster-whisper)
* [OpenNMT/CTranslate2 Engine](https://github.com/OpenNMT/CTranslate2)

---

## Cross-References

* [Moshi (Kyutai) Dossier](../moshi/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

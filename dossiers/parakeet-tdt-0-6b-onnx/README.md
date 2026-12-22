# Parakeet TDT 0.6B ONNX

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [NVIDIA-NeMo/Speech](https://github.com/NVIDIA-NeMo/Speech)
* **Access & License:** Model weights **`CC-BY-4.0`** (external download; NVIDIA attribution required); `parakeet-rs` crate **MIT** or **Apache-2.0**; `sherpa-onnx` host runtime **Apache-2.0**
* **Language / Stack:** **FastConformer** encoder + **Token-and-Duration Transducer (TDT)** decoder (~600M params), ONNX graphs (`encoder`/`decoder`/`joiner` + `tokens.txt`) executed via `parakeet-rs` (`ort` or `burn`) or `sherpa-onnx`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Parakeet TDT `0.6B` ONNX (`parakeet-rs`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `NVIDIA-NeMo/Speech` | SPDX `Apache-2.0` | release `v3.1.0` | stars `18,857` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

NVIDIA Parakeet TDT `0.6B` (`v2` English-only / `v3` 25 European languages) pairs a **FastConformer** acoustic encoder with a **Token-and-Duration Transducer (`TDT`)** decoder (~600M params) for fast, accurate local dictation without external ITN or punctuation models.

* **Duration-skipping `TDT` decoding:** Predicts each token together with frame duration so the decoder skips silent or repeated acoustic frames, raising throughput above standard RNN-T frame-by-frame steps.
* **Built-in punctuation and capitalization:** Emits formatted text and word-level timestamps directly with zero external inverse text normalization (`ITN`) pipeline.
* **High accuracy under INT8:** Existing benchmarks cite ~2.16% WER on LibriSpeech `test-clean` across both FP32 and INT8 ONNX exports with negligible quantization loss.
* **Explicit `RT` vs `RTF` convention:** `RT = 1 / RTF` — `RT` (real-time multiplier, higher is faster) vs `RTF` (processing/audio ratio, lower is faster).
* **Measured ONNX Runtime throughput:** CPU INT8 reaches ~18–29x `RT` (`RTF ~0.033–0.056`, ~0.35–0.4 s short-chunk P50); CUDA FP32 hits ~128x `RT` (~3.0 GiB VRAM); TensorRT mixed FP16/FP32 hits ~159x `RT` (~1.93 GiB VRAM).
* **VAD-coupled pseudo-streaming:** Pairs `Silero VAD` speech segmentation with fast batch TDT decoding for responsive live dictation while idling cheaply during silence.
* **Dual Rust execution paths:** Runs via `parakeet-rs` (`ort` ONNX Runtime or pure-Rust `burn` Metal/Vulkan/WGPU/CPU) or `sherpa-onnx` (`sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8`).

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Exposed inside `sherpa-onnx` / `parakeet-rs` CLI examples and `srx voice` pipelines. |
| TUI | None | Model/runtime backend; dictation UI surfaces live in `srx-tui` and `srx-ui`. |
| Desktop GUI | None | Powers local dictation inside desktop ADEs without standalone app chrome. |
| IDE | Indirect | Transcribes spoken commands and edits inside `srx-voice` across IDE surfaces. |
| Web | None | Native ONNX/Burn inference target; not a hosted SaaS app. |
| Mobile | Partial | INT8 ONNX graphs run inside `sherpa-onnx` on iOS/Android hosts externally. |
| Tablet | Partial | Same mobile/tablet ONNX runtime path. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Model variants:** `v2` targets English-only dictation; `v3` covers 25 European languages (`sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8`).
* **Graph bundle files:** Exports `encoder`, `decoder`, `joiner` `.onnx` graphs alongside `tokens.txt`.
* **External download policy:** `CC-BY-4.0` weights download on demand into user cache with SHA-256 checksums and NVIDIA attribution notices — never embedded in Sharbh's `MIT` binary.
* **Resource lease TTL:** Idle TTL eviction frees ~1.5–2.0 GB INT8 RAM/VRAM when local coding LLMs request capacity.

---

## Architecture

```mermaid
flowchart LR
  Mic["Microphone PCM Stream"] --> VAD["Silero VAD (~10-15 MB, Gates Silence)"]
  VAD --> Lease["Resource Lease Broker (Evict on Idle TTL)"]
  Lease --> ASR["parakeet-rs (ort / burn) or sherpa-onnx"]
  ASR --> Weights["External CC-BY-4.0 INT8 ONNX (~1.5-2.0 GB)"]
  ASR --> Text["Punctuated Dictation + Timestamps (srx-voice)"]
```

* Coupling `Silero VAD` with lease-evicted INT8 `Parakeet TDT` delivers fast offline dictation without locking 2–5 GB of memory permanently beside local coding LLMs.

---

## Release Notes and Feature Evolution

* **`v3.1.0` (verified `2026-12-20`, `18,852` stars):** Advances `NVIDIA-NeMo/Speech` (`Apache-2.0` code; `CC-BY-4.0` model weights) with `v2` English and `v3` multilingual TDT checkpoints.
* **INT8 ONNX quantization parity:** Keeps `~2.16% WER` on LibriSpeech `test-clean` while cutting active RAM from `~2.6–5.1 GB` FP32 down to `~1.5–2.0 GB`.
* **Rust backend diversity:** Supports both `parakeet-rs` (`ort` or `burn` Metal/Vulkan/WGPU/CPU) and `sherpa-onnx` C/Rust execution.
* **Hardware scaling:** Scales from `~18–29x RT` on CPU INT8 up to `~128x RT` on CUDA FP32 and `~159x RT` on TensorRT mixed FP16/FP32.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Variant (`v2` EN / `v3` multi) | Model pack | Selects English-only or multilingual TDT weights | `.srx/voice.yaml` `asr_variant` |
| Precision (`INT8` / `FP32`) | Model pack | `~1.5–2.0 GB` INT8 vs. `~2.6–5.1 GB` FP32 | `INT8` default inside `srx-voice` |
| Backend (`sherpa-onnx` / `parakeet-rs`) | Worker build | Picks ONNX Runtime C API, `ort`, or `burn` | Confined behind `VoiceEngine` trait |
| Idle eviction TTL | Resource policy | Releases RAM/VRAM when dictation pauses | Managed by `ResourceLeaseBroker` |
| `RT` / `RTF` telemetry keys | Profiler | Logs speed multiplier and inverse ratio together | Recorded by `srx-voice` benchmark harness |

---

## Developer Workflow Analysis

1. **Opt-in pack download:** Users enable Parakeet TDT once; Sharbh fetches `INT8` ONNX weights with SHA-256 checks and `CC-BY-4.0` attribution into user cache.
2. **Silence-gated dictation:** `Silero VAD v6.3` trims silence before speech chunks reach the `600M`-parameter TDT decoder.
3. **Sub-second transcript delivery:** CPU INT8 delivers `~0.35–0.4 s` short-chunk P50 latency with zero cloud audio upload.
4. **Dynamic VRAM eviction:** After idle timeout, `ResourceLeaseBroker` evicts the `~1.5–2.0 GB` ASR session so local coding LLMs reclaim memory.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `18,852` GitHub stars, release `v3.1.0`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`NVIDIA-NeMo/Speech`; weights `CC-BY-4.0`).
* **Throughput figures (ONNX Runtime):** CPU INT8 `~18–29x RT` (`RTF ~0.033–0.056`); CUDA FP32 `~128x RT` (`~3.0 GiB` VRAM); TensorRT `~159x RT` (`~1.93 GiB` VRAM).
* **Benchmark note:** Exact Apple Silicon Metal/CoreML throughput and power draw through `burn` or `ort` remain unprofiled inside Sharbh CI.

---

## Architectural Trade-offs, Security & User Pain Points

* **Active memory footprint:** FP32 weights consume ~2.6–5.1 GB RAM/VRAM; even INT8 uses ~1.5–2.0 GB, demanding lease-based eviction on 8–16 GB laptops.
* **`CC-BY-4.0` weight attribution:** Weights permit commercial reuse with attribution, distinct from `MIT`/`Apache-2.0` source code, requiring separate external pack licensing.
* **Hotword boosting uncertainty:** Code-identifier Aho-Corasick hotword boosting inside `parakeet-rs` remains unverified compared with `sherpa-onnx` transducer beam-search tooling.
* **Unprofiled Apple Silicon power draw:** Local Metal/CoreML profiling is required before enabling default GPU offload on laptops.
* **Metric inversion trap:** Mixing `RT` (higher is faster) and `RTF` (lower is faster) silently breaks routing thresholds unless both are logged explicitly.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Low `~2.16% WER` preserved in INT8; fast `~18–29x RT` CPU and `~128–159x RT` GPU decoding; dual Rust paths (`parakeet-rs` and `sherpa-onnx`); active `NVIDIA-NeMo/Speech` (`v3.1.0`, `18,852` stars). |
| **Weaknesses** | `~1.5–2.0 GB` INT8 footprint (`~2.6–5.1 GB` FP32); `CC-BY-4.0` weights require external download with attribution; Apple Silicon Metal/CoreML numbers unverified. |
| **Opportunities** | Delivers accurate offline English and multilingual coding dictation inside `srx-voice` with zero cloud voice subscriptions. |
| **Threats** | Memory contention with local LLMs on `8–16 GB` laptops; faster/smaller streaming ASR rivals (`Zipformer`, `Moonshine`); unverified hotword boosting in `parakeet-rs`. |

### Strategic Takeaways

* **SO:** Ship `INT8` Parakeet TDT as the default downloadable local ASR pack paired with `Silero VAD v6.3`.
* **WO:** Profile Apple Silicon CoreML and `burn` Metal throughput before setting default macOS GPU offload flags.
* **ST:** Gate the `~1.5–2.0 GB` session behind `ResourceLeaseBroker` idle TTL eviction so coding LLMs keep priority.
* **WT:** Keep `CC-BY-4.0` weights and NVIDIA attribution notices strictly outside Sharbh's `MIT` binary archives.

---

## Competitive Positioning and TCO

| Dimension | Parakeet TDT `0.6B` ONNX | Alternatives (`Whisper`, `Zipformer`/`Moonshine`, Cloud STT) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free weights (`CC-BY-4.0`); local compute | Cloud STT bills per minute; `Whisper` slower on CPU | Zero subscription fee |
| **Idle Footprint** | `~1.5–2.0 GB` INT8 active; `0 MB` when evicted | `Moonshine`/`Zipformer` smaller; cloud `0 MB` local | Lazy load + idle TTL eviction |
| **Offline / Air-Gap** | `100%` offline after opt-in weight download | Cloud STT requires internet | `AirgapLocal` default |
| **Extensibility** | `v2` EN / `v3` multi via `sherpa-onnx` or `parakeet-rs` | Cloud APIs add custom vocab | `VoiceEngine` trait (`FF-028`) |
| **Governance / License** | Weights `CC-BY-4.0`; runtime `Apache-2.0`/`MIT` | Proprietary cloud data retention | `MIT` core + external attribution |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Hands-Free Developer** | Dictate accurate prompts without cloud audio leaks | Cloud dictation sends repo context off-machine | Low; opt-in local pack swap | `~2.16% WER` offline via `srx-voice` |
| **Laptop Engineer (`16 GB` RAM)** | Use voice steering alongside local coding LLMs | Resident FP32 ASR wastes `2.6–5.1 GB` RAM | Low via `ResourceLeaseBroker` | INT8 default + automatic TTL eviction |
| **Compliance Reviewer** | Distribute voice support under clean licenses | Bundling weights blurs `MIT` license scope | Low when weights stay external | External cache + `CC-BY-4.0` notice |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered model weights impersonating Parakeet TDT | SHA-256 digest check on download and load | Host filesystem compromise |
| **Tampering** | Adversarial audio or corrupted ONNX weights | Checksum gate + isolated `srx-voice` worker | Prompt-injection via spoken text |
| **Repudiation** | Unrecorded transcript edits into agent prompts | Audit prompt origin (`voice`) in `srx-audit.db` | User manually edits transcript |
| **Information Disclosure** | Microphone audio sent to cloud STT vendors | Strictly local decoding; zero cloud egress | Local audio temp buffers if spilled |
| **Denial of Service** | Continuous mic noise loops waste CPU/RAM | `Silero VAD` silence gate + idle worker TTL | Heavy background speech load |
| **Elevation of Privilege** | Runtime memory bug inside ONNX decoder | Disposable low-privilege `srx-voice` worker | OS sandbox bypass risk |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **RAM/VRAM contention with local LLM** | High | Medium | Slow generation / OOM | `ResourceLeaseBroker` budget | Evict ASR worker; fall back to smaller STT |
| **Inverted `RT` vs. `RTF` routing logic** | Medium | Low | Wrong backend selected | Dual-metric benchmark assertions | Always store both `RT` and `RTF` |
| **Missing `CC-BY-4.0` attribution notice** | Medium | Low | License compliance gap | Packaging SBOM / notice check | Bundle attribution sidecar with cache |
| **Misrecognized code identifiers** | Low | Medium | Wrong prompt tokens | User preview before submit | Require user confirm + hotword check |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Privacy-focused developers, accessibility users, and voice-enabled ADE builders seeking fast offline dictation without cloud STT billing. |
| **Positioning & Messaging** | Positions as NVIDIA's `600M`-parameter FastConformer + `TDT` ASR model delivering `~2.16% WER` and native punctuation at `~18-29x RT` on CPU `INT8`. |
| **Distribution & Acquisition Channels** | Distributes via `NVIDIA-NeMo/Speech` (`v3.1.0`, `18,857` stars, `Apache-2.0` code), Hugging Face (`CC-BY-4.0` weights), `parakeet-rs`, and `sherpa-onnx` ONNX packs. |
| **Pricing, Packaging & Monetization** | Free `$0` `CC-BY-4.0` weights (NVIDIA attribution required) and `MIT` or `Apache-2.0` / `Apache-2.0` Rust runtimes; enterprise NeMo services stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Opt-in model-pack loop: download `v2` English or `v3` 25-language `INT8` ONNX graphs (`encoder`, `decoder`, `joiner`, `tokens.txt`) and run local dictation. |
| **Ecosystem, Partnerships & Moats** | NVIDIA Research credibility, zero external `ITN` requirement, and dual Rust execution (`parakeet-rs` over `ort`/`burn` and `sherpa-onnx`) anchor adoption. |
| **Retention, Expansion & Risks** | Sub-second CPU chunks retain users, while `~1.5-2.0 GB` `INT8` RAM contention, unprofiled Apple Silicon Metal/CoreML, and unverified `parakeet-rs` hotwords pose risks. |

### Sharbh Counter-GTM Playbook

* Adopt Parakeet TDT `0.6B` `INT8` as Sharbh's default downloadable `Foundation` ASR pack behind `VoiceEngine` (`FF-028`) and `.srx/voice.yaml` (`AirgapLocal`), preserving explicit `CC-BY-4.0` NVIDIA notices.
* Download `INT8` weights solely into external SHA-256 caches outside `MIT` binaries, gated by `Silero VAD v6.3` and `ResourceLeaseBroker` idle eviction.
* Wrap `parakeet-rs` and `sherpa-onnx` behind `VoiceEngine` rather than forking upstream, log `RT` plus `RTF`, and require user confirm before `srx-audit.db` submit.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Strong accuracy (~2.16% LibriSpeech `test-clean` WER) preserved under INT8 quantization with native punctuation and word timestamps.
* High CPU speed (~18–29x `RT`) removes mandatory GPU requirements for responsive offline dictation.

### How Sharbh Outperforms or Uses It
* **Default `Foundation` local ASR pack:** Downloaded on demand inside `srx-voice` under Resource Lease Broker management, evicting its ~1.5–2.0 GB INT8 footprint on idle TTL.
* **VAD-gated pseudo-streaming:** `Silero VAD` blocks silence before invoking Parakeet TDT, cutting CPU burn during idle mic monitoring.
* **Explicit `CC-BY-4.0` isolation:** Verifies SHA-256 digests and stores NVIDIA `CC-BY-4.0` attribution notices in the user model cache outside Sharbh's `MIT` binary.
* **Unambiguous `RT`/`RTF` telemetry:** Records both `RT` and `RTF` explicitly in profiler outputs across Whisper, Parakeet, and Zipformer backends.

### Structural Weaknesses Sharbh Refuses to Inherit
* No bundling multi-gigabyte `CC-BY-4.0` weights inside the core binary or dropping attribution notices.
* No keeping 2–5 GB FP32 ASR models permanently resident alongside local LLMs.
* No ambiguous single-number "RTF" telemetry mixing multipliers with ratios.

---

## Primary Sources

* [NVIDIA-NeMo/Speech GitHub repository](https://github.com/NVIDIA-NeMo/Speech)
* [NVIDIA Parakeet TDT 0.6B model card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2)
* [sherpa-onnx NeMo Parakeet documentation](https://github.com/k2-fsa/sherpa-onnx)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

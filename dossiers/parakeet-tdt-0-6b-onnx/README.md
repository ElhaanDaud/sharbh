# Parakeet TDT 0.6B ONNX

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [NVIDIA-NeMo/Speech](https://github.com/NVIDIA-NeMo/Speech)
* **Access & License:** Model weights **`CC-BY-4.0`** (external download; NVIDIA attribution required); `parakeet-rs` crate **MIT OR Apache-2.0**; `sherpa-onnx` host runtime **Apache-2.0**
* **Language / Stack:** FastConformer encoder + Token-and-Duration Transducer (TDT) decoder (~600M params), ONNX format via `parakeet-rs` (`ort` or pure-Rust `burn`) or `sherpa-onnx`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Parakeet TDT `0.6B` ONNX (`parakeet-rs`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `NVIDIA-NeMo/Speech` | SPDX `Apache-2.0` | release `v3.1.0` | stars `18,852` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

NVIDIA Parakeet TDT `0.6B` (v2 English / v3 multilingual variants) pairs a FastConformer acoustic encoder with a **Token-and-Duration Transducer (TDT)** decoder (~600M parameters). Unlike standard RNN-T transducers that evaluate every encoder frame step-by-step, a TDT decoder predicts each output token together with a frame duration, letting the decoder skip silent or repeated acoustic frames and raise decoding throughput.

* **Accuracy:** Benchmarks report **~2.16% WER** on LibriSpeech `test-clean` for both FP32 and INT8 quantized ONNX exports (negligible quantization loss).
* **Throughput — `RT` vs `RTF` convention:** These two metrics are reciprocals (`RT = 1 / RTF`):
  * **`RT` (real-time speed multiplier, higher is faster):** audio duration divided by wall-clock processing time. Values `> 1.0x RT` run faster than live speech.
  * **`RTF` (real-time factor, lower is faster):** wall-clock processing time divided by audio duration. Values `< 1.0` run faster than live speech.
  * Measured ONNX Runtime figures:
    * **CPU INT8:** **~18–29x RT** (`RTF ~0.033–0.056`); short-chunk P50 latency **~0.35–0.4 s**.
    * **CUDA FP32:** **~128x RT** (`RTF ~0.0078`) using **~3.0 GiB VRAM**.
    * **TensorRT mixed FP16/FP32:** **~159x RT** (`RTF ~0.0063`) using **~1.93 GiB VRAM**.
* **Streaming model:** Operates via VAD-segmented pseudo-streaming (pairing Silero VAD chunks with fast batch TDT decoding).
* **Rust execution paths:** Runs via `parakeet-rs` (**MIT OR Apache-2.0**, supporting `ort` ONNX Runtime or pure-Rust `burn` with Metal/Vulkan/WGPU/CPU backends) or directly inside `sherpa-onnx` (**Apache-2.0**).

---

## Architectural Trade-offs & Limitations

* **Memory footprint:** FP32 ONNX weights consume **~2.6–5.1 GB RAM/VRAM** depending on runtime caching. **INT8** reduces active memory to **~1.5–2.0 GB**, which is still heavier than Silero VAD (~10–15 MB) and warrants dynamic lease scheduling on 8–16 GB laptops.
* **Weight license boundary:** Weights are **`CC-BY-4.0`** (commercial use and modification permitted with attribution to NVIDIA), not `MIT`/`Apache-2.0`. They must be downloaded externally as optional model packs with attribution notices rather than embedded in Sharbh's source tree or core Cargo binary.
* **Hotword boosting uncertainty:** Whether `parakeet-rs` specifically exposes Aho-Corasick code-identifier hotword boosting is unverified and depends on its decoder implementation; running Parakeet TDT through `sherpa-onnx` enables explicit transducer beam-search tooling where supported.
* **Unverified Apple Silicon benchmarks:** Exact Metal/CoreML throughput and power draw through `burn` or `ort` on Apple Silicon macOS are unverified and require local profiling before declaring default GPU offload policies.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Low word error rate (**~2.16% WER** on LibriSpeech `test-clean`) preserved under INT8 quantization (~1.5–2.0 GB RAM).
* High CPU throughput (**~18–29x RT**, `RTF ~0.033`) delivers sub-second short-chunk dictation without requiring a discrete GPU, while CUDA/TensorRT reach **~128–159x RT**.
* Clean Rust execution options via `parakeet-rs` (**MIT OR Apache-2.0**) or `sherpa-onnx` (**Apache-2.0**).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Default downloadable local ASR model inside `srx-voice`, gated behind the Resource Lease Broker so its ~1.5–2.0 GB INT8 footprint is loaded on demand and evicted on idle TTL when GPU/RAM is needed by local coding LLMs.
* **VAD-coupled pseudo-streaming:** Silero VAD gates silence before chunks reach Parakeet TDT, turning short utterances into responsive preview transcripts while avoiding wasted CPU cycles during idle mic monitoring.
* **Explicit `CC-BY-4.0` separation:** Weights are fetched into the user's model cache with SHA-256 verification and bundled NVIDIA `CC-BY-4.0` attribution metadata outside Sharbh's `MIT` source license and release binary.
* **Consistent `RT`/`RTF` telemetry:** Sharbh's internal voice profiler records both `RT` and `RTF` explicitly in benchmark outputs so model-routing decisions never invert throughput ratios across Whisper, Parakeet, and Zipformer backends.

### Structural Weaknesses Sharbh Refuses to Inherit
* Bundling multi-gigabyte `CC-BY-4.0` weights inside the core application binary or omitting upstream attribution notices.
* Keeping ~2–5 GB FP32 ASR sessions permanently resident in RAM/VRAM alongside local LLMs instead of using INT8 defaults and lease-based eviction.
* Reporting ambiguous "RTF" numbers without distinguishing `RT` (multiplier, higher is faster) from `RTF` (ratio, lower is faster).

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

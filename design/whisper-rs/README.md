# whisper-rs / whisper.cpp

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [tazz4843/whisper-rs](https://github.com/tazz4843/whisper-rs)
* **Access & License:** `whisper.cpp` and OpenAI Whisper model weights **MIT**; `whisper-rs` crate **`Unlicense`** (public-domain dedication)
* **Language / Stack:** C/C++ inference engine (`whisper.cpp`, GGML/GGUF quantization) + Rust FFI (`whisper-rs` / `whisper-rs-sys`), Cargo features: `metal`, `coreml`, `cuda`, `vulkan`, `hipblas`, `openblas`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`whisper-rs` / `whisper.cpp`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tazz4843/whisper-rs` | SPDX `Unlicense` | stars `941` | pushed `2025-07-30` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`whisper.cpp` provides a dependency-light C/C++ GGML inference engine for OpenAI's multilingual Whisper ASR models, exposed to Rust via `whisper-rs` / `whisper-rs-sys`. It serves as a broad-coverage offline transcription backend with wide hardware backend flags (`metal`, `coreml`, `cuda`, `vulkan`, `hipblas`, `openblas`).

* **Recommended quantized checkpoint (`large-v3-turbo`):** ~809M parameters with **4 decoder layers** (down from 32 in `large-v3`), reducing decode latency while preserving strong multilingual accuracy:
  * **F16:** ~1.63 GB file size.
  * **`Q8_0`:** ~886 MB file size.
  * **`Q5_K_M`:** ~620 MB file size.
* **Vocabulary biasing mechanisms:** Lacks a hard transducer hotword-boosting API. Soft biasing relies on **`initial_prompt`** (seeded into the last ~224 tokens of the context window), or **`--grammar`** using GBNF rules for constrained output formats.
* **Scope:** ASR only—ships neither built-in VAD nor TTS, requiring an external VAD gate such as Silero VAD.

---

## Architectural Trade-offs & Limitations

* **Memory footprint:** `large-v3-turbo` uses **~6 GB VRAM** for comfortable GPU offload or **~4–6 GB RAM** on CPU—heavier than `Parakeet TDT 0.6B INT8` (~1.5–2.0 GB).
* **Prompt-list hallucination risk:** Passing comma-separated symbol lists via `initial_prompt` can cause clip-start hallucinations, dropped opening words, or verbatim prompt echoing during short utterances or quiet audio.
* **Native build & SDK complexity:** `whisper-rs-sys` requires a C/C++ toolchain, CMake, and optional vendor SDK headers/libraries for Metal, CoreML, CUDA, or Vulkan, raising CI matrix complexity and potential symbol collisions with other GGML crates (e.g., `llama.cpp`).
* **License nuance:** While `whisper.cpp` and Whisper weights are **MIT**, `whisper-rs` is **`Unlicense`** (public-domain dedication). `Unlicense` is permissive and included in Sharbh's Section 17 allowlist, though downstream strict SPDX allowlists expecting specifically `MIT` or `Apache-2.0` must review it explicitly.
* **Unverified details:** Exact latest `whisper-rs` crate version and unified Apple Silicon `RT`/`RTF` latency figures are unverified here.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature **MIT**/**Unlicense** offline multilingual ASR with quantized `Q5_K_M` (~620 MB) and `Q8_0` (~886 MB) checkpoints.
* Broad native accelerator coverage (`metal`, `coreml`, `cuda`, `vulkan`, `hipblas`, `openblas`) plus optional GBNF grammar-constrained decoding for structured command utterances.
* Widely tested fallback when English-focused or transducer models struggle with non-English dictation, accents, or noisy audio.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Optional fallback local ASR backend inside `srx-voice`, compiled behind an opt-in Cargo feature and isolated in its own worker process so `whisper.cpp` GGML symbols never collide with `llama.cpp` symbols inside `srx-llm`.
* **Default-off in favor of streaming hotword stack:** Sharbh defaults to `sherpa-onnx` + `Parakeet TDT 0.6B INT8` for lower memory and hard Aho-Corasick code-identifier boosting, activating `whisper-rs` on demand for multilingual dictation or explicit user selection.
* **Guarded `initial_prompt` + VAD framing:** Silero VAD trims leading/trailing silence before dispatch, and short utterances suppress raw comma-list `initial_prompt` injection to prevent Whisper start-of-clip hallucinations.
* **Lease-managed GPU offload:** Acquires VRAM leases from `srx-kernel`'s Resource Lease Broker and unloads idle `whisper.cpp` contexts via TTL so `~6 GB` Whisper offload does not silently OOM concurrent local coding LLMs.

### Structural Weaknesses Sharbh Refuses to Inherit
* Linking `whisper.cpp` and `llama.cpp` GGML C++ runtimes into the same host daemon address space where symbol collisions and crashes bring down active terminals.
* Relying on fragile `initial_prompt` comma lists as a substitute for structured hotword boosting or repository symbol post-correction.
* Shipping mandatory C++/CUDA build dependencies in Sharbh's minimal core workspace build.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

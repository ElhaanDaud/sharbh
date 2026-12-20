# sherpa-onnx

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [k2-fsa/sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx)
* **Access & License:** **Apache-2.0** *(critical watch-item: verify/exclude bundled `espeak-ng` **`GPL-3.0`** / **`GPL-3.0-or-later`** linkage if TTS paths are enabled)*
* **Language / Stack:** C++ core on ONNX Runtime (`k2-fsa`) + C API (`sherpa-onnx-sys`) + official safe RAII Rust crate (`sherpa-onnx`, e.g., `2.0.4`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`sherpa-onnx`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k2-fsa/sherpa-onnx` | SPDX `Apache-2.0` | release `v2.0.4` | stars `16,727` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`sherpa-onnx` (`k2-fsa`) is a unified offline speech toolkit built in C++ atop ONNX Runtime with an official safe RAII Rust crate (`sherpa-onnx`, superseding the deprecated community `sherpa-rs` crate). Without requiring Python or PyTorch, it covers:

* **Streaming and non-streaming ASR:** Zipformer, Paraformer, Whisper, SenseVoice, Moonshine, and NeMo Parakeet TDT/CTC models.
* **Code-identifier hotword boosting:** On transducer models (and select CTC/Paraformer configurations), enabling **`modified_beam_search`** constructs an **Aho-Corasick automaton** over supplied hotword phrases (`TERM:score`) and adds proportional log-probability boosts (`ys_log_probs`) directly during beam search. This lets an ADE bias recognition toward active repository symbols, crate names, file paths, and CLI flags—something prompt-only Whisper biasing handles unreliably.
* **Supporting speech primitives:** Integrated Silero VAD segmentation, keyword spotting (KWS), speaker diarization, and optional TTS backends (VITS, Matcha, Kokoro).
* **Build and packaging controls:** Its `build.rs` auto-downloads prebuilt static (default) or `shared` libraries for macOS and Linux. Offline and reproducible builds override download behavior via `SHERPA_ONNX_LIB_DIR`, `SHERPA_ONNX_ARCHIVE_DIR`, or a custom CMake build.

---

## Architectural Trade-offs & Limitations

* **Hotword decoder constraints:** Aho-Corasick hotword boosting is disabled in `greedy_search` and requires **`modified_beam_search`** plus matching `modeling_unit` and `bpe_vocab` tokenization files; misconfigured vocab tables silently degrade or fail loading.
* **Build & binary footprint:** Pulls in C++ ONNX Runtime plus prebuilt or CMake-compiled native libraries, which must be reconciled with Sharbh's shared `srx-onnx` binary strategy to avoid conflicting `libonnxruntime` symbols in one process.
* **`espeak-ng` GPL-3.0 licensing trap:** `sherpa-onnx`'s bundled TTS phonemization (via `piper-phonemize` / `espeak-ng`) introduces **`GPL-3.0`** / **`GPL-3.0-or-later`** code if linked and distributed. When compiling from source, CMake exposes flags to drop executables and tests (`-DBUILD_ESPEAK_NG_EXE=OFF -DBUILD_ESPEAK_NG_TESTS=OFF -DBUILD_PIPER_PHONMIZE_EXE=OFF -DBUILD_PIPER_PHONMIZE_TESTS=OFF`), though upstream CMake does **not** currently expose a single `-DSHERPA_ONNX_ENABLE_ESPEAK=OFF` toggle that strips the underlying library source across all TTS targets. Whether default prebuilt TTS archives statically link or isolate `espeak-ng` remains unverified—so Sharbh must verify archive symbols and build STT-only configurations or isolate TTS phonemization cleanly.
* **Model weight licensing:** Toolkit code is `Apache-2.0`, while downloaded weights carry independent licenses (`CC-BY-4.0`, `MIT`, `Apache-2.0`, or dataset-specific terms) that must be tracked separately.
* **Exact runtime benchmarks:** Memory and latency vary widely across Zipformer, Paraformer, and Parakeet models; unified per-model Apple Silicon/Linux Rust benchmarks are unverified here.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Apache-2.0** unified offline C++/Rust speech stack delivering true streaming ASR, keyword spotting, diarization, and bundled VAD with zero Python runtime.
* Deterministic **Aho-Corasick hotword boosting** during `modified_beam_search` directly targets developer terminology (camelCase/snake_case identifiers, crate names, repo symbols) instead of relying on soft prompt text.
* Official RAII Rust crate (`sherpa-onnx 2.0.4+`) supports offline builds via `SHERPA_ONNX_LIB_DIR` / `SHERPA_ONNX_ARCHIVE_DIR`.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Primary offline streaming ASR and hotword-boosting engine inside `srx-voice`, wrapped behind Sharbh's internal `SttBackend` trait so `srxd` stays free of C++ FFI and ONNX Runtime symbols.
* **Repository-aware dynamic hotword compilation:** Sharbh feeds active workspace symbols extracted from `SCIP` / Tree-sitter indexes and open buffers directly into `sherpa-onnx`'s `TERM:score` hotword list for `modified_beam_search`, weighting identifiers nearest the cursor higher while keeping vocabulary bounded for low beam-search latency.
* **Strict `espeak-ng` exclusion gate:** Build CI passes CMake executable/test disable flags (`-DBUILD_ESPEAK_NG_EXE=OFF -DBUILD_ESPEAK_NG_TESTS=OFF -DBUILD_PIPER_PHONMIZE_EXE=OFF -DBUILD_PIPER_PHONMIZE_TESTS=OFF`), configures STT/VAD-only builds without `espeak-ng` linked, and runs binary symbol checks (`nm`/`otool`/`readelf`) under Section 17.2 before accepting any archive.
* **Offline-locked provisioning:** Sharbh pins pre-audited archives locally with SHA-256 verification and `SHERPA_ONNX_LIB_DIR` so air-gapped Cargo builds never trigger unexpected network fetches from `build.rs`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Unaudited prebuilt TTS archives that silently link **`GPL-3.0`** `espeak-ng` into an `MIT OR Apache-2.0` binary.
* Implicit `build.rs` network downloads during builds or duplicate `libonnxruntime` symbol collisions alongside `ort`.
* Silently falling back to `greedy_search` where hotword boosting is disabled without surfacing the degraded mode to the user.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

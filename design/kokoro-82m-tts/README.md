# Kokoro-82M TTS

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [hexgrad/kokoro](https://github.com/hexgrad/kokoro)
* **Access & License:** Model weights **Apache-2.0** *(critical caveat: default Python G2P `misaki` and many Rust/Go ONNX ports fall back to **`espeak-ng` `GPL-3.0` / `GPL-3.0-or-later`**)*
* **Language / Stack:** 82M-parameter StyleTTS 2 / ISTFTNet-inspired architecture; ONNX exports (`onnx-community/Kokoro-82M-ONNX`); Rust runners (`kokoro-rs`, `kokoroxide`, or `sherpa-onnx`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Kokoro-82M TTS**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `hexgrad/kokoro` | SPDX `Apache-2.0` | stars `10,920` | pushed `2025-08-06` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Kokoro-82M is a compact 82-million-parameter neural text-to-speech model inspired by StyleTTS 2 and ISTFTNet. Converted to community ONNX graphs (`onnx-community/Kokoro-82M-ONNX`), it synthesizes natural-sounding local speech in **`<2 GB` VRAM** (and runs efficiently on CPU for short status readouts and conversational replies) with no cloud API requirement.

The neural acoustic model itself is **Apache-2.0**, turning phoneme sequences into waveforms. However, neural TTS requires a **grapheme-to-phoneme (G2P)** frontend to convert raw text, code identifiers, numbers, and symbols into phonemes before inference:

* Default Python G2P pipelines (`misaki`) and several community Rust/Go ports rely on **`espeak-ng`** as their fallback phonemizer for out-of-dictionary (OOD) English words and non-English languages.
* `espeak-ng` is licensed **`GPL-3.0` / `GPL-3.0-or-later`**, which triggers copyleft obligations if linked into or distributed inside Sharbh's `MIT` binary.

---

## Architectural Trade-offs & Limitations

* **`espeak-ng` copyleft contamination risk:** Directly linking `espeak-ng` (or shipping a `sherpa-onnx` prebuilt TTS archive that statically links `espeak-ng` / `piper-phonemize`) breaks Sharbh's `MIT` core policy. Note that `sherpa-onnx` CMake flags (`-DBUILD_ESPEAK_NG_EXE=OFF -DBUILD_ESPEAK_NG_TESTS=OFF -DBUILD_PIPER_PHONMIZE_EXE=OFF -DBUILD_PIPER_PHONMIZE_TESTS=OFF`) only suppress executables/tests—they do not strip the underlying library source across all TTS targets.
* **Out-of-dictionary pronunciation drop:** Removing `espeak-ng` in favor of a pure permissive dictionary + rule-based G2P avoids copyleft obligations but reduces pronunciation fidelity on unusual non-English words, acronyms, and unspaced code identifiers unless Sharbh applies identifier-splitting rules first.
* **Community Rust crate audit pending:** Exact latest license files, maintenance health, and `RT`/`RTF` latency benchmarks on macOS/Linux CPU for `kokoro-rs` and `kokoroxide` are unverified here and must pass `cargo-deny` review before pinning.
* **Memory & lifecycle:** Small enough (`<2 GB` VRAM or CPU-only) to run alongside dictation, yet still warrants lease-based idle unloading on constrained laptops.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Apache-2.0** 82M-parameter neural TTS weights delivering strong perceptual quality per parameter with **`<2 GB` VRAM** footprint and local ONNX execution.
* Clean replacement for archived `rhasspy/piper` and **`GPL-3.0-or-later`** `piper1-gpl` for in-process ADE speech output.
* Compatible with ONNX Runtime execution inside Sharbh's shared `srx-onnx`.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation` (weights + ONNX graph only):** Runs inside `srx-voice` through `srx-onnx`, paired exclusively with a **permissive dictionary/rule-based G2P** implemented or audited under `MIT`/`Apache-2.0`.
* **Developer-aware pre-phonemization:** Before G2P lookup, Sharbh normalizes code-oriented text—splitting `snake_case`/`camelCase` tokens, expanding file extensions and CLI flags, and verbalizing diffs or test counts concisely—mitigating OOD weaknesses without calling `espeak-ng`.
* **Hard GPL boundary:** If a user explicitly opts into `espeak-ng` for rare non-English G2P coverage, it may only be invoked as an optional, user-installed external subprocess—never linked, bundled, or auto-downloaded inside Sharbh artifacts.
* **Interruptible playback:** Synthesis streams chunk-by-chunk through a cancellable `tokio` audio pipeline so Silero VAD barge-in frames halt queued audio buffers immediately without waiting for an entire response to synthesize.

### Structural Weaknesses Sharbh Refuses to Inherit
* Linking **`GPL-3.0`** `espeak-ng` or `piper-phonemize` directly into `srx-voice` or shipping unaudited prebuilt TTS libraries.
* Reading raw punctuation, stack traces, or unsplit `PascalCase` symbol identifiers verbatim through generic prose G2P rules.
* Adopting un-audited community wrapper crates without verifying both their Cargo license and transitive native library dependencies under Section 17.2.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

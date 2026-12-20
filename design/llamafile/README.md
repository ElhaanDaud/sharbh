# Llamafile

* **Category:** Section 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)
* **Source / Distribution:** [mozilla-ai/llamafile](https://github.com/mozilla-ai/llamafile) *(renamed from `Mozilla-Ocho/llamafile`)*
* **Access & License:** Main repo (`Mozilla-Ocho/llamafile`, maintained under Mozilla.ai) **Apache-2.0**; upstream modifications/deltas to `llama.cpp` and `whisper.cpp` **MIT**
* **Language / Stack:** C/C++, **Cosmopolitan Libc** (Actually Portable Executable / APE format), `llama.cpp` (plus `whisper.cpp` via `whisperfile`); `v0.10.x` restructured build to track upstream `llama.cpp` closely
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Llamafile** (`Mozilla-Ocho/llamafile`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mozilla-ai/llamafile` | SPDX `NOASSERTION` | release `0.10.7` | stars `26,939` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Llamafile packages an inference engine binary (`llama.cpp`, or `whisper.cpp` as `whisperfile`) together with quantized **GGUF model weights** inside a **single zip-backed Actually Portable Executable (APE)** built with Cosmopolitan Libc. That single file runs across Linux, macOS, Windows, and BSDs on both `x86_64` and `aarch64` without separate runtime installation.

The `v0.10.x` line restructured builds to follow upstream `llama.cpp` more closely, reducing historical drift from new quantization formats and model architectures.

---

## Architectural Trade-offs & Limitations

* **Apple Silicon Metal bootstrap friction:** On macOS, Metal GPU acceleration requires **Xcode Command Line Tools** (`xcode-select --install`) to compile a local dynamic library (DSO) on first run, cached under `$TMPDIR/.llamafile` or `$HOME/.llamafile`.
* **Gatekeeper & shell quirks:** Unsigned APE binaries trigger macOS Gatekeeper prompts, and older macOS `zsh` versions require `sh -c` invocation wrappers.
* **Windows 4 GB PE cap:** While not affecting macOS/Linux, Windows PE limits single-file APE executables to 4 GB, preventing bundling of larger coding models on Windows.
* **Duplicate runtime vs direct `llama.cpp`:** Running Llamafiles as Sharbh's primary inference backend duplicates `llama.cpp` per model file and forfeits unified engine updates and Resource Lease Broker control.
* **Licensing & supply-chain posture:** **Apache-2.0** (with **MIT** deltas for `llama.cpp`/`whisper.cpp`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Apache-2.0** single-file distribution packaging both engine and GGUF weights for frictionless sharing across macOS, Linux, BSD, and Windows (`x86_64`/`aarch64`).
* Clean archival format for shipping a custom fine-tuned adapter merged into GGUF as a self-contained runnable demo or air-gapped handoff artifact.

### How Sharbh Outperforms or Uses It
* **Optional export/packaging `Interop` only:** Offered as an optional export target after `Unsloth`/`Axolotl`/`TRL` distillation produces a fine-tuned GGUF artifact—never used as Sharbh's primary daily inference engine.
* **Direct `llama.cpp` / `mistral.rs` runtime:** Primary inference inside `srx-llm` loads standalone GGUF files directly into one lease-managed engine binary, avoiding per-model duplicated binaries, first-run Xcode DSO compilation, and macOS Gatekeeper APE friction.
* **Separate weight provenance:** Export manifests record base-model license, LoRA training trace metadata, and SHA-256 checksums alongside the packaged Llamafile.

### Structural Weaknesses Sharbh Refuses to Inherit
* Requiring Xcode Command Line Tools on first run just to turn on macOS Metal acceleration for a local model.
* Duplicating inference engine binaries inside every downloaded model file instead of sharing one verified `srx-llm` runtime.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 15)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

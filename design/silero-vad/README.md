# Silero VAD

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [snakers4/silero-vad](https://github.com/snakers4/silero-vad)
* **Access & License:** **MIT** (model weights and standard ONNX export; community Rust wrapper crates typically `MIT` or `MIT OR Apache-2.0`)
* **Language / Stack:** ~1–2 MB ONNX model executed on 1-thread CPU via `ort` (pinned inside `srx-onnx`) or bundled inside `sherpa-onnx`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Silero VAD**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `snakers4/silero-vad` | SPDX `MIT` | release `v6.3` | stars `10,936` | pushed `2026-11-26` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Silero VAD is a compact (~1–2 MB) recurrent neural voice activity detector distributed in ONNX format. It runs deterministically on a single CPU thread (`with_intra_threads(1)`) without GPU offload, consuming fixed-size PCM audio chunks and emitting a speech probability score while updating internal recurrent hidden-state tensors across consecutive frames:

* **Strict frame geometry:** Expects exact chunk sizes of **512 samples (32 ms) at 16 kHz** or **256 samples (32 ms) at 8 kHz**. Passing arbitrary buffer lengths causes ONNX tensor shape mismatches.
* **Throughput and latency:** Per-frame inference takes approximately **0.2–1 ms** (median **~200–300 µs** per 32 ms chunk), yielding a real-time factor **`RTF < 0.01`** (over 100x faster than real time, i.e., `RT > 100x`).
* **Memory profile:** Total active memory sits around **~10–15 MB RAM** including the ONNX Runtime session state, making it cheap enough to run continuously while Sharbh waits for dictation or voice-command triggers.

In a local voice pipeline, Silero VAD acts as both the **upstream gate** (preventing expensive ASR models from decoding silence or keyboard noise) and the **barge-in trigger** (detecting user speech onset during TTS playback).

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Minimal ONNX model requiring no Python runtime when executed via `ort` or `sherpa-onnx`; GPU execution providers are unnecessary and add initialization overhead.
* **Fixed chunk-size contract:** Audio capture callbacks (e.g., CoreAudio/PipeWire/ALSA varying buffer sizes) must pass through a ring buffer / framer that emits exact 256- or 512-sample chunks.
* **No semantic end-of-turn awareness:** Pure acoustic energy/speech detection fires false end-of-utterance cutoffs during mid-thought pauses (e.g., pausing while reading a struct field name or error message). It must be paired with configurable hangover/debounce windows, push-to-talk release signals, or a separate turn-detection heuristic.
* **Acoustic-only false triggers:** Keyboard clicks, mic bumps, or speaker echo (if acoustic echo cancellation is absent during TTS playback) can raise false barge-in events.
* **Licensing & supply-chain posture:** **MIT** for both the model weights and standard ONNX distribution. External weight hashes must still be pinned and verified under Section 17.2 non-Cargo SBOM checks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **MIT**-licensed, ~1–2 MB ONNX artifact with sub-millisecond single-thread CPU inference (`RTF < 0.01`) and ~10–15 MB resident memory including runtime overhead.
* Proven streaming state-tensor design requiring zero Python, cloud round-trips, or GPU memory reservations.
* Runs identically through Sharbh's shared `srx-onnx` (`ort`) or via `sherpa-onnx`'s integrated VAD interface.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Always-on CPU speech gate inside `srx-voice`, keeping GPU/VRAM free for local LLM inference and only waking Parakeet TDT or `whisper.cpp` leases when speech frames clear threshold hysteresis.
* **Shared ONNX Runtime pin:** Executed through Sharbh's single `srx-onnx` crate so `srx-voice`, `srx-index`, and `srx-llm` do not link duplicate ONNX Runtime binaries.
* **Fixed-frame ring buffer & pause debounce:** Captures arbitrary OS audio callback frames into a pre-allocated lock-free ring buffer emitting exact 512-sample / 32 ms 16 kHz frames, paired with configurable start-pad, hangover silence windows, and push-to-talk override so mid-thought coding pauses do not cut off dictation.
* **Out-of-band barge-in integration:** Speech onset transitions emit a high-priority cancellation frame into `srx-voice`'s `tokio` control channel (clean-room equivalent of Pipecat's system frames) to halt TTS playback immediately while ignoring low-confidence transients when AEC is disabled.

### Structural Weaknesses Sharbh Refuses to Inherit
* Running ASR decoders continuously on silence or leaking duplicate ONNX Runtime instances per worker crate.
* Treating raw acoustic silence thresholds as complete semantic turn-completion boundaries without push-to-talk, transcript preview, or debounce controls.
* Unpinned weight downloads at runtime without offline cache paths and SHA-256 verification.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

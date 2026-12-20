# Piper TTS

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [rhasspy/piper](https://github.com/rhasspy/piper)
* **Access & License:** Archived `rhasspy/piper` (**MIT**, read-only Oct 6, 2025); active successor `OHF-Voice/piper1-gpl` (**GPL-3.0-or-later**); embedded `espeak-ng` (**GPL-3.0**); voice weights carry separate dataset-dependent licenses
* **Language / Stack:** C++ and Python `VITS` neural TTS executed via `ONNX Runtime` with embedded `espeak-ng` text-to-phoneme (`G2P`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Piper TTS (`piper1-gpl`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rhasspy/piper` | SPDX `MIT` | release `2023.11.14-2` | stars `11,349` | pushed `2025-08-26` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Piper is a fast, offline CPU-only `VITS` neural text-to-speech (`TTS`) engine designed for edge and single-board hardware via `ONNX Runtime`. Its repository lineage split and relicensed in October 2025 when active maintenance moved under the Open Home Foundation (`OHF-Voice`).

* **Archived `rhasspy/piper` lineage:** Created by Michael Hansen under the Rhasspy project; officially archived read-only on October 6, 2025 (`release 2023.11.14-2`).
* **Active `OHF-Voice/piper1-gpl` successor:** Moved to Open Home Foundation (`Home Assistant` ecosystem) and relicensed under **`GPL-3.0-or-later`** (`pip install piper-tts`).
* **`espeak-ng` `G2P` dependency:** Converts raw text to phoneme IDs via embedded `espeak-ng` (`GPL-3.0`), contaminating even historical `MIT` `rhasspy/piper` builds when linked.
* **`VITS` `ONNX` synthesis:** Runs lightweight quantized `VITS` acoustic models through `ONNX Runtime` on CPU-only hardware with zero cloud dependency.
* **Multi-language voice catalog:** Ships dozens of community-trained voices across languages, each packaged as `.onnx` plus `.onnx.json` metadata.
* **Dataset-dependent weight licenses:** Individual voice checkpoints carry separate model-card terms inherited from their source speech corpora.
* **Wyoming protocol integration:** Powers local smart-home voice replies inside Home Assistant over the `Wyoming` streaming voice protocol.
* **Streaming sentence playback:** Synthesizes sentence-by-sentence chunks so perceived time-to-first-audio stays low on modest CPUs.
* **Simple CLI piping:** Reads text lines from `stdin` and outputs raw PCM or `.wav` files directly to audio players (`aplay`, `sox`).
* **Community maintainer note:** Open Home Foundation notes active reliance on community contributors and sought additional core maintainers for `piper1-gpl`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `piper` binary / `python -m piper` reads text and emits `.wav` or raw PCM streams. |
| TUI | None | No interactive terminal UI. |
| Desktop GUI | None | No first-party desktop app; embedded by third-party voice assistants. |
| IDE | None | No bundled IDE plugin. |
| Web | None | No first-party web UI; third-party Docker wrappers expose HTTP APIs. |
| Mobile | Partial | Community Android/iOS apps embed `ONNX` voices externally; no official app in this repo. |
| Tablet | None | No official tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Voice config flags:** `--model <voice.onnx>`, `--config <voice.onnx.json>`, `--output_file`, `--output_raw`, `--speaker`, `--length_scale`, and `--sentence_silence` tune synthesis speed and prosody.
* **Python package migration:** Modern `pip install piper-tts` pulls from `OHF-Voice/piper1-gpl` (`GPL-3.0-or-later`), not the archived `rhasspy/piper` repo.
* **Ecosystem wrappers:** Widely paired with `Wyoming` (`wyoming-piper`), `Home Assistant`, and local dictation stacks outside Sharbh.
* **License audit trap:** Checking only GitHub's SPDX field on archived `rhasspy/piper` (`MIT`) misses both the `espeak-ng` (`GPL-3.0`) link and the active `GPL-3.0-or-later` successor repo.

---

## Architecture

```mermaid
flowchart LR
  Text["Input Text / Stdin"] --> G2P["espeak-ng G2P (GPL-3.0)"]
  G2P --> IDs["Phoneme ID Sequence"]
  IDs --> ORT["ONNX Runtime (VITS Voice Model)"]
  Cfg["Voice Config (.onnx.json)"] --> ORT
  ORT --> Audio["PCM / WAV Audio Output"]
```

* Because `espeak-ng` (`GPL-3.0`) sits directly inside the synthesis pipeline, even historical `rhasspy/piper` builds fail Sharbh's strict `MIT` linking boundary.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `11,349` GitHub stars, final archived release `2023.11.14-2`, pushed `2025-08-26`, status `ARCHIVED`, SPDX `MIT` (`rhasspy/piper` legacy archive only).
* **CPU edge performance:** Optimized for CPU-only single-board computers (such as Raspberry Pi), delivering fast offline synthesis without GPU VRAM requirements.
* **Benchmark note:** Sharbh has not run local latency or RAM benchmarks on `piper1-gpl` because copyleft licensing excludes it from Sharbh's build graph.

---

## Architectural Trade-offs, Security & User Pain Points

* **Copyleft license incompatibility:** Active `OHF-Voice/piper1-gpl` (`GPL-3.0-or-later`) and embedded `espeak-ng` (`GPL-3.0`) directly violate Sharbh's strict `MIT` core linking and redistribution policy.
* **Archived `MIT` dead end:** Pinning old `rhasspy/piper` leaves Sharbh with unmaintained C++ code since October 2025 while still carrying `espeak-ng` `GPL-3.0`.
* **Fragmented voice weight licensing:** Redistributing checkpoints without auditing individual training-corpus licenses risks commercial or permissive distribution violations.
* **C++/Python runtime footprint:** Requires `ONNX Runtime` plus `espeak-ng` data bundles managed outside Sharbh's pure-Rust Cargo graph.
* **Prosody ceiling:** Lightweight `VITS` models trail newer compact neural TTS models such as `Kokoro-82M` on natural intonation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proven fast CPU-only offline `VITS` synthesis with minimal memory footprint on edge hardware.
* Wide multi-language voice catalog powered by `espeak-ng` rules and simple `.onnx` + `.onnx.json` packaging.
* Useful reference benchmark for offline local TTS startup and streaming UX.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, prebuilt archives, and default installer due to `GPL-3.0-or-later` (`piper1-gpl`), `GPL-3.0` (`espeak-ng`), and archival of `rhasspy/piper`.
* **Permissive pure-Rust replacement:** Runs `Apache-2.0` `Kokoro-82M` ONNX weights inside `srx-voice` via `srx-onnx`, paired strictly with permissive dictionary/rule G2P (zero `espeak-ng` linkage).
* **Optional user-owned external command:** Users who install `piper1-gpl` independently outside Sharbh may configure a personal external stdio command, with zero Sharbh bundling or linking.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `GPL-3.0-or-later` synthesis engine or `GPL-3.0` `espeak-ng` library inside Sharbh's `MIT` binary.
* No dependency on archived, unpatched `rhasspy/piper` C++ code.
* No unverified redistribution of voice weights carrying incompatible corpus licenses.

---

## Primary Sources

* [rhasspy/piper archived GitHub repository](https://github.com/rhasspy/piper)
* [OHF-Voice/piper1-gpl active successor repository](https://github.com/OHF-Voice/piper1-gpl)
* [piper-tts package on PyPI](https://pypi.org/project/piper-tts/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

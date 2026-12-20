# Piper TTS

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [rhasspy/piper](https://github.com/rhasspy/piper)
* **Access & License:** **`GPL-3.0-or-later`** (`OHF-Voice/piper1-gpl`); embedded **`espeak-ng`** is **`GPL-3.0`**; voice model weights carry separate dataset-dependent licenses; legacy `MIT` `rhasspy/piper` archived read-only in late 2025
* **Language / Stack:** C++ / Python VITS neural TTS executed via ONNX Runtime with embedded `espeak-ng` text-to-phoneme (G2P)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Piper TTS (`piper1-gpl`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rhasspy/piper` | SPDX `MIT` | release `2023.11.14-2` | stars `11,349` | pushed `2025-08-26` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Piper is a fast, local CPU-only VITS neural text-to-speech engine built for edge and single-board hardware via ONNX Runtime. It achieves wide multi-language voice coverage by converting input text to phonemes through **`espeak-ng`** before feeding phoneme IDs into VITS ONNX voice models.

Project lineage and licensing changed decisively in late 2025:

* **Legacy `rhasspy/piper` (`MIT`):** Archived and made read-only in late 2025; no longer receives active maintenance or security fixes. Even historically, it depended on **`espeak-ng` (`GPL-3.0`)** for G2P conversion.
* **Active `OHF-Voice/piper1-gpl` (Open Home Foundation):** Relicensed under **`GPL-3.0-or-later`** while retaining the **`espeak-ng` (`GPL-3.0`)** dependency.
* **Voice weights:** Individual voice checkpoints carry separate model-card licenses tied to their training corpora.

---

## Architectural Trade-offs & Limitations

* **Copyleft license incompatibility:** Both active `piper1-gpl` (`GPL-3.0-or-later`) and `espeak-ng` (`GPL-3.0`) conflict with Sharbh's strict `MIT` core linking and redistribution policy.
* **Archived MIT lineage:** Pinning the old `rhasspy/piper` MIT snapshot does not resolve the embedded `espeak-ng` `GPL-3.0` dependency and leaves Sharbh carrying unmaintained C++ code.
* **Exact Rust metrics unverified:** Latency and RAM measurements for `piper1-gpl` under Rust orchestration are unverified because it is excluded from Sharbh's build graph.
* **Licensing & supply-chain posture:** Disqualified for Cargo linking, bundling, or release-archive inclusion.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Very fast local CPU-only VITS synthesis proven on low-power edge devices with no cloud dependency.
* Broad multi-language voice catalog powered by `espeak-ng` G2P rules and community-trained checkpoints.
* Simple ONNX voice-file packaging format that remains a useful reference benchmark for local TTS footprint.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo dependency graph, prebuilt archives, and default installer due to `GPL-3.0-or-later` (`piper1-gpl`) and `GPL-3.0` (`espeak-ng`) copyleft obligations, plus the archival of `rhasspy/piper`.
* **Clean-room permissive replacement:** Sharbh ships local neural TTS using **Apache-2.0** `Kokoro-82M` ONNX weights running inside `srx-voice` via `srx-onnx`, paired exclusively with a permissive dictionary/rule G2P (never linking `espeak-ng`).
* **User-installed subprocess boundary only (if ever requested):** A user who independently installs `piper1-gpl` outside Sharbh can wire an external shell/stdio command in personal config, with zero Sharbh distribution or linking.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding **`GPL-3.0-or-later`** synthesis code or **`GPL-3.0`** `espeak-ng` libraries into an `MIT OR Apache-2.0` desktop ADE binary.
* Depending on the archived, unmaintained `rhasspy/piper` repository without upstream CVE fixes.
* Silently redistributing voice weights whose training-corpus licenses conflict with commercial or permissive distribution.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

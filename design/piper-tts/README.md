# Piper TTS

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Access & License:** **`GPL-3.0-or-later`** (`espeak-ng` GPL-3.0; individual voice models carry dataset-dependent licenses; legacy MIT `rhasspy/piper` archived)
* **Language / Stack:** C++/Python ONNX
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Piper TTS (`piper1-gpl`)**

---

## Core Concepts & Technical Mechanisms

CPU edge TTS.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: C++/Python ONNX.
* Licensing & supply-chain posture: **`GPL-3.0-or-later`** (`espeak-ng` GPL-3.0; individual voice models carry dataset-dependent licenses; legacy MIT `rhasspy/piper` archived).
* Verdict rationale: GPL-3.0-or-later copyleft incompatible with core embedding (superseded by Apache-2.0 Kokoro + permissive G2P).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Notable historical or category capabilities: CPU edge TTS.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** GPL-3.0-or-later copyleft incompatible with core embedding (superseded by Apache-2.0 Kokoro + permissive G2P).
* **No direct integration or bundling:** Sharbh excludes this artifact from its Cargo graph, release archives, and default workflows, providing clean-room pure-Rust alternatives where the underlying workflow belongs in the 16-track vision.

### Structural Weaknesses Sharbh Refuses to Inherit
* License restrictions, deprecation/shutdown status, supply-chain incidents, or incompatible runtimes (**`GPL-3.0-or-later`** (`espeak-ng` GPL-3.0; individual voice models carry dataset-dependent licenses; legacy MIT `rhasspy/piper` archived); C++/Python ONNX).

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

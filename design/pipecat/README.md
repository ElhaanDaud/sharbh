# Pipecat (Daily)

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Access & License:** **BSD-2-Clause**
* **Language / Stack:** Python async pipeline
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Pipecat** (Daily)

---

## Core Concepts & Technical Mechanisms

Out-of-band system control frames canceling TTS playback and stale LLM tasks on barge-in.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python async pipeline.
* Licensing & supply-chain posture: **BSD-2-Clause**.
* Verdict rationale: Implement out-of-band barge-in cancellation frames natively in Rust `tokio` channels without Python (gated by voice control classes).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Out-of-band system control frames canceling TTS playback and stale LLM tasks on barge-in.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Implement out-of-band barge-in cancellation frames natively in Rust `tokio` channels without Python (gated by voice control classes).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**BSD-2-Clause**; Python async pipeline).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

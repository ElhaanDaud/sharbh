# Hex

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** (macOS, Windows, Linux)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Hex** (`anomalyco/hex`)

---

## Core Concepts & Technical Mechanisms

Local cross-platform voice dictation tool (invoked by OpenCode Desktop via `hex-client`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (macOS, Windows, Linux).
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Embed equivalent local dictation workflow directly inside Sharbh's `ade-voice-worker` sharing the host Resource Lease Broker (optional Hex HTTP interop).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Local cross-platform voice dictation tool (invoked by OpenCode Desktop via `hex-client`).

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Embed equivalent local dictation workflow directly inside Sharbh's `ade-voice-worker` sharing the host Resource Lease Broker (optional Hex HTTP interop).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; **Rust** (macOS, Windows, Linux)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

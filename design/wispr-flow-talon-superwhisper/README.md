# Wispr Flow / Talon Voice / Superwhisper

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Access & License:** **Proprietary** SaaS / EULA
* **Language / Stack:** Closed desktop apps (Talon X11-only on Linux)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Wispr Flow / Talon Voice / Superwhisper**

---

## Core Concepts & Technical Mechanisms

Context-aware dictation (Wispr/Superwhisper); deterministic `.talon` voice grammars (Talon).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Closed desktop apps (Talon X11-only on Linux).
* Licensing & supply-chain posture: **Proprietary** SaaS / EULA.
* Verdict rationale: Clean-room reverse-engineer context-aware dictation and declarative Wayland/macOS voice grammars natively in pure Rust with transcript preview and destructive-action gates (zero proprietary code).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Context-aware dictation (Wispr/Superwhisper); deterministic `.talon` voice grammars (Talon).

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer context-aware dictation and declarative Wayland/macOS voice grammars natively in pure Rust with transcript preview and destructive-action gates (zero proprietary code).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** SaaS / EULA; Closed desktop apps (Talon X11-only on Linux)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

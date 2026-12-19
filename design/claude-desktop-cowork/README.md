# Claude Desktop / Cowork

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** **Proprietary** *(Dispatch retired Dec 2026)*
* **Language / Stack:** Electron / macOS VM
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Claude Desktop / Cowork**

---

## Core Concepts & Technical Mechanisms

Desktop agent shell, scheduled dispatch, artifact panes.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Electron / macOS VM.
* Licensing & supply-chain posture: **Proprietary** *(Dispatch retired Dec 2026)*.
* Verdict rationale: Clean-room reverse-engineer desktop agent shell, scheduled task automation, and artifact review panes natively in pure Rust (zero proprietary code).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Desktop agent shell, scheduled dispatch, artifact panes.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer desktop agent shell, scheduled task automation, and artifact review panes natively in pure Rust (zero proprietary code).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** *(Dispatch retired Dec 2026)*; Electron / macOS VM).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

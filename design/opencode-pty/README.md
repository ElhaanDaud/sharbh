# opencode-pty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust Edition 2024 (`0.6.1`, MSRV `1.90`, `portable-pty` + `ghostty-vt`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`opencode-pty`** (`anomalyco/opencode`, `packages/process-daemon/`)

---

## Core Concepts & Technical Mechanisms

Standalone persistent PTY daemon surviving client disconnects and restarts.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust Edition 2024 (`0.6.1`, MSRV `1.90`, `portable-pty` + `ghostty-vt`).
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Reference architecture for Sharbh's crash-isolated `ade-pty-shim` daemon (adding N-1 protocol skew and capability-token auth).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Standalone persistent PTY daemon surviving client disconnects and restarts.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Reference architecture for Sharbh's crash-isolated `ade-pty-shim` daemon (adding N-1 protocol skew and capability-token auth).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; Rust Edition 2024 (`0.6.1`, MSRV `1.90`, `portable-pty` + `ghostty-vt`)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

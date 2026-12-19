# WaveTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Go backend (`wavesrv`, `wsh`), Electron + React/TS, SQLite
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **WaveTerm** (`wavetermdev/waveterm`)

---

## Core Concepts & Technical Mechanisms

Typed modular block workspace (PTY, previews, editor, browser, AI chat); `wsh` ephemeral remote SSH agent.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go backend (`wavesrv`, `wsh`), Electron + React/TS, SQLite.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Build typed workspace blocks, SQLite layout persistence, and Rust SSH helper natively without Electron or Go.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Typed modular block workspace (PTY, previews, editor, browser, AI chat); `wsh` ephemeral remote SSH agent.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build typed workspace blocks, SQLite layout persistence, and Rust SSH helper natively without Electron or Go.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **Apache-2.0**; Go backend (`wavesrv`, `wsh`), Electron + React/TS, SQLite).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

# OpenTUI

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Zig core + Rust, TypeScript, React, Solid bindings
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenTUI** (`anomalyco/opentui`)

---

## Core Concepts & Technical Mechanisms

Terminal UI rendering primitives powering OpenCode's TUI.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Zig core + Rust, TypeScript, React, Solid bindings.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Keep `Ratatui` pure-Rust as Sharbh's SSH/CLI baseline (evaluating OpenTUI layout concepts without adding a mandatory Zig core build dependency).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Terminal UI rendering primitives powering OpenCode's TUI.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Keep `Ratatui` pure-Rust as Sharbh's SSH/CLI baseline (evaluating OpenTUI layout concepts without adding a mandatory Zig core build dependency).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; Zig core + Rust, TypeScript, React, Solid bindings).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

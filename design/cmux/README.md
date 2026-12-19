# cmux

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **GPL-3.0-or-later**
* **Language / Stack:** Swift/AppKit (macOS-only) + `libghostty` + WebKit
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **cmux** (`manaflow-ai/cmux`)

---

## Core Concepts & Technical Mechanisms

Vertical sidebar showing git branch, PR status, cwd, and listening ports; notification rings for blocked agents; scriptable Unix JSON-RPC.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Swift/AppKit (macOS-only) + `libghostty` + WebKit.
* Licensing & supply-chain posture: Open-source, **GPL-3.0-or-later**.
* Verdict rationale: Clean-room reverse-engineer vertical branch/PR/port telemetry sidebar and blocked-agent attention rings cross-platform in pure Rust (zero GPL-3.0 source copied).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Vertical sidebar showing git branch, PR status, cwd, and listening ports; notification rings for blocked agents; scriptable Unix JSON-RPC.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer vertical branch/PR/port telemetry sidebar and blocked-agent attention rings cross-platform in pure Rust (zero GPL-3.0 source copied).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **GPL-3.0-or-later**; Swift/AppKit (macOS-only) + `libghostty` + WebKit).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

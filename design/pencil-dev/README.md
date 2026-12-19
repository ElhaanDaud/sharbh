# Pencil.dev

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Access & License:** **Proprietary** (open `.pen` JSON format)
* **Language / Stack:** Local `.pen` JSON MCP
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Pencil.dev (`pen.dev`)**

---

## Core Concepts & Technical Mechanisms

Git-tracked `.pen` vector JSON with bidirectional agent MCP.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Local `.pen` JSON MCP.
* Licensing & supply-chain posture: **Proprietary** (open `.pen` JSON format).
* Verdict rationale: Support open `.pen` JSON diff/preview/editing natively in Rust while allowing optional external MCP interop.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Git-tracked `.pen` vector JSON with bidirectional agent MCP.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Support open `.pen` JSON diff/preview/editing natively in Rust while allowing optional external MCP interop.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** (open `.pen` JSON format); Local `.pen` JSON MCP).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

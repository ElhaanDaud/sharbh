# Wrath

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`wrathd` daemon + CLI + `wrath-mcp`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Wrath** (`anomalyco/wrath`)

---

## Core Concepts & Technical Mechanisms

Plugin-based local automation hub exposing plugins over CLI and MCP.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`wrathd` daemon + CLI + `wrath-mcp`).
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Study local Rust plugin-hub + MCP daemon layout (smart-home domain excluded).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Plugin-based local automation hub exposing plugins over CLI and MCP.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Study local Rust plugin-hub + MCP daemon layout (smart-home domain excluded).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **Apache-2.0**; **Rust** (`wrathd` daemon + CLI + `wrath-mcp`)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

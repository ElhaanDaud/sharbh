# Cline

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** TypeScript `@cline/sdk` driving IDE/CLI/Kanban
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Cline** (`cline/cline`)

---

## Core Concepts & Technical Mechanisms

Decoupled agent loop surviving IDE restarts; Plan/Act approval modes; checkpoints; dynamic MCP host.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript `@cline/sdk` driving IDE/CLI/Kanban.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Replace TS loop with native Rust `ade-agent-worker` and orthogonal Autonomy×Sandbox×Egress control axes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Decoupled agent loop surviving IDE restarts; Plan/Act approval modes; checkpoints; dynamic MCP host.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Replace TS loop with native Rust `ade-agent-worker` and orthogonal Autonomy×Sandbox×Egress control axes.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **Apache-2.0**; TypeScript `@cline/sdk` driving IDE/CLI/Kanban).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

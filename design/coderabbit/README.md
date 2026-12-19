# CodeRabbit

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** **Proprietary** SaaS/CLI/ext. *(config templates MIT)*
* **Language / Stack:** Cloud + `ast-grep` + linters + code graph
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **CodeRabbit**

---

## Core Concepts & Technical Mechanisms

Deterministic checks + sandboxed agent PR review; local pre-push CLI (`coderabbit review --uncommitted --agent`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Cloud + `ast-grep` + linters + code graph.
* Licensing & supply-chain posture: **Proprietary** SaaS/CLI/ext. *(config templates MIT)*.
* Verdict rationale: Deliver local graph-aware, `ast-grep-core` + adversarial subagent pre-push review natively in `ade-sf-worker` (optional CLI interop for existing seats).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Deterministic checks + sandboxed agent PR review; local pre-push CLI (`coderabbit review --uncommitted --agent`).

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Deliver local graph-aware, `ast-grep-core` + adversarial subagent pre-push review natively in `ade-sf-worker` (optional CLI interop for existing seats).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** SaaS/CLI/ext. *(config templates MIT)*; Cloud + `ast-grep` + linters + code graph).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

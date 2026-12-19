# LangGraph / DeepAgents / DBOS

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Access & License:** **MIT / Apache-2.0** *(LangGraph Platform **Proprietary**)*
* **Language / Stack:** Python / TS
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **LangGraph / DeepAgents / DBOS**

---

## Core Concepts & Technical Mechanisms

Checkpoint graphs, virtual FS offloading, DB-transactional step checkpointing.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python / TS.
* Licensing & supply-chain posture: **MIT / Apache-2.0** *(LangGraph Platform **Proprietary**)*.
* Verdict rationale: Transactional SQLite checkpoints built natively in Rust `ade-kernel`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Checkpoint graphs, virtual FS offloading, DB-transactional step checkpointing.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Transactional SQLite checkpoints built natively in Rust `ade-kernel`.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**MIT / Apache-2.0** *(LangGraph Platform **Proprietary**)*; Python / TS).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

# TabbyML

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Core **Apache-2.0**; `ee/` **Proprietary**
* **Language / Stack:** **Rust** (Tokio, SQLite, Tree-sitter, Tantivy) + TS UI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **TabbyML** (`TabbyML/tabby`)

---

## Core Concepts & Technical Mechanisms

Local FIM completion + Rust repo indexing.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (Tokio, SQLite, Tree-sitter, Tantivy) + TS UI.
* Licensing & supply-chain posture: Core **Apache-2.0**; `ee/` **Proprietary**.
* Verdict rationale: Native Rust FIM + `ade-index-worker` without separate server or `ee/`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Local FIM completion + Rust repo indexing.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Native Rust FIM + `ade-index-worker` without separate server or `ee/`.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Core **Apache-2.0**; `ee/` **Proprietary**; **Rust** (Tokio, SQLite, Tree-sitter, Tantivy) + TS UI).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

# Atuin Desktop

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** **Apache-2.0** *(archived Sep 30, 2026)*
* **Language / Stack:** **Rust** execution core (Tauri) + TS
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Atuin Desktop** (`atuinsh/desktop`)

---

## Core Concepts & Technical Mechanisms

Local-first executable Markdown runbooks (shell, SQL, HTTP, metrics).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** execution core (Tauri) + TS.
* Licensing & supply-chain posture: **Apache-2.0** *(archived Sep 30, 2026)*.
* Verdict rationale: Native typed executable runbook blocks inside Sharbh workspace.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Local-first executable Markdown runbooks (shell, SQL, HTTP, metrics).

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Native typed executable runbook blocks inside Sharbh workspace.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Apache-2.0** *(archived Sep 30, 2026)*; **Rust** execution core (Tauri) + TS).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

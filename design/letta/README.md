# Letta (fka MemGPT)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Python
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Letta** (fka MemGPT)

---

## Core Concepts & Technical Mechanisms

OS-inspired tiered memory (core/recall/archival) self-edited via tools.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python.
* Licensing & supply-chain posture: **Apache-2.0**.
* Verdict rationale: Self-editable core/archival memory tools built natively over SQLite + `TrustRank` lattice.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: OS-inspired tiered memory (core/recall/archival) self-edited via tools.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Self-editable core/archival memory tools built natively over SQLite + `TrustRank` lattice.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Apache-2.0**; Python).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

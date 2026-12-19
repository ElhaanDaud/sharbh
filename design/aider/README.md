# Aider

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **Apache-2.0** *(slowed cadence)*
* **Language / Stack:** Python (3.10–3.12)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Aider** (`Aider-AI/aider`)

---

## Core Concepts & Technical Mechanisms

Tree-sitter **PageRank repo-map**; model-tuned edit formats (`diff`, `diff-fenced`, `udiff`, `whole`); deterministic prompt-cache prefix ordering.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python (3.10–3.12).
* Licensing & supply-chain posture: Open-source, **Apache-2.0** *(slowed cadence)*.
* Verdict rationale: Implement PageRank repo-map, patch parsers, and cache-ordered prompt layout natively in Rust (`ade-index-worker`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Tree-sitter **PageRank repo-map**; model-tuned edit formats (`diff`, `diff-fenced`, `udiff`, `whole`); deterministic prompt-cache prefix ordering.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Implement PageRank repo-map, patch parsers, and cache-ordered prompt layout natively in Rust (`ade-index-worker`).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **Apache-2.0** *(slowed cadence)*; Python (3.10–3.12)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

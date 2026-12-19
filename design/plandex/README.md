# Plandex

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **MIT** *(Cloud wound down Oct 2025)*
* **Language / Stack:** Go + Docker/PostgreSQL
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Plandex** (`plandex-ai/plandex`)

---

## Core Concepts & Technical Mechanisms

Tree-sitter maps (30+ langs); cumulative diff review sandbox quarantining multi-file edits for branching/selective apply.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go + Docker/PostgreSQL.
* Licensing & supply-chain posture: Open-source, **MIT** *(Cloud wound down Oct 2025)*.
* Verdict rationale: Build cumulative diff staging sandbox natively in Rust without Go or Postgres.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Tree-sitter maps (30+ langs); cumulative diff review sandbox quarantining multi-file edits for branching/selective apply.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build cumulative diff staging sandbox natively in Rust without Go or Postgres.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT** *(Cloud wound down Oct 2025)*; Go + Docker/PostgreSQL).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

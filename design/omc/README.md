# OMC

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TS/CLI wrapper
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMC (`oh-my-claudecode`)**

---

## Core Concepts & Technical Mechanisms

`team-plan -> team-exec -> team-verify` staged multi-agent loop.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS/CLI wrapper.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Compile staged team-verify state machine into Rust Task DAG IR.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: `team-plan -> team-exec -> team-verify` staged multi-agent loop.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Compile staged team-verify state machine into Rust Task DAG IR.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; TS/CLI wrapper).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

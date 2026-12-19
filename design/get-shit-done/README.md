# Get Shit Done

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Markdown + `.planning/` disk state + subagents
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Get Shit Done (`get-shit-done` / `gsd-2`)**

---

## Core Concepts & Technical Mechanisms

Prevents >30–50% context rot via Thin Orchestrator + Fresh Subagent Waves (`STATE.md`, `{phase}-PLAN.md` YAML `wave`/`depends_on` DAGs, goal-backward checks).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Markdown + `.planning/` disk state + subagents.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Compile wave DAGs and fresh-subagent isolation deterministically inside Sharbh's Rust Task DAG IR.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Prevents >30–50% context rot via Thin Orchestrator + Fresh Subagent Waves (`STATE.md`, `{phase}-PLAN.md` YAML `wave`/`depends_on` DAGs, goal-backward checks).

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Compile wave DAGs and fresh-subagent isolation deterministically inside Sharbh's Rust Task DAG IR.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; Markdown + `.planning/` disk state + subagents).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

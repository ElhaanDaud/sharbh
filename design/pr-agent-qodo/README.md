# PR-Agent / Qodo

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Access & License:** Community **MIT** *(history: Apache->AGPL->MIT)*; Qodo **Proprietary**
* **Language / Stack:** Python CLI + SaaS
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **PR-Agent / Qodo** (`The-PR-Agent/pr-agent`)

---

## Core Concepts & Technical Mechanisms

Automated PR descriptions, diff review, test gen, org rules compliance.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Python CLI + SaaS.
* Licensing & supply-chain posture: Community **MIT** *(history: Apache->AGPL->MIT)*; Qodo **Proprietary**.
* Verdict rationale: Native `ade-sf-worker` + `ChangeId` provenance generates diffs/summaries/reviews locally with zero Python or SaaS.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Automated PR descriptions, diff review, test gen, org rules compliance.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Native `ade-sf-worker` + `ChangeId` provenance generates diffs/summaries/reviews locally with zero Python or SaaS.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Community **MIT** *(history: Apache->AGPL->MIT)*; Qodo **Proprietary**; Python CLI + SaaS).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

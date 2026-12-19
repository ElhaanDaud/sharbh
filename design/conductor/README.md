# Conductor

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** **Proprietary** *(Meta acq. Nov 2026)*
* **Language / Stack:** Swift / AVF VM
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Conductor**

---

## Core Concepts & Technical Mechanisms

`VirtioFS` VM isolation with egress allowlists.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Swift / AVF VM.
* Licensing & supply-chain posture: **Proprietary** *(Meta acq. Nov 2026)*.
* Verdict rationale: Clean-room reverse-engineer VM-per-workspace isolation and egress allowlists cross-platform in pure Rust over `SandboxProvider` (zero proprietary Swift code).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: `VirtioFS` VM isolation with egress allowlists.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer VM-per-workspace isolation and egress allowlists cross-platform in pure Rust over `SandboxProvider` (zero proprietary Swift code).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** *(Meta acq. Nov 2026)*; Swift / AVF VM).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

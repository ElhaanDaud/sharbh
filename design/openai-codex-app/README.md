# OpenAI Codex App

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** **Proprietary** Electron app
* **Language / Stack:** Electron desktop wrapping `openai/codex` CLI (`codex-rs`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenAI Codex App**

---

## Core Concepts & Technical Mechanisms

Parallel worktree threads, diff/test/PR review, OS sandbox policies, cloud handoff.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Electron desktop wrapping `openai/codex` CLI (`codex-rs`).
* Licensing & supply-chain posture: **Proprietary** Electron app.
* Verdict rationale: Clean-room reverse-engineer parallel worktree thread UI, review workflows, and cloud handoff natively in pure Rust (zero proprietary Electron shell; `codex` CLI tracked in Section 4).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Parallel worktree threads, diff/test/PR review, OS sandbox policies, cloud handoff.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer parallel worktree thread UI, review workflows, and cloud handoff natively in pure Rust (zero proprietary Electron shell; `codex` CLI tracked in Section 4).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** Electron app; Electron desktop wrapping `openai/codex` CLI (`codex-rs`)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

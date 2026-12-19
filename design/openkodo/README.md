# OpenKodo

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Desktop **MIT**; gateway **Commercial** (`api.openkodo.dev`)
* **Language / Stack:** Forked desktop agent IDE + multi-model gateway
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenKodo** (`OpenKodo/openkodo`, `openkodo.ai`)

---

## Core Concepts & Technical Mechanisms

Parallel agents in isolated Git worktrees alongside editor, terminal mux, and live diffs.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Forked desktop agent IDE + multi-model gateway.
* Licensing & supply-chain posture: Desktop **MIT**; gateway **Commercial** (`api.openkodo.dev`).
* Verdict rationale: Build unified worktree-IDE layout and local-first multi-model routing natively without commercial gateway lock-in.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Parallel agents in isolated Git worktrees alongside editor, terminal mux, and live diffs.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build unified worktree-IDE layout and local-first multi-model routing natively without commercial gateway lock-in.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Desktop **MIT**; gateway **Commercial** (`api.openkodo.dev`); Forked desktop agent IDE + multi-model gateway).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

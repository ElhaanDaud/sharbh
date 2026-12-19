# OMX

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TS/CLI wrapper + `.omx/` state dir
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMX (`oh-my-codex`)**

---

## Core Concepts & Technical Mechanisms

Live HUD telemetry, `.omx/` persistent project memory, parallel worktree workers.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TS/CLI wrapper + `.omx/` state dir.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Native HUD telemetry + `.omx/` importer into `.ade/` repo layout.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Live HUD telemetry, `.omx/` persistent project memory, parallel worktree workers.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Native HUD telemetry + `.omx/` importer into `.ade/` repo layout.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; TS/CLI wrapper + `.omx/` state dir).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

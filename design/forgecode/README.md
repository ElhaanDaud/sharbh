# ForgeCode

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** workspace (`forge_domain`/`services`/`infra`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ForgeCode** (`tailcallhq/forgecode`)

---

## Core Concepts & Technical Mechanisms

Layered Rust workspace; `task` subagent resume; compaction + doom-loop detection; worktree sandbox; `forge_snaps` undo.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** workspace (`forge_domain`/`services`/`infra`).
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Deliver layered Rust architecture, doom-loop detection, and snapshots behind `Cedar` policies and `HolisticCheckpoint`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Layered Rust workspace; `task` subagent resume; compaction + doom-loop detection; worktree sandbox; `forge_snaps` undo.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Deliver layered Rust architecture, doom-loop detection, and snapshots behind `Cedar` policies and `HolisticCheckpoint`.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **Apache-2.0**; **Rust** workspace (`forge_domain`/`services`/`infra`)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

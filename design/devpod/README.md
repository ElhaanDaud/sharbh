# DevPod

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Access & License:** Open-source, **MPL-2.0** *(stalled mid-2025)*
* **Language / Stack:** Go CLI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **DevPod** (`loft-sh/devpod`)

---

## Core Concepts & Technical Mechanisms

Client-only DevContainer orchestration over Docker/SSH/K8s.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go CLI.
* Licensing & supply-chain posture: Open-source, **MPL-2.0** *(stalled mid-2025)*.
* Verdict rationale: Implement `devcontainer.json` provider traits natively in Rust without MPL-2.0 Go code (or invoke standard `devcontainer` CLI).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Client-only DevContainer orchestration over Docker/SSH/K8s.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Implement `devcontainer.json` provider traits natively in Rust without MPL-2.0 Go code (or invoke standard `devcontainer` CLI).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MPL-2.0** *(stalled mid-2025)*; Go CLI).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

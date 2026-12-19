# GitButler

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** Source-available **`FSL-1.1-MIT`**
* **Language / Stack:** Rust / Tauri / Svelte
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **GitButler**

---

## Core Concepts & Technical Mechanisms

Virtual branch lanes inside one working directory.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust / Tauri / Svelte.
* Licensing & supply-chain posture: Source-available **`FSL-1.1-MIT`**.
* Verdict rationale: Clean-room reverse-engineer virtual branch lane UX natively atop `git`/`jj` CLI in `ade-vcs` (zero FSL-1.1-MIT source copied).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Virtual branch lanes inside one working directory.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer virtual branch lane UX natively atop `git`/`jj` CLI in `ade-vcs` (zero FSL-1.1-MIT source copied).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Source-available **`FSL-1.1-MIT`**; Rust / Tauri / Svelte).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

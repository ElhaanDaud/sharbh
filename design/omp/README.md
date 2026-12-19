# OMP / Oh-My-Pi

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **MIT** (`cargo-deny` enforced)
* **Language / Stack:** ~80k LOC **Rust** core + TS/Bun (Stencil Labs)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMP / Oh-My-Pi** (`can1357/oh-my-pi`)

---

## Core Concepts & Technical Mechanisms

Wires **LSP** ops into edits (symbol renames propagate references), **DAP** hooks, **hash-anchored edits**, subagents, persistent kernels, 60+ providers.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: ~80k LOC **Rust** core + TS/Bun (Stencil Labs).
* Licensing & supply-chain posture: Open-source, **MIT** (`cargo-deny` enforced).
* Verdict rationale: Implement hash-anchored edits and LSP/DAP tool wrappers natively in pure Rust with zero TS/Bun dependency.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Wires **LSP** ops into edits (symbol renames propagate references), **DAP** hooks, **hash-anchored edits**, subagents, persistent kernels, 60+ providers.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Implement hash-anchored edits and LSP/DAP tool wrappers natively in pure Rust with zero TS/Bun dependency.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT** (`cargo-deny` enforced); ~80k LOC **Rust** core + TS/Bun (Stencil Labs)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

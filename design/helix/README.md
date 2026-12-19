# Helix

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** Open-source, **MPL-2.0**
* **Language / Stack:** Rust TUI (`helix-core`, `helix-view`, `helix-lsp`), Tree-sitter, Steel branch
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Helix** (`helix-editor/helix`)

---

## Core Concepts & Technical Mechanisms

Rope buffer + multi-selection modal editing; integrated Tree-sitter and LSP.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust TUI (`helix-core`, `helix-view`, `helix-lsp`), Tree-sitter, Steel branch.
* Licensing & supply-chain posture: Open-source, **MPL-2.0**.
* Verdict rationale: Exclude MPL-2.0 `helix-core`; build multi-selection transactions natively atop MIT `ropey`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Rope buffer + multi-selection modal editing; integrated Tree-sitter and LSP.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Exclude MPL-2.0 `helix-core`; build multi-selection transactions natively atop MIT `ropey`.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MPL-2.0**; Rust TUI (`helix-core`, `helix-view`, `helix-lsp`), Tree-sitter, Steel branch).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

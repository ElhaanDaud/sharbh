# VS Code Copilot Agent Mode

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** Extension **MIT**; VS Code binary & cloud **Proprietary**
* **Language / Stack:** TypeScript/Electron + MCP
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **VS Code Copilot Agent Mode** (`microsoft/vscode-copilot-chat`)

---

## Core Concepts & Technical Mechanisms

Unified Ask/Edit/Agent tool loop with lint/build self-correction and MCP discovery.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript/Electron + MCP.
* Licensing & supply-chain posture: Extension **MIT**; VS Code binary & cloud **Proprietary**.
* Verdict rationale: Build native Ask/Edit/Agent loop directly tied to LSP diagnostics, `ast-grep-core`, and Tier 0 verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Unified Ask/Edit/Agent tool loop with lint/build self-correction and MCP discovery.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build native Ask/Edit/Agent loop directly tied to LSP diagnostics, `ast-grep-core`, and Tier 0 verification.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Extension **MIT**; VS Code binary & cloud **Proprietary**; TypeScript/Electron + MCP).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

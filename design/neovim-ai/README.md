# Neovim AI

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Lua (+ Rust/Python helpers), Tree-sitter, LSP
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Neovim AI (`avante.nvim`, `codecompanion.nvim`)**

---

## Core Concepts & Technical Mechanisms

Hunk-level unified diff apply/reject; ACP/MCP adapter boundary.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Lua (+ Rust/Python helpers), Tree-sitter, LSP.
* Licensing & supply-chain posture: Open-source, **Apache-2.0**.
* Verdict rationale: Deliver hunk-level diff UX and clean ACP/MCP ports natively in Rust.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Hunk-level unified diff apply/reject; ACP/MCP adapter boundary.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Deliver hunk-level diff UX and clean ACP/MCP ports natively in Rust.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **Apache-2.0**; Lua (+ Rust/Python helpers), Tree-sitter, LSP).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

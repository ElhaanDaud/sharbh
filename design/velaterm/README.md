# VelaTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Tauri 2 + Rust (`portable-pty`, `rusqlite`) + React/TS (`@xterm/xterm`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **VelaTerm** (`vlinx-io/VelaTerm`)

---

## Core Concepts & Technical Mechanisms

Hierarchical project/group/session tree; cross-session IPC commands (`vspawn`, `vtell`, `vsearch`, `vkb`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Tauri 2 + Rust (`portable-pty`, `rusqlite`) + React/TS (`@xterm/xterm`).
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Replace Tauri webview/`xterm.js` with native GPU/TUI panes and Unix-socket cross-session IPC inside `ade-daemon`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Hierarchical project/group/session tree; cross-session IPC commands (`vspawn`, `vtell`, `vsearch`, `vkb`).

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Replace Tauri webview/`xterm.js` with native GPU/TUI panes and Unix-socket cross-session IPC inside `ade-daemon`.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; Tauri 2 + Rust (`portable-pty`, `rusqlite`) + React/TS (`@xterm/xterm`)).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

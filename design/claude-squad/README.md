# Claude Squad

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **AGPL-3.0**
* **Language / Stack:** Go TUI wrapping `tmux` + `git`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Claude Squad** (`smtg-ai/claude-squad`)

---

## Core Concepts & Technical Mechanisms

Multi-agent dashboard isolating each CLI agent in a `tmux` session and `git worktree`.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go TUI wrapping `tmux` + `git`.
* Licensing & supply-chain posture: Open-source, **AGPL-3.0**.
* Verdict rationale: Clean-room reverse-engineer multi-agent worktree dashboard natively atop `ade-pty-shim` and `ade-kernel` (zero AGPL-3.0 source or `tmux` dependency).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Multi-agent dashboard isolating each CLI agent in a `tmux` session and `git worktree`.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Clean-room reverse-engineer multi-agent worktree dashboard natively atop `ade-pty-shim` and `ade-kernel` (zero AGPL-3.0 source or `tmux` dependency).
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **AGPL-3.0**; Go TUI wrapping `tmux` + `git`).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

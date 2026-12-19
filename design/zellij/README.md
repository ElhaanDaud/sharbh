# Zellij

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust, Tokio, Wasmtime (WASI), Protobuf IPC
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Zellij** (`zellij-org/zellij`)

---

## Core Concepts & Technical Mechanisms

Decoupled client-server session persistence; sandboxed WASI plugin ABI (`zellij-tile`); declarative layouts; floating panes.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Rust, Tokio, Wasmtime (WASI), Protobuf IPC.
* Licensing & supply-chain posture: Open-source, **MIT**.
* Verdict rationale: Deliver session persistence and `WASI 0.3` panes inside `ade-pty-shim` + `ade-wasm-worker` without nested terminal-inside-terminal keybind conflicts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Decoupled client-server session persistence; sandboxed WASI plugin ABI (`zellij-tile`); declarative layouts; floating panes.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Deliver session persistence and `WASI 0.3` panes inside `ade-pty-shim` + `ade-wasm-worker` without nested terminal-inside-terminal keybind conflicts.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT**; Rust, Tokio, Wasmtime (WASI), Protobuf IPC).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

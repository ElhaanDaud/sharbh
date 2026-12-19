# Rex (Superlogical)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** **Proprietary** (free binary, embeds MIT `libghostty`; wire protocol undisclosed)
* **Language / Stack:** Go daemon/CLI, Zig (`libghostty`), Swift, Odin
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Rex** (Superlogical)

---

## Core Concepts & Technical Mechanisms

Persistent client-server multiplexer surviving disconnects/sleep; SSH/Tailscale handoff; **OSC 7501** (program status) and **OSC 7577** (resume).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go daemon/CLI, Zig (`libghostty`), Swift, Odin.
* Licensing & supply-chain posture: **Proprietary** (free binary, embeds MIT `libghostty`; wire protocol undisclosed).
* Verdict rationale: Build crash-isolated Rust `ade-pty-shim` implementing public OSC 7501/7577 and native disconnect survival without Go or closed wire protocols.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Persistent client-server multiplexer surviving disconnects/sleep; SSH/Tailscale handoff; **OSC 7501** (program status) and **OSC 7577** (resume).

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build crash-isolated Rust `ade-pty-shim` implementing public OSC 7501/7577 and native disconnect survival without Go or closed wire protocols.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (**Proprietary** (free binary, embeds MIT `libghostty`; wire protocol undisclosed); Go daemon/CLI, Zig (`libghostty`), Swift, Odin).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

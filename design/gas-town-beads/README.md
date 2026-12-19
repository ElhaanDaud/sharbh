# Gas Town / Beads

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **MIT** (embedded Dolt **Apache-2.0**)
* **Language / Stack:** Go, Embedded Dolt, `tmux`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Gas Town / Beads** (`gastownhall/gastown`, `beads`)

---

## Core Concepts & Technical Mechanisms

**Beads (`bd`)**: dependency-graph issue/memory plane. **Gas Town (`gt`)**: *Mayor* coordinator, *Witness* watchdog, *Polecats* workers, *Refinery* sequential merge queue.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Go, Embedded Dolt, `tmux`.
* Licensing & supply-chain posture: Open-source, **MIT** (embedded Dolt **Apache-2.0**).
* Verdict rationale: Build dependency-graph store, lifecycle watchdog, and sequential Refinery merge queue in Rust/SQLite without Go, Dolt, or `tmux`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: **Beads (`bd`)**: dependency-graph issue/memory plane. **Gas Town (`gt`)**: *Mayor* coordinator, *Witness* watchdog, *Polecats* workers, *Refinery* sequential merge queue.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build dependency-graph store, lifecycle watchdog, and sequential Refinery merge queue in Rust/SQLite without Go, Dolt, or `tmux`.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT** (embedded Dolt **Apache-2.0**); Go, Embedded Dolt, `tmux`).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

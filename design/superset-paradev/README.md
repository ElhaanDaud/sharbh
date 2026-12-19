# Superset / Paradev

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **MIT** *(relicensed Nov 2026)*
* **Language / Stack:** TypeScript, Bun, Electron, tRPC, Postgres/Neon + Redis
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Superset / Paradev** (`ParadevAI/Paradev`)

---

## Core Concepts & Technical Mechanisms

Parallel CLI agent worktrees; decoupled terminal daemon over Unix sockets surviving UI crashes; diff review and port forwarding.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: TypeScript, Bun, Electron, tRPC, Postgres/Neon + Redis.
* Licensing & supply-chain posture: Open-source, **MIT** *(relicensed Nov 2026)*.
* Verdict rationale: Build crash-isolated `ade-pty-shim` and worktree port forwarding natively in Rust/SQLite without Electron, Bun, Postgres, or Redis.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides notable capabilities in its category: Parallel CLI agent worktrees; decoupled terminal daemon over Unix sockets surviving UI crashes; diff review and port forwarding.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust replacement:** Build crash-isolated `ade-pty-shim` and worktree port forwarding natively in Rust/SQLite without Electron, Bun, Postgres, or Redis.
* **Unified kernel & surface:** Sharbh delivers these workflows inside the single `<50 MB` idle `ade-daemon`, crash-isolated `ade-pty-shim`, and disposable worker topology without stacking separate Electron/Node/Python runtimes.
* **Security & verification by default:** Enforces Z3-analyzable `Cedar` policies, OS-level sandboxing (`Landlock`/microVM), host credential-injecting egress proxies, and `VerificationEnvelope` gates.

### Structural Weaknesses Sharbh Refuses to Inherit
* Licensing, runtime footprint, or architectural boundaries documented above (Open-source, **MIT** *(relicensed Nov 2026)*; TypeScript, Bun, Electron, tRPC, Postgres/Neon + Redis).
* Sharbh performs clean-room design from public specs and observable behavior — zero incompatible source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

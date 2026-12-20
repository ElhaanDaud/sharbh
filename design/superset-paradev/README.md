# Superset / Paradev (`ParadevAI/Paradev`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **MIT** *(formerly `superset-sh/superset` under ELv2; renamed to Paradev in October 2026 and relicensed to MIT on November 4, 2026)*
* **Language / Stack:** TypeScript monorepo (Bun, Turborepo), Electron desktop shell (macOS primary; experimental Linux AppImage; planned Windows), React + Vite, tRPC, Drizzle ORM + Neon / PostgreSQL (local dev uses Docker Postgres + Redis), TypeScript SDK (`@superset_sh/sdk`), CLI, and MCP server
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Superset / Paradev** (`ParadevAI/Paradev`, formerly `superset-sh/superset`)

---

## Core Concepts & Technical Mechanisms

### Crash-Resilient Decoupled Terminal Daemon
* Orchestrates parallel CLI coding agents (Claude Code, Codex, OpenCode, Cursor Agent, Aider) in isolated Git worktrees while hosting live PTY processes inside a **decoupled terminal daemon over Unix domain sockets**.
* Decoupling PTY ownership from the Electron renderer ensures active long-running agent sessions survive desktop UI crashes, reloads, and upgrades.

### Worktree Port Forwarding & Review Surface
* Provides a unified diff/review viewer per worktree, built-in local port forwarding so multiple parallel worktree dev servers do not collide on fixed ports, MCP integration, and one-click handoff to external IDEs.
* Ships an SDK (`@superset_sh/sdk`), CLI, and MCP server for external scripting.

---

## Architectural Trade-offs & Limitations

* **Heavy runtime and service dependency stack:** Combines Electron, Bun, React, tRPC, and Drizzle ORM targeting **PostgreSQL/Neon + Redis** (via Docker locally), creating substantial idle RAM consumption and offline/local-first friction compared to embedded SQLite.
* **IPC congestion and native-addon fragility:** High-frequency terminal output streams saturate Electron/tRPC JSON serialization boundaries; Bun exhibits compatibility edge cases with native C++ addons (`node-pty`, SQLite bindings) during cross-platform packaging.
* **Cross-platform gap:** macOS is primary while Linux relies on experimental AppImages and Windows remains planned.
* **No local sequential merge queue or OS sandbox lattice:** Lacks a first-party Refinery verify-before-merge queue, `Cedar` authorization policy, or kernel-level `Landlock`/microVM isolation around spawned worktree agents.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Newly permissive MIT license (Nov 2026) validates the decoupled Unix-socket PTY daemon pattern so UI restarts never kill live agent terminals.
* Solves a real multi-worktree developer friction point with built-in port forwarding and unified per-worktree diff inspection.

### How Sharbh Outperforms or Uses It
* **Single pure-Rust `srx-pty` daemon:** Replaces the Electron + Bun + `node-pty` + tRPC stack with a standalone pure-Rust `srx-pty` (`<15 MB` base RSS, `<50 ms` start, `portable-pty` + `alacritty_terminal`, `prepareHandover` causal-freeze handovers, N-1 `proto_minor` skew tolerance) communicating over compact framed Unix-socket RPC with `SO_PEERCRED`/`LOCAL_PEERCRED` and capability-token auth.
* **Embedded SQLite WAL instead of Postgres/Neon + Redis:** Eliminates Docker Postgres and Redis dependencies entirely — all Task DAG IR state, single-lease claiming, worktree port-allocation leases, and `EventBus` messages live locally in `srx-kernel.db` with zero network or container prerequisites offline.
* **Native macOS/Linux parity + host egress proxy:** Delivers uniform Linux and macOS support (plus `Ratatui` TUI over SSH), per-worktree port allocation integrated with the Resource Lease Broker, and `srx-sandbox` (`Landlock`/`seccomp`/microVM) confinement.

### Structural Weaknesses Sharbh Refuses to Inherit
* Electron + Bun + tRPC serialization overhead and native-addon ABI rebuild issues.
* Requiring Docker PostgreSQL/Neon and Redis for a local-first single-developer workspace.
* macOS-centric desktop packaging with experimental Linux parity and zero fail-closed `Cedar` policy or blind holdout gating.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 18.1, 19)
* Upstream status note: `ParadevAI/Paradev` operates as an active MIT multi-agent orchestrator (formerly `superset-sh/superset`).
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

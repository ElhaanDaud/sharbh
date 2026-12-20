# Vibe Kanban (`BloopAI/vibe-kanban`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Rust backend (`Cargo.toml`, Tokio, Axum REST/WebSocket server, `git2`, SQLite with append-only raw agent logs offloaded to filesystem files, `ts-rs` Rust-to-TS typegen) + Node.js (>=20) and React/TypeScript frontend (`pnpm`, distributed via `npx vibe-kanban` or self-hosted)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Vibe Kanban** (`BloopAI/vibe-kanban`)

---

## Core Concepts & Technical Mechanisms

### Kanban Task Dispatch & Per-Task Git Worktrees
* Organizes coding tasks across *To Do / In Progress / In Review / Done* columns, automatically provisioning an isolated Git worktree and branch for each dispatched card.
* Wraps 10+ external CLI coding agents (Claude Code, Codex, Gemini CLI, Copilot, Cursor, OpenCode, Aider, Qwen Code) behind Rust executors in `crates/executors`.
* Generates synchronized TypeScript API contracts from Rust structs via `ts-rs`, driving live transcript inspection, inline diff comments, dev-server previews/emulation, and PR creation.

### Log Offloading for Write-Contention Relief
* Initially persisted raw streaming agent logs inside SQLite; concurrent multi-agent write contention forced moving append-only logs onto flat filesystem files while retaining relational task metadata in SQLite.

### Surfaces and Unofficial / Power-User Variations

* **Web and Desktop:** Both Web and Desktop apps present a visual Kanban board across 10+ CLI engines.
* **Per-Task Workspace:** Each card opens an isolated branch, terminal pane, and live dev server.
* **Review Controls:** Users inspect side-by-side diffs and add inline comments inside each task view.
* **Browser Preview:** A built-in browser preview includes device emulation for mobile and desktop viewports.

---

## Architectural Trade-offs & Limitations

* **Hardcoded executor compilation:** Adding a custom CLI agent historically required modifying Rust source inside `crates/executors` and recompiling rather than plugging in an ACP/MCP adapter dynamically.
* **SQLite write contention under fan-out:** Unbounded concurrent agent log appends stalled single-writer SQLite transactions until offloaded to unindexed flat files.
* **Node.js + React browser UI footprint:** Requires Node.js (>=20) and a React frontend (`npx vibe-kanban`), consuming browser renderer RAM and exposing a local HTTP/WebSocket surface rather than an authenticated Unix-socket desktop/TUI shell.
* **Worktree bootstrap gaps & single-user schema:** Isolated worktrees miss `.env`, `node_modules`, and gitignored configs without manual setup hooks; the data model assumes a single local developer with no RBAC, multi-lease claiming, or cryptographic audit trail.
* **No `git2` SHA-256 / `reftable` parity:** Using `git2` (`libgit2`) inherits C FFI build coupling and lags `git`/`jj` CLI semantics on Git 3.0 `reftable` and SHA-256 repositories.
* **Upstream status (April 2026):** Upstream moved `BloopAI/vibe-kanban` to rest and maintenance mode in April 2026. Do not rely on active upstream updates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Apache-2.0 Rust/Tokio/Axum backend validating that a local Kanban control plane can supervise parallel CLI agents in isolated worktrees.
* Practical operational lesson in separating append-only agent logs onto disk from transactional SQLite task metadata, plus inline diff-comment review UX.

### How Sharbh Outperforms or Uses It
* **Native Rust UI + single `srxd`:** Replaces the Node.js/React/Axum HTTP stack with in-process `srx-ui` (GPU desktop candidate or `Ratatui` TUI baseline) speaking authenticated Unix-socket RPC (`SO_PEERCRED` / `LOCAL_PEERCRED` + per-launch capability tokens) to `srxd` (`<50 MB` idle RSS).
* **Open executor plane instead of hardcoded `crates/executors`:** Primary execution runs natively in pure-Rust `srx-agent`; optional third-party CLIs attach dynamically over stdio **ACP** without recompiling the daemon.
* **Checksums, single-lease rules, and `srx-vcs`:** Keeps the metadata and log split. Writes checksummed logs to flat disk files. Stores task DAG IR and single-lease locks in WAL `srx-kernel.db`. Enforces `idempotency_key`, `request_sha256`, and `UNIQUE WHERE released_at IS NULL` rules. Stores events in append-only `srx-audit.db`. Replaces `git2` writes with `git`/`jj` CLI (`GIT_CONFIG_NOSYSTEM=1`, empty hooks path). Uses `gix 0.90/0.91` (`default-features=false`) for Git 3.0 read paths (`Repo<Sha1>`, `Repo<Sha256>`). Uses APFS `clonefile` and Linux `FICLONE` for CoW worktrees.
* **Refinery merge queue & `Cedar` policy:** Adds sequential verify-before-merge gating, `srx-oracle` blind holdouts, OS sandboxing (`Landlock`/`seccomp`/microVM), and host credential-injecting egress proxies.

### Structural Weaknesses Sharbh Refuses to Inherit
* Hardcoded Rust executor tables that require forking to integrate new external agents.
* Unauthenticated localhost HTTP/WebSocket control planes paired with Node.js/React packaging and `npx` supply-chain exposure.
* `libgit2` C FFI write paths incompatible with `reftable` and Git 3.0 OID formats.
* Single-writer SQLite stalls caused by mixing raw streaming logs with transactional orchestration state.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

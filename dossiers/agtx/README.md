# agtx (`fynnfluegge/agtx`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [fynnfluegge/agtx](https://github.com/fynnfluegge/agtx)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Rust TUI (~94% of codebase), SQLite (`~/.config/agtx/`), dedicated `tmux` server (`agtx server tmux`), built-in stdio MCP server (`agtx mcp-serve`), optional QR-paired mobile monitoring web app over Wi-Fi/Tailscale
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **agtx** (`fynnfluegge/agtx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fynnfluegge/agtx` | SPDX `Apache-2.0` | release `v1.0.7` | stars `1,770` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### SQLite Kanban Blackboard & Phase Handovers
* Coordinates tasks through a centralized SQLite blackboard cycling across five explicit stages: *Backlog -> Planning -> Running -> Review -> Done*.
* Assigns configurable per-phase agent handovers so distinct models or CLI harnesses can own planning, implementation, and review while persisting session history inside the board state.
* Exposes the board and task transitions over stdio MCP (`agtx mcp-serve`), allowing an orchestrator agent or unattended `/agtx:oneshot` run to pull, update, and advance tasks programmatically.

### Per-Task Isolation & Multiplexing
* Provisions an isolated Git worktree under `.agtx/worktrees/` and a dedicated `tmux` window under `agtx server tmux` for every active task.
* Enforces context isolation between tasks by routing cross-agent handoffs and artifacts through the SQLite blackboard rather than shared terminal buffers or ambient working directories.
* Offers optional QR-paired LAN/Tailscale mobile monitoring for inspecting running boards without SSH.

---

## Architectural Trade-offs & Limitations

* **Worktree disk and build duplication:** Each isolated worktree duplicates `target/` or `node_modules/` directories on disk unless externally shared via build caches or Copy-on-Write clones.
* **Missing cross-worktree language intelligence:** No integrated LSP server index spans isolated worktrees, forcing cold indexing per task or editor-side re-indexing.
* **Unseeded worktrees:** Fresh Git worktrees omit gitignored `.env` files and local dependencies unless custom setup scripts copy or symlink them.
* **Hard `tmux` dependency:** Coupling execution to `tmux` restricts non-POSIX portability, introduces nested prefix-key conflicts, and lacks structured program-status escape protocols (`OSC 7501`/`7577`).
* **Linux binary portability and blackboard bottleneck:** Pre-built Linux binaries have encountered `GLIBC` version mismatches; strict context isolation forces all inter-agent state through the board table.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides an Apache-2.0, Rust-native (~94%) SQLite Kanban blackboard with clear *Backlog -> Planning -> Running -> Review -> Done* phase transitions.
* Separates planning, coding, and review via per-phase agent handovers and exposes task orchestration cleanly through `agtx mcp-serve`.

### How Sharbh Outperforms or Uses It
* **Reused as a `Foundation` schema and handover core:** Sharbh adapts `agtx`'s Apache-2.0 Kanban state model and per-phase handover logic inside `srx-agent` and maps board states into `srx-kernel`'s unified **Task DAG IR** (adding dependency edges, transactional `idempotency_key` + `request_sha256` deduplication, and `UNIQUE WHERE released_at IS NULL` single-lease claiming).
* **Replaces `tmux` with `srx-pty`:** Swaps `agtx server tmux` for the crash-isolated pure-Rust `srx-pty` (`<15 MB` base RSS, `portable-pty` + `alacritty_terminal`, `prepareHandover`, `OSC 133`/`7501`/`7577`), removing the external `tmux` binary dependency and nested keybind collisions.
* **Accelerates worktrees and sequential merges:** Uses APFS `clonefile` / Linux `FICLONE` CoW worktree cloning inside `srx-vcs`, shared `sccache`/CAS build artifacts, LRU-bounded LSP caching in `srx-index`, and a sequential **Refinery** verify-before-merge queue gated by `srx-oracle` blind holdouts.
* **Isolated behind workspace traits:** Wraps any reused `agtx` crate modules behind Sharbh's `srx-kernel` trait boundary so upstream API churn never leaks into `srxd` (`<50 MB` idle RSS) or bypasses `Cedar` policy checks.

### Structural Weaknesses Sharbh Refuses to Inherit
* Hard runtime dependency on external `tmux` and `GLIBC`-sensitive pre-built binaries.
* Flat five-column board state without DAG dependency edges, single-lease fencing, or sequential Refinery merge verification.
* Unsandboxed CLI agent execution lacking `srx-sandbox` (`Landlock`/`seccomp`/microVM), host credential-injecting egress proxies, or `HolisticCheckpoint` rollback.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

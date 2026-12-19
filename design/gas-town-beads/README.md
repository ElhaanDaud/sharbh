# Gas Town / Beads (`gastownhall/gastown`, `gastownhall/beads`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **MIT** (Gas Town & Beads); embedded **Dolt** database is **Apache-2.0**
* **Language / Stack:** Go (`gastownhall/gastown`, `gastownhall/beads`; formerly under `steveyegge/`), Embedded Dolt (version-controlled SQL DB), `tmux` session multiplexing, wrapping external CLI agents (Claude Code, Gemini CLI, Codex); ecosystem includes Wasteland federation protocol and `gastown-otel`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Gas Town / Beads** (`gastownhall/gastown`, `gastownhall/beads`)

---

## Core Concepts & Technical Mechanisms

### Beads (`bd`): Persistent Dependency-Graph Memory Plane
* Stores issues, task specs, dependencies, and status history inside an embedded **Dolt** version-controlled SQL database so multi-agent plans survive context window resets, crashes, and restarts.
* Enables branching, diffing, and distributed synchronization of task graphs independent of ephemeral chat transcripts.

### Gas Town (`gt`): Hierarchical Roles & Refinery Merge Queue
* **Town-level roles:** *Mayor* (high-level coordinator dispatching work), *Deacon* (background watchdog/patrol checking worker liveness), and *Dogs*/*Boot* (maintenance and garbage-collection workers).
* **Rig-level roles:** *Polecats* (ephemeral coding workers executing in isolated Git worktrees), *Witness* (per-rig lifecycle and ground-truth monitor), and **Refinery** (sequential per-rig merge queue processor reconciling completed worktree branches one at a time).

### Surfaces and Unofficial / Power-User Variations

* **CLI and TUI:** The core `gt` and `bd` tools run Mayor workflows inside `tmux` terminal panes.
* **Community GUI:** `gastown-gui` provides a local web dashboard on port `7667`.
* **Execution Graph Viewer:** `Bead Me Up Scotty` displays real-time execution graphs for active task beads.

---

## Architectural Trade-offs & Limitations

* **Heavy multi-runtime footprint:** Combines Go binaries, Embedded Dolt SQL storage, and `tmux` server processes alongside multiple concurrent external CLI agent processes, inflating idle RAM, disk usage, and installation complexity.
* **High supervisory token burn:** Running separate LLM-backed roles (*Mayor*, *Deacon*, *Witness*, *Polecats*, *Refinery*) multiplies API token consumption even on small or medium changes.
* **Patrol fragility & orphaned workers:** Early Deacon recovery bugs caused erratic worker termination; loops or stalled Polecats required continuous patrol/GC cleanup.
* **Poor fit for ambiguous design work:** Rigid town/rig delegation excels at well-decomposed mechanical batches but struggles on exploratory, human-in-the-loop architecture tasks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Beads (`bd`)** proves that a durable dependency-graph issue store outlives fragile LLM context windows.
* **Refinery** (sequential per-rig verify-before-merge queue) and **Witness** (lifecycle truth monitor separate from coding workers) solve the hardest failure modes of parallel Git-worktree agent fleets.

### How Sharbh Outperforms or Uses It
* **Deterministic Rust kernel replaces LLM-heavy supervision:** Moves *Witness* liveness tracking, GC/reaping, and *Refinery* queue orchestration out of expensive supervisor LLM prompts into deterministic Rust inside `srxd` (`<50 MB` idle RSS) using `cgroup v2` / `PR_SET_PDEATHSIG` (Linux) and `kqueue` `EVFILT_PROC` (macOS) reapers, single-lease claiming (`UNIQUE WHERE released_at IS NULL`), and 5 persistent SQLite circuit breakers — eliminating erratic Deacon kills and cutting supervisory token overhead to zero when idle.
* **SQLite WAL Task DAG IR replaces Go + Dolt:** Encodes Beads-style dependency graphs, `idempotency_key` + `request_sha256` deduplication, and `ChangeId` provenance inside single-writer `srx-kernel.db` with zero Go or Dolt runtime dependency (keeping Dolt/DoltgreSQL strictly as optional `Interop` for data-engineering DB branching in Domain B).
* **Replaces `tmux` with `srx-pty`:** Runs Polecat-equivalent ephemeral workers over `srx-pty` and APFS `clonefile` / Linux `FICLONE` CoW worktrees inside `srx-vcs`.
* **Progressive Autonomy (`Manual -> Pair/XP -> Supervised Wave -> Dark Factory`):** Lets developers start interactively for ambiguous design work before escalating well-specified DAG waves to autonomous Refinery merges gated by `srx-oracle` blind holdouts.

### Structural Weaknesses Sharbh Refuses to Inherit
* Spending frontier LLM tokens on deterministic watchdog, scheduling, and garbage-collection loops.
* Heavy Go + Embedded Dolt + `tmux` operational stack for single-machine local orchestration.
* Unbounded multi-agent fan-out without single-lease fencing, persistent circuit breakers, or OS-level sandbox tiers.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

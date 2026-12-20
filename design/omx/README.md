# OMX (`oh-my-codex`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [Yeachan-Heo/oh-my-codex](https://github.com/Yeachan-Heo/oh-my-codex)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / Node.js CLI wrapper + `.omx/` durable state directory
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMX (`oh-my-codex`)** (`Yeachan-Heo/oh-my-codex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Yeachan-Heo/oh-my-codex` | SPDX `MIT` | release `v0.27.0` | stars `33,965` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OMX adapts the staged multi-agent workflow lineage of `oh-my-claudecode` to OpenAI's Codex CLI, adding three concrete operational primitives:

* **`.omx/` persistent project state:** Stores execution logs, checkpoints, history ledgers, mode flags, and plans inside a repository-local `.omx/` directory so sessions survive restarts.
* **Live HUD telemetry:** Displays active worker roles, phase state, progress counters, and token/runtime activity in a persistent status bar during parallel execution.
* **Parallel worktree workers:** Splits independent implementation tasks across concurrent worker panes running on separate git worktrees.

---

## Architectural Trade-offs & Limitations

* **Node.js wrapper bound to Codex CLI:** Duplicates process supervision and state tracking outside the terminal/editor kernel while tying UX to one CLI agent ecosystem.
* **Flat-file concurrency risk:** Storing mutable mode state, checkpoints, and ledgers as plain files under `.omx/` lacks transactional ACID isolation, idempotency fencing, or append-only audit separation when multiple workers write concurrently.
* **Unverified memory poisoning:** Writing unfiltered worker outputs straight into persistent `.omx/` memory risks propagating stale facts or prompt injections into future sessions.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proved that developers running parallel coding agents need a **live HUD** summarizing active worktrees, phases, and blocked workers at a glance—plus durable repository-scoped state across restarts.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust HUD telemetry & `.srx/` storage:**
  * Streams typed `AdeSpanEvent` and worker-lease updates from `srxd` and `srx-kernel.db` straight into Sharbh's native GPU UI (`srx-ui`) and SSH TUI (`ratatui`)—zero Node.js polling or log scraping.
  * Separates mutable scheduler state (`srx-kernel.db`) from append-only audit/breaker ledgers (`srx-audit.db`) with `idempotency_key` + `request_sha256` and `UNIQUE WHERE released_at IS NULL` worktree leases.
  * Tags persistent project memory entries with `TrustRank` bounds so unverified worker notes cannot escalate autonomy or poison future planning waves.
  * Accelerates parallel worktree creation with APFS `clonefile` / Linux `FICLONE` CoW cloning instead of full checkouts.
* **`.omx/` importer:** Reads existing `.omx/` plans and checkpoints one-way into `.srx/` and Sharbh's Task DAG IR so teams migrating off OMX retain project history.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never uses unguarded mutable files in `.omx/` as the multi-writer coordination ledger for parallel agents.
* Never ties ADE telemetry, memory, or worktree scheduling to a single vendor's CLI wrapper.
* Never persists unfiltered tool output into long-term project memory without `TrustRank` and secret scrubbing.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

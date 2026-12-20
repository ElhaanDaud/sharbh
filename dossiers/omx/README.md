# OMX (`oh-my-codex`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [Yeachan-Heo/oh-my-codex](https://github.com/Yeachan-Heo/oh-my-codex)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **TypeScript / Node.js** CLI wrapper over **OpenAI Codex CLI** + **`.omx/`** durable state + **`tmux`** parallel teams + `.codex/hooks.json`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMX (`oh-my-codex`)** (`Yeachan-Heo/oh-my-codex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Yeachan-Heo/oh-my-codex` | SPDX `MIT` | release `v0.27.0` | stars `33,965` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OMX (`oh-my-codex`, `v0.27.0`) layers persistent state, native lifecycle hooks, workflow skills, a live HUD, and `tmux` parallel worktree teams directly atop the **OpenAI Codex CLI** without forking it.

* **Non-destructive Codex layering:** Wraps official Codex extension points cleanly so upstream CLI releases install without manual fork rebases.
* **`.omx/` durable state directory:** Stores logs, checkpoints, mode flags, plans, and ledgers locally under `.omx/` to survive session restarts.
* **Canonical `AGENTS.md` scaffolding:** Generates and maintains repository-scoped `AGENTS.md` instructions via `omx setup`.
* **Native Codex hooks (`.codex/hooks.json`):** Registers `PreToolUse` and `PostToolUse` lifecycle hooks plus `omx tmux-hook` event routing.
* **Staged workflow skills pipeline:** Chains `$deep-interview` (alignment) -> `$ralplan` (architecture/trade-offs) -> `$ultragoal` or `$team` (parallel execution), plus `$code-review` and `$ultraqa`.
* **Parallel `tmux` team runner (`omx team`):** Launches `omx team N:executor "<task>"` inside an active `$TMUX` session with each worker isolated inside `.omx/team/...` Git worktrees.
* **Team lifecycle controls:** Provides `omx team status`, `omx team resume`, and `omx team shutdown` for managing long-running waves.
* **Live HUD status bar:** Surfaces active worker roles, phase state, progress counters, and token/runtime telemetry during parallel runs.
* **Environment preflight (`omx doctor`):** Validates Codex, `tmux`, hook wiring, and config integrity before launching teams.
* **One-way lineage from `oh-my-claudecode`:** Translates proven Claude Code harness patterns into OpenAI Codex CLI conventions.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Node.js CLI (`omx setup`, `omx doctor`, `omx team`, `omx tmux-hook`). |
| TUI | `tmux` HUD | Live status HUD and multi-pane execution hosted inside `tmux` (`$TMUX`). |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Indirect | Operates beside editors through `.omx/`, `AGENTS.md`, and Codex hooks. |
| Web | Not shipped | No hosted web workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Required env var:** `omx team` requires an active `$TMUX` session to spawn isolated executor panes.
* **Subcommands & hooks:** `omx setup`, `omx doctor`, `omx tmux-hook`, `omx team N:executor "<task>"`, `status`, `resume`, `shutdown`; injects `PreToolUse`/`PostToolUse` into `.codex/hooks.json`.
* **State paths:** Mutable plans/checkpoints live in `.omx/` and per-worker worktrees inside `.omx/team/...`.

---

## Architecture

```mermaid
flowchart LR
    Dev["Developer ($TMUX Session)"] --> CLI["omx CLI (Node.js v0.27.0)"]
    CLI --> Skills["$deep-interview / $ralplan / $team / $ultraqa"]
    CLI --> Hooks[".codex/hooks.json (PreToolUse / PostToolUse)"]
    CLI --> Team["omx team N:executor (tmux Panes)"]
    Team --> WT[".omx/team/... Git Worktrees"]
    Team --> State[".omx/ Flat-File State + Live HUD"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v0.27.0` carries `33,965` GitHub stars with daily-active commits pushed `2026-12-20`.
* **Measured runtime benchmarks:** Upstream publishes no reproducible parallel-writer collision rate, idle-RSS, or SWE-bench delta tables (`unmeasured` multi-worker `.omx/` contention overhead).
* **Dependency tax:** Adds Node.js + external `tmux` + Codex CLI process supervision layers per active workspace.

---

## Architectural Trade-offs, Security & User Pain Points

* **Single-vendor CLI lock-in:** Deeply coupled to OpenAI Codex CLI flags, `.codex/hooks.json`, and `tmux` assumptions rather than a provider-agnostic ADE kernel.
* **Flat-file concurrency races:** Multiple workers mutating `.omx/` files lack ACID SQLite transactions, idempotency keys, or append-only audit separation.
* **Memory-poisoning exposure:** Persisting unfiltered worker notes directly into `.omx/` risks carrying stale assumptions or prompt injections into later waves.
* **Mandatory `tmux` dependency:** `omx team` fails outside `$TMUX`, adding terminal-multiplexer friction on native desktop or SSH setups.
* **Full checkout cost:** Uses standard Git worktrees instead of APFS `clonefile` / Linux `FICLONE` CoW cloning.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved developers value a **live HUD**, staged `$deep-interview` -> `$ralplan` -> `$team` skills, `omx doctor` preflight checks, and durable repo-local state across restarts.

### How Sharbh Outperforms or Uses It

* **Native pure-Rust HUD & `.srx/` kernel (`Supersede`):** Streams typed `AdeSpanEvent` and worker-lease updates straight from `srxd` and `srx-kernel.db` into `srx-ui` and `ratatui` under `MIT`—zero Node.js polling or mandatory `tmux`.
* **Transactional ACID separation:** Splits mutable DAG state (`srx-kernel.db`) from append-only audit/breaker ledgers (`srx-audit.db`) with `idempotency_key` + `request_sha256` and `UNIQUE WHERE released_at IS NULL` single-lease claiming.
* **`TrustRank` + CoW worktrees + importer:** Tags persisted memory with `TrustRank`, accelerates parallel branches via APFS `clonefile` / Linux `FICLONE`, and imports existing `.omx/` plans one-way into `.srx/`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Coordinating parallel multi-agent writers over unguarded flat files in `.omx/`.
* Tying orchestration, HUDs, and lifecycle hooks to one vendor's CLI wrapper and mandatory `tmux`.
* Writing unfiltered tool outputs into persistent memory without `TrustRank` tagging or secret scrubbing.

---

## Primary Sources

* [Yeachan-Heo/oh-my-codex GitHub repository](https://github.com/Yeachan-Heo/oh-my-codex)
* [OMX v0.27.0 releases](https://github.com/Yeachan-Heo/oh-my-codex/releases)
* [OpenOrchestrators OMX overview](https://openorchestrators.org)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

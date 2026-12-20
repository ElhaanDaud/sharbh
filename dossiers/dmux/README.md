# dmux

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [standardagents/dmux](https://github.com/standardagents/dmux)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / `Node.js` (18+) TUI multiplexer wrapping external `tmux` (3.0+) and `git` (2.20+) worktrees
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **dmux** (`standardagents/dmux`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `standardagents/dmux` | SPDX `MIT` | release `v5.11.1` | stars `1,835` | pushed `2026-08-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`dmux` (`v5.11.1`, `dmux.ai`) is an `MIT`-licensed TypeScript/`Node.js` terminal multiplexer designed to run multiple CLI coding agents concurrently inside isolated `tmux` panes backed by dedicated `git worktree` directories and branches.

* **Per-pane `git worktree` isolation:** Gives each agent task an independent working copy and unique branch so concurrent edits never collide inside one shared directory.
* **Wide coding-CLI roster:** Supports `Claude Code`, `Codex`, `OpenCode`, `Cline CLI`, `Gemini CLI`, `Qwen CLI`, `Amp`, `pi`, `Cursor CLI`, `GitHub Copilot CLI`, `Crush`, plus plain shell panes.
* **Multi-select goal launches:** Launches multiple agents simultaneously against the same prompt in separate worktrees for side-by-side A/B model evaluation.
* **AI-powered naming and summaries:** Calls a configured inference provider (API key, custom OpenAI endpoint, or subscription login) to generate branch names, pane titles, commit messages, and summaries.
* **Smart merging and PR creation:** Opens a pane menu (`m`) to merge completed branches back into `main` or push and create GitHub Pull Requests.
* **Durable terminal resume state:** Restores last observed working directories for shell panes and tracks agent conversation resume state across pane recreation.
* **Built-in worktree file browser:** Searches files and previews code diffs scoped strictly to a pane's worktree without leaving `dmux`.
* **Lifecycle hooks:** Executes user scripts on worktree creation, pre-merge, and post-merge events.
* **Multi-project sessions and alerts:** Manages multiple repositories inside one session with pane visibility toggles and native macOS attention notifications.
* **External runtime prerequisites:** Requires `Node.js 18+`, `tmux 3.0+`, and `git 2.20+` installed separately on `PATH`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `dmux` `Node.js` CLI launches multiplexed `tmux` sessions and runs lifecycle hooks. |
| TUI | Full | Interactive terminal pane menu (`m`), file browser, diff preview, and multi-agent launcher atop `tmux`. |
| Desktop GUI | None | Terminal-only tool; sends native macOS notification alerts. |
| IDE | None | Runs inside terminals; no native IDE extension. |
| Web | None | No hosted web interface. |
| Mobile | None | Reachable only indirectly over mobile `SSH` + `tmux`. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Pane action menu (`m`):** Central keyboard shortcut exposing merge, PR creation, file browser, rename, and pane close/cleanup actions.
* **Inference setup:** Configures optional provider keys or OpenAI-compatible endpoints on first run purely for automatic branch naming, titles, and commit messages.
* **Multi-agent prerequisites:** At least one supported CLI agent binary must already be installed on `$PATH` alongside `Node.js 18+`, `tmux 3.0+`, and `git 2.20+`.
* **Hooks directory:** Supports custom pre-/post-merge and worktree-creation shell hooks inside repo/user config.

---

## Architecture

```mermaid
flowchart LR
  Op["Operator Terminal"] --> Node["dmux TUI / Launcher (Node.js / TS, MIT)"]
  Node --> Tmux["External tmux 3.0+ (1 Pane per Task)"]
  Node --> WT["External git 2.20+ Worktree per Pane"]
  Tmux --> A1["Claude Code / Codex / OpenCode / Gemini"]
  WT --> A1
  A1 --> Menu["Pane Menu (m): Diff Browser / Merge / PR"]
```

* Layering `Node.js`, `tmux`, and `git` delivers fast ergonomics while inheriting zero OS sandboxing, extra runtime overhead, and manual merge conflict handling.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `1,835` GitHub stars, release `v5.11.1`, pushed `2026-08-16`, license `MIT`.
* **Layered overhead:** Running `Node.js 18+`, external `tmux 3.0+`, and `git 2.20+` subprocesses consumes more startup latency and memory than one native pure-Rust daemon (`srxd` + `srx-pty`).
* **Benchmark note:** Sharbh contains no measured idle-RSS or spawn-latency benchmark comparing `dmux` `v5.11.1` against `srx-vcs` CoW worktrees.

---

## Architectural Trade-offs, Security & User Pain Points

* **Three external runtime deps:** Requires `Node.js 18+`, `tmux 3.0+`, and `git 2.20+` just to orchestrate parallel panes.
* **Zero OS sandboxing or egress control:** Spawned CLI agents inherit full host-user filesystem permissions, raw env secrets, and unrestricted network access.
* **Manual merge conflict burden:** Parallel worktrees prevent edit collisions during coding, yet divergent branches merge manually without a sequential verify-before-merge queue.
* **No semantic terminal telemetry:** Lacks native `OSC 133`/`7501` command-block status parsing, GPU text rendering, or inline diff review canvas.
* **Slowed recent cadence:** Last pushed snapshot date `2026-08-16` lags active pure-Rust ADEs pushed daily.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean `MIT`-licensed workflow pairing automatic `git worktree` isolation, consistent naming, and resumable chat tracking across a wide CLI agent roster.
* Multi-select launches simplify side-by-side A/B model evaluations cleanly inside existing `tmux` environments.
* Built-in worktree file browser and pane menu streamline quick diffs and PR creation.

### How Sharbh Outperforms or Uses It
* **Optional external `Interop` only:** Users already running `tmux` + `Node.js` may invoke `dmux` out-of-process alongside Sharbh—never required, bundled, or used as primary runtime. External agents remain behind CLI/`ACP` boundaries, `Cedar` policy, and the host egress proxy.
* **Native pure-Rust replacement:** `srx-vcs` + `srx-kernel` replace `Node.js`/`tmux` using APFS `clonefile` / Linux `FICLONE` CoW worktrees, single-lease SQLite claiming (`UNIQUE WHERE released_at IS NULL`), `srx-pty` persistent panes (`<15 MB` base RSS), and sequential **Refinery** verify-before-merge queues.
* **Hardened isolation:** Executes agents under `Autonomy × Sandbox × Egress` compiled to `Cedar` (`Landlock`/`seccomp`, microVM, or Seatbelt) with credential-injecting egress proxies.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `Node.js 18+` or `tmux 3.0+` prerequisites inside core worktree orchestration.
* No unsandboxed parallel agent execution holding ambient host-user permissions and secrets.
* No uncoordinated parallel branch merging lacking a sequential verify-before-merge Refinery queue.

---

## Primary Sources

* [standardagents/dmux GitHub repository](https://github.com/standardagents/dmux)
* [dmux official site](https://dmux.ai/)
* [standardagents/dmux releases (v5.11.1)](https://github.com/standardagents/dmux/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

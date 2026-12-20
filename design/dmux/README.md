# dmux

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [standardagents/dmux](https://github.com/standardagents/dmux)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript/Node.js wrapping `tmux` + `git`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **dmux** (`standardagents/dmux`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `standardagents/dmux` | SPDX `MIT` | release `v5.11.1` | stars `1,835` | pushed `2026-08-16` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Parallel AI Agent Pane Orchestration:** Launches multiple CLI coding agents (Claude Code, Codex, OpenCode, Cline, Gemini CLI, and peers) in parallel `tmux` panes managed from a unified launcher.
* **Automatic Per-Pane Git Worktrees & Naming:** Provisions a dedicated `git worktree` and branch per agent pane with automated naming conventions for branches, windows, and commits.
* **Read-Only Worktree File Browser & Resume State:** Ships a read-only file browser scoped to each worktree, durable state tracking for resuming prior agent chats, and helper actions for merging branches or opening PRs.

---

## Architectural Trade-offs & Limitations

* **Layered External Runtime Dependencies:** Requires Node.js 18+, external `tmux` 3.0+, and `git` 2.20+. Every session carries Node/TS overhead plus `tmux` indirection instead of one native daemon.
* **No OS Sandbox or Egress Isolation:** Spawned CLI agents inherit full host-user permissions, environment secrets, and unrestricted network access.
* **Manual Merge Conflict Burden:** Creating parallel branches solves filesystem stepping during execution, yet merging divergent branches remains manual without a sequential verify-before-merge queue.
* **CLI/TUI-Only Surface:** Offers no GPU text grid, native code editor, semantic command blocks, `OSC 7501` status telemetry, or inline diff review canvas.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides an MIT-licensed, low-friction workflow for spinning up parallel coding CLIs with automatic `git worktree` isolation, consistent branch/window naming, and resumable chat tracking.
* Works across existing terminal setups where users already rely on `tmux`, Node.js, and `git`.

### How Sharbh Outperforms or Uses It
* **Optional external `Interop` only:** Users operating inside pre-existing `tmux` + Node.js environments can still invoke `dmux` out-of-process alongside Sharbh (never required, never bundled, and never Sharbh's primary runtime). Any `dmux`-triggered external agent stays behind explicit CLI/ACP boundaries, `Cedar` authorization, and the host egress proxy.
* **Native pure-Rust replacement inside Sharbh:** `srx-vcs` + `srx-kernel` replace the Node.js/`tmux` stack natively using APFS `clonefile` / Linux `FICLONE` CoW worktrees, single-lease SQLite claiming (`UNIQUE WHERE released_at IS NULL`), `srx-pty` persistent panes (`<15 MB` base RSS), and a sequential **Refinery** verify-before-merge queue that catches conflicts and test regressions automatically before landing on the trunk branch.
* **Hardened isolation:** Each worktree agent executes under explicit `Autonomy × Sandbox × Egress` axes compiled to `Cedar` (`Landlock`/seccomp, Tier 1 microVM, or macOS Seatbelt Tier 2 best-effort) with host credential-injecting egress proxies rather than raw host-user permissions.
* **Offline solo operation:** Sharbh keeps full parallel worktree orchestration operational offline with zero Node.js or `tmux` dependency installed.

### Structural Weaknesses Sharbh Refuses to Inherit
* External Node.js 18+ and `tmux` 3.0+ runtime prerequisites inside core worktree orchestration.
* Unsandboxed parallel agent execution with full host-user filesystem, environment, and network access.
* Uncoordinated parallel branch merging lacking a sequential verify-before-merge Refinery queue.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

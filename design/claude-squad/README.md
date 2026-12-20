# Claude Squad

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [smtg-ai/claude-squad](https://github.com/smtg-ai/claude-squad)
* **Access & License:** Open-source, **AGPL-3.0**
* **Language / Stack:** Go TUI wrapping `tmux` + `git`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Claude Squad** (`smtg-ai/claude-squad`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `smtg-ai/claude-squad` | SPDX `AGPL-3.0` | release `v1.0.20` | stars `9,003` | pushed `2026-11-13` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Multi-Agent Worktree Dashboard:** Provides a Go TUI dashboard that supervises parallel runs of external CLI coding agents (Claude Code, Codex, Gemini CLI, and Aider).
* **Session-Per-Agent & Worktree-Per-Agent Isolation:** Assigns each agent instance its own `tmux` session (for background persistence across TUI detach/close) and its own dedicated `git worktree` and branch so agents do not overwrite each other's files.
* **Diff Review & Auto-Accept Modes:** Includes quick diff inspection, branch push/pull shortcuts, and an optional auto-accept ("yolo") mode that bypasses interactive agent confirmations.

---

## Architectural Trade-offs & Limitations

* **AGPL-3.0 Copyleft License:** Strict **AGPL-3.0** licensing prohibits incorporating or linking Claude Squad code inside Sharbh's `MIT` core.
* **External `tmux` & `git` Wrapper Overhead:** Embeds no PTY engine, VT parser, or worktree manager — spawning external `tmux` servers and shelling out to `git` inside a Go TUI runtime.
* **Zero OS Sandboxing ("Yolo" Risk):** Agents execute with full host-user filesystem, environment, and network permissions. Running auto-accept mode without OS-level isolation (`Landlock`/microVM) or egress allowlists exposes host credentials and unrelated repositories.
* **Manual Conflict Resolution:** Parallel branches still collide manually at merge time with no automated sequential merge queue, blind holdout verification, or `HolisticCheckpoint` rollback.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Validated the core ergonomics of supervising a fleet of parallel CLI coding agents in one dashboard where each agent owns an isolated `git worktree` and persistent session.
* Surfaces diffs and branch actions inline so operators can approve or discard parallel agent work without juggling dozens of raw terminal tabs.

### How Sharbh Outperforms or Uses It
* **Native pure-Rust fleet dashboard:** Sharbh clean-room implements multi-agent worktree supervision directly atop `srx-kernel` (`<50 MB` idle `srxd`), `srx-pty` (`<15 MB` base RSS, replacing external `tmux`), and `srx-vcs` (APFS `clonefile` / Linux `FICLONE` CoW worktrees + `gix` read path). Zero Go, zero `tmux`, and zero AGPL-3.0 code.
* **Safe autonomy replacing "yolo" mode:** Instead of an all-or-nothing auto-accept toggle with host permissions, Sharbh separates **Autonomy Mode** (`Manual` -> `Pair/XP` -> `Supervised Wave` -> `Dark Factory`), **Sandbox Tier** (`Tier 1 microVM` | `Tier 2 OS NS/LSM or Seatbelt` | `Tier 3 worktree-only`), and **Egress Tier** (`Airgap-Local` | `LAN/VPN-Mesh` | `Internet-Relay`) compiled to Z3-analyzable `Cedar`. Unsafe combinations (such as `Dark Factory × Tier 3`) are hard-blocked by default.
* **Automated Refinery merge queue & holdouts:** Completed worktree branches feed a sequential **Refinery** verify-before-merge queue gated by `srx-oracle` blind holdouts (`VerificationEnvelope`) and 5 persistent SQLite circuit breakers — eliminating manual merge thrash and unverified landings.
* **First-party + BYOA flexibility:** Drives Sharbh's native pure-Rust `srx-agent` by default while still supporting optional BYO-subscription `ACP` CLI escape hatches (Claude Code, Codex, Gemini CLI) strictly as out-of-process `Interop`.

### Structural Weaknesses Sharbh Refuses to Inherit
* **AGPL-3.0** copyleft licensing incompatible with Sharbh's `MIT` core.
* External `tmux` process dependency and Go wrapper indirection.
* Unsandboxed "yolo" auto-accept execution granting full host-user filesystem and credential access.
* Clean-room boundary: zero AGPL-3.0 source code, prompts, or verbatim schemas are copied.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

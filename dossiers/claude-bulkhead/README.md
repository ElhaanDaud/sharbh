# claude-bulkhead

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** `https://github.com/dooly6276/claude-bulkhead` (`npx claude-bulkhead`, agent plugin hooks)
* **Access & License:** **MIT**
* **Language / Stack:** Zero-dependency **Node.js** `PreToolUse` hook scripts
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dooly6276/claude-bulkhead` | SPDX `MIT` | release `v0.5.4` | stars `32` | pushed `2026-12-14` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Installs hooks via `npx claude-bulkhead setup` for supported CLI agents. |
| **TUI** | None | No interactive terminal UI exists. |
| **Desktop GUI** | None | No desktop interface exists. |
| **IDE** | None | No native editor integration exists outside local hook configs. |
| **Web** | None | No browser interface exists. |
| **Mobile** | None | No iOS or Android app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard interface exists. |

---

## Core Concepts and Technical Mechanisms

* **PreToolUse interception:** Hooks inspect queued Bash or PowerShell JSON calls before the agent runs them.
* **Kill guard:** Blocks broad `pkill` commands that terminate processes owned by sibling agent sessions.
* **Port guard:** Tracks active ports per session to prevent bind collisions between parallel dev servers.
* **Git stage guard:** Denies broad `git add -A`, `git add .`, and destructive worktree actions when another session shares the tree.
* **Memory and wait guards:** Limits heavy parallel tasks to reduce local memory exhaustion.
* **Actionable denial messages:** Returns `permissionDecision: "deny"` with safe alternatives such as a specific PID, open port, or explicit file path.
* **Cross-agent setup:** Supports hook paths for Claude Code, GitHub Copilot CLI, Cursor, and OpenCode.

---

## Architectural Trade-offs and Limitations

* **Ad-hoc shell parse:** Regex checks on raw shell strings miss aliases, scripts, subshells, and indirect wrappers.
* **Advisory hook boundary:** External `PreToolUse` scripts cannot enforce hard kernel isolation once a command runs.
* **Race conditions:** Checks against live process tables and ports occur before execution, not inside an atomic resource broker.
* **Node.js startup cost:** Every tool call spawns a Node.js process to parse JSON and inspect OS state.

---

## How Sharbh Surpasses or Uses This

### What Makes claude-bulkhead Effective Today

* Targets real multi-agent local collisions: broad kills, port clashes, stray git commits, and RAM spikes.
* Returns concrete recovery hints inside denial messages so agents self-correct without human help.
* Ships zero external npm dependencies for easy audit and local setup.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Atomic daemon broker:** `srxd` owns session PID groups, ephemeral port leases, worktree locks, and memory cgroups atomically.
* **Kernel-level isolation:** `srx-sandbox` enforces real process and namespace limits so one agent cannot signal or kill sibling sessions.
* **Isolated CoW worktrees:** Every agent runs in its own copy-on-write worktree, which eliminates shared-tree `git add -A` collisions by design.
* **Sub-millisecond Rust guards:** Built-in `srx-guard` checks execute in-process with zero Node.js cold starts and structured recovery hints.

### Structural Weaknesses Sharbh Refuses to Inherit

* String-based shell command parse checks as the primary safety boundary.
* TOCTOU races from external pre-execution port and PID checks.
* Shared worktrees that expose sibling edits to stray commits.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

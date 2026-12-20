# Worktrunk

* **Category:** Section 16. Collaboration, Native VCS/Git 3.0, Indexing, Protocols & CNCF/Kubernetes
* **Source / Distribution:** `https://github.com/max-sixty/worktrunk` (`wt` CLI via Homebrew or `cargo install worktrunk`; ~13,085 stars)
* **Access & License:** **Open Source** (`MIT OR Apache-2.0`)
* **Language / Stack:** **Rust** CLI binary with shell integration and filesystem CoW helpers
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `max-sixty/worktrunk` | SPDX `Apache-2.0` | release `v0.85.1` | stars `13,085` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `wt switch`, `wt list`, `wt merge`, `wt remove`, and `-x` agent launch flags. |
| **TUI** | Partial | Formatted status tables and diff previews inside terminal output. |
| **Desktop GUI** | None | No native desktop control plane. |
| **IDE** | None | No embedded editor or stacked-diff pane. |
| **Web** | None | No browser client. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No wallboard view. |

---

## Core Concepts and Technical Mechanisms

* **Low-friction worktree lifecycle:** `wt` replaces verbose `git worktree` paths with concise branch-centric commands. Developers create, switch, inspect, merge, and delete parallel worktrees with short verbs.
* **Direct agent launch (`-x`):** `wt switch -c -x claude <branch>` creates an isolated worktree and launches an AI CLI immediately. Parallel agents cannot overwrite the same directory.
* **CoW build-cache reuse:** On APFS, btrfs, and XFS, Worktrunk clones dependency and build trees such as `node_modules/` and `target/`. New worktrees avoid slow cold rebuilds.
* **Lifecycle hooks:** Project hooks automate setup, teardown, and verification checks across switch, create, and merge events.
* **LLM commit summaries:** Optional diff-to-message helpers draft commit descriptions inside the worktree workflow.
* **Live status list:** `wt list` displays all active worktrees beside dirty flags and diff summaries.

---

## Architectural Trade-offs and Limitations

* **CLI-only orchestration:** Worktrunk manages Git directories only. It lacks a crash-isolated PTY daemon, visual merge queue, or multi-agent DAG scheduler.
* **No pre-write collision guard:** Parallel worktrees prevent file overwrites on disk but cannot detect logical or symbol conflicts before merge.
* **Trust risk in repo hooks:** Automated setup hooks must be strictly sandboxed to prevent arbitrary code execution from untrusted repositories.
* **Git subprocess coupling:** Heavy operations still depend on external `git` CLI (`GPL-2.0`) worktree state and text-based merge conflicts.
* **No multi-surface UI:** Teams lack synchronized Desktop GUI, Web, Mobile, Tablet, and TV worktree dashboards.

---

## How Sharbh Surpasses or Uses This

### What Makes Worktrunk Effective Today

* Makes parallel Git worktrees feel as fast and simple as ordinary branch switches.
* Uses APFS, btrfs, and XFS copy-on-write clones to eliminate cold `target/` and `node_modules/` builds.
* Ships clean dual-licensed `MIT OR Apache-2.0` Rust ergonomics for parallel agent isolation.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native CoW worktree engine:** `srx-vcs` builds zero-copy worktrees directly on `ChangeId` stacked diffs without verbose `git worktree` wrappers.
* **Daemon-backed agent lifecycle:** `srxd` couples every worktree with a crash-isolated `srx-pty` session, `Cedar` sandbox, and `srx-oracle` gate.
* **Pre-write intent guards:** Sharbh tracks declared symbol scopes before edits so parallel workers avoid semantic merge collisions.
* **Hook safety defaults:** Repository hooks require explicit trust approval and run inside disposable sandboxes with zero credential leaks.
* **Six-surface fleet view:** Live worktree DAGs, diffs, and merge status appear across CLI, TUI, Desktop GUI, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Worktree managers detached from PTY persistence, sandboxes, and verification gates.
* Blind parallel edits with zero pre-write semantic collision detection.
* CLI-only tools that lack unified diff review and multi-surface fleet control.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

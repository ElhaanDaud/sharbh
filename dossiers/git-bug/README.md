# `git-bug`

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source / Distribution:** [git-bug/git-bug](https://github.com/git-bug/git-bug)
* **Access & License:** Open-source **`GPL-3.0`** (copyleft — excluded from linking, bundling, or copying; clean-room concept reference only)
* **Language / Stack:** **Go** CLI, TUI (`termui`), embedded web UI, SQLite FTS5 cache (`v0.12.0`), and Git-ref CRDT object store
* **Sharbh Verdict:** **`Supersede`**
* **Source Entry:** **`git-bug`** (`git-bug/git-bug`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `git-bug/git-bug` | SPDX `GPL-3.0` | release `v0.12.0` | stars `10,921` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`git-bug` embeds an offline-first distributed issue tracker directly inside Git objects and specialized references so teams track bugs, comments, and identities alongside code without a SaaS server.

* **Git-ref object storage:** Stores bugs, operation logs, comments, labels, and identities inside dedicated Git refs without touching the working tree.
* **CRDT-style remote sync:** Merges concurrent offline edits conflict-free over standard `git push` and `git pull` remotes (GitHub, GitLab, bare SSH).
* **v0.12.0 SQLite FTS5 cache:** Replaced legacy flat excerpt caches with an incremental **SQLite FTS5** full-text index that updates only modified entities.
* **Lock-free concurrent access:** Removed the blocking repository-wide lock in `v0.12.0` so the TUI, web UI, and CLI scripts run simultaneously safely.
* **Optional native Git transport:** Added `git config git-bug.git-transport git` in `v0.12.0` to delegate tricky auth/SSH pushes to the system `git` binary instead of `go-git`.
* **Spec-faithful `gitconfig` parser:** Uses a dedicated Go `gitconfig` library honoring `include` and `includeIf` directives like native Git.
* **Three built-in interfaces:** Exposes CLI (`git bug add`, `git bug ls`, `git bug show`), interactive TUI (`git bug termui`), and local embedded web UI.
* **External tracker bridges:** Provides import/export bridges for GitHub Issues, GitLab, Jira, and mailing-list patch workflows (such as `b4`).
* **Offline identity objects:** Models contributor identities as signed/versioned Git entities independent of any single hosted forge account.
* **Zero working-tree pollution:** Keeps `.git/` as the sole persistence layer so builds, diffs, and branch checkouts remain clean.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `git bug` subcommand suite (`add`, `ls`, `show`, `push`, `pull`, `bridge`). |
| TUI | Primary | Full interactive terminal UI launched via `git bug termui`. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Not shipped | No first-party editor extension or LSP integration. |
| Web | Embedded local UI | Built-in local web interface launched from the CLI over localhost. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Git config toggle:** `git config git-bug.git-transport git` swaps `go-git` for the system `git` executable on complex SSH/credential setups (`v0.12.0`).
* **Bridge configuration:** Subcommand `git bug bridge` manages credentials and sync cursors for GitHub, GitLab, and Jira.
* **Community wrappers:** Integrates with Linux-style email workflows via `b4` and shell scripts consuming `--format json`.

---

## Architecture

```mermaid
flowchart LR
    CLI["CLI (git bug)"] --> Cache["SQLite FTS5 Incremental Cache (v0.12.0)"]
    TUI["TUI (termui)"] --> Cache
    Web["Embedded Local Web UI"] --> Cache
    Cache --> Refs["Git Refs & Operation DAG Objects"]
    Refs --> Transport["go-git or Native git Transport"]
    Transport --> Remote["Git Remotes & GitHub/GitLab/Jira Bridges"]
```

---

## Empirical Metrics & Benchmarks

* **Repository baseline:** `v0.12.0` carries `10,921` GitHub stars with active commits pushed `2026-12-19`.
* **Measured runtime benchmarks:** `v0.12.0` notes faster incremental indexing via SQLite FTS5 and concurrent multi-process access, though no numeric p95 query-latency or RSS tables are published (`unmeasured` at >50,000 issues).
* **Concurrency milestone:** `0` repository-wide blocking locks remain in `v0.12.0` compared to exclusive single-process locks in earlier releases.

---

## Architectural Trade-offs, Security & User Pain Points

* **`GPL-3.0` copyleft barrier:** Strictly prevents linking, embedding, or copying Go source code into Sharbh's `MIT` core workspace.
* **No Task DAG or agent binding:** Tracks human bug records only—missing links to `ChangeId` checkpoints, `srx-kernel` worktree leases, or `srx-oracle` verification envelopes.
* **Separate Go binary & duplicated SQLite cache:** Adds an extra runtime, web server, and cache database disconnected from `srxd` and `srx-index.db`.
* **`go-git` auth/edge friction:** Historical reliance on `go-git` required adding the optional native `git` transport escape hatch in `v0.12.0`.
* **Limited project-planning primitives:** Focuses on issues and comments rather than epics, sprint boards, dependency DAGs, or automated verification gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves engineering teams can replace SaaS issue trackers with offline-first, Git-ref-backed operation logs and an incremental SQLite FTS5 read cache.
* `v0.12.0` confirms that removing repo-wide locks enables simultaneous CLI, TUI, and web access over shared Git refs.

### How Sharbh Outperforms or Uses It

* **Clean-room pure-Rust engine (`Supersede`):** Sharbh implements append-only CRDT issues, epics, sprints, and Kanban boards in `refs/sharbh/issues/*` and `refs/sharbh/boards/*` under `MIT` with zero `GPL-3.0` code copied.
* **Unified `srx-index.db` query plane:** Materializes Git-ref issues, docs, backlinks, and code symbols into one shared SQLite FTS5 database powering CLI, desktop, web, and agents.
* **Native Task DAG + `ChangeId` provenance:** Every issue links directly to `srx-kernel` tasks, `VerificationEnvelope` receipts, and `HolisticCheckpoint` snapshots.

### Structural Weaknesses Sharbh Refuses to Inherit

* `GPL-3.0` copyleft dependencies inside core ADE crates.
* Siloed Go issue trackers duplicating SQLite caches and web servers outside `srxd`.

---

## Primary Sources

* [git-bug/git-bug GitHub repository](https://github.com/git-bug/git-bug)
* [git-bug v0.12.0 release notes](https://github.com/git-bug/git-bug/releases/tag/v0.12.0)
* [Linuxiac coverage of git-bug v0.12.0 SQLite FTS5 overhaul](https://linuxiac.com)

## Cross-References

* [Collaboration Feature Spec](../../features/collaboration.md)
* [Feature Matrix](../../features/matrix.md)
* [Radicle Dossier](../radicle/README.md)
* [Design Directory Index](../README.md)

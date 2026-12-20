# `git-bug`

* **Category:** Track 16A — Collaboration, Native VCS/Git 3.0, Indexing, and Open Protocols
* **Source Repository:** `https://github.com/git-bug/git-bug`
* **Access and License:** Open-source **`GPL-3.0`** (excluded from linking or copying; clean-room concept reference only)
* **Language / Stack:** Go CLI, TUI, and embedded web UI backed by Git references
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `git-bug/git-bug` | SPDX `GPL-3.0` | release `v0.12.0` | stars `10,921` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

`git-bug` embeds an offline-first distributed issue tracker directly inside a Git repository.

* **Git-ref storage:** Stores issue records and edit operations in dedicated Git refs instead of polluting the main working tree.
* **Push/pull synchronization:** Replicates bugs, labels, comments, and status edits through standard Git remotes with conflict-free merges.
* **Multi-surface UX:** Exposes one shared issue store across CLI, terminal UI, and local web views.
* **External bridges:** Offers optional one-way or two-way sync adapters for GitHub, GitLab, and Jira during migration.

---

## Architectural Trade-offs and Limitations

* **`GPL-3.0` copyleft license:** Bars linking, embedding, or copying Go source code into Sharbh's `MIT` core.
* **No Task DAG or agent binding:** Tracks human issues only, with no native link to `ChangeId` checkpoints, `srx-kernel` leases, or `srx-oracle` verdicts.
* **Separate Go binary:** Adds another runtime, indexer, and web server outside `srxd` and `srx-index.db`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves teams can retire paid Linear, Jira, and SaaS issue subscriptions using offline-first Git references.
* Keeps code history and issue discussions synchronized inside one repository.

### How Sharbh Outperforms or Uses It

* **Clean-room pure-Rust issue and board engine:** Sharbh implements append-only CRDT issues, epics, sprints, and Kanban boards in `refs/sharbh/issues/*` and `refs/sharbh/boards/*` with zero `GPL-3.0` code copied.
* **Unified `srx-index.db` query plane:** Materializes Git-ref issues, Markdown docs, and backlinks into SQLite FTS5 tables for fast local views and agent queries.
* **Native Task DAG and `ChangeId` links:** Every issue binds cleanly to `srx-kernel` tasks, verification envelopes, and `HolisticCheckpoint` snapshots.

### Structural Weaknesses Sharbh Refuses to Inherit

* `GPL-3.0` copyleft dependencies inside core ADE crates.
* Siloed Go issue binaries disconnected from code indexes and agent orchestration.

---

## Cross-References

* [Collaboration Feature Spec](../../features/collaboration.md)
* [Feature Matrix](../../features/matrix.md)
* [Radicle Dossier](../radicle/README.md)
* [Design Directory Index](../INDEX.md)

# Jujutsu

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Access & License:** **Apache-2.0** (`jj-lib` `=0.48.x`, unstable API)
* **Language / Stack:** **Rust** (`jj-vcs/jj`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Jujutsu (`jj` / `jj-lib`)**

---

## Core Concepts & Technical Mechanisms

Jujutsu (`jj`) is a Git-compatible distributed version control system written in Rust that removes several failure modes common in concurrent coding-agent workflows:

* **Working-copy-as-commit:** Automatically snapshots working directory changes into a commit without requiring explicit `git add` or `git stash` choreography before switching branches or spawning parallel tasks.
* **First-class conflicts stored in commits:** Rebase and merge operations never halt halfway leaving conflicted lockfiles across the tree; conflict algebraic trees persist cleanly inside commits and can be resolved later by humans or dedicated repair agents.
* **Operation log & time-travel undo:** Every mutation appends to an immutable operation log, enabling atomic `jj op undo` and rollback across concurrent workspace operations.
* **Format-independent `ChangeId`:** Assigns a stable identifier to a logical change that survives rebases, amends, and commit-hash churn (including SHA-1 <-> SHA-256 transitions).
* **Automatic descendant rebasing:** Amending an earlier commit in a stack immediately rebases dependent commits on top of it, making stacked review queues native to the data model.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Pure **Rust** (`jj-vcs/jj`). Requires a CLA for upstream contributions.
* **Licensing & supply-chain posture:** **Apache-2.0** (`jj` binary and `jj-lib` on crates.io).
* **API instability trap:** `jj-lib` (`=0.48.x`; legacy `jujutsu-lib` deprecated) is explicitly unstable with frequent breaking releases. Upstream maintainers recommend external tools drive the `jj` CLI rather than linking `jj-lib` as a stable library API.
* **Ecosystem adoption:** Smaller standalone user base than Git, though colocated Git backend compatibility keeps standard remotes, hooks, and CI systems usable.
* **Verdict rationale:** Out-of-process `jj` CLI is stable boundary (`jj-lib` pinned exact `=0.48.x` only if profiled).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Eliminates dirty-working-tree friction, half-finished rebase states, and lost commit provenance during parallel multi-agent edits.
* Provides native stacked changes (`ChangeId`) and atomic undo via the operation log without proprietary cloud SaaS lock-in.

### How Sharbh Outperforms or Uses It
* **Stable CLI boundary inside `ade-vcs`:** Treats the out-of-process `jj` CLI as the stable interop contract (discoverable via `ade doctor`), optionally isolating `jj-lib` behind an internal trait pinned to exact `=0.48.x` only if profiling proves CLI invocation latency is a bottleneck.
* **Anchor for provenance & stacked Refinery queues:** Uses `jj`'s `ChangeId` concept (plus patch/AST hash fallback for pure-Git repos) to anchor `DeltaDB`-style edit-to-thread provenance, virtual branch lanes (clean-room alternative to `GitButler`), and stacked review queues (clean-room alternative to `Graphite`).
* **Conflict-tolerant multi-agent merges:** Allows background verification workers and repair agents to inspect committed conflicts structurally rather than stalling on interactive shell prompts or corrupted index files.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No unpinned `jj-lib` churn in `ade-daemon`:** Isolates `jj` behind `ade-vcs` trait boundaries so pre-1.0 breaking changes never cascade across Sharbh's kernel or UI.
* **No mandatory `jj` installation for solo Git users:** Works cleanly on plain Git 2.x/3.0 repos when `jj` is absent, exposing `jj`-backed capabilities automatically when present or initialized in colocated mode.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16A, Section 17.1, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

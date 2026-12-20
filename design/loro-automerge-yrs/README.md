# loro / automerge / yrs

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [loro-dev/loro](https://github.com/loro-dev/loro)
* **Access & License:** `loro` **MIT**; `automerge`/`yrs` **MIT**
* **Language / Stack:** **Rust**
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`loro` / `automerge` / `yrs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `loro-dev/loro` | SPDX `MIT` | release `loro.js@0.4.5` | stars `6,371` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

These three Rust CRDT libraries provide conflict-free replicated data types for multiplayer text buffers, shared chat/review threads, structured document state, and offline-first undo/time-travel without central locking:

* **`loro` (`MIT`):** Implements Fugue/Eg-walker-inspired list/text CRDTs, movable trees, maps, and built-in version frontiers/shallow snapshots suited to operation-level edit history and time-travel provenance.
* **`automerge` (`MIT`):** Mature columnar binary document format with compact sync protocol (`bloom`-like state exchange), change-history inspection, and wide JS/Rust ecosystem bindings. Note: **`iroh-automerge` is an example repository, not a published `crates.io` dependency**.
* **`yrs` (`MIT`):** Rust port of Yjs binary encoding (`Y.Doc`, `Y.Text`, `Y.Map`, awareness protocol) providing broad wire compatibility with existing browser editors and collaborative tooling.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Pure **Rust** crates hosted inside `srx-collab` and (for operation-level provenance metadata) `srx-vcs`.
* **Licensing & supply-chain posture:** All three are permissive (`loro`, `automerge`, and `yrs` are **MIT**), compatible with Sharbh's core.
* **Schema & memory bloat risk:** Keeping full CRDT operation logs forever in hot editor buffers causes memory growth on large codebases and stalls sub-16 ms keystrokes if coupled directly to remote RPCs (the classic `xi-editor` async bottleneck).
* **No triple-CRDT dependency:** Shipping two or three CRDT engines simultaneously fragments sync wire formats, doubles binary size, and splits `DeltaDB`-style provenance schemas.
* **Verdict rationale:** Select **one** engine via ADR before freezing `DeltaDB` provenance and collaboration sync schemas.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Enables offline-first collaborative editing, structured review threads, and deterministic conflict convergence without a central operational-transform server.
* Provides compact binary delta sync suitable for encrypted relay over `iroh` streams and blind offline mailboxes.

### How Sharbh Outperforms or Uses It
* **Single-engine ADR discipline:** Sharbh explicitly mandates selecting **one** CRDT engine (`loro` vs `automerge` vs `yrs`) via Architecture Decision Record before freezing collaboration wire schemas or operation-level edit-to-thread provenance (`DeltaDB` clean-room concept).
* **Sub-16 ms editor decoupling:** Local keystrokes mutate in-process `ropey` buffers synchronously inside the UI client. Disk stays canonical for worktree files, agents mutate isolated worktrees, and CRDT deltas flush asynchronously as `(client_id, lamport_ts)` batches with `BufferRev` compare-and-swap (CAS) and explicit file leases.
* **Clean-room `DeltaDB` provenance:** Anchors code lines bidirectionally to agent threads and human review comments using immutable `jj`/`srx-vcs` `ChangeId` plus patch/AST hashes — achieving operation-level provenance without proprietary Zed Delta binaries or `AGPL-3.0` `delta-claude` plugins.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No `iroh-automerge` phantom dependency:** Treats `iroh-automerge` strictly as a reference example pattern, not a production crate.
* **No unbounded CRDT tombstone retention in hot memory:** Snapshots and compacts historical operation logs out-of-band into SQLite/CAS storage while preserving cold audit/provenance links.
* **No silent prompt injection from peer CRDT updates:** Remote collaborator comments/edits in shared rooms remain tainted until explicitly gated by a human before entering agent prompts.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A, Section 17.1, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

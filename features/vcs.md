# Feature Spec: Native VCS, Git 3.0, and Refinery

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `ade-vcs`, `ade-daemon`
* **ADRs:** [ADR-0002](../design/adr/crdt.md)
* **References:** [Feature Matrix](./matrix.md) | [Orca](../design/orca/README.md) | [Code2Prompt](../design/code2prompt/README.md)

`ade-vcs` prepares Sharbh for Git 3.0 (`SHA-1` and `SHA-256`), fast Copy-on-Write worktrees, and atomic multi-state checkpoints.

---

## 1. Core Mechanisms

* **Dual-backend VCS:** Use pure-Rust `gix` for fast lock-free repository reads and object diffs. Delegate writes safely to optional `git` CLI (`GPL-2.0` external `Interop`) or `jj`.
* **Git 3.0 readiness:** Support both `SHA-1` and `SHA-256` object formats cleanly inside internal `ObjectId` and `ChangeId` newtypes.
* **Copy-on-Write (CoW) worktrees:** Spawn isolated agent worktrees with APFS `clonefile` (macOS) or `FICLONE` reflinks (Linux) so parallel DAG tasks share disk blocks.
* **Refinery local merge queue:** Validate each ready worktree through required verification lanes before landing commits onto the target branch.
* **Two-phase `HolisticCheckpoint`:** Commit DB branch, VCS snapshot, flat-log offset, and memory snapshot under one logical `ChangeId`. Append-only `ade-audit.db`, breaker, and `ade-oracle.db` ledgers never rewind.
* **Four single-writer SQLite databases:** Separate `ade-kernel.db`, `ade-audit.db`, `ade-index.db`, and `ade-oracle.db`. Mirror audit intents from `ade-kernel.db` via a transactional outbox because SQLite WAL `ATTACH` does not commit atomically across files.
* **Pluggable `DbBranchProvider`:** Default to local SQLite snapshots; support optional `Dolt`/`DoltgreSQL` or `Neon` branches as external `Interop`.

---

## 2. Trade-offs and Mitigations

* **Non-CoW filesystems:** Fall back to sparse worktrees or standard clones cleanly when `clonefile` or `FICLONE` returns `EXDEV` or `ENOTSUP`.
* **Cross-DB migration safety:** Hold an exclusive startup lock, create a `VACUUM INTO` backup, bump `PRAGMA user_version`, use transactional DDL, and restore on error.

---

## 3. Verification Targets

* Run `ChangeId` rollback tests confirming code and kernel state rewind while `ade-audit.db` and `ade-oracle.db` remain monotonic.
* Verify `SHA-256` Git repository reads, diffs, and worktree isolation in CI.

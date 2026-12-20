# Replit Agent

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [Replit Agent](https://replit.com/products/agent)
* **Access & License:** **Proprietary** cloud SaaS
* **Language / Stack:** Cloud container/microVM infrastructure ("Agent Habitat") with **Nix** (`replit.nix`) declarative environments *(agent harness internals unverified)*
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Replit Agent**

---

## Core Concepts & Technical Mechanisms

Replit Agent delivers full-stack app generation paired with tightly synchronized state rollback across code, conversation, memory, and dev databases.

* **Holistic Checkpoints & One-Click Rollback:** Snapshots project files, installed packages, LLM conversation history, agent memory, and the **development database state** together as one unit—kept isolated from production databases.
* **Nix-Pinned Environments (`replit.nix`):** Guarantees reproducible toolchains and system libraries inside the Agent Habitat container.
* **Task-Scoped Tokens & 4-Stage Deployments:** Issues short-lived task-scoped tokens/proxies and separates provisioning, building, bundling, and promotion stages.

### Surfaces and Unofficial / Power-User Variations
* **Cloud Web:** Delivers full-stack generation inside Replit-hosted cloud containers.
* **Replit Desktop:** Provides sandboxed local environments through Microsoft Execution Containers.
* **Replit Mobile:** Offers iOS and Android apps with agent chat, multi-file tabs, and live artifact previews.

---

## Architectural Trade-offs & Limitations

* **Closed cloud coupling:** Depends on Replit's proprietary stack and managed database services, even with local containers in Replit Desktop.
* **Audit/rewind hazard if naive:** Rolling back logs or safety counters alongside workspace files can erase security evidence or reset runaway-spend breakers if append-only ledgers are not separated from rewindable state.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Jointly snapshotting files, chat history, agent memory, and dev database state eliminates split-brain debugging after failed agent edits.
* Keeping dev DB branches isolated from production prevents destructive schema migrations during iteration.
* Declarative environment pinning and task-scoped token proxies limit drift and credential blast radius.

### How Sharbh Outperforms or Uses It
* **Two-phase `HolisticCheckpoint` WAL manifest:** Sharbh clean-room implements atomic rollback in `srx-kernel` binding `{checkpoint_id, change_id, repo_algo, worktree_oid, session_log_offset, sqlite_snapshot_id, db_branch_ref, phase}` with explicit states (`Preparing | Committed | RollingBack | Degraded`) over single-writer SQLite (`srx-kernel.db`) and optional `DbBranchProvider` (`Dolt`/`DoltgreSQL`, `Neon`, `Supabase`).
* **Non-rewindable append-only ledgers:** Unlike naive all-in-one rollback, Sharbh **never** rewinds `srx-audit.db`, the 5 circuit-breaker counters, `srx-oracle` probe counts, or `sigstore` attestations—emitting superseding tombstones instead. External side effects (`git push`, cloud triggers) and non-branchable DBs are explicitly badged `Non-Reversible` before restore executes.
* **Local-first environment & credential isolation:** Replaces hosted Replit containers with local `SandboxProvider` backends plus host credential-injecting egress proxies—operating offline (`Local-Full`) with zero SaaS lock-in.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary hosted cloud containers and managed DB lock-in.
* Rewinding audit logs, safety counters, or oracle probe budgets during workspace rollback.
* Silently discarding non-reversible external side effects without pre-restore warnings.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

# ForgeCode (`tailcallhq/forgecode`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [tailcallhq/forgecode](https://github.com/tailcallhq/forgecode)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** Cargo workspace (`forge_domain`, `forge_services`, `forge_infra`, `forge_repo`, `forge_app`, `forge_main`) supporting 300+ LLM models
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ForgeCode** (`tailcallhq/forgecode`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tailcallhq/forgecode` | SPDX `Apache-2.0` | release `v2.14.0` | stars `7,639` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Clean Layered Rust Workspace
* Separates domain types (`forge_domain`), business logic (`forge_services`), concrete OS/HTTP/MCP/process infrastructure (`forge_infra`), persistence (`forge_repo`), application orchestration (`forge_app`), and CLI/TUI/ZSH entrypoints (`forge_main`).
* Exposes a native **MCP** client and routes across 300+ LLM models.

### Subagents, Compaction, Doom-Loop Detection & Snapshots
* Dispatches scoped **subagents** through an internal `task` tool supporting session resumption (`session_id`) and custom definitions stored in `.forge/agents/`.
* Includes a **compaction engine** (`crates/forge_domain/src/compact/`) with manual/auto thresholds and **doom-loop detection** to break repetitive failing tool calls.
* Provides Git worktree isolation (`--sandbox <NAME>`) paired with `Policy` enums (`Allow`/`Deny`/`Confirm`), plus snapshot/rewind undo via **`forge_snaps`** (`fs_undo`).

### Surfaces and Unofficial / Power-User Variations
* **Rust CLI and TUI:** Provides interactive shell mode, ZSH hooks, and headless automation in one workspace binary.
* **VS Code companion extension:** Adds `@[file:line]` reference helpers and a terminal trigger beside the Rust CLI/TUI.
* **Built-in subagents:** Ships `Muse`, `Forge`, and `Sage` as default agent profiles alongside custom `.forge/agents/` definitions.

---

## Architectural Trade-offs & Limitations

* **Workspace-level, not OS-kernel, sandboxing:** `--sandbox <NAME>` isolates files via Git worktrees and application-layer `Policy` enums rather than verified kernel boundaries (`Landlock`/`seccomp`, Seatbelt, `bwrap`, or microVMs), leaving child shell commands running with host user privileges.
* **No native ACP server mode:** Lacks native **ACP** interoperability (open/inactive upstream Issue `#2968` on `tailcallhq/forgecode`), blocking clean drop-in attachment from external editors.
* **File-only snapshots:** `forge_snaps` (`fs_undo`) rewinds working files without binding conversation offsets, SQLite state, or branchable database references into a two-phase multi-store checkpoint.
* **Single-CLI scope:** Does not coordinate a persistent Task DAG IR, single-lease claiming, sequential Refinery merge queue, or blind holdout oracle.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Well-factored Apache-2.0 Rust workspace separation (`domain`/`services`/`infra`/`repo`) keeping core logic testable and decoupled from I/O.
* Practical runtime safety primitives: resumable `task` subagents, compaction with **doom-loop detection**, worktree isolation, and `forge_snaps` rewind undo.

### How Sharbh Outperforms or Uses It
* **Disposable worker architecture enforcing hard crate boundaries:** Extends ForgeCode's layering into multi-process isolation — `<50 MB` idle `srxd`, crash-isolated `srx-pty`, and 8 lazy disposable workers governed by `cargo tree` boundary checks and a host-wide Resource Lease Broker.
* **Kernel confinement + `Cedar` policies replacing app-level `Policy` enums:** Upgrades `--sandbox <NAME>` and `Allow`/`Deny`/`Confirm` enums to Z3-analyzable **`Cedar`** policies (`forbid`-overrides-`permit`) paired with OS-level `srx-sandbox` (`Landlock` + `seccompiler` / `bwrap` / Seatbelt / microVM) and host credential-injecting egress proxies.
* **Two-phase `HolisticCheckpoint` replacing `forge_snaps`:** Upgrades file-only `fs_undo` to a two-phase WAL manifest binding `{checkpoint_id, change_id, repo_algo, worktree_oid, session_log_offset, sqlite_snapshot_id, db_branch_ref, phase}` while guaranteeing append-only ledgers (`srx-audit.db`, 5 circuit breakers, `srx-oracle` probe counts, `sigstore` attestations) never rewind.
* **Persistent doom-loop circuit breakers & native ACP:** Moves doom-loop detection into `srxd`'s non-rewindable SQLite circuit breakers so retries cannot bypass caps via rollback, and implements native ACP/MCP support across Sharbh's extension planes.

### Structural Weaknesses Sharbh Refuses to Inherit
* Relying on Git worktrees and application-layer `Allow`/`Deny`/`Confirm` enums as a substitute for OS kernel sandboxing.
* Missing native ACP server mode limiting IDE and orchestrator interoperability.
* File-only undo snapshots that drift out of sync with agent session history, SQLite state, and external side effects.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 18.1, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

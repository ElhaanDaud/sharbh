# Plandex (`plandex-ai/plandex`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **MIT** *(Plandex Cloud began winding down October 3, 2025; GitHub repo remains unarchived for local/self-hosted BYOK runs)*
* **Language / Stack:** **Go** (CLI + local REST server with 60+ endpoints), Docker Compose + PostgreSQL, Tree-sitter (30+ languages)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Plandex** (`plandex-ai/plandex`)

---

## Core Concepts & Technical Mechanisms

### Cumulative Diff Review Sandbox
* Quarantines multi-file AI edits inside an isolated **cumulative staging sandbox** separate from the developer's working files.
* Supports incremental plan accumulation, step-by-step diff review, branch exploration, rewinding, and selective hunk/file application once changes are verified.

### Tree-Sitter Project Maps & Model Packs
* Extracts classes, signatures, and imports across 30+ languages using Tree-sitter to load selective code slices targeting large effective contexts (advertised up to 2M tokens).
* Routes tasks across providers through declarative JSON model-pack definitions balancing cost and capability per step.

---

## Architectural Trade-offs & Limitations

* **Heavy Go + Docker + PostgreSQL dependency stack:** Running a single-developer coding agent locally requires a Go REST server (60+ endpoints), Docker Compose, and PostgreSQL — excessive RAM, startup latency, and operational complexity for an offline desktop/TUI ADE.
* **Post-cloud low upstream momentum:** Following the October 2025 wind-down of Plandex Cloud, upstream development slowed.
* **Missing native MCP, ACP, and OS sandboxing:** Lacks verified upstream native MCP/ACP interoperability (mostly community forks/patches) and does not provide kernel-level `Landlock`/`seccomp`/microVM confinement for arbitrary build/test execution.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Cumulative diff review sandbox** protects working files during large multi-file refactors, letting humans inspect, branch, rewind, and selectively apply accumulated edits before touching the active checkout.
* Language-aware Tree-sitter slice loading and role-based model routing keep token usage bounded across big repositories.

### How Sharbh Outperforms or Uses It
* **Native Rust staging sandbox in `ade-vcs` with zero Go/Docker/Postgres:** Clean-room reimplements Plandex's cumulative diff sandbox using APFS `clonefile` / Linux `FICLONE` CoW worktrees, shadow-Git pre-turn trees, `ChangeId`-keyed immutable history, and two-phase **`HolisticCheckpoint`** manifests backed by single-writer SQLite WAL (`ade-kernel.db`) — eliminating the 60-endpoint Go server and Docker/PostgreSQL stack.
* **Integrated editor + hunk-level Refinery apply:** Surfaces accumulated worktree diffs directly inside Sharbh's in-process `ropey` + Tree-sitter diff view for selective hunk/file apply, branching, or sequential **Refinery** verify-before-merge gating.
* **Full protocol & isolation stack:** Pairs Tree-sitter + SCIP/PageRank indexing (`ade-index-worker`) and local/BYOK model routing (`ade-llm-worker`) with native **MCP** (`rmcp`), **ACP**, and OS-level `ade-sandbox` confinement (`Landlock`/`seccomp`/microVM) plus `ade-oracle` blind holdouts.

### Structural Weaknesses Sharbh Refuses to Inherit
* Requiring Docker Compose and PostgreSQL just to stage multi-file diffs on a local laptop.
* Stalled post-cloud-shutdown Go codebase lacking native MCP, ACP, and OS kernel sandboxing.
* Unsynchronized staging buffers disconnected from SQLite session history, audit logs, and DB branch checkpoints.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Sections 4, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

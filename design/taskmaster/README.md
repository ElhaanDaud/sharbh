# Taskmaster

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [eyaltoledano/claude-task-master](https://github.com/eyaltoledano/claude-task-master)
* **Access & License:** Source-available, **Commons Clause** *(non-OSI restriction incompatible with `MIT OR Apache-2.0` core)*
* **Language / Stack:** Node.js / JavaScript CLI
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Taskmaster**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eyaltoledano/claude-task-master` | SPDX `NOASSERTION` | release `task-master-ai@0.43.1` | stars `28,641` | pushed `2026-12-15` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Taskmaster parses Product Requirements Documents (PRDs) into JSON subtask graphs with status flags and dependency edges consumed by CLI coding agents via MCP/CLI commands.

---

## Architectural Trade-offs & Limitations

* **Non-OSI Commons Clause restriction:** Fails Sharbh's clean-room permissive license gate (`AGENTS.md` Section 1).
* **Node.js flat-JSON fragility:** Stores concurrent agent task states in flat JSON files without transactional SQLite leasing, idempotency keys, or worktree isolation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Highlighted demand for structured PRD-to-task dependency graphs exposed directly to coding agents.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Zero source, prompt, or package reuse.
* Sharbh replaces PRD subtask graphs natively using its transactional SQLite **Task DAG IR** (`srx-kernel.db`) with CoW worktree leases, `agtx` (Apache-2.0) Kanban schema inspiration, and `srx-oracle` completion verification.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero Commons Clause licensing contamination and zero unguarded flat-JSON multi-agent task queues.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

# Get Shit Done (`get-shit-done` / `gsd-2`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [gsd-build/get-shit-done](https://github.com/gsd-build/get-shit-done)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Markdown procedural workflows + `.planning/` disk state + subagent dispatch (CLI/prompt harness)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Get Shit Done (`get-shit-done` / `gsd-2`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gsd-build/get-shit-done` | SPDX `MIT` | release `v1.42.3` | stars `64,033` | pushed `2026-05-31` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

GSD tackles **context rot**—the measurable quality drop observed when coding agents operate past ~30–50% context-window fill—by moving all durable project state onto disk and keeping every execution step inside a fresh, tightly scoped subagent.

### `.planning/` Disk State Model

| Artifact | Purpose |
| :--- | :--- |
| **`PROJECT.md`** | High-level system goals and constraints. |
| **`REQUIREMENTS.md`** | Numbered requirements (`REQ-001`, …) mapped to phases. |
| **`ROADMAP.md`** | Milestone sequence broken into ordered phases. |
| **`STATE.md`** | Living checkpoint: YAML frontmatter (machine counters, milestone/phase flags) + concise human digest of position, blockers, and next step. |
| **`phases/NN-PP-PLAN.md`** | Atomic execution spec with YAML `wave`/`depends_on`/target-files frontmatter and XML-structured tasks (`<read_first>`, `<action>`, `<verify>`) capped at 2–3 tasks per plan. |

### Thin Orchestrator + Fresh Subagent Waves

1. The orchestrator reads only `STATE.md` and plan frontmatter—never absorbing raw code edits or compiler logs.
2. Independent `PLAN.md` nodes in the same `wave` dispatch concurrently to fresh-context subagents.
3. Each plan ends with **goal-backward verification** checking requirement satisfaction before advancing `STATE.md`.

---

## Architectural Trade-offs & Limitations

* **Markdown/YAML parsing fragility:** Scheduling DAGs by reading free-form Markdown/XML frontmatter inside an LLM invites malformed state updates, stale locks, and accidental dependency cycles.
* **No true worktree/OS isolation by default:** Parallel wave tasks risk file conflicts and dirty-tree races when backed only by prompt conventions rather than isolated CoW worktrees and file leases.
* **Unchecked resume races:** Concurrent agents updating `.planning/STATE.md` directly on disk can overwrite each other's progress counters without transactional SQLite locking.
* **Heavy ceremony for one-line fixes:** Creating full `PROJECT`/`REQUIREMENTS`/`ROADMAP` hierarchies is overkill for targeted bugfixes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proved that **Thin Orchestrator + Fresh Subagent Waves** plus capped 2–3-task atomic plans materially outperform monolithic long-context agent threads—especially for smaller local models.
* `STATE.md` + `PLAN.md` makes work resumable across restarts and human handoffs.

### How Sharbh Outperforms or Uses It
* **Compiled Rust Task DAG IR inside `srx-kernel`:**
  * Replaces regex/LLM-parsed Markdown state with typed, transactional SQLite tables in `srx-kernel.db` (`idempotency_key`, `request_sha256`, `UNIQUE WHERE released_at IS NULL` leases—preventing concurrent `STATE.md` overwrite races).
  * Compiles `wave` / `depends_on` / `target_files` into a cycle-checked DAG scheduled natively by Sharbh's orchestrator; independent wave nodes run in parallel CoW git worktrees (`APFS clonefile` / Linux `FICLONE`) with explicit file leases.
  * Runs each task inside a **fresh-context micro-worker** receiving only `<read_first>` symbol slices from `srx-index`, enforcing the <30% context-fill budget mechanically.
  * Runs goal-backward checks inside `srx-oracle` (`AuthorView`/`AuditorView` separation) so executors cannot rewrite tests to satisfy `<verify>`.
* **GSD importer / exporter:** Supports reading legacy `.planning/` directories into Sharbh's Task DAG IR and optionally exporting readable Markdown projections for Git history.
* **Adaptive sizing:** Auto-bypasses multi-file phase ceremony for single-hunk edits while preserving strict wave orchestration for multi-file features.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never uses unguarded concurrent Markdown files as the authoritative multi-agent scheduler database.
* Never runs parallel wave executors against the same mutable working directory.
* Never relies on an LLM to remember dependency edges, retry counts, or wave completion flags.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

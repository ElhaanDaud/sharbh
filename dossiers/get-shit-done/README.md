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

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Prompt/slash workflow harness running inside host CLI coding agents. |
| **TUI** | None | No standalone terminal UI ships. |
| **Desktop GUI** | None | No desktop client ships. |
| **IDE** | Indirect | Installs `.planning/` workflows into host IDE agents. |
| **Web** | None | Repository docs only. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet client ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Disk state root:** Keeps `PROJECT.md`, `REQUIREMENTS.md`, `ROADMAP.md`, `STATE.md`, and `phases/NN-PP-PLAN.md` inside `.planning/`.
* **Plan frontmatter keys:** YAML headers declare `wave`, `depends_on`, and `target_files` to sequence parallel execution batches.
* **Structured task blocks:** XML tags `read_first`, `action`, and `verify` cap each `PLAN.md` at `2`–`3` focused tasks.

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

* **Durable disk checkpoint (`STATE.md`):** Stores machine counters and current phase position outside volatile chat history.
* **Thin orchestrator loop:** Reads only `STATE.md` and `PLAN.md` frontmatter, avoiding raw edits and noisy compiler logs.
* **Wave-scoped concurrency:** Dispatches independent `wave` nodes simultaneously into fresh-context subagents capped at `2`–`3` tasks.
* **Context-fill ceiling:** Targets under `30%` context-window fill per worker using explicit `read_first` file lists.
* **Goal-backward verification:** Executes `verify` requirement checks before advancing `STATE.md` counters.

```mermaid
flowchart LR
    State["STATE.md + ROADMAP.md"] --> Orch["Thin Orchestrator"]
    Orch --> Wave["Wave Subagents (2-3 Tasks Each)"]
    Wave --> Verify["Goal-Backward Verify"]
    Verify --> Next["Updated STATE.md Checkpoint"]
```

---

## Release Notes and Feature Evolution

* **`v1.42.3` (`pushed 2026-05-31`, `64,033` stars, `MIT`, `ARCHIVED`):** Popularized `.planning/` disk checkpoints, thin-orchestrator wave dispatch, and `2`–`3`-task atomic plans before upstream archival.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **System charter** | `.planning/PROJECT.md` | High-level goals and constraints | Root spec / ADR context |
| **Requirements list** | `.planning/REQUIREMENTS.md` | Numbered `REQ-001` items mapped to phases | Typed `srx-kernel.db` task graph |
| **Milestone plan** | `.planning/ROADMAP.md` | Ordered phase sequence | `plan/README.md` DAG |
| **Living checkpoint** | `.planning/STATE.md` | YAML counters and blocker digest | Transactional SQLite state |
| **Atomic wave spec** | `phases/NN-PP-PLAN.md` | `wave`, `depends_on`, `target_files`, `read_first`, `verify` | CoW worktrees + `srx-oracle` |

---

## Developer Workflow Analysis

1. **Initialize `.planning/`:** Developer authors `PROJECT.md`, `REQUIREMENTS.md`, and `ROADMAP.md` for the milestone.
2. **Read thin state:** Orchestrator loads only `STATE.md` and `PLAN.md` frontmatter to select the next wave.
3. **Run fresh wave:** Independent `PLAN.md` nodes dispatch to fresh subagents kept below `30%` context fill.
4. **Verify and advance:** Workers execute goal-backward `verify` checks and update `STATE.md` before the next wave starts.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `64,033` GitHub stars at archival (`gsd-build/get-shit-done`, `v1.42.3`, pushed `2026-05-31`).
* **Scoping targets:** Aims for under `30%` context-window fill with `2`–`3` tasks per atomic plan.
* **Completion delta:** Exact pass-rate gains versus monolithic threads remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Archived maintenance status:** Receives zero upstream security or bug fixes after `2026-05-31`.
* **Concurrent write races:** Parallel workers updating `.planning/STATE.md` overwrite counters without SQLite transactions.
* **Shared working tree hazard:** Prompt-based waves collide on files unless backed by isolated CoW worktrees and leases.
* **LLM-parsed YAML fragility:** Free-form frontmatter edits risk dependency cycles or lost retry metadata.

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

## Primary Sources

* [gsd-build/get-shit-done GitHub Repository (Archived)](https://github.com/gsd-build/get-shit-done)
* [GSD Releases (`v1.42.3`)](https://github.com/gsd-build/get-shit-done/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

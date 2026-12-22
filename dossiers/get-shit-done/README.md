# Get Shit Done (`get-shit-done` / `gsd-core`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [gsd-build/get-shit-done](https://github.com/gsd-build/get-shit-done) (archived; active successor: **`open-gsd/gsd-core`**, `@opengsd/gsd-core`)
* **Access & License:** Open-source, **MIT** (archived original repository; active governance moved to Open GSD)
* **Language / Stack:** Markdown procedural workflows, `.planning/` disk state (`PROJECT.md`, `REQUIREMENTS.md`, `ROADMAP.md`, `STATE.md`, `phases/NN-PP-PLAN.md`), XML task blocks, and fresh-context subagent wave dispatch
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Get Shit Done (`get-shit-done` / `gsd-2`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gsd-build/get-shit-done` | SPDX `MIT` | release `v1.42.3` | stars `64,025` | pushed `2026-05-31` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Installer and slash-command harness (`npx @opengsd/gsd-core@latest` / `npx get-shit-done-cc@latest`) running inside host CLI coding agents. |
| **TUI** | None | No standalone terminal UI ships. |
| **Desktop GUI** | None | No desktop client ships. |
| **IDE** | Indirect | Installs `.planning/` workflows into host IDE agents (`Cursor`, `VS Code`, `Claude Code`). |
| **Web** | None | Repository docs only. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet client ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Active successor install:** Use `npx @opengsd/gsd-core@latest` (`open-gsd/gsd-core`) instead of the archived `gsd-build/get-shit-done` repo.
* **Disk state root:** Keeps `PROJECT.md`, `REQUIREMENTS.md`, `ROADMAP.md`, `STATE.md`, and `phases/NN-PP-PLAN.md` inside `.planning/`.
* **Plan frontmatter keys:** YAML headers declare `wave`, `depends_on`, and `target_files` to sequence parallel execution batches.
* **Structured task blocks:** XML tags `read_first`, `action`, and `verify` cap each `PLAN.md` at `2`–`3` focused tasks.

---

## Core Concepts & Technical Mechanisms

GSD (`v1.42.3`, archived and continued under `open-gsd/gsd-core`) combats **context rot** — quality degradation once agent context fill passes ~30–50% — by storing durable state on disk and dispatching fresh-context subagent waves.

### `.planning/` Disk State Model

| Artifact | Purpose |
| :--- | :--- |
| **`PROJECT.md`** | High-level system goals and constraints. |
| **`REQUIREMENTS.md`** | Numbered requirements (`REQ-001`, …) mapped to phases. |
| **`ROADMAP.md`** | Milestone sequence broken into ordered phases. |
| **`STATE.md`** | Living checkpoint: YAML frontmatter (machine counters, milestone/phase flags) + concise human digest of position, blockers, and next step. |
| **`phases/NN-PP-PLAN.md`** | Atomic execution spec with YAML `wave`/`depends_on`/target-files frontmatter and XML-structured tasks (`read_first`, `action`, `verify`) capped at 2–3 tasks per plan. |

### Thin Orchestrator + Fresh Subagent Waves

* **Archived original & active successor:** `gsd-build/get-shit-done` went read-only on `2026-05-31`; active community maintenance transitioned to **GSD Core** (`open-gsd/gsd-core`).
* **Durable disk checkpoint (`STATE.md`):** Stores machine counters and current phase position outside volatile chat history for cross-session resumability.
* **Thin orchestrator loop:** Reads only `STATE.md` and `PLAN.md` frontmatter, avoiding raw edits and noisy compiler logs.
* **Wave-scoped concurrency:** Dispatches independent `wave` nodes simultaneously into fresh-context subagents capped at `2`–`3` tasks.
* **Context-fill ceiling:** Targets under `30%` context-window fill per worker using explicit `read_first` file lists.
* **Goal-backward verification:** Executes `verify` requirement checks before advancing `STATE.md` counters.

```mermaid
flowchart LR
    State["STATE.md + ROADMAP.md"] --> Orch["Thin Orchestrator (srx-kernel Task DAG)"]
    Orch --> Wave["Wave Subagents (2-3 Tasks, CoW Worktree)"]
    Wave --> Verify["Goal-Backward Verify (srx-oracle)"]
    Verify --> Next["Transactional SQLite Checkpoint"]
```

---

## Release Notes and Feature Evolution

* **`v1.42.3` (`pushed 2026-05-31`, `64,033` stars, `MIT`, `ARCHIVED`):** Popularized `.planning/` disk checkpoints, thin-orchestrator wave dispatch, and `2`–`3`-task atomic plans before upstream archival and community handoff to `open-gsd/gsd-core`.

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

* **Adoption snapshot:** `64,033` GitHub stars at archival (`gsd-build/get-shit-done`, `v1.42.3`, pushed `2026-05-31`, `MIT`).
* **Scoping targets:** Aims for under `30%` context-window fill with `2`–`3` tasks per atomic plan.
* **Completion delta:** Exact pass-rate gains versus monolithic threads remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Archived maintenance status:** Receives zero upstream security or bug fixes after `2026-05-31`; unpinned references miss governance moves to `open-gsd/gsd-core`.
* **Concurrent write races:** Parallel workers updating `.planning/STATE.md` overwrite counters without SQLite transactions.
* **Shared working tree hazard:** Prompt-based waves collide on files unless backed by isolated CoW worktrees and leases.
* **LLM-parsed YAML fragility:** Free-form frontmatter edits risk dependency cycles or lost retry metadata.
* **High ceremony for tiny fixes:** Generating `PROJECT.md`, `REQUIREMENTS.md`, and `ROADMAP.md` wastes overhead on single-hunk bugfixes.

---

## SWOT Analysis

* **Strengths:** Validated thin-orchestrator + fresh subagent waves, `<30%` context-fill target, `2–3`-task atomic plans, readable `.planning/` files, `MIT`, and `64,033` stars (`v1.42.3`).
* **Weaknesses:** **Original repo `ARCHIVED` `2026-05-31`** (governance moved to `open-gsd/gsd-core`); concurrent `STATE.md` write races; shared checkout hazards; fragile LLM-parsed YAML.
* **Opportunities:** Compiles `.planning/` wave semantics cleanly onto transactional SQLite Task DAG IR and CoW worktrees ([ADR-0006](../../adr/0006-transport.md), [specs/kernel.md](../../specs/kernel.md)).
* **Threats:** Teams pinning the archived `gsd-build/get-shit-done` repo receive zero security or compatibility fixes after `2026-05-31`.

---

## Competitive Positioning and TCO

| Dimension | GSD (`v1.42.3`, `ARCHIVED`) | Sharbh `srx-kernel` Task DAG |
| --- | --- | --- |
| Primary license | `MIT` (archived; see `gsd-core`) | Active `MIT` core |
| Idle footprint | Markdown + `npx` harness | Single pure-Rust `srxd` (`<50 MB`) |
| Scheduler state | Flat `.planning/STATE.md` | Transactional `srx-kernel.db` (`specs/kernel.md`) |
| Parallel isolation | Shared working directory | CoW `clonefile` / `FICLONE` worktrees |
| Verification gate | Prompt `verify` step | Blinded `srx-oracle` airlock |
| Sizing flexibility | Full multi-file ceremony | Adaptive single-hunk vs. wave mode |

* **Operational TCO:** Moving off archived Markdown scheduling removes concurrent counter races and avoids multi-file ceremony on tiny fixes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Solo engineer:** Wants fresh-context workers capped under `30%` fill so quality never degrades mid-milestone.
* **Parallel swarm team:** Wants transactional wave scheduling without workers overwriting `STATE.md` counters.
* **Maintainer:** Wants an actively maintained runtime rather than an archived repository from `2026-05-31`.
* **Switching costs:** Low; Sharbh's legacy importer ingests `.planning/` folders cleanly while skipping heavy ceremony on small edits.

---

## STRIDE Threat Model

| Category | Risk in GSD (`v1.42.3`) | Mitigation in Sharbh (`srx-kernel`) |
| --- | --- | --- |
| **Spoofing** | Stale archived `npx` ref pulls unexpected fork | Pin active verified `srx` releases |
| **Tampering** | Parallel workers overwrite `STATE.md` counters | ACID SQLite transactions (`specs/kernel.md`) |
| **Repudiation** | Missing tamper-proof wave completion ledger | Signed receipts in `srx-audit.db` |
| **Information Disclosure** | Shared tree leaks context across wave tasks | Isolated CoW worktrees + `read_first` slices |
| **Denial of Service** | LLM-parsed YAML creates dependency cycles | Typed Task DAG validator + cycle reject |
| **Elevation of Privilege** | Executor runs `verify` checks on own diff | Blinded `srx-oracle` `AuditorView` split |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Archived repo receives zero fixes | Aging prompt/harness breakage | Medium | Repo `ARCHIVED` status | Use active `srx-kernel` (or `open-gsd/gsd-core`) |
| Concurrent `STATE.md` race | Lost task progress or double run | High | Counter / file conflict | `idempotency_key` + single-lease SQLite |
| Shared checkout collision | Corrupted edits across wave | High | Git dirty-tree conflict | Per-task CoW worktrees (`specs/kernel.md`) |
| Broken YAML `depends_on` | Deadlocked wave graph | Medium | Parser / DAG error | Compiled typed Task DAG IR (`ADR-0006`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and multi-agent harness users on `Claude Code`, `Cursor`, or `VS Code` who fight context rot past `30–50%` context fill. |
| **Positioning & Messaging** | Popularized `.planning/` disk state (`PROJECT.md`, `REQUIREMENTS.md`, `ROADMAP.md`, `STATE.md`) and thin-orchestrator `<30%` waves (`2–3` tasks per `PLAN.md`) to beat context rot. |
| **Distribution & Acquisition Channels** | Achieved massive viral pull on GitHub (`64,025` stars at `v1.42.3`) and `npx get-shit-done-cc@latest` before archival (`2026-05-31`) and handoff to `@opengsd/gsd-core`. |
| **Pricing, Packaging & Monetization** | Distributed as `$0` `MIT` Markdown workflows and `npx` installers (`open-gsd/gsd-core` successor); commercial offerings or paid tiers remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve slash-command onboarding: initialize `.planning/` files, dispatch wave subagents with XML `read_first`/`action`/`verify` blocks, and advance `STATE.md` counters. |
| **Ecosystem, Partnerships & Moats** | Built strong mindshare across host CLI/IDE agents (`Cursor`, `Claude Code`), though governance transition to `open-gsd/gsd-core` split historical brand momentum. |
| **Retention, Expansion & Risks** | Original repo went `ARCHIVED` on `2026-05-31` with zero new fixes; concurrent `STATE.md` write races, shared worktree collisions, and fragile LLM-parsed YAML cause friction. |

### Sharbh Counter-GTM Playbook

* **Archival and race-condition displacement wedge:** Target teams stuck on the archived `gsd-build/get-shit-done` repo (`2026-05-31`). Displace `STATE.md` counter overwrites, shared working-tree collisions, and heavy ceremony on single-hunk fixes.
* **Transactional DAG and CoW migration:** Import `.planning/` folders into compiled `srx-kernel.db` Task DAG IR (`idempotency_key`, `request_sha256`, `UNIQUE WHERE released_at IS NULL` leases in `specs/kernel.md`). Run isolated APFS `clonefile` or Linux `FICLONE` worktrees fed `read_first` slices from `srx-index` and blinded `srx-oracle` (`AuthorView`/`AuditorView`) checks (`ADR-0006`).
* **Active `MIT` runtime counter-messaging:** Replace brittle LLM-parsed Markdown state and `npx` scripts with an active pure-Rust `<50 MB` `srxd` daemon that offers adaptive single-hunk vs wave sizing and `srx-audit.db` receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Validated **thin orchestrator + fresh subagent waves** and capped 2–3-task plans as durable defenses against context rot, especially for local models.
* Human-readable `.planning/` files aid onboarding and cross-session handoffs.

### How Sharbh Outperforms or Uses It
* **Compiled Rust Task DAG IR:** Replaces LLM-parsed Markdown with transactional SQLite tables in `srx-kernel.db` (`idempotency_key`, `request_sha256`, `UNIQUE WHERE released_at IS NULL` file leases, [specs/kernel.md](../../specs/kernel.md)).
* **True CoW parallel waves:** Dispatches independent wave nodes inside isolated `APFS clonefile` / Linux `FICLONE` worktrees with fresh `<30%`-context micro-workers fed `read_first` slices from `srx-index` ([ADR-0006](../../adr/0006-transport.md)).
* **Blind holdout checks:** Runs goal-backward `verify` gates inside `srx-oracle` (`AuthorView`/`AuditorView` separation) so executors cannot game tests.
* **Legacy importer and adaptive sizing:** Imports `.planning/` directories cleanly and skips multi-file ceremony for single-hunk edits.

### Structural Weaknesses Sharbh Refuses to Inherit
* No unguarded concurrent Markdown files acting as the multi-agent scheduler database.
* No parallel wave executors sharing one mutable working directory.
* No relying on LLM memory for dependency edges, retries, or completion counters.

---

## Primary Sources

* [gsd-build/get-shit-done archived GitHub repository](https://github.com/gsd-build/get-shit-done)
* [GSD Releases (`v1.42.3`)](https://github.com/gsd-build/get-shit-done/releases)
* [GSD Core successor (`open-gsd/gsd-core`)](https://github.com/open-gsd/gsd-core)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 7, 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

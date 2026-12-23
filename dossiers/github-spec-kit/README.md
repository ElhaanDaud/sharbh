# GitHub Spec Kit

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [github/spec-kit](https://github.com/github/spec-kit)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Python CLI (`specify`) + Markdown templates + shell/PowerShell bootstrap scripts + `.specify/` artifact directory
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **GitHub Spec Kit** (`github/spec-kit`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/spec-kit` | SPDX `MIT` | release `v1.5.1` | stars `156,440` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Python `specify` CLI (`specify init`) bootstraps `.specify/` artifacts and agent prompts. |
| **TUI** | Partial | Interactive init prompts; bypassed with `--non-interactive` in CI. |
| **Desktop GUI** | None | No standalone desktop app ships. |
| **IDE** | Skill / plugin | Generates slash commands for `copilot`, `claude`, `cursor`, and `gemini`. |
| **Web** | None | Docs and repository templates only. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Non-interactive CI init:** `specify init . --integration <copilot|claude|cursor|gemini> --non-interactive --script <sh|ps|py>` runs headlessly without prompts.
* **In-place bootstrap:** Passing `.` or `--here` initializes `.specify/` inside an existing repository instead of creating a subfolder.
* **Slash command suite:** Installs `/speckit-constitution`, `/speckit-tasks`, and `/speckit-implement` into the chosen agent prompt folder.

---

## Core Concepts & Technical Mechanisms

GitHub Spec Kit formalizes **Specification-Driven Development (SDD)** as a version-controlled, agent-agnostic artifact pipeline stored under `.specify/`:

* **Root artifact directory:** Stores all versioned specification contracts, reusable templates, and helper scripts inside `.specify/` alongside repository source code.
* **CLI bootstrap command:** Runs `specify init` through the Python `specify` package to scaffold workspace folders and target prompt files.
* **In-place initialization:** Accepts a target directory path or `--here` flag so teams add `.specify/` inside active repositories without nested subfolders.
* **Governance contract (`constitution.md`):** Stores repository-wide architecture rules and quality invariants in `.specify/memory/constitution.md` for every downstream phase.
* **Specification and clarification:** Captures user behavior in `Specify` and resolves open ambiguity markers in `Clarify` before technical design starts.
* **Technical planning and analysis:** Converts approved specs into architecture plans during `Plan` and checks cross-artifact consistency during `Analyze`.
* **Ordered execution checklist (`tasks.md`):** Emits sequential task checkboxes in `tasks.md` for target agents to execute during `Implement`.
* **Template skeleton layout:** Maintains `spec-template.md`, `plan-template.md`, and `tasks-template.md` inside `.specify/templates/` so agents format outputs uniformly.
* **Agent prompt targets:** Uses `--integration` to emit prompt files for `copilot`, `claude`, `cursor`, and `gemini` directories.
* **Slash command surface:** Installs `/speckit-constitution`, `/speckit-tasks`, and `/speckit-implement` commands to drive each workflow stage inside host agents.
* **Headless CI and script backends:** Supports `--non-interactive` execution and selectable `sh`, `ps`, and `py` helper scripts under `.specify/scripts/`.

```mermaid
flowchart LR
    A["Constitution"] --> B["Specify"]
    B --> C["Clarify"]
    C --> D["Plan"]
    D --> E["Analyze"]
    E --> F["Tasks (tasks.md)"]
    F --> G["Implement"]
```

---

## Release Notes and Feature Evolution

* **`v1.5.1` (`pushed 2026-12-17`, `156,316` stars, `MIT`):** Active 7-stage SDD pipeline adding `--integration` selection, `--non-interactive` CI initialization, and selectable `--script sh|ps|py` helper backends.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / File / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Workspace init** | `specify init <name|.> --here` | Creates `.specify/` in new or existing repo | Pure-Rust `.specify/` importer |
| **Agent selection** | `--integration <copilot|claude|cursor|gemini>` | Targets host prompt directory | Canonical `.agents/` 6-runtime sync |
| **Headless mode** | `--non-interactive` | Uses defaults for CI and agent harnesses | Deterministic `srx flow` flags |
| **Script backend** | `--script <sh|ps|py>` | Selects `.specify/scripts/` runtime variant | Zero-script pure-Rust `srx-xtask` |
| **Governance contract** | `.specify/memory/constitution.md` | Root rulebook read by all downstream phases | `ast-grep-core` Tier 0 + `Cedar` |
| **Phase commands** | `/speckit-constitution`, `/speckit-tasks`, `/speckit-implement` | Drives specification and execution order | Compiled Task DAG IR + CoW worktrees |

---

## Developer Workflow Analysis

1. **Bootstrap workspace:** Developer runs `specify init . --integration copilot --non-interactive --script sh` to scaffold `.specify/` and agent commands.
2. **Author constitution:** Developer writes architectural rules and stack limits inside `.specify/memory/constitution.md` via `/speckit-constitution`.
3. **Draft feature pipeline:** Agent steps through `Specify -> Clarify -> Plan -> Analyze -> Tasks` to emit an ordered `tasks.md` checklist.
4. **Implement tasks:** Agent executes `/speckit-implement` sequentially against `tasks.md` checkboxes.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `156,316` GitHub stars (`github/spec-kit`, release `v1.5.1`, pushed `2026-12-17`).
* **Pipeline footprint:** Enforces `7` sequential SDD stages backed by `3` core templates under `.specify/templates/`.
* **Compliance measurement:** Upstream reports no quantitative pass rate proving LLM prompts obey `constitution.md` without deterministic checks (`Unmeasured` vs. `ast-grep-core` Tier 0 gates).

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted script surface:** `.specify/scripts/` helper variants (`sh`, `ps`, `py`) execute with host user privileges outside OS sandboxes.
* **Prompt-only `Analyze` drift (pain point):** Advisory LLM consistency checks miss missing modules or broken invariants that symbol indexes catch.
* **Checklist lock collisions (pain point):** Flat `tasks.md` files cannot assign exclusive file leases across parallel worktree agents.

---

## Architectural Trade-offs & Limitations

* **Python + shell script installer surface:** Requires Python tooling (`specify`) and platform-divergent bash/PowerShell helper scripts just to scaffold Markdown files.
* **Advisory consistency checks:** `Analyze` and `Constitution` compliance run as LLM prompts rather than deterministic graph/rule verifiers.
* **High ceremony for small fixes:** Full 7-stage SDD adds friction when modifying a single function or fixing a failing test.
* **Static `tasks.md` vs. parallel execution:** Flat Markdown checklists lack typed file leases, conflict detection, or transactional dependency tracking for concurrent worktree agents.

---

## SWOT Analysis

* **Strengths:** Widely adopted 7-stage SDD pipeline (`Constitution -> Specify -> Clarify -> Plan -> Analyze -> Tasks -> Implement`), clean Git-tracked Markdown contracts, `MIT` license, and `156,316` stars (`v1.5.1`).
* **Weaknesses:** Requires Python CLI and platform-divergent `sh`/`ps`/`py` bootstrap scripts; prompt-only `Analyze`; flat `tasks.md` checklists cannot lock parallel worktrees.
* **Opportunities:** Compiles `.specify/` artifacts cleanly into pure-Rust Task DAG IR and deterministic `ast-grep-core` / `Cedar` invariants ([ADR-0006](../../adr/0006-transport.md), [ADR-0007](../../adr/0007-sandbox.md)).
* **Threats:** Unsandboxed `.specify/scripts/` helpers and high 7-stage ceremony encourage teams to bypass governance on urgent fixes.

---

## Competitive Positioning and TCO

| Dimension | GitHub Spec Kit (`v1.5.1`) | Sharbh `srx-flow` + Task DAG IR |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Idle footprint | Python CLI + `sh`/`ps`/`py` scripts | Single pure-Rust `srx` binary |
| Rule enforcement | Prose `constitution.md` + prompts | `ast-grep-core` Tier 0 + `Cedar` (`ADR-0007`) |
| Consistency check | LLM-only `Analyze` pass | EGM Goldfish + `srx-index` symbols |
| Parallel locking | Flat `tasks.md` checkboxes | ACID `srx-kernel.db` file leases |
| Workflow sizing | Full 7-stage ceremony | Adaptive `Direct` / `Spec-Lite` / full SDD |

* **Operational TCO:** Dropping Python and OS-divergent bootstrap scripts cuts onboarding friction while adaptive sizing removes overhead on small fixes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Staff engineer:** Wants repository-wide invariants (`constitution.md`) enforced across every feature without manual policing.
* **CI automation operator:** Wants headless `--non-interactive` scaffolding wired reliably into agent prompt directories.
* **Parallel swarm team:** Wants atomic worktree leases instead of conflicting edits to flat `tasks.md` checkboxes.
* **Switching costs:** Low; Sharbh's pure-Rust importer reads existing `.specify/` folders natively with zero migration lock-in.

---

## STRIDE Threat Model

| Category | Risk in GitHub Spec Kit (`v1.5.1`) | Mitigation in Sharbh (`srx-flow` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | External repo supplies rogue `.specify/scripts/` | Zero-script pure-Rust `srx-xtask` + trust gate |
| **Tampering** | Agent edits `tasks.md` to skip failed stage | Immutable Task DAG state in `srx-kernel.db` |
| **Repudiation** | Missing proof that `constitution.md` checks ran | Record Tier 0 & `srx-oracle` receipts in `srx-audit.db` |
| **Information Disclosure** | Host-level `sh`/`ps`/`py` helper reads secrets | Run optional helpers inside `srx-sandbox` |
| **Denial of Service** | 7-stage ceremony stalls small hotfixes | Adaptive `Direct` / `Spec-Lite` / SDD tracks |
| **Elevation of Privilege** | Bootstrap script executes with host rights | Require signed trust grant + `Cedar` policy |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Parallel agents race on `tasks.md` | Duplicate work or lost checks | Medium | Git conflict on checklist | Use leased Task DAG nodes in SQLite |
| Prompt `Analyze` misses dead API | Broken plan reaches coding | Medium | Compile/symbol failure | Verify plan refs against `srx-index` |
| OS-divergent script fails on Windows | Init breaks in mixed teams | Low | Shell/PS exit error | Replace scripts with pure-Rust `srx-xtask` |
| Untrusted repo script runs on init | Host file compromise | High | Pre-trust hook check | Fail-closed trust gate (`ADR-0007`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Staff engineers, platform leads, and CI operators enforcing Specification-Driven Development (`SDD`) contracts across `copilot`, `claude`, `cursor`, and `gemini`. |
| **Positioning & Messaging** | Version-controlled 7-stage `SDD` pipeline (`Constitution -> Specify -> Clarify -> Plan -> Analyze -> Tasks -> Implement`) stored inside `.specify/` Markdown contracts. |
| **Distribution & Acquisition Channels** | Open-source `MIT` repo (`github/spec-kit`, `v1.5.1`, `156,440` stars) installing the Python `specify` CLI and slash commands across agent directories. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source toolkit (`$0` license) backed by GitHub ecosystem distribution; commercial platform attribution remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Rapid adoption via `specify init . --non-interactive` scaffolds `.specify/templates/`, `constitution.md`, and `/speckit-*` slash commands in existing repositories. |
| **Ecosystem, Partnerships & Moats** | Large `156k`-star community standard for `.specify/` Markdown artifacts spanning four major coding-agent host directories. |
| **Retention, Expansion & Risks** | Python plus `sh`/`ps`/`py` scripts introduce unsandboxed host risk; prompt-only `Analyze` drifts, and flat `tasks.md` checklists block parallel worktree locking. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams hitting `tasks.md` lock collisions across parallel agents, prompt-only `Analyze` drift, or Windows and POSIX bootstrap script breaks.
* **Migration & proof-of-value:** Import `.specify/` contracts into `srx-flow` Task DAG IR, enforce `constitution.md` via `ast-grep-core` and `Cedar`, and verify via `srx-index` and `srx-oracle` (`ADR-0006`, `ADR-0007`).
* **Counter-messaging:** Replace Python CLIs, OS-divergent `.specify/scripts/`, and rigid 7-stage ceremony with zero-script `MIT` pure-Rust `srx-xtask` and adaptive `Direct` / `Spec-Lite` / `SDD` sizing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean, widely adopted 7-stage SDD vocabulary with versioned Markdown contracts stored alongside source code in Git.
* Separating `Constitution` (repo invariants) from per-feature `Specify`/`Clarify` keeps requirements readable across model changes.

### How Sharbh Outperforms or Uses It
* **Opt-in `.specify/` importer compiled into Rust Task DAG IR:**
  * Reads `.specify/` templates, `constitution.md`, and `tasks.md` natively in pure Rust—zero Python CLI or bash/PowerShell bootstrap scripts required ([ADR-0006](../../adr/0006-transport.md)).
  * Promotes `Constitution` rules into enforceable `ast-grep-core` Tier 0 checks, `Cedar` policies, and `srx-kernel` invariants wherever expressible deterministically ([ADR-0007](../../adr/0007-sandbox.md)).
  * Replaces prompt-only `Analyze` passes with fresh-context EGM Goldfish spec reviews plus `srx-index` symbol verification checking that referenced modules/APIs actually exist.
  * Compiles `tasks.md` into typed Task DAG nodes scheduled across isolated CoW worktrees with `srx-oracle` verification receipts.
* **Scoped workflow sizing:** Developers pick `Direct` (small fix), `Spec-Lite`, or full `Spec Kit` SDD mode per task instead of paying 7-stage overhead universally.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never requires Python or platform-specific PowerShell/bash bootstrap scripts to manage specification state.
* Never treats `tasks.md` checkboxes as authoritative multi-agent execution locks.
* Never leaves `Constitution` invariants solely as unverified prose when deterministic Tier 0 checks can enforce them.

---

## Primary Sources

* [github/spec-kit GitHub Repository](https://github.com/github/spec-kit)
* [GitHub Spec Kit Releases (`v1.5.1`)](https://github.com/github/spec-kit/releases)
* [MIT License text](https://opensource.org/license/mit)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

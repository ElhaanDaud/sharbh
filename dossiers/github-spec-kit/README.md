# GitHub Spec Kit

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [github/spec-kit](https://github.com/github/spec-kit)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Python CLI (`specify`) + Markdown templates + shell/PowerShell bootstrap scripts + `.specify/` artifact directory
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **GitHub Spec Kit** (`github/spec-kit`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/spec-kit` | SPDX `MIT` | release `v1.5.1` | stars `156,316` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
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

```mermaid
flowchart LR
    A["Constitution"] --> B["Specify"]
    B --> C["Clarify"]
    C --> D["Plan"]
    D --> E["Analyze"]
    E --> F["Tasks (tasks.md)"]
    F --> G["Implement"]
```

* **`Constitution`:** Repository-wide architectural and quality invariants stored in `.specify/memory/constitution.md` and checked across every feature.
* **`Specify -> Clarify`:** Captures user-facing behavior and resolves open ambiguity markers before technical design begins.
* **`Plan -> Analyze -> Tasks`:** Produces technical plans, cross-checks spec/plan consistency, and emits ordered `tasks.md` checklists consumed by coding agents during `Implement`.
* **Template skeleton layout:** Keeps `spec-template.md`, `plan-template.md`, and `tasks-template.md` under `.specify/templates/` so agents emit consistent structures.
* **Selectable script backend:** Stores POSIX (`sh`), PowerShell (`ps`), or Python (`py`) helper utilities under `.specify/scripts/`.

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

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean, widely adopted 7-stage SDD vocabulary with versioned Markdown contracts stored alongside source code in Git.
* Separating `Constitution` (repo invariants) from per-feature `Specify`/`Clarify` keeps requirements readable across model changes.

### How Sharbh Outperforms or Uses It
* **Opt-in `.specify/` importer compiled into Rust Task DAG IR:**
  * Reads `.specify/` templates, `constitution.md`, and `tasks.md` natively in pure Rust—zero Python CLI or bash/PowerShell bootstrap scripts required.
  * Promotes `Constitution` rules into enforceable `ast-grep-core` Tier 0 checks, `Cedar` policies, and `srx-kernel` invariants wherever expressible deterministically.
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

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

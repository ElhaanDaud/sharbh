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

* **`Constitution`:** Repository-wide architectural and quality invariants checked across every feature.
* **`Specify -> Clarify`:** Captures user-facing behavior and resolves open ambiguity markers before technical design begins.
* **`Plan -> Analyze -> Tasks`:** Produces technical plans, cross-checks spec/plan consistency, and emits ordered `tasks.md` checklists consumed by coding agents during `Implement`.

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

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

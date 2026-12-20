# Compound Engineering

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [EveryInc/compound-engineering-plugin](https://github.com/EveryInc/compound-engineering-plugin)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Markdown slash-command workflow plugin (`ce-*` skills) targeting `Claude Code`, `Cursor`, `Codex`, and compatible coding-agent instruction files
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Compound Engineering** (`EveryInc/compound-engineering-plugin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `EveryInc/compound-engineering-plugin` | SPDX `MIT` | release `compound-engineering-v3.41.0` | stars `26,522` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Compound Engineering (`compound-engineering-v3.41.0`) treats every completed task as institutional learning so subsequent agent sessions improve instead of resetting to zero. It packages a five-step Markdown workflow loop (*Brainstorm -> Plan -> Work -> Review -> Compound*) compatible with `Claude Code`, `Cursor`, and `Codex`.

* **Ideation prelude (`/ce-ideate`):** Optional discovery command exploring candidate improvements before locking requirements.
* **Structured brainstorming (`/ce-brainstorm`):** Runs interactive Q&A to tighten scope and emit right-sized requirements documents.
* **History-grounded planning (`/ce-plan`):** Builds step-by-step blueprints while reading prior learnings stored under `docs/solutions/` or agent instruction files.
* **Focused execution (`/ce-work`):** Drives implementation tasks, environment setup, and verification steps against the approved plan.
* **Pre-merge review (`/ce-review` / `/ce-code-review`):** Audits changes against repo conventions, architectural drift, and edge cases before landing.
* **Post-merge distillation (`/ce-compound`):** Extracts root causes, repo quirks, and recurring failure modes into categorized Markdown files (`docs/solutions/`) or `CLAUDE.md` rules.
* **Multi-host skill format:** Ships reusable slash-command Markdown definitions running across `Claude Code`, `Cursor`, and `Codex`.
* **Cumulative repo memory:** Closes the loop so planning reads lessons produced by previous reviews and bug fixes.
* **Zero runtime daemon:** Pure prompt/document plugin requiring no database, server, or compiled binary.
* **Prose-heavy persistence limit:** Stores operational rules primarily in unstructured Markdown rather than executable linters or AST checks.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Exposed as slash commands (`/ce-brainstorm`, `/ce-plan`, `/ce-work`, `/ce-review`, `/ce-compound`) inside CLI coding agents. |
| TUI | None | Inherits host agent TUI (`Claude Code`, `Codex`). |
| Desktop GUI | None | No standalone desktop app. |
| IDE | Partial | Installs Markdown command definitions consumed inside `Cursor` and compatible IDE agent panes. |
| Web | None | No hosted web dashboard. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Solution store path:** Persists distilled write-ups under `docs/solutions/` alongside optional updates to root `CLAUDE.md` / `AGENTS.md` instruction files.
* **Multi-runtime syncing:** Community plugins convert Markdown command bundles across `Claude Code`, `Cursor`, and `Codex` directories automatically.
* **No automated pruning:** Upstream Markdown loop appends new lessons without tracking hit counts, staleness, or symbol renames inside `docs/solutions/`.
* **Prompt-injection surface:** Unreviewed `/ce-compound` runs processing external PR text can codify incorrect workarounds or low-trust rules into permanent global instructions.

---

## Architecture

```mermaid
flowchart LR
  Idea["/ce-ideate (Optional)"] --> Brain["/ce-brainstorm (Requirements)"]
  Brain --> Plan["/ce-plan (Reads docs/solutions/)"]
  Plan --> Work["/ce-work (Implement + Verify)"]
  Work --> Rev["/ce-review (Standards + Edge Cases)"]
  Rev --> Comp["/ce-compound (Distill Root Causes)"]
  Comp --> Store["docs/solutions/ and CLAUDE.md"]
  Store --> Plan
```

* Closing the post-merge learning loop keeps institutional memory fresh, yet lacks deterministic static-rule promotion, human approval gates, and drift pruning.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `26,522` GitHub stars, release `compound-engineering-v3.41.0`, pushed `2026-12-18`, license `MIT`.
* **Context growth cost:** Appending prose lessons after every PR monotonically increases prompt token footprint until pruned manually.
* **Benchmark note:** Sharbh contains no measured repeat-bug reduction or token-growth study run against `v3.41.0`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Unbounded instruction bloat:** Continually expanding `AGENTS.md` / `CLAUDE.md` raises token costs, dilutes critical invariants, and accelerates context rot.
* **Memory poisoning hazard:** Unreviewed post-merge writes can turn temporary hacks, outdated workarounds, or untrusted PR comments into permanent repo rules.
* **Prose instead of deterministic lints:** Writing "do not hold `FairMutex` across `.await`" in Markdown is far weaker than compiling an `ast-grep-core` Tier 0 rule or Clippy lint that fails deterministically in milliseconds.
* **No staleness tracking:** Solution docs silently rot after refactors remove referenced files, flags, or APIs.
* **Host-only execution:** Provides no standalone Rust CLI, `CAS` provenance, secret redaction, or `TrustRank` screening.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Recognizes that agent reliability should compound across a repository's lifetime instead of resetting to zero on every task.
* Captures root causes right after review while defect context stays fresh.
* Simple `MIT` slash-command workflow works across `Claude Code`, `Cursor`, and `Codex`.

### How Sharbh Outperforms or Uses It
* **Human-gated post-merge rule proposals:** After Refinery merges a fix, `srx-verify` emits structured rule proposals carrying originating `ChangeId` and failure evidence—requiring explicit human approval before writing to `.srx/taste.md`.
* **Defect-to-rule promotion ladder:** Prioritizes compiling recurring bugs into deterministic `ast-grep-core` rules with positive/negative fixtures (`Tier 0 <200 ms`) before falling back to concise prose in `.srx/taste.md`.
* **Shrink-and-prune hygiene:** Tracks rule hit counts and symbol staleness (`egm-drift-report`) inside `srx-audit.db`, recommending retirement of dead rules automatically.
* **Secret and `TrustRank` scrubbing:** Screens every proposed entry through Sharbh's exact-secret redactor and `TrustRank` policy so PII, hacks, or holdout details never leak into shared guidance.

### Structural Weaknesses Sharbh Refuses to Inherit
* No silent agent self-edits appending unreviewed rules into root `AGENTS.md` / `CLAUDE.md`.
* No prose reminders chosen when deterministic `ast-grep-core` rules or lints eliminate the bug class permanently.
* No unbounded solution-doc growth lacking hit-tracking and drift pruning.

---

## Primary Sources

* [EveryInc/compound-engineering-plugin GitHub repository](https://github.com/EveryInc/compound-engineering-plugin)
* [Every.to Compound Engineering essay](https://every.to/)
* [EveryInc/compound-engineering-plugin releases (v3.41.0)](https://github.com/EveryInc/compound-engineering-plugin/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

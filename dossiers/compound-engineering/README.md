# Compound Engineering

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [EveryInc/compound-engineering-plugin](https://github.com/EveryInc/compound-engineering-plugin)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Markdown slash-command workflow plugin (`ce-*` skills) targeting `Claude Code`, `Cursor`, `Codex`, and compatible coding-agent instruction files
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Compound Engineering** (`EveryInc/compound-engineering-plugin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `EveryInc/compound-engineering-plugin` | SPDX `MIT` | release `compound-engineering-v3.41.0` | stars `26,536` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Evolution

* **Release snapshot (`compound-engineering-v3.41.0`, pushed `2026-12-18`):** `EveryInc/compound-engineering-plugin` (`26,522` stars, `MIT`) ships Markdown slash-command skills (`ce-*`) targeting `Claude Code`, `Cursor`, and `Codex`.
* **Expanded command loop:** Packages `/ce-ideate` (optional prelude), `/ce-brainstorm`, `/ce-plan`, `/ce-work`, `/ce-review` (`/ce-code-review`), and `/ce-compound`.
* **Cumulative docs memory:** Distills root causes and quirks into categorized Markdown files under `docs/solutions/` and optional `CLAUDE.md` / `AGENTS.md` rules.
* **Release-history note:** Detailed per-tag changelog entries before `compound-engineering-v3.41.0` are unverified in local cache.

---

## Settings, Configuration, and Feature Matrix

| Command / Path | Stage | Behavior | Sharbh Mapping (`srx-verify` / `srx-lint`) |
| --- | --- | --- | --- |
| `/ce-ideate` | Discovery | Explores candidate improvements | Optional `/plan` exploration |
| `/ce-brainstorm` | Requirements | Interactive Q&A scope tightening | Native `/grill` alignment phase |
| `/ce-plan` | Planning | Reads `docs/solutions/` history | Task DAG + `srx-index` retrieval |
| `/ce-work` | Execution | Drives tasks and verification | Sandboxed `srx-agent` (`ADR-0006`) |
| `/ce-review` (`/ce-code-review`) | Pre-merge audit | Checks conventions and edge cases | Blinded `srx-oracle` + `egm-review` |
| `/ce-compound` | Post-merge | Writes root causes to `docs/solutions/` | Human-gated `.srx/taste.md` proposals |
| `docs/solutions/` | Lesson store | Categorized Markdown write-ups | Hit-tracked rules + `ast-grep` promotion |
| `CLAUDE.md` / `AGENTS.md` | Agent rules | Optional permanent instructions | Canonical `.agents/` + `flow agents check` |

* **Runtime model:** Pure Markdown plugin with zero background daemon, database, or compiled binary.
* **Pruning gap:** Upstream appends lessons without hit counts, symbol staleness tracking, or `TrustRank` screening.

---

## Developer Workflow Analysis

1. **Ideate and brainstorm:** A developer runs optional `/ce-ideate` and `/ce-brainstorm` to narrow scope into a requirements document.
2. **Plan with history:** `/ce-plan` reads `docs/solutions/` and instruction files so past bug lessons shape the new blueprint.
3. **Execute work:** `/ce-work` runs implementation steps, setup commands, and checks against the approved plan.
4. **Review before merge:** `/ce-review` (or `/ce-code-review`) audits diffs for conventions, drift, and edge cases.
5. **Compound lessons:** After landing, `/ce-compound` distills root causes into `docs/solutions/` or `CLAUDE.md` for future runs.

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

## SWOT Analysis

* **Strengths:** Turns completed tasks into institutional memory, works across `Claude Code`, `Cursor`, and `Codex`, requires zero daemon, and uses `MIT` (`26,522` stars).
* **Weaknesses:** Unbounded prose bloat in `AGENTS.md`/`CLAUDE.md`, no deterministic lint promotion, no staleness pruning, and unreviewed post-merge rule writes.
* **Opportunities:** Its post-merge distillation step adapts into human-gated `.srx/taste.md` proposals promoted to `ast-grep-core` rules (`ADR-0006`, `ADR-0007`).
* **Threats:** Untrusted PR text ingested by `/ce-compound` can poison permanent instruction files with bad hacks or prompt injections.

---

## Competitive Positioning and TCO

| Dimension | Compound Engineering (`v3.41.0`) | Sharbh `srx-verify` + `.srx/taste.md` |
| --- | --- | --- |
| Primary artifact | Prose Markdown (`docs/solutions/`) | Deterministic `ast-grep` + concise prose |
| Approval gate | Automatic/agent-driven edits | Human-approved proposals with `ChangeId` |
| Staleness hygiene | Manual cleanup only | Hit counts + `egm-drift-report` pruning |
| Prompt token cost | Grows monotonically per PR | Bounded `Tier 0` checks + pruned rules |
| License | `MIT` | Clean-room `MIT` core |
| Security screening | None on `/ce-compound` writes | Secret redactor + `TrustRank` (`ADR-0007`) |

* **Operational TCO:** Compiling recurring defects into `<200 ms` `ast-grep-core` rules cuts repeated LLM prompt tokens and prevents prose rot.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Tech lead engineer:** Wants repeat defect classes caught automatically instead of reminding agents in prose every sprint.
* **Agent workflow operator:** Wants structured `Brainstorm -> Plan -> Work -> Review -> Compound` checkpoints across hosts.
* **Security engineer:** Wants secret redaction and human review before any post-merge lesson enters permanent repo rules.
* **Switching costs:** Low; existing `docs/solutions/` Markdown write-ups convert cleanly into reviewed `.srx/taste.md` proposals or `ast-grep` rules with zero lock-in.

---

## STRIDE Threat Model

| Category | Risk in Compound Engineering | Mitigation in Sharbh (`srx-verify`) |
| --- | --- | --- |
| **Spoofing** | External PR comment steers `/ce-compound` output | Tag external input with low `TrustRank` |
| **Tampering** | Unreviewed edit injects bad rule into `CLAUDE.md` | Require human approval before rule commit (`ADR-0007`) |
| **Repudiation** | Distilled rule lacks originating PR/bug evidence | Attach `ChangeId` and failure proof in `srx-audit.db` |
| **Information Disclosure** | PII or secrets copied into `docs/solutions/` | Run exact-secret redactor before proposal write |
| **Denial of Service** | Bloated `AGENTS.md` wastes context window | Promote to `ast-grep` + prune dead prose |
| **Elevation of Privilege** | Permanent instruction overrides safety rules | Keep `.srx/taste.md` strictly below `Cedar` policy |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Poisoned `/ce-compound` rule | Agents repeat flawed workaround | High | `TrustRank` / human review reject | Human-gated proposal workflow (`ADR-0007`) |
| Unbounded `AGENTS.md` growth | Context rot and token inflation | Medium | Zone 0 token budget check | Auto-recommend pruning dead rules |
| Dead file/API refs in docs | Misleading plans during `/ce-plan` | Low | `egm-drift-report` check | Track hit counts and retire stale rules |
| Prose rule ignored by LLM | Bug class recurs in production | Medium | Repeat failure signature | Promote to deterministic `ast-grep` Tier 0 rule |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Tech leads and multi-agent developers running `Claude Code`, `Cursor`, or `Codex` who want repeatable post-merge learning across sprints. |
| **Positioning & Messaging** | Frames `Compound Engineering` (`v3.41.0`, `26,536` stars) around a five-step loop (*Brainstorm -> Plan -> Work -> Review -> Compound*) turning bugs into team memory. |
| **Distribution & Acquisition Channels** | Distributes as a zero-daemon `MIT` Markdown slash-command plugin (`EveryInc/compound-engineering-plugin`) paired with `Every.to` essays and community sync scripts. |
| **Pricing, Packaging & Monetization** | Ships completely free under `MIT` (`$0`, no runtime server or SaaS plan); indirect media or advisory monetization at `Every.to` remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Viral developer adoption: drop `ce-*` skills into a repo, run `/ce-compound` after merges, and commit `docs/solutions/` plus `CLAUDE.md` updates. |
| **Ecosystem, Partnerships & Moats** | Gains cross-host reach across `Claude Code`, `Cursor`, and `Codex` with zero binary footprint, though Markdown rules are trivial to fork. |
| **Retention, Expansion & Risks** | Risks monotonic `AGENTS.md`/`CLAUDE.md` token bloat, silent staleness in `docs/solutions/`, and prompt-injection poisoning from unreviewed `/ce-compound` writes. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams hitting `AGENTS.md` context rot, stale `docs/solutions/` references, or recurring bugs that Markdown prose warnings fail to block.
* **Migration & proof-of-value:** Convert existing `docs/solutions/` lessons into human-gated `.srx/taste.md` proposals with `ChangeId` evidence (`ADR-0006`), promoting repeat defect classes into `<200 ms` `ast-grep-core` Tier 0 rules inside `srx-verify` with `egm-drift-report` pruning.
* **Counter-messaging:** Stop paying growing prompt-token bills to remind LLMs in prose when `MIT` pure-Rust `srx-verify` enforces deterministic `ast-grep` checks and `TrustRank` scrubbing (`ADR-0007`) automatically.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Recognizes that agent reliability should compound across a repository's lifetime instead of resetting to zero on every task.
* Captures root causes right after review while defect context stays fresh.
* Simple `MIT` slash-command workflow works across `Claude Code`, `Cursor`, and `Codex`.

### How Sharbh Outperforms or Uses It
* **Human-gated post-merge rule proposals:** After Refinery merges a fix, `srx-verify` emits structured rule proposals carrying originating `ChangeId` and failure evidence—requiring explicit human approval before writing to `.srx/taste.md` ([ADR-0006](../../adr/0006-transport.md)).
* **Defect-to-rule promotion ladder:** Prioritizes compiling recurring bugs into deterministic `ast-grep-core` rules with positive/negative fixtures (`Tier 0 <200 ms`) before falling back to concise prose in `.srx/taste.md`.
* **Shrink-and-prune hygiene:** Tracks rule hit counts and symbol staleness (`egm-drift-report`) inside `srx-audit.db`, recommending retirement of dead rules automatically.
* **Secret and `TrustRank` scrubbing:** Screens every proposed entry through Sharbh's exact-secret redactor and `TrustRank` policy so PII, hacks, or holdout details never leak into shared guidance ([ADR-0007](../../adr/0007-sandbox.md)).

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

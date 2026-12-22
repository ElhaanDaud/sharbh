# EGM (Elephant-Goldfish Model)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [google/elephant-goldfish-model](https://github.com/google/elephant-goldfish-model)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** 7 portable Markdown skills (`egm-brainstorm`, `egm-draft`, `egm-review`, `egm-resolve`, `egm-review-loop`, `egm-bootstrap`, `egm-drift-report`) + fresh-context reviewer personas
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **EGM (Elephant-Goldfish Model)** (`google/elephant-goldfish-model`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/elephant-goldfish-model` | SPDX `Apache-2.0` | release `v0.2.0` | stars `27,795` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Loaded as `7` portable Markdown skills and `/egm` entrypoints inside CLI agents (`Claude Code`, `Codex`, `Antigravity`). |
| **TUI** | None | Runs inside host terminal agent workflows. |
| **Desktop GUI** | Indirect | Supported inside desktop ADEs with subagent launchers (`Antigravity`, `srx-ui`). |
| **IDE** | Full | Ships portable reviewer personas (`egm-design`, `egm-codebase-details`, `egm-synthesizer`, `egm-structural`). |
| **Web** | None | Repository skills and docs only. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Seven core skills:** `egm-brainstorm`, `egm-draft`, `egm-review`, `egm-resolve`, `egm-review-loop`, `egm-bootstrap`, and `egm-drift-report`.
* **Entrypoint command:** `/egm` initializes or resumes tasks, drafts, and review workflows across supported agent runtimes.
* **Fresh-context invariant:** Goldfish reviewers must launch with zero prior chat transcript and read-only access to the target artifact and codebase.
* **Sharbh subagent wiring:** Maps directly onto `.agents/` personas (`egm-design`, `egm-codebase-details`, `egm-synthesizer`, `egm-structural`).

---

## Core Concepts & Technical Mechanisms

The Elephant-Goldfish Model (**EGM**, `v0.2.0`, inspired by Dave Rensin's framework at Google) counters **conversational blind spots and confirmation bias** in long AI coding sessions by splitting planning/authoring memory from stateless adversarial review.

* **The Elephant (long-horizon authoring session):** Retains full conversational memory, design trade-offs, and project context while brainstorming and drafting specs.
* **The Goldfish (hard fresh-context reviewer):** Runs in a **zero-memory stateless context** that sees only the artifact and target codebase — never the drafting chat history — exposing unstated assumptions, missing edge cases, and hand-waved contracts.
* **Divergence-only drift report (`egm-drift-report`):** Reports strictly missing features, incomplete structs, and doc-vs-code mismatches rather than summarizing matching code.
* **Bounded convergence loop (`egm-review-loop`):** Alternates stateless Goldfish reviews with Elephant `egm-resolve` triage until findings converge or hit iteration caps.
* **Structured finding dispositions:** Tracks accepted, deferred, and rejected reviewer items explicitly across `egm-resolve` rounds to prevent circular re-litigation.
* **Folder-level bootstrap (`egm-bootstrap`):** Scaffolds concise per-directory READMEs giving future Elephant and Goldfish passes grounded architectural boundaries.
* **Symbol-grounded review target:** Pairs best with `srx-index` (`Tree-sitter` + `SCIP`/`LSP`) so reviewers cite verified symbols instead of guessing.
* **Strict read-only review boundary:** Confirms Goldfish auditors critique artifacts strictly from cold file reads without editing source files or suppressing findings.
* **Entrypoint workflow command (`/egm`):** Initializes or resumes brainstorm, draft, review, resolve, bootstrap, and drift-report runs uniformly across host runtimes.
* **Portable reviewer personas:** Ships dedicated lenses (`egm-design`, `egm-codebase-details`, `egm-synthesizer`, `egm-structural`) mapping straight onto Sharbh's `.agents/` subagents.

```mermaid
flowchart LR
    Ele["Elephant Author (egm-brainstorm / egm-draft)"] --> Art["Artifact + Codebase Slice"]
    Art --> Gold["Stateless Goldfish (egm-review / egm-drift-report)"]
    Gold --> Res["Elephant Triage (egm-resolve)"]
    Res --> Audit["srx-audit.db (ChangeId, spec_hash)"]
```

### Seven Built-In EGM Skills

| Skill | Role | Output |
| :--- | :--- | :--- |
| **`egm-brainstorm`** | Elephant | Explores constraints, alternatives, and open questions before committing to design. |
| **`egm-draft`** | Elephant | Produces structured specification/design documents with explicit file/API targets. |
| **`egm-review`** | Goldfish | Cold, fresh-context multi-lens review attacking completeness, ambiguity, and edge cases. |
| **`egm-resolve`** | Elephant | Triage and integrate Goldfish findings back into the spec with explicit dispositions. |
| **`egm-review-loop`** | Loop | Repeats Goldfish review and Elephant resolve until findings converge or hit iteration caps. |
| **`egm-bootstrap`** | Setup | Initializes specs and design index layout for an existing repository. |
| **`egm-drift-report`** | Goldfish | Compares design docs/READMEs against live source code, reporting only **divergences**: missing features, incomplete models/structs, hardcoded shortcuts, and architectural drift. |

---

## Release Notes and Feature Evolution

* **`v0.2.0` (`pushed 2026-12-20`, `27,690` stars, `Apache-2.0`):** Active release packaging `7` portable Markdown skills separating long-horizon Elephant authoring from zero-memory Goldfish review and divergence-only `egm-drift-report`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Skill / Boundary | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Authoring skills** | `egm-brainstorm`, `egm-draft` | Retains long-horizon Elephant context | Interactive `/plan` session |
| **Cold review skills** | `egm-review`, `egm-review-loop` | Zero-memory stateless Goldfish lenses | `srx-kernel` empty-transcript worker |
| **Triage & setup** | `egm-resolve`, `egm-bootstrap` | Records dispositions and initializes layout | `srx-audit.db` `(ChangeId, spec_hash)` |
| **Drift audit** | `egm-drift-report` | Emits divergences between docs and code | `srx-index` symbol-grounded check |
| **Read-only isolation** | Reviewer mount boundary | Prevents Goldfish writes to source or audit logs | `srx-sandbox` read-only worktree |

---

## Developer Workflow Analysis

1. **Draft in Elephant mode:** Author writes a structured spec with explicit file and API targets using `egm-brainstorm` and `egm-draft`.
2. **Spawn stateless Goldfish:** Runner launches `egm-review` with zero prior chat transcript and read-only codebase access.
3. **Resolve until convergence:** Elephant triages every finding with `egm-resolve` inside a capped `egm-review-loop`.
4. **Audit doc-vs-code drift:** Team invokes `egm-drift-report` grounded in `srx-index` symbols to catch missing fields or stale paths.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `27,690` GitHub stars (`google/elephant-goldfish-model`, release `v0.2.0`, pushed `2026-12-20`, `Apache-2.0`).
* **Skill inventory:** Ships `7` core Markdown skills covering authoring, cold review, bootstrapping, and drift reporting.
* **Defect catch rate:** Quantitative catch-rate delta versus same-session self-review remains `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Memory-bleed violation (pain point):** Plain CLI agents rely on user discipline to open a fresh session; shared history breaks Goldfish independence.
* **Token multiplication (pain point):** Unfiltered multi-lens reviews over large repos inflate API spend without `srx-index` slicing.
* **Macro false positives:** Prose drift checks can flag false mismatches on macro-generated code unless grounded by `SCIP`/`LSP`.
* **Mutable audit ledgers:** Allowing reviewers write access lets loops silently alter target files or `DEFERRED.md` instead of surfacing findings.

---

## Architectural Trade-offs & Limitations

* **Skill-level enforcement only:** In plain CLI agents, the hard fresh-context Goldfish invariant depends on manually opening a separate session; accidental memory bleed voids the guarantee.
* **Token multiplier:** Multi-lens review loops invoke repeated fresh reads of specs and mapped source files, raising cost against unfiltered repos.
* **Unverified prose findings:** Without `SCIP`/`LSP` symbol indexes, `egm-drift-report` can flag false divergences on macro-generated code or dynamic wiring.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Concise `Apache-2.0` 7-skill framework (`27,690` stars, `v0.2.0`) targeting confirmation bias directly. | Skill-level enforcement only — plain CLIs rely on user discipline to open fresh sessions. |
| Hard Elephant/Goldfish split exposes unstated assumptions, missing edge cases, and hand-waved specs. | Multi-lens fresh reads multiply token spend against unfiltered large repositories. |
| `egm-drift-report` outputs strictly divergences (missing features, incomplete structs, drift) with zero fluff. | Without `SCIP`/`LSP` symbol indexes, prose drift checks trigger macro false positives. |
| Portable reviewer personas (`egm-design`, `egm-codebase-details`, `egm-synthesizer`, `egm-structural`). | Unisolated reviewers risk editing target files or mutable `DEFERRED.md` / audit ledgers. |

| Opportunities | Threats |
| :--- | :--- |
| Mechanically enforce empty-transcript, read-only Goldfish workers inside `srx-verify` + `srx-agent`. | Accidental memory bleed from drafting chat silently destroys Goldfish independence. |
| Ground `egm-drift-report` in `srx-index` (`Tree-sitter` + `SCIP`/`LSP`) to locate exact symbol drift. | Unfiltered monorepo reviews burn expensive frontier API quotas without slicing. |
| Persist accepted/deferred/rejected dispositions inside `srx-audit.db` keyed by `(ChangeId, spec_hash)`. | Circular review loops spin indefinitely without hard iteration caps in `egm-review-loop`. |
| Route minimal spec + symbol-subgraph slices onto cheap local models via `srx-llm` / `llama-server`. | Catch-rate delta vs. same-session self-review stays `Unmeasured` until CI evals run. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Embed EGM (`Apache-2.0`) as Sharbh's `Foundation` review protocol inside `srx-verify` + `srx-agent` with `srx-index` symbol grounding.
* **WO (Weaknesses + Opportunities):** Enforce empty transcripts, read-only worktree mounts, and capped `egm-review-loop` iterations mechanically in `srx-kernel`.
* **ST (Strengths + Threats):** Keep divergence-only `egm-drift-report` outputs paired with `srx-index` slicing so local small models run reviews affordably.
* **WT (Weaknesses + Threats):** Never run "self-review" inside the authoring context window or grant Goldfish reviewers write access to target files or audit ledgers.

## Competitive Positioning and TCO

| Dimension | EGM (`v0.2.0`) | Direct Rivals (self-review / PR review bots) | Sharbh (`srx-verify` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` 7 Markdown skills; \$0 license; multi-lens token cost scales with slicing. | Self-review: cheaper, misses blind spots. Bots: per-seat SaaS. | `MIT` core slicing symbol subgraphs onto local `srx-llm` models. |
| **Idle Footprint** | Zero daemon overhead; defect catch-rate delta remains `Unmeasured` in CI. | SaaS bots add external webhook infra. | Zero idle bytes; empty-transcript worker exits after review. |
| **Offline / Air-Gap** | 100% offline Markdown skills usable with local models. | Hosted PR bots upload diffs to cloud SaaS. | 100% air-gapped cold reviews via `srx-llm` / `llama-server`. |
| **Extensibility** | `7` core skills, `/egm`, custom Goldfish reviewer personas. | Fixed SaaS review checklists. | `.agents/` personas + `srx-index` + `srx-audit.db` dispositions. |
| **Governance / License** | `Apache-2.0` (`google/elephant-goldfish-model`, `27,690` stars). | Proprietary closed PR-bot SaaS tools. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Spec & Architecture Author** | Expose unstated assumptions and missing contracts before writing implementation code. | Same-session self-review suffers confirmation bias; manual session splits break. | Low: portable Markdown skills work across `Claude Code`, `Codex`, `Antigravity`. | Mechanical empty-transcript Goldfish worker launched by `srx-kernel`. |
| **Tech Lead Auditing Drift** | Spot missing features, incomplete structs, and doc-vs-code drift accurately. | Unfiltered prose reviews hit macro false positives and burn excess tokens. | Low: `egm-drift-report` outputs plain structured Markdown findings. | `srx-index` symbol-grounded drift reports over exact mapped files. |
| **AI Quality Manager** | Track accepted, deferred, and rejected findings across iterations without silent edits. | Unisolated reviewers can edit source or `DEFERRED.md` directly. | Low: dispositions map straight to SQLite rows keyed by `(ChangeId, spec_hash)`. | Read-only worktree mount + immutable `srx-audit.db` disposition trail. |

## STRIDE Threat Model

| Threat Category | Attack Vector in EGM | Current Mitigation (`v0.2.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Elephant session pretends to be a fresh Goldfish reviewer via shared memory. | Prompt rule requiring fresh zero-memory session. | Mechanically spawn empty-transcript worker with zero Elephant recall access. |
| **Tampering** | Reviewer silently modifies target source files or `DEFERRED.md` to hide gaps. | Read-only convention inside reviewer personas. | Enforce OS read-only worktree mount and deny writes to `srx-audit.db`. |
| **Repudiation** | Dispositions vanish across chat threads leading to circular re-litigation. | Explicit `egm-resolve` disposition tracking in prose. | Persist accepted/deferred/rejected entries by `(ChangeId, spec_hash)` in SQLite. |
| **Information Disclosure** | Full monorepo sent to cloud reviewers across multi-lens passes. | No built-in symbol slicer inside Markdown skills. | Slice minimal spec + `srx-index` subgraph; route locally via `srx-llm`. |
| **Denial of Service** | Unbounded `egm-review-loop` cycles burn tokens and never converge. | Iteration cap rule inside `egm-review-loop`. | Hard `srx-flow` retry and dollar circuit breakers terminate non-converging loops. |
| **Elevation of Privilege** | Reviewer follows prompt injection inside spec to invoke write/shell tools. | Read-only intent across Goldfish skill instructions. | Enforce `Cedar` read-only tool profile inside `Tier2OsSandbox`. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Shared chat history breaks Goldfish independence** | High | High | Confirmation bias lets critical spec gaps ship unchallenged. | Worker-isolation assertion on empty transcript flag. | Spawn fresh read-only worker strictly through `srx-kernel`. |
| **Multi-lens loop blows API token budget** | Medium | High | Steep unexpected spend on large repo reviews. | Token/cost meter spike during `egm-review-loop`. | Slice files via `srx-index`, route to `srx-llm`, and cap iterations. |
| **Macro-generated code triggers false drift alert** | Low | High | Reviewer noise wastes `egm-resolve` triage time. | `SCIP`/`LSP` cross-check shows symbol exists. | Ground `egm-drift-report` in `srx-index` expanded symbol graphs. |
| **Reviewer edits target file or audit ledger** | High | Medium | Silent suppression of real defects or unreviewed patch. | Read-only mount write error or Git diff alert. | Mount worktree read-only and enforce `Cedar` read-only role. |
| **Loop fails to converge across rounds** | Medium | Medium | Repeated circular critiques stall feature delivery. | `egm-review-loop` iteration cap reached. | Escalate unresolved disagreement to human via `ask_question`. |
| **Deferred findings lost across releases** | Medium | Medium | Known spec gaps forgotten until production bug hits. | Missing disposition rows in `srx-audit.db`. | Key every disposition deterministically by `(ChangeId, spec_hash)`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets spec authors, tech leads, and AI quality managers on CLI or IDE coding agents (`Claude Code`, `Codex`, `Antigravity`) who fight confirmation bias in long sessions. |
| **Positioning & Messaging** | Positions `EGM` (`v0.2.0`, inspired by Dave Rensin's framework at Google) as an `Apache-2.0` seven-skill protocol that splits long-horizon Elephant work from zero-memory Goldfish review. |
| **Distribution & Acquisition Channels** | Distributes via GitHub (`google/elephant-goldfish-model`, `27,795` stars, pushed `2026-12-20`) as `7` portable Markdown skills and the `/egm` entrypoint. |
| **Pricing, Packaging & Monetization** | Ships `Apache-2.0` Markdown skills at `$0` (`Undisclosed` internal investment); downstream teams pay host model token bills, which multiply without `srx-index` slicing. |
| **Sales Motion & Adoption Loop** | Spreads rapidly across `.agents/` ecosystems when teams adopt `/egm`, `egm-review-loop`, and divergence-only `egm-drift-report` checks across design docs and code. |
| **Ecosystem, Partnerships & Moats** | Builds wide adoption via portable reviewer personas (`egm-design`, `egm-codebase-details`, `egm-synthesizer`, `egm-structural`) and Google engineering credibility. |
| **Retention, Expansion & Risks** | Risks broken guarantees when plain CLIs leak chat history into Goldfish prompts, trigger macro false positives without `SCIP`/`LSP`, or overspend tokens on unfiltered monorepos. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution story:** Adopt `google/elephant-goldfish-model` (`Apache-2.0`) as Sharbh's `Foundation` adversarial review protocol inside `srx-verify` and `srx-agent`, and honor all `7` core skills plus `.agents/` reviewer personas.
* **Permissive fallback hedge and governance:** Enforce empty-transcript Goldfish workers in `srx-kernel` and read-only `Tier2OsSandbox` mounts via `Cedar`. Run `srx-index` (`Tree-sitter` + `SCIP`/`LSP`) slices on local `srx-llm`, and store `(ChangeId, spec_hash)` dispositions in `srx-audit.db` under `srx-flow` circuit breakers.
* **Boundary messaging:** Wrap EGM's portable Markdown protocol mechanically in Rust rather than fork prematurely. Eliminate manual session-split failures and macro drift noise while upstream skill compatibility stays intact.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Concise `Apache-2.0` 7-skill design directly addresses confirmation bias during design review and silent doc-vs-code drift.
* `egm-drift-report` produces concise divergence-only output rather than verbose summaries of matching code.

### How Sharbh Outperforms or Uses It
* **Native `Foundation` inside `srx-verify` + `srx-agent`:** Mechanically spawns Goldfish review workers with empty transcripts, read-only worktree mounts, and zero access to Elephant memory or SQLite recall tables.
* **Symbol-grounded `egm-drift-report`:** Pairs `srx-index` (Tree-sitter + `SCIP`/`LSP` struct/fn/endpoint extraction) with `egm-drift-report` lenses so missing fields, renamed APIs, and dropped routes are located deterministically.
* **Built-in multi-lens spec & PR review:** Persists resolved findings and dispositions inside `srx-audit.db` keyed by `(ChangeId, spec_hash)`.
* **Cost-controlled local execution:** Minimal spec + symbol-subgraph slices run efficiently on small local models via `srx-llm` / `llama-server`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No "self-review" executed inside the same context window that authored the spec or patch.
* No write access granted to Goldfish reviewers over target files or mutable `DEFERRED.md`/audit ledgers.
* No dumping full monorepos into drift passes when `srx-index` isolates exact mapped files.

---

## Primary Sources

* [google/elephant-goldfish-model GitHub Repository](https://github.com/google/elephant-goldfish-model)
* [EGM Releases (`v0.2.0`)](https://github.com/google/elephant-goldfish-model/releases)
* [Google engineering blog post on EGM concepts](https://developers.googleblog.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 7, 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

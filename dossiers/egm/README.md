# EGM (Elephant-Goldfish Model)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [google/elephant-goldfish-model](https://github.com/google/elephant-goldfish-model)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** 7 portable Markdown skills + fresh-context reviewer personas
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **EGM (Elephant-Goldfish Model)** (`google/elephant-goldfish-model`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/elephant-goldfish-model` | SPDX `Apache-2.0` | release `v0.2.0` | stars `27,690` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Loaded as `7` portable Markdown skills and subagent personas inside CLI agents. |
| **TUI** | None | Runs inside host terminal agent workflows. |
| **Desktop GUI** | Indirect | Supported inside desktop ADEs with subagent launchers (`Antigravity`, `srx-ui`). |
| **IDE** | Full | Ships portable reviewer personas (`egm-design`, `egm-codebase-details`, `egm-synthesizer`). |
| **Web** | None | Repository skills and docs only. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Seven core skills:** `egm-brainstorm`, `egm-draft`, `egm-review`, `egm-resolve`, `egm-review-loop`, `egm-bootstrap`, and `egm-drift-report`.
* **Fresh-context invariant:** Goldfish reviewers must launch with zero prior chat transcript and read-only access to the target artifact and codebase.
* **Sharbh subagent wiring:** Maps directly onto `.agents/` personas (`egm-design`, `egm-codebase-details`, `egm-synthesizer`, `egm-structural`).

---

## Core Concepts & Technical Mechanisms

The Elephant-Goldfish Model (EGM) counters **conversational blind spots and confirmation bias** in long AI coding sessions by splitting planning/authoring memory from stateless adversarial review:

* **The Elephant (long-horizon authoring session):** Retains full conversational memory, design trade-offs, and project context while brainstorming and drafting specs.
* **The Goldfish (hard fresh-context reviewer):** Runs in a **zero-memory stateless context** that sees only the artifact and target codebase—never the drafting chat history—exposing unstated assumptions, missing edge cases, and hand-waved contracts.
* **Divergence-only drift report (`egm-drift-report`):** Reports strictly missing features, incomplete structs, and doc-vs-code mismatches rather than summarizing matching code.
* **Bounded convergence loop (`egm-review-loop`):** Alternates stateless Goldfish reviews with Elephant `egm-resolve` triage until findings converge or hit iteration caps.
* **Symbol-grounded review target:** Pairs best with `srx-index` (`Tree-sitter` + `SCIP`/`LSP`) so reviewers cite verified symbols instead of guessing.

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
| **`egm-review-loop`** | Loop | Repeats `Goldfish review -> Elephant resolve` until findings converge or hit iteration caps. |
| **`egm-bootstrap`** | Setup | Initializes specs and design index layout for an existing repository. |
| **`egm-drift-report`** | Goldfish | Compares design docs/READMEs against live source code, reporting only **divergences**: missing features, incomplete models/structs, hardcoded shortcuts, and architectural drift. |

---

## Release Notes and Feature Evolution

* **`v0.2.0` (`pushed 2026-12-20`, `27,690` stars, `Apache-2.0`):** Active release packaging `7` portable Markdown skills that separate long-horizon Elephant authoring from zero-memory Goldfish review and divergence-only `egm-drift-report`.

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

* **Adoption snapshot:** `27,690` GitHub stars (`google/elephant-goldfish-model`, release `v0.2.0`, pushed `2026-12-20`).
* **Skill inventory:** Ships `7` core Markdown skills covering authoring, cold review, bootstrapping, and drift reporting.
* **Defect catch rate:** Quantitative catch-rate delta versus same-session self-review remains `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Memory-bleed violation (pain point):** Plain CLI agents rely on user discipline to open a fresh session; shared history breaks Goldfish independence.
* **Token multiplication (pain point):** Unfiltered multi-lens reviews over large repos inflate API spend without `srx-index` slicing.
* **Macro false positives:** Prose drift checks can flag false mismatches on macro-generated code unless grounded by `SCIP`/`LSP`.

---

## Architectural Trade-offs & Limitations

* **Skill-level enforcement only:** In plain CLI agents, the "hard fresh-context Goldfish invariant" relies on the user or orchestrator manually opening a separate session; accidental memory bleed voids the review guarantee.
* **Token multiplier:** Multi-lens review loops invoke repeated fresh reads of specs and mapped source files, increasing cost when run against large unfiltered repos.
* **Unverified prose findings:** Like all LLM reviewers, `egm-drift-report` can flag false divergences on macro-generated code or dynamic wiring unless grounded by SCIP/LSP symbol indexes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Apache-2.0, concise 7-skill design directly addresses the two hardest failure modes in agentic software engineering: confirmation bias during design review and silent doc-vs-code drift.
* `egm-drift-report` produces concise divergence-only output rather than verbose summaries of matching code.

### How Sharbh Outperforms or Uses It
* **Native `Foundation` inside `srx-verify` + `srx-agent`:**
  * **Mechanically enforced fresh-context Goldfish invariant:** Instead of trusting prompt discipline, `srx-kernel` spawns every Goldfish review worker with an empty conversation transcript, read-only worktree mount, and zero access to the Elephant session's memory or SQLite recall tables.
  * **Symbol-grounded `egm-drift-report`:** Pairs `srx-index` (Tree-sitter + SCIP/LSP struct/fn/endpoint extraction) with `egm-drift-report` lenses so missing fields, renamed APIs, and dropped routes are located deterministically before the LLM explains discrepancies.
  * **Built-in multi-lens spec & PR review:** Feeds both human design specs and automated `srx-verify` code reviews, recording resolved findings and dispositions inside `srx-audit.db` keyed by `(ChangeId, spec_hash)`.
  * **Cost-controlled local execution:** Because Goldfish passes consume only minimal spec + symbol-subgraph slices, they run efficiently on smaller local models via `srx-llm` / `llama-server`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never runs "self-review" inside the same context window that authored the spec or patch.
* Never allows a Goldfish reviewer write access to target files or mutable `DEFERRED.md`/audit ledgers.
* Never dumps entire monorepos into a drift pass when `srx-index` can isolate exact mapped files.

---

## Primary Sources

* [google/elephant-goldfish-model GitHub Repository](https://github.com/google/elephant-goldfish-model)
* [EGM Releases (`v0.2.0`)](https://github.com/google/elephant-goldfish-model/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

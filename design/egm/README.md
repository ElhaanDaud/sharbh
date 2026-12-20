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

## Core Concepts & Technical Mechanisms

The Elephant-Goldfish Model (EGM) counters **conversational blind spots and confirmation bias** in long AI coding sessions by splitting planning/authoring memory from stateless adversarial review:

* **The Elephant (long-horizon authoring session):** Retains full conversational memory, design trade-offs, and project context while brainstorming and drafting specs.
* **The Goldfish (hard fresh-context reviewer):** Runs in a **zero-memory stateless context** that sees only the artifact and target codebase—never the drafting chat history—exposing unstated assumptions, missing edge cases, and hand-waved contracts.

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

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

# OpenSpec

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [Fission-AI/OpenSpec](https://github.com/Fission-AI/OpenSpec)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Lightweight CLI + Markdown/YAML delta-specification directory (`spec.md`, `proposal.md`, `tasks.md`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenSpec** (`Fission-AI/OpenSpec`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Fission-AI/OpenSpec` | SPDX `MIT` | release `v2.4.1` | stars `77,450` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenSpec targets **brownfield repositories** where rewriting full system specs per feature creates excessive churn. Its central mechanism is **delta specification tracking**:

* **Canonical source-of-truth specs (`spec.md`):** Represents current verified system behavior across modules.
* **Per-change delta proposals (`proposal.md` + `tasks.md`):** Every feature or refactor records only `ADDED`, `MODIFIED`, and `REMOVED` specification deltas alongside an ordered task breakdown.
* **Archive/merge step:** Once implemented and verified, delta changes fold back into the canonical `spec.md`, leaving a chronological audit trail of behavior changes without bloating every agent prompt with historical drafts.

---

## Architectural Trade-offs & Limitations

* **Manual spec-merge discipline:** Without VCS-integrated enforcement, code changes merge while delta specs sit unarchived or conflict silently across parallel branches.
* **No symbol-level grounding:** Delta Markdown prose does not automatically link to exact AST symbols, Rust traits, or test IDs—so specs drift silently during refactors.
* **Prompt-only task tracking:** `tasks.md` cannot enforce isolated worktrees, file leases, or `srx-oracle` verification receipts on its own.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Brownfield-first delta specs (`ADDED`/`MODIFIED`/`REMOVED`) fit evolving production repositories far better than greenfield-only PRD frameworks.
* Keeps per-change context minimal and diffable alongside source commits.

### How Sharbh Outperforms or Uses It
* **Opt-in delta-spec importer mapped into Sharbh's Task DAG IR + Refinery merge queue:**
  * Parses OpenSpec `proposal.md`, `spec.md` deltas, and `tasks.md` natively in Rust with zero external JS/Node CLI dependency.
  * **Atomic merge-queue folding:** Ties delta-spec archival directly to Refinery fast-forward merges and immutable `ChangeId` provenance—if a patch lands, its spec delta folds in the same transaction; if rejected/reverted, the canonical spec stays clean.
  * **Drift-checked bindings:** Links spec requirement IDs to `srx-oracle` holdout tests and `srx-index` symbols so `egm-drift-report` flags unimplemented `ADDED`/`MODIFIED` clauses immediately.
  * **Parallel branch safety:** Because Sharbh schedules delta tasks inside isolated CoW worktrees with explicit requirement IDs, concurrent spec changes detect semantic collisions before merge rather than failing during manual Markdown copy-paste.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never relies on manual developer/agent discipline to archive delta specs after code merges.
* Never decouples specification deltas from VCS `ChangeId` provenance or test-verification receipts.
* Never requires installing an external CLI wrapper solely to manage Markdown delta files.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

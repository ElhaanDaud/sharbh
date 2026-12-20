# Compound Engineering

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [EveryInc/compound-engineering-plugin](https://github.com/EveryInc/compound-engineering-plugin)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Markdown workflow plugin (`EveryInc/compound-engineering-plugin`) operating over coding agent instruction files
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Compound Engineering** (`EveryInc/compound-engineering-plugin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `EveryInc/compound-engineering-plugin` | SPDX `MIT` | release `compound-engineering-v3.41.0` | stars `26,522` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Compound Engineering treats every completed engineering task as training data for future agent runs through a recurring closed loop:

```mermaid
flowchart LR
    A["Plan"] --> B["Work"]
    B --> C["Review"]
    C --> D["Compound"]
    D -- "Updated Rules / Solution Docs" --> A
```

* **`Plan -> Work -> Review`:** Scopes architecture, implements the change, and audits defects and edge cases.
* **`Compound` (post-merge distillation):** Captures root causes, repo quirks, and recurring failure modes into persistent instruction files (e.g., `CLAUDE.md` or categorized solution docs) so subsequent sessions avoid repeating the same mistake.

---

## Architectural Trade-offs & Limitations

* **Unbounded instruction bloat:** Appending prose lessons after every task steadily expands `AGENTS.md`/`CLAUDE.md`, raising token cost, diluting high-priority rules, and eventually triggering context rot.
* **Memory poisoning & low-trust feedback:** Unreviewed post-merge writes can codify incorrect workarounds, temporary hacks, or untrusted PR text into permanent global agent rules.
* **Prose instead of deterministic rules:** Recording "remember not to hold `FairMutex` across `.await`" in Markdown is far weaker than compiling an `ast-grep-core` Tier 0 rule or Clippy lint that fails deterministically in milliseconds.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Recognizes that agent reliability should improve over the lifetime of a repository rather than resetting to zero after every merged PR.
* Forces explicit post-mortem capture right when defect context is still fresh.

### How Sharbh Outperforms or Uses It
* **Native post-merge rule-proposal hook feeding `.srx/taste.md` + Tier 0 promotion:**
  1. **Human-gated proposals (never silent self-edits):** After Refinery merges a fix, `srx-verify` generates structured rule proposals carrying the originating `ChangeId` and failure evidence—requiring explicit human approval before writing to `.srx/taste.md`.
  2. **Defect-to-rule promotion ladder:** Prioritizes promoting recurring bugs into deterministic **`ast-grep-core` rules + paired positive/negative fixtures** (`Tier 0 <200 ms`) over adding verbose prose notes. Prose lands in `.srx/taste.md` only when a pattern cannot be checked syntactically or statically.
  3. **Shrink-and-prune hygiene:** Tracks hit counts and staleness against live code (`egm-drift-report`) inside `srx-audit.db`, recommending retirement of rules whose target files/patterns no longer exist so `.srx/taste.md` stays compact.
  4. **`TrustRank` + secret scrubbing:** Screens every distilled entry through Sharbh's exact-secret-match redactor and `TrustRank` check so temporary hacks, PII, or holdout details never enter shared repo guidance.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never allows agents to silently append unreviewed rules into root `AGENTS.md` / `CLAUDE.md` files.
* Never defaults to prose reminders when a deterministic `ast-grep-core` rule or static lint can eliminate the bug class permanently.
* Never lets accumulated solution docs grow unbounded without hit-tracking and drift pruning.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

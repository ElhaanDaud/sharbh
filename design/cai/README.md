# CAI (Cybersecurity AI)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [aliasrobotics/cai](https://github.com/aliasrobotics/cai)
* **Access & License:** **Split / tiered license** — `CAI FREE` (frozen ~`v0.5.10`, research use); `CAI PRO` (`v1.1.5+`, **Proprietary commercial**)
* **Language / Stack:** **Python** CLI
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **CAI** (`aliasrobotics/cai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aliasrobotics/cai` | SPDX `NOASSERTION` | stars `9,902` | pushed `2026-08-22` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

CAI provides lightweight offensive/defensive agent orchestration in Python supporting 300+ LLMs (`CAI_LICENSE_OFF=1` in legacy OSS mode) with session audit logging.

---

## Architectural Trade-offs & Limitations

* **Split research/commercial licensing & frozen OSS tree:** Ongoing development moved into proprietary `CAI PRO`, leaving the public OSS version frozen and framed around research use—creating unacceptable legal and maintenance risk.
* **Scope mismatch:** Focuses on offensive security CLI workflows rather than defensive ADE code review, AST rules, or local worktree verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Offered a multi-provider Python CLI for security researchers running quick offensive/defensive agent loops with audit logs.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Excluded from Sharbh's runtime, interop defaults, and dependency graph.
* Defensive scanning, audit logging (`srx-audit.db`), and multi-provider routing (`srx-llm`) are built natively in permissive Rust without split-license risk.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never depends on frozen open-core forks whose active code migrated to proprietary tiers.
* Never links offensive security prompt packs into Sharbh's core developer workflow.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 6, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

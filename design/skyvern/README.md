# Skyvern (`Skyvern-AI/skyvern`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [Skyvern-AI/skyvern](https://github.com/Skyvern-AI/skyvern)
* **Access & License:** Open-source, **`AGPL-3.0`** *(strong network copyleft — incompatible with `MIT OR Apache-2.0` core)*
* **Language / Stack:** **Python** + Playwright + vision LLMs + database backend
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Skyvern** (`Skyvern-AI/skyvern`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Skyvern-AI/skyvern` | SPDX `AGPL-3.0` | release `v1.0.59` | stars `23,720` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Skyvern drives vision-and-LLM browser automation resilient to DOM churn across multi-step forms, authentication flows, and file downloads.

---

## Architectural Trade-offs & Limitations

* **`AGPL-3.0` copyleft hazard:** Strictly forbids copying source code, prompts, or linking modules inside Sharbh's `MIT` workspace (`AGENTS.md` Section 1).
* **Heavy Python/DB/browser stack:** Excessive operational weight for a local-first ADE.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Demonstrates combining visual grounding with Playwright resilience when CSS/XPath selectors break across layout refactors.

### How Sharbh Outperforms or Uses It
* **Clean-room `Supersede` (zero `AGPL-3.0` source copied):** Sharbh composes vision-guided browser QA natively over **`Playwright MCP` (Apache-2.0)** + optional **`UI-TARS` (Apache-2.0)** local VLM sidecar with ephemeral profiles, `TrustRank` tainting, and Resource Lease Broker caps—zero `AGPL-3.0` code, zero Python DB stack.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero `AGPL-3.0` licensing contamination or heavyweight multi-service browser automation daemons.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

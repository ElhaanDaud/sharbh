# Stagehand (`browserbase/stagehand`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [browserbase/stagehand](https://github.com/browserbase/stagehand)
* **Access & License:** SDK **MIT**; optional Browserbase cloud **Proprietary**
* **Language / Stack:** **TypeScript** (primary) / Python + Playwright
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Stagehand** (`browserbase/stagehand`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `browserbase/stagehand` | SPDX `MIT` | release `@browserbasehq/stagehand@4.5.0` | stars `26,376` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Stagehand provides three focused hybrid automation primitives—**`act`**, **`extract`**, and **`observe`**—plus **action caching** so developers mix deterministic Playwright assertions with LLM-driven fallback steps.

---

## Architectural Trade-offs & Limitations

* **Node.js/Playwright overhead & cloud orientation:** Full observability and fleet scaling target proprietary Browserbase SaaS.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Action caching turns successful one-off LLM browser interactions into repeatable, low-token deterministic runs.

### How Sharbh Outperforms or Uses It
* **Optional external MCP/CLI QA runner (`Interop`):** Connects out-of-process with ephemeral profiles behind `srx-mcp`; zero Browserbase cloud dependency for local runs.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never couples local web E2E verification to a proprietary cloud browser grid.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

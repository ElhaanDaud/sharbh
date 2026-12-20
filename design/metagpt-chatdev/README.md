# MetaGPT / ChatDev

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [FoundationAgents/MetaGPT](https://github.com/FoundationAgents/MetaGPT)
* **Access & License:** Open-source — MetaGPT **MIT**; ChatDev **Apache-2.0**
* **Language / Stack:** **Python** multi-agent simulation frameworks
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **MetaGPT / ChatDev** (`FoundationAgents/MetaGPT`, `OpenBMB/ChatDev`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `FoundationAgents/MetaGPT` | SPDX `MIT` | release `v0.8.1` | stars `71,813` | pushed `2026-01-21` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **MetaGPT:** Encodes Standard Operating Procedures (SOPs) into a simulated software company (PM, Architect, Engineer roles) passing structured documents in waterfall order.
* **ChatDev:** Research framework modeling software synthesis as sequential multi-turn chat chains between role-playing agents across design, coding, testing, and documentation.

---

## Architectural Trade-offs & Limitations

* **Rigid waterfall batch simulation:** Tuned for generating small greenfield toy apps end-to-end rather than iterative editing, debugging, and refactoring inside existing large repositories.
* **Python runtime & persona token tax:** Role-play dialogue adds heavy token overhead with weaker reliability than direct tool-calling + compiler/test verification loops.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Early academic/OSS proof points demonstrating that structured SOP handoffs outperform unguided single-prompt greenfield generation.

### How Sharbh Outperforms or Uses It
* **Verdict: `Disqualified`:** Superseded in practice by iterative tool-calling, isolated CoW worktrees, spec-driven delta loops, and `srx-oracle` test verification inside pure-Rust Sharbh.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds Python role-play chat-chain simulators into interactive coding workflows.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

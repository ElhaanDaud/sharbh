# Anthropic Computer Use / OpenAI CUA

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [Anthropic Computer Use](https://docs.anthropic.com/en/docs/agents-and-tools/computer-use)
* **Access & License:** Sample demos **MIT** (`anthropics/claude-quickstarts` `computer-use-demo`, `openai/openai-cua-sample-app`); underlying models and APIs **Proprietary** cloud services
* **Language / Stack:** **Python** + Docker / X11 / VNC or Playwright sandboxes + vendor cloud screenshot-action APIs
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Anthropic Computer Use / OpenAI CUA**

---

## Core Concepts & Technical Mechanisms

Both sample harnesses expose screenshot-to-mouse/keyboard tool loops tuned specifically for proprietary frontier cloud models to operate arbitrary desktop GUIs and browsers.

---

## Architectural Trade-offs & Limitations

* **Proprietary vendor lock-in & high blast radius:** Depends on closed vendor APIs, incurs cloud screenshot latency/cost, and requires strict VM/OS sandboxing to prevent destructive host actions.
* **Pixel-only fragility:** Clicking raw screenshot coordinates wastes vision tokens when native accessibility trees provide exact semantic element IDs and bounds.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proved that screenshot-action loops unlock verification for legacy or canvas-based GUIs lacking APIs or DOMs.

### How Sharbh Outperforms or Uses It
* **Clean-room provider-agnostic `Supersede`:**
  * Uses **local `AccessKit` / OS accessibility-tree diffs** first for fast, low-token deterministic GUI interaction inside Sharbh and native desktop targets.
  * Falls back to screenshot grounding via provider-agnostic MCP tools and optional local **`UI-TARS` (Apache-2.0)** VLMs inside **Tier 1/2 `srx-sandbox`** VMs—zero proprietary API lock-in and zero unguarded host mouse/keyboard injection.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never binds desktop automation to one vendor's proprietary screenshot-action API.
* Never grants GUI agents unrestricted control over the developer's live host desktop outside sandbox boundaries.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

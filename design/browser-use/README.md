# Browser-Use (`browser-use/browser-use`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** + Playwright / CDP + vision-language models
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Browser-Use** (`browser-use/browser-use`)

---

## Core Concepts & Technical Mechanisms

Browser-Use merges DOM/accessibility-tree extraction with **visual element bounding-box overlays** so vision-capable LLMs can locate and interact with web UIs that resist pure selector automation.

---

## Architectural Trade-offs & Limitations

* **Python + Chromium footprint & Shadow DOM/canvas brittleness:** Adds heavy runtime overhead and struggles with complex custom canvas UIs compared to deterministic Playwright scripts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* MIT-licensed visual + DOM hybrid loop effective for exploratory web QA when pure accessibility snapshots are insufficient.

### How Sharbh Outperforms or Uses It
* **Optional external MCP/sidecar QA runner (`Interop`):** Invoked out-of-process with ephemeral profiles behind `ade-mcp-port` and Resource Lease Broker limits; default deterministic web checks stay on `Playwright MCP`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds Python or headless Chromium inside Sharbh's Rust workspace.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

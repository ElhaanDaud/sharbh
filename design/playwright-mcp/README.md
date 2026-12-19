# Playwright MCP

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Node.js** + Chromium / Playwright MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Playwright MCP** (`microsoft/playwright-mcp`)

---

## Core Concepts & Technical Mechanisms

Playwright MCP drives headless or headed browsers via **structured accessibility-tree DOM snapshots** rather than screenshots, letting non-vision or small local models navigate, click, fill forms, and verify web UIs at low token cost.

---

## Architectural Trade-offs & Limitations

* **Node.js + Chromium memory footprint:** External browser processes compete with builds and local LLMs for RAM/unified memory if left running unmanaged.
* **Dynamic web injection risk:** Arbitrary page DOM text enters agent context and must carry low `TrustRank`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Fast, deterministic, Apache-2.0 accessibility-tree browser automation requiring zero vision-token overhead for routine web QA.

### How Sharbh Outperforms or Uses It
* **Default external browser verification runner (`Interop`):** Launched out-of-process behind `ade-mcp-port` with **ephemeral throwaway browser profiles by default** (no access to the user's real cookies or SSO logins).
* **Resource Lease Broker tracking:** Accounts for Chromium RAM slots and terminates idle verification browsers under memory pressure; tags all page snapshots with low `TrustRank`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles Node.js/Chromium into Sharbh's core release archives or reuses personal authenticated browser profiles by default.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

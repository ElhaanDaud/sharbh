# Chrome DevTools MCP

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [ChromeDevTools/chrome-devtools-mcp](https://github.com/ChromeDevTools/chrome-devtools-mcp)
* **Access & License:** Open-source, **BSD-3-Clause** *(verified via GitHub SPDX API; earlier listed Apache-2.0)*
* **Language / Stack:** **Node.js** + Chromium DevTools Protocol (CDP) MCP server
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Chrome DevTools MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ChromeDevTools/chrome-devtools-mcp` | SPDX `BSD-3-Clause` | release `chrome-devtools-mcp-v1.17.0` | stars `63,979` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Exposes Chromium DevTools Protocol diagnostics—console logs, network requests, performance traces, heap/layout inspection, and source-map debugging—directly to coding agents over MCP.

---

## Architectural Trade-offs & Limitations

* **External Node.js + Chromium runtime:** Heavy memory overhead and ambient network/DOM data-exposure risk if connected to authenticated browser profiles.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Gives agents precise runtime root-cause signals (stack traces, failed network calls, perf flamegraphs) complementing Playwright MCP's UI actions.

### How Sharbh Outperforms or Uses It
* **External browser debugging runner (`Interop`):** Runs behind `srx-mcp` using **ephemeral profiles by default**, tracked by Sharbh's Resource Lease Broker, with secret scrubbing applied before network headers or console payloads enter `srx-audit.db` or telemetry.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles Chromium/Node.js into Sharbh core or logs raw browser Authorization/Cookie headers unfiltered.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

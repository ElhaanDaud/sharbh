# UI-TARS (`bytedance/UI-TARS`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [bytedance/UI-TARS](https://github.com/bytedance/UI-TARS)
* **Access & License:** Open-source, **Apache-2.0** (desktop harness and open-weight VLM family)
* **Language / Stack:** TypeScript / **Electron** desktop harness + local **vision-language model** weights
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **UI-TARS** (`bytedance/UI-TARS`, `bytedance/UI-TARS-desktop`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bytedance/UI-TARS` | SPDX `Apache-2.0` | stars `11,716` | pushed `2026-01-27` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

UI-TARS pairs an end-to-end native GUI grounding VLM with a desktop/browser harness that executes OS-level clicks and typing directly from screenshots when DOM or accessibility trees are unavailable.

---

## Architectural Trade-offs & Limitations

* **Electron wrapper & heavy VRAM cost:** Running local GUI VLMs requires substantial unified memory/VRAM; bundling Electron conflicts with Sharbh's native Rust desktop footprint.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Apache-2.0 open-weight local GUI grounding option eliminating cloud lock-in for screenshot-driven visual QA.

### How Sharbh Outperforms or Uses It
* **Optional external sidecar QA runner (`Interop`):** Invokes UI-TARS model endpoints (served via `vLLM`/`Ollama`/`llama-server`) or MCP tools strictly when accessibility-tree automation (`AccessKit` / `Playwright MCP`) cannot inspect a target canvas—tracked by the Resource Lease Broker and gated behind explicit OS sandbox approval.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bundles Electron or large VLM weights inside Sharbh release archives (Section 17.2).

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

# Harbor & Terminal-Bench

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [harbor-framework/harbor](https://github.com/harbor-framework/harbor)
* **Access & License:** Open-source — Harbor **Apache-2.0**; Terminal-Bench **MIT / Apache**
* **Language / Stack:** **Python** + containerized sandboxes (Docker / Daytona / Modal)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Harbor / Terminal-Bench** (`harbor-framework/harbor`, `harbor-framework/terminal-bench`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `harbor-framework/harbor` | SPDX `Apache-2.0` | release `v0.30.0` | stars `8,233` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Terminal-Bench:** Standardized multi-step terminal, build, debug, and systems-engineering task suite testing autonomous coding agents end-to-end.
* **Harbor:** Container-orchestrated evaluation runner executing arbitrary agent harnesses (Claude Code, OpenHands, Codex, `mini-swe-agent`, Sharbh CLI) against benchmark tasks with trace capture and reproducible scoring.

---

## Architectural Trade-offs & Limitations

* **Offline CI/eval infrastructure:** Heavy Python + container orchestration built for regression benchmarking rather than interactive desktop ADE runtime.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides an objective, reproducible end-to-end systems benchmark preventing subjective "vibe checks" when tuning agent loops or local model routers.

### How Sharbh Outperforms or Uses It
* **Primary external CI / regression evaluation suite (`Interop`):** Wired into Sharbh's CI (outside release archives, Section 17.2) to benchmark `srx-agent`, `srx-pty`, and local `mistral.rs` / `llama-server` routing changes quantitatively against open baselines.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds Python/Docker benchmark infrastructure inside Sharbh's desktop/CLI binaries.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 8C, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

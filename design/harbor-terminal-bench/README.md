# Harbor & Terminal-Bench

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Access & License:** Open-source — Harbor **Apache-2.0**; Terminal-Bench **MIT / Apache**
* **Language / Stack:** **Python** + containerized sandboxes (Docker / Daytona / Modal)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Harbor / Terminal-Bench** (`harbor-framework/harbor`, `harbor-framework/terminal-bench`)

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
* **Primary external CI / regression evaluation suite (`Interop`):** Wired into Sharbh's CI (outside release archives, Section 17.2) to benchmark `ade-agent-worker`, `ade-pty-shim`, and local `mistral.rs` / `llama-server` routing changes quantitatively against open baselines.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never embeds Python/Docker benchmark infrastructure inside Sharbh's desktop/CLI binaries.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 8C, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

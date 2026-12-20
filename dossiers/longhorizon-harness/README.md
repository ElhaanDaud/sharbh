# LongHorizon-Harness

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** `https://github.com/AMAP-ML/LongHorizon-Harness` (`1,936` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** long-running computer-use harness with fresh-context execution, independent auditing, and verified checkpoints
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `AMAP-ML/LongHorizon-Harness` | SPDX `MIT` | release `v0.1.8` | stars `1,936` | pushed `2026-12-01` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs long-horizon tasks across desktop apps and CLI workflows. |
| **TUI** | None | No interactive terminal dashboard. |
| **Desktop GUI** | Partial | Drives target desktop applications via computer-use automation. |
| **IDE** | None | No IDE extension. |
| **Web** | None | No web client. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Fresh-context execution:** Resets agent context at checkpoint boundaries to stop drift and context rot during multi-hour runs.
* **Independent auditing:** Delegates checkpoint verification to a separate auditor context instead of trusting self-reports.
* **Verified checkpoints:** Advances long workflows only after checkpoint assertions confirm actual system state.
* **Cross-app computer use:** Combines GUI desktop actions and CLI steps under one checkpointed loop.

---

## Architectural Trade-offs and Limitations

* **Python harness overhead:** Relies on Python scripting rather than a compiled pure-Rust kernel and lazy computer-use worker.
* **No hardware input safety guard:** Lacks Sharbh's `INV-GUI-10` anti-self-click guard and stateful chord blocklist for `Cedar` approval modals.
* **No OS-level `srx-oracle` namespace:** Independent auditing runs at the prompt level rather than inside a separate mount namespace.
* **Limited supervision UX:** Omits native desktop, TUI, mobile approval, and live diff review surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes LongHorizon-Harness Effective Today

* Combines fresh-context resets, independent auditing, and verified checkpoints cleanly (`1,936` stars).
* Directly addresses context degradation during extended multi-step tasks.
* Covers both desktop GUI actions and CLI workflows under one harness.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Kernel checkpoints + `srx handoff`:** Resets context deterministically via `CAS` snapshots, visible `Handoff` dividers, and `LoopThrashGuard`.
* **Blind `srx-oracle` auditing:** Runs independent holdout verification inside separate Linux mount/K8s namespaces with cryptographic receipts.
* **Safe `srx-computer` (`v0.4.0`):** Enforces `INV-GUI-10` approval modal pause, destructive chord blocks, and signed helper manifests.
* **Six-surface operator control:** Lets operators inspect and steer long-horizon runs from CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Prompt-only auditor separation without OS namespace enforcement.
* Unrestricted computer-use input capable of clicking security or approval dialogs.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from LongHorizon-Harness.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

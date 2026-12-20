# OpenWorker

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/andrewyng/openworker` (`23,999` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Rust** desktop AI coworker for security review with re-scanned fixes, cloud posture audits, and inbox triage
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `andrewyng/openworker` | SPDX `MIT` | release `v0.3.1` | stars `23,999` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Rust backend commands support local execution. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | Native | Desktop coworker application focused on delivering finished work items. |
| **IDE** | None | No first-party IDE plugin. |
| **Web** | None | No standalone web client. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Finished-work delivery:** Frames tasks around end-to-end deliverables rather than open-ended chat turns.
* **Security review with re-scan loop:** Pairs finding discovery with automated fix application and re-scanning to verify remediation.
* **Cloud posture audits:** Inspects cloud configuration issues as first-class coworker workflows.
* **Rust core implementation:** Selects Rust for lower resource footprint and memory safety on the desktop.

---

## Architectural Trade-offs and Limitations

* **Vertical task focus:** Emphasizes general coworker tasks (inboxes, cloud audits) over full IDE, Git 3.0, and polyglot factory workflows.
* **No unified `Cedar` / `srx-sandbox` fabric:** Lacks action-scoped taint tracking, `ScopedReverseProxy` secret injection, and `Tier1MicroVm` dispatch.
* **No blind oracle separation:** Re-scans run inside the same workspace trust context rather than an isolated `srx-oracle` namespace.
* **Desktop-only reach:** Omits SSH-friendly `Ratatui` TUI, `wasm32` Web, Mobile, Tablet, and TV surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenWorker Effective Today

* Strong adoption (`23,999` stars) validating Rust desktop coworkers under `MIT`.
* Closes the security loop by re-scanning fixes automatically before delivery.
* Treats cloud posture checks and review fixes as structured deliverables.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Deterministic re-scan lanes (`srx-verify`):** Runs `VerifyLane::Lane0`, `cvc5` `Lane1`, `SARIF` checks, and `Bucket D` Red-to-Green refutation automatically.
* **Airgapped secret safety:** Keeps API keys and cloud tokens inside `srx-proxy --broker`, never in agent environments.
* **Full ADE + coworker parity:** Combines editor, GPU terminal, stacked diffs, CoW worktrees, and CRDT team boards in one runtime.
* **Six-surface reach:** Runs identically across CLI, TUI, Desktop, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-surface desktop packaging without an SSH/headless TUI baseline.
* Running remediation verification inside the same mutable workspace trust boundary.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from OpenWorker.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

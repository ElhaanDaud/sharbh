# oh-my-hermes

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/rlaope/oh-my-hermes` (`6,806` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** operating layer over `Hermes Agent` with per-lane skills, models, and `dag-ulw` execution
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rlaope/oh-my-hermes` | SPDX `MIT` | release `v5.0.8` | stars `6,807` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launches parallel lanes and `dag-ulw` tasks on top of an unpatched Hermes runtime. |
| **TUI** | Partial | Terminal status output for parallel lane execution. |
| **Desktop GUI** | None | No native desktop application. |
| **IDE** | None | No IDE extension. |
| **Web** | None | No web client. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Non-invasive operating layer:** Orchestrates `Hermes Agent` externally without patching upstream runtime source files.
* **Per-lane specialization:** Assigns each coworker lane a dedicated skill definition and model selection.
* **One-command `dag-ulw` fan-out:** Runs parallel DAG lanes under one command boundary.
* **Completion honesty rule:** Refuses to report planned work as finished before execution actually completes.

---

## Architectural Trade-offs and Limitations

* **Single-runtime coupling:** Depends on `Hermes Agent` internals instead of a daemon-native ACP and Task DAG kernel.
* **No OS-level worktree confinement:** Relies on Python wrapper discipline rather than `Landlock`, `AppContainer`, or `Tier1MicroVm` isolation.
* **Missing cryptographic receipts:** Tracks completion in prompt state rather than hash-chained `srx-audit.db` receipts and blind tests.
* **CLI-only reach:** Lacks native GPU desktop, web, mobile, tablet, and TV supervision surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes oh-my-hermes Effective Today

* Adds structured parallel DAG lanes without forking or patching `Hermes Agent`.
* Assigns matched skills and models to each specialized lane.
* Enforces a clear rule against marking planned work as done.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native `srx-kernel` DAG:** Tracks `Run`, `Task`, `Dispatch`, `Mailbox`, and `DecisionGate` state in `STRICT` SQLite tables instead of wrapper state.
* **Deterministic completion proofs:** Marks tasks done only after `VerifyLane::Lane0` checks and `srx-oracle` receipts pass.
* **Model-agnostic lanes:** Routes native `srx-agent` and optional BYO CLIs inside isolated CoW worktrees (`srx-vcs`).
* **Six-surface control:** Supervises every lane from CLI, TUI, Desktop GUI, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Coupling orchestration logic to one Python agent harness.
* Soft prompt-only completion rules without cryptographic receipts.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from oh-my-hermes.

---

## Cross-References

* [Hermes Agent Dossier](../hermes-agent/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Multica

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/multica-ai/multica` (`61,004` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Source-available / modified license (**Apache-2.0** text plus custom `# Multica License` addendum; verified via GitHub `/license` API)
* **Language / Stack:** **Go** managed agents platform with task assignment, progress tracking, and compounding skills
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `multica-ai/multica` | SPDX `NOASSERTION` | release `v0.17.0` | stars `61,007` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Manages platform configuration and worker registration. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No native GPU desktop client. |
| **IDE** | None | No IDE plugin. |
| **Web** | Full | Primary control plane for assigning tasks and monitoring managed agent runs. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Managed task assignment:** Treats agents as assignable workers on a shared progress board.
* **Compounding skill loop:** Saves reusable skills generated during completed runs so later tasks start faster.
* **Run progress tracking:** Exposes task lifecycle states from queued work through completion in a web dashboard.
* **Go server backend:** Centralizes coordination logic inside a compiled Go service rather than shell wrappers.

---

## Architectural Trade-offs and Limitations

* **Custom license addendum:** Adds `# Multica License` restrictions on top of `Apache-2.0`. Sharbh forbids copying code, prompts, or schemas from this repository.
* **Web-centric control plane:** Requires a central service instead of local-first Git/CRDT storage and offline resilience.
* **No local CoW or `Cedar` core:** Lacks built-in `clonefile`/`FICLONE` worktrees, `Cedar` per-tool gating, and blind holdout testing.
* **Compounding skill trust risk:** Reuses learned skills across tasks without signed `TrustRank` provenance boundaries.

---

## How Sharbh Surpasses or Uses This

### What Makes Multica Effective Today

* Popular (`61,004` stars) task-board abstraction for assigning work to managed agents.
* Built-in workflow for turning completed runs into reusable skills.
* Compiled Go backend provides straightforward server deployment.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **MIT clean-room runtime:** Delivers full task assignment, dispatch, and skill curation under pure `MIT` licensing with zero custom addenda.
* **Local-first Git + `loro` sync:** Stores boards, specs, and docs in local `srx-kernel.db` and signed Git COBs without requiring SaaS servers.
* **Verified skill promotion:** Gates learned heuristics through `srx-dream`, `TrustRank`, and `VerifyLane::Lane0` checks before reuse.
* **Six-surface reach:** Ships native CLI, TUI, `gpui` Desktop, Web, Mobile, Tablet, and TV clients.

### Structural Weaknesses Sharbh Refuses to Inherit

* Custom `Apache-2.0` license restrictions incompatible with Sharbh's clean-room `MIT` allowlist.
* Server-first architecture that breaks airgapped and offline engineering workflows.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Multica.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

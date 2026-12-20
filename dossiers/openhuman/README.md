# OpenHuman

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/tinyhumansai/openhuman` (`43,248` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source copyleft, **GPL-3.0** (clean-room reference only; excluded from code, prompt, and schema reuse)
* **Language / Stack:** **Rust** personal agent harness, desktop app, built-in memory, token compression, and tool search
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tinyhumansai/openhuman` | SPDX `GPL-3.0` | release `v0.64.15` | stars `43,249` | pushed `2026-12-15` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Rust library and headless runner support agent workflows. |
| **TUI** | None | No dedicated terminal UI. |
| **Desktop GUI** | Native | Desktop app built on top of the Rust harness library. |
| **IDE** | None | No IDE extension. |
| **Web** | None | No web client. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Rust harness library:** Packages memory, token compression, and tool search inside a reusable Rust core.
* **Built-in token compression:** Shrinks prompt payloads locally before sending turns to model providers.
* **Instant tool search:** Discovers relevant tools dynamically rather than loading every tool schema into the base prompt.
* **Personal desktop shell:** Wraps the local harness in a desktop application aimed at broad personal-agent tasks.

---

## Architectural Trade-offs and Limitations

* **`GPL-3.0` copyleft license:** Incompatible with Sharbh's `MIT` core allowlist. Zero code, prompts, or schemas may be reused.
* **Broad personal-agent scope:** Targets general personal workflows instead of hardened multi-worktree software engineering, Git 3.0, and blind verification.
* **No `Cedar` or microVM kernel:** Lacks default-deny `Cedar` policies, disposable OS/microVM sandboxes, and `srx-oracle` hidden holdout tests.
* **Limited team/surface model:** Omits `srx-collab` CRDT rooms, TUI SSH baseline, mobile biometric approvals, and TV wallboard mode.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenHuman Effective Today

* Strong adoption (`43,248` stars) proving demand for Rust-based low-overhead agent harnesses.
* Combines local memory, token compression, and on-demand tool discovery inside one library.
* Keeps tool schemas out of the base prompt until needed.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **MIT-licensed clean-room stack:** Builds Zone 0 `<1,000`-token prompts, `CAS` log spans, and lazy MCP stub search under pure `MIT`.
* **Engineering-grade isolation:** Separates `srxd`, `srx-pty`, `srx-sandbox`, and `8` lazy workers with OS sandboxes and `Cedar` invariants.
* **Worktree and proof discipline:** Adds CoW worktrees (`srx-vcs`), `ChangeId` stacked diffs, and blind `srx-oracle` verification.
* **Six-surface parity:** Delivers CLI, `Ratatui` TUI, `gpui` Desktop, `wasm32` Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* `GPL-3.0` copyleft licensing inside core runtime libraries.
* Mixing personal-agent memory with unisolated repository code execution.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from OpenHuman.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

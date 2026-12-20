# Kodu AI

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [kodu-ai/claude-coder](https://github.com/kodu-ai/claude-coder)
* **Access & License:** Open-source, **MIT** *(VS Code extension)*
* **Language / Stack:** TypeScript / VS Code extension runtime
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Kodu AI**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kodu-ai/claude-coder` | SPDX `NOASSERTION` | stars `5,184` | pushed `2025-04-30` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* Autonomous coding-agent loop delivered directly inside the VS Code extension host API, coordinating file edits, terminal invocations, and multi-step prompts within an existing VS Code window.

---

## Architectural Trade-offs & Limitations

* **Locked to the VS Code extension host:** Depends on Electron-based VS Code APIs for editor buffers, diffs, panels, and terminal integration, leaving no standalone headless daemon or terminal UI.
* **No worktree DAG, OS sandbox lattice, or reusable Rust core:** Cannot run independently inside Sharbh's pure-Rust workspace or replace `srx-pty` / `srx-agent`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Accessible MIT-licensed autonomous coding UX for developers already committed to VS Code.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded because coupling to the TypeScript VS Code extension runtime prevents direct reuse, standalone CLI/SSH operation, or kernel-isolated orchestration.
* **Clean-room pure-Rust replacement:** Sharbh runs autonomous editing loops natively in `srx-agent` connected directly to in-process `ropey` + Tree-sitter buffers, `srx-pty`, CoW worktrees, and `srx-sandbox` confinement with zero VS Code/Electron host requirement.

### Structural Weaknesses Sharbh Refuses to Inherit
* Tying core agent orchestration to VS Code's Electron extension-host process and API lifecycle.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

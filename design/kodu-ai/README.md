# Kodu AI

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **MIT** *(VS Code extension)*
* **Language / Stack:** TypeScript / VS Code extension runtime
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Kodu AI**

---

## Core Concepts & Technical Mechanisms

* Autonomous coding-agent loop delivered directly inside the VS Code extension host API, coordinating file edits, terminal invocations, and multi-step prompts within an existing VS Code window.

---

## Architectural Trade-offs & Limitations

* **Locked to the VS Code extension host:** Depends on Electron-based VS Code APIs for editor buffers, diffs, panels, and terminal integration, leaving no standalone headless daemon or terminal UI.
* **No worktree DAG, OS sandbox lattice, or reusable Rust core:** Cannot run independently inside Sharbh's pure-Rust workspace or replace `ade-pty-shim` / `ade-agent-worker`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Accessible MIT-licensed autonomous coding UX for developers already committed to VS Code.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded because coupling to the TypeScript VS Code extension runtime prevents direct reuse, standalone CLI/SSH operation, or kernel-isolated orchestration.
* **Clean-room pure-Rust replacement:** Sharbh runs autonomous editing loops natively in `ade-agent-worker` connected directly to in-process `ropey` + Tree-sitter buffers, `ade-pty-shim`, CoW worktrees, and `ade-sandbox` confinement with zero VS Code/Electron host requirement.

### Structural Weaknesses Sharbh Refuses to Inherit
* Tying core agent orchestration to VS Code's Electron extension-host process and API lifecycle.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Sections 2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

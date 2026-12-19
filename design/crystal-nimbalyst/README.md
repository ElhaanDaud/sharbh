# Crystal / Nimbalyst (`stravu/crystal`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Open-source, **MIT** *(`stravu/crystal` officially deprecated February 2026 and succeeded by Nimbalyst; optional Nimbalyst cloud-sync/enterprise terms unverified)*
* **Language / Stack:** TypeScript monorepo, Electron desktop shell, React + Jotai, Monaco Editor, Lexical rich-text/markdown editor, Excalidraw extension, local PGLite (Postgres in WASM) or SQLite, `node-pty` terminal/SDK wrapping
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Crystal / Nimbalyst**

---

## Core Concepts & Technical Mechanisms

* Isolated parallel AI coding sessions (Claude Code, Codex CLI) inside separate Git worktrees.
* Successor **Nimbalyst** layers session kanban boards and multi-editor views combining code (Monaco), rich Markdown (Lexical), and diagrams (Excalidraw).

---

## Architectural Trade-offs & Limitations

* **Deprecated upstream repository:** `stravu/crystal` was deprecated in February 2026, ending maintenance and security fixes on the original codebase.
* **Heavy Electron + PGLite/Monaco footprint:** Bundling Chromium, Monaco, Lexical, Excalidraw, `node-pty`, and Postgres-in-WASM incurs substantial idle RAM and native-addon rebuild fragility relative to native Rust.
* **No reusable Rust crates:** TypeScript/Electron architecture shares no linkable components with Sharbh's `MIT OR Apache-2.0` Rust workspace.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Early validation of parallel worktree session management paired with visual Kanban boards and mixed code/markdown/diagram workspaces (continued conceptually in Nimbalyst).

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, runtime, and interop list because `stravu/crystal` is deprecated as of February 2026 and offers no reusable Rust primitives.
* **Clean-room pure-Rust replacement:** Sharbh delivers parallel CoW worktrees (`ade-vcs`), Task DAG IR Kanban views (`ade-kernel`), in-process `ropey` + Tree-sitter editing, and structured artifact panes natively inside `ade-daemon` (`<50 MB` idle RSS) and `ade-ui` without Electron or PGLite.

### Structural Weaknesses Sharbh Refuses to Inherit
* Building on a deprecated February 2026 repository.
* Stacking Electron, Monaco, `node-pty`, and WASM-hosted Postgres (`PGLite`) inside a local worktree manager.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Sections 2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

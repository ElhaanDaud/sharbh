# Crystal (`stravu/crystal`, deprecated)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [stravu/crystal](https://github.com/stravu/crystal)
* **Access & License:** Open-source, **MIT** *(upstream deprecated `stravu/crystal` in February 2026; active MIT `nimbalyst/nimbalyst` moved to a standalone dossier)*
* **Language / Stack:** TypeScript monorepo, Electron desktop shell, React + Jotai, Monaco Editor, Lexical rich-text/markdown editor, Excalidraw extension, local PGLite (Postgres in WASM) or SQLite, `node-pty` terminal/SDK wrapping
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Crystal** (`stravu/crystal`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stravu/crystal` | SPDX `MIT` | release `v0.3.5` | stars `3,134` | pushed `2026-02-26` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* Isolated parallel AI coding sessions (Claude Code, Codex CLI) inside separate Git worktrees.
* **Scope note:** This dossier covers deprecated `stravu/crystal` only. Active MIT `nimbalyst/nimbalyst` (2,209★, 6 lists) moved to [Nimbalyst](../nimbalyst/README.md).

---

## Architectural Trade-offs & Limitations

* **Deprecated upstream repository:** `stravu/crystal` was deprecated in February 2026, ending maintenance and security fixes on the original codebase.
* **Heavy Electron + PGLite/Monaco footprint:** Bundling Chromium, Monaco, Lexical, Excalidraw, `node-pty`, and Postgres-in-WASM incurs substantial idle RAM and native-addon rebuild fragility relative to native Rust.
* **No reusable Rust crates:** TypeScript/Electron architecture shares no linkable components with Sharbh's `MIT` Rust workspace.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Early validation of parallel worktree session management paired with visual Kanban boards and mixed code/markdown/diagram workspaces (continued conceptually in Nimbalyst).

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, runtime, and interop list because `stravu/crystal` is deprecated as of February 2026 and offers no reusable Rust primitives.
* **Clean-room pure-Rust replacement:** Sharbh delivers parallel CoW worktrees (`srx-vcs`), Task DAG IR Kanban views (`srx-kernel`), in-process `ropey` + Tree-sitter editing, and structured artifact panes natively inside `srxd` (`<50 MB` idle RSS) and `srx-ui` without Electron or PGLite.

### Structural Weaknesses Sharbh Refuses to Inherit
* Building on a deprecated February 2026 repository.
* Stacking Electron, Monaco, `node-pty`, and WASM-hosted Postgres (`PGLite`) inside a local worktree manager.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 19)
* [Nimbalyst (`nimbalyst/nimbalyst`)](../nimbalyst/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

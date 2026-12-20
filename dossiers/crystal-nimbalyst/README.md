# Crystal (`stravu/crystal`, deprecated)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [stravu/crystal](https://github.com/stravu/crystal)
* **Access & License:** Open-source, **`MIT`** (deprecated February 2026; active successor **`nimbalyst/nimbalyst`** tracks separately)
* **Language / Stack:** **TypeScript** monorepo, **Electron** desktop shell, `React` + `Jotai`, `Monaco Editor`, `Lexical`, `Excalidraw`, `PGLite` / `SQLite`, `node-pty`
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Crystal** (`stravu/crystal`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stravu/crystal` | SPDX `MIT` | release `v0.3.5` | stars `3,134` | pushed `2026-02-26` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Crystal (`stravu/crystal`) was an early `MIT`-licensed Electron GUI for launching parallel `Claude Code` and `Codex CLI` sessions isolated inside separate Git worktrees. In **February 2026**, maintainers deprecated `stravu/crystal` and shifted active work to **Nimbalyst** (`nimbalyst/nimbalyst`).

* **Parallel worktree sessions:** Created one dedicated Git worktree and branch per active agent session to avoid working-tree overwrites.
* **Electron multi-pane desktop:** Bundled `Chromium`, `React`, and `Jotai` state management across macOS, Windows, and Linux.
* **Embedded `Monaco Editor`:** Displayed syntax-highlighted source files and inline diff reviews beside running agent terminals.
* **Rich-text planning (`Lexical`):** Embedded `Lexical` editors for markdown specs, notes, and task drafts within the workspace.
* **Visual diagramming (`Excalidraw`):** Integrated `Excalidraw` canvases for sketching architecture flows beside code changes.
* **Dual local storage (`PGLite` / `SQLite`):** Stored session metadata in Postgres-in-WASM (`PGLite`) or local `SQLite`.
* **`node-pty` CLI wrapping:** Spawned `Claude Code` and `Codex CLI` subprocesses inside `node-pty` pseudo-terminals with native C++ addon builds.
* **February 2026 deprecation:** Froze `stravu/crystal` at `v0.3.5` (last push `2026-02-26`) and redirected users to successor **Nimbalyst**.
* **Successor expansion (Nimbalyst):** Added session Kanban boards, inline AI diff reviews, visual mockup/diagram editors, and an iOS companion app in `nimbalyst/nimbalyst`.
* **No reusable Rust library surface:** Pure TypeScript/Electron desktop app offering zero linkable crates for a Rust control plane.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Wrapper only | Launches external `claude` and `codex` CLIs; desktop-first UX. |
| TUI | Not shipped | No standalone terminal UI. |
| Desktop GUI | Primary (deprecated) | Electron desktop app (`v0.3.5`) for macOS, Windows, and Linux. |
| IDE | Embedded partial | Bundles `Monaco Editor` diffs inside Electron (not a VS Code extension). |
| Web | Not shipped | Local desktop shell only inside `stravu/crystal`. |
| Mobile | Successor only | iOS companion shipped in successor **Nimbalyst**, not deprecated Crystal. |
| Tablet | Not shipped | No tablet interface inside `stravu/crystal`. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Deprecation redirect:** Active development, issues, and releases moved to `nimbalyst/nimbalyst` (`https://nimbalyst.com`).
* **Native addon rebuilds:** `node-pty` requires Electron ABI rebuilds whenever Node or Electron versions bump.
* **Local DB modes:** Alternates between `PGLite` (WASM Postgres) and `SQLite` for session history persistence.

---

## Architecture

```mermaid
flowchart LR
    User["Developer"] --> Electron["Electron Shell (React + Jotai, Deprecated)"]
    Electron --> Monaco["Monaco Editor + Lexical + Excalidraw"]
    Electron --> Pty["node-pty Subprocess Wrapper"]
    Pty --> Agents["External Claude Code / Codex CLIs"]
    Agents --> WT["Isolated Git Worktrees"]
    Electron --> DB["PGLite (WASM Postgres) / SQLite"]
```

---

## Empirical Metrics & Benchmarks

* **Repository baseline:** Reached `3,134` GitHub stars at final tag `v0.3.5` (last pushed `2026-02-26`).
* **Measured runtime benchmarks:** Upstream publishes no idle-RSS, startup-latency, or `PGLite` memory-overhead benchmarks against native Rust multiplexers (`unmeasured` Chromium + WASM-Postgres RAM total).
* **Successor pointer:** Active `nimbalyst/nimbalyst` holds separate tracking inside [Nimbalyst dossier](../nimbalyst/README.md).

---

## Architectural Trade-offs, Security & User Pain Points

* **Deprecated upstream repo:** Frozen since February 2026 with zero ongoing security fixes for bundled Electron, Chromium, or `node-pty` dependencies.
* **Extreme stack bloat:** Stacking `Electron` + `Chromium` + `Monaco` + `Lexical` + `Excalidraw` + `node-pty` + `PGLite` inflates idle RAM far beyond `<50 MB`.
* **Native `node-pty` rebuild fragility:** Cross-platform Electron ABI mismatches break builds and auto-updates routinely.
* **No unified `Cedar` / sandbox boundary:** Wraps host CLIs directly without default-deny OS sandboxing or host-sealed credential proxies.
* **Zero reusable Rust crates:** Shares no permissive Rust runtime primitives with Sharbh.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Validated parallel Git-worktree agent sessions combined with inline diff review, planning docs, and visual boards (carried forward by Nimbalyst).

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes deprecated `stravu/crystal` from its `MIT` workspace, Cargo graph, and interop list.
* **Pure-Rust native replacement:** Sharbh delivers CoW worktrees (`srx-vcs`), Task DAG Kanban views (`srx-kernel`), `ropey` + `tree-sitter` editing, and native PTY hosting (`srx-pty`) inside `<50 MB` idle `srxd` with zero Electron or `PGLite`.
* **Separate active tracking:** Ongoing evaluation of the active successor lives strictly in [Nimbalyst](../nimbalyst/README.md).

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on a repository deprecated in February 2026.
* Bundling Electron, Monaco, `node-pty`, and WASM-hosted Postgres (`PGLite`) inside a local worktree orchestrator.

---

## Primary Sources

* [stravu/crystal GitHub repository (deprecated)](https://github.com/stravu/crystal)
* [Nimbalyst official website (active successor)](https://nimbalyst.com)
* [Crystal v0.3.5 release page](https://github.com/stravu/crystal/releases/tag/v0.3.5)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 19)
* [Nimbalyst (`nimbalyst/nimbalyst`)](../nimbalyst/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

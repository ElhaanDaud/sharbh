# Canvas and Spatial IDEs

* **Category:** Section 3. AI-Native Code Editors and Spatial IDEs
* **Cluster Scope:** 5 spatial canvas IDEs, GPU-rendered agent editors, and VS Code panel frameworks
* **Access & License:** Permissive (`MIT`, `Apache-2.0`), custom (`NOASSERTION`), and unstated licenses; see table
* **Language / Stack:** Rust, TypeScript, Tauri 2.0, GPU canvas renderers, and VS Code extension hosts
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [0-ai-ug/cate](https://github.com/0-ai-ug/cate) | [collabs-inc/collab-public](https://github.com/collabs-inc/collab-public) | [kyle-ssg/kyde](https://github.com/kyle-ssg/kyde) | [peterfei/ifai](https://github.com/peterfei/ifai)
<!-- srx:research:start -->
* **Verified Snapshot:** umbrella `5` repositories (`MIT / Apache-2.0` + `NOASSERTION` / unstated) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | `facadecode` exposes agent-to-agent control over SSH-linked terminals. |
| **TUI** | None | Spatial canvases and VS Code panels require graphical surfaces. |
| **Desktop GUI** | Strong | Four entries target desktop GUI via native GPU renderers or Tauri shells. |
| **IDE** | Strong | All five entries embed or extend code editors alongside agent panes. |
| **Web** | None | No entry provides a standalone browser client or `wasm32` build. |
| **Mobile** | None | No entry ships an iOS or Android companion layout. |
| **Tablet** | None | No entry adapts infinite-canvas controls for tablet touch screens. |
| **TV** | None | No entry provides a 10-foot wallboard status display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Spatial canvas navigation:** Pan/zoom canvases group live editors, PTY panes, and agent logs on one infinite 2D plane instead of fixed sidebar tabs.
* **Tauri 2.0 hybrid shells:** Several entries wrap webview canvases around Rust system backends to shrink binary size relative to Electron.
* **Embedded panel hosts:** VS Code panel wrappers expose spatial views inside existing IDE tabs without standalone OS windowing.
* **License audit caution:** Entries carrying `NOASSERTION` or missing SPDX metadata are studied strictly for observable spatial UX concepts.

---

## Core Concepts and Technical Mechanisms

This cluster groups five IDE-class tools that arrange editors, terminals, and agents on spatial canvases or panel hosts. Their layout patterns guide the clean-room `srx-ui` spatial mode and `srx-editor` integration.

```mermaid
flowchart LR
    Plane["Infinite 2D Spatial Canvas"] --> Ed["Live Code Editor Panes"]
    Plane --> Term["Agent Terminal / PTY Nodes"]
    Plane --> Diff["Inline Diff & Review Cards"]
    Ed --> Shell["Tauri 2.0 / GPU / VS Code Host"]
    Term --> Shell
    Diff --> Shell
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Cate** | `0-ai-ug/cate` | `MIT` (stated) | Canvas IDE | Places editor, terminal, and browser panels on an infinite zoomable canvas. | `awesome-agent-orchestrators.md`, `awesome-claude-code.md`, `awesome-cli-coding-agents.md` |
| **collaborator** | `collabs-inc/collab-public` | Unstated | Canvas IDE | Replaces browser-style tabs with pan-and-zoom tiles for terminals and files. | `awesome-agent-orchestrators.md` |
| **kyde** | `kyle-ssg/kyde` | `Apache-2.0` | Rust / GPU | Pairs per-worktree agent status with a native GPU editor and Git client. | `topic-git-worktree-agent.json` |
| **IfAI** | `peterfei/ifai` | `NOASSERTION` | TypeScript / Tauri 2.0 | Combines a code editor with a multi-agent orchestrator in a Tauri desktop app. | `topic-agent-orchestrator.json` |
| **Facade Code** | `y5ez3g/facadecode` | `MIT` | Rust / VS Code | Adds an agent terminal panel to VS Code with cross-host SSH messaging. | `awesome-agent-orchestrators.md`, `topic-ai-coding-agent.json` |

---

## Empirical Metrics and Benchmarks

* **Frame-rate scaling:** Pan/zoom rendering over dozens of live PTYs and diff panes stresses webview DOM layouts compared to native GPU rendering (`Unmeasured` against `srx-ui` `<16 ms` frame budget).
* **Memory footprint:** Tauri webviews still spin OS browser engines per window; exact idle RSS versus pure-Rust `srx-ui` remains `Unmeasured`.
* **Keyboard ergonomics:** Spatial layouts often sacrifice fast modal keyboard navigation for pointer-driven canvas panning.

---

## Security Posture, CVEs, and User Pain Points

* **Webview IPC attack surface:** Hybrid JS/Rust shells require strict capability scoping to block untrusted content inside preview panes from calling native FS/shell commands.
* **Unverified SPDX metadata:** `NOASSERTION` or omitted licenses forbid copying source code, templates, or UI assets into Sharbh's `MIT` core.
* **No sandboxed worktree isolation:** Spatial arrangement groups multiple agents visually without guaranteeing OS-level `Landlock`/Seatbelt confinement or `Cedar` authorization.
* **Lost SSH/TUI continuity:** Canvas-only layouts drop remote terminal parity for headless developers.

---

## Architectural Trade-offs and Limitations

* **Canvas clutter without hierarchy:** Infinite pan-and-zoom boards lose clarity past eight open tiles unless structured workspaces group them.
* **Electron and WebView memory cost:** Tauri and VS Code hosts duplicate DOM runtimes and increase idle RSS relative to native Rust.
* **No persistent daemon boundary:** Window exit or editor reload often drops attached agent terminals unless detached manually.
* **Weak cross-surface reach:** Spatial layouts fail on phones, tablets, SSH TUIs, and wallboard TVs without semantic list views.
* **Absent verification and policy layers:** None of these IDEs integrate `Cedar` sandbox rules, blind holdout checks, or cryptographic merge receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Spatial grouping (`Cate`, `collaborator`) lets operators see editor diffs, terminals, and live previews side by side.
* Native GPU rendering (`kyde`) keeps frame times low while many agents update output streams at once.
* Cross-host SSH agent messaging (`Facade Code`) connects local editor context to remote build machines.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Dual tiling and canvas view:** `srx-ui` pairs keyboard-first tiling with an optional zoomable canvas backed by the same `srx-pty` daemon.
* **Single `MIT` Rust editor core:** Embeds `ropey` buffers, `tree-sitter` syntax trees, and LSP clients with zero Electron or WebView overhead.
* **Graceful degradation across surfaces:** Projects the same workspace graph onto SSH TUI, mobile inbox, tablet split, and TV status board.
* **Built-in worktree and review flow:** Links every editor tile to an isolated CoW worktree, `ChangeId` diff stack, and `srx-oracle` gate.

### Structural Weaknesses Sharbh Refuses to Inherit

* Infinite-canvas-only navigation that breaks keyboard productivity and accessibility (`AccessKit`).
* Editor-coupled agent processes that die when a GUI window closes or reloads.
* VS Code fork lock-in or unstated licenses that block clean-room maintenance.
* Heavy web-engine memory footprints across parallel agent workspaces.

---

## Primary Sources

* [0-ai-ug/cate](https://github.com/0-ai-ug/cate)
* [collabs-inc/collab-public](https://github.com/collabs-inc/collab-public)
* [kyle-ssg/kyde](https://github.com/kyle-ssg/kyde)
* [peterfei/ifai](https://github.com/peterfei/ifai)
* [y5ez3g/facadecode](https://github.com/y5ez3g/facadecode)

---

## Cross-References

* [Zed Dossier](../zed/README.md)
* [Helix Dossier](../helix/README.md)
* [Lapce and Floem Dossier](../lapce-floem/README.md)
* [UI ADR](../../adr/0001-ui.md)
* [Buffer ADR](../../adr/0004-buffer.md)
* [Surfaces Specification](../../specs/surfaces.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

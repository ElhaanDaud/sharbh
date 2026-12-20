# Canvas and Spatial IDEs

* **Category:** Section 3. AI-Native Code Editors and Spatial IDEs
* **Cluster Scope:** 5 spatial canvas IDEs, GPU-rendered agent editors, and VS Code panel frameworks
* **Access & License:** Permissive (`MIT`, `Apache-2.0`), custom (`NOASSERTION`), and unstated licenses; see table
* **Language / Stack:** Rust, TypeScript, Tauri 2.0, GPU canvas renderers, and VS Code extension hosts
* **Sharbh Verdict:** **Supersede**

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

---

## Core Concepts and Technical Mechanisms

This cluster groups five IDE-class tools that arrange editors, terminals, and agents on spatial canvases or panel hosts. Their layout patterns guide the clean-room `srx-ui` spatial mode and `srx-editor` integration.

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Cate** | `0-ai-ug/cate` | `MIT` (stated) | Canvas IDE | Places editor, terminal, and browser panels on an infinite zoomable canvas. | `awesome-agent-orchestrators.md`, `awesome-claude-code.md`, `awesome-cli-coding-agents.md` |
| **collaborator** | `collabs-inc/collab-public` | Unstated | Canvas IDE | Replaces browser-style tabs with pan-and-zoom tiles for terminals and files. | `awesome-agent-orchestrators.md` |
| **kyde** | `kyle-ssg/kyde` | `Apache-2.0` | Rust / GPU | Pairs per-worktree agent status with a native GPU editor and Git client. | `topic-git-worktree-agent.json` |
| **IfAI** | `peterfei/ifai` | `NOASSERTION` | TypeScript / Tauri 2.0 | Combines a code editor with a multi-agent orchestrator in a Tauri desktop app. | `topic-agent-orchestrator.json` |
| **Facade Code** | `y5ez3g/facadecode` | `MIT` | Rust / VS Code | Adds an agent terminal panel to VS Code with cross-host SSH messaging. | `awesome-agent-orchestrators.md`, `topic-ai-coding-agent.json` |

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

## Cross-References

* [Zed Dossier](../zed/README.md)
* [Helix Dossier](../helix/README.md)
* [Lapce and Floem Dossier](../lapce-floem/README.md)
* [UI ADR](../../adr/ui.md)
* [Buffer ADR](../../adr/buffer.md)
* [Surfaces Specification](../../specs/surfaces.md)
* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

# Onlook

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** `https://github.com/onlook-dev/onlook` (~28,396 stars; desktop visual code editor)
* **Access & License:** **Open Source** (`Apache-2.0`)
* **Language / Stack:** **Electron**, **React**, **TypeScript**, **Vite**, and **Tailwind CSS** AST pre-processor
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `onlook-dev/onlook` | SPDX `Apache-2.0` | release `v2.0.2` | stars `28,397` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop-first workflow with no standalone headless CLI. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | Full (Electron) | Infinite visual canvas attaches to local React, Next.js, or Vite apps. |
| **IDE** | Partial | Visual style inspector writes AST edits directly to local JSX/TSX files. |
| **Web** | Partial | Cloud and web-hosted workspace support targets React and Tailwind repos. |
| **Mobile** | None | No native iOS or Android editor. |
| **Tablet** | None | No dedicated tablet app. |
| **TV** | None | No wallboard view. |

---

## Core Concepts and Technical Mechanisms

* **Code as truth:** Onlook opens real local React, Next.js, and Vite projects instead of mockups. Visual edits update actual source files on disk.
* **DOM-to-AST write-back:** Compiler pre-processors tag rendered DOM nodes with source locations. Direct selection, resize, or restyle actions rewrite the exact JSX/TSX AST node.
* **Tailwind inspector:** Visual controls map directly to Tailwind CSS classes and `shadcn/ui` variants. Designers modify spacing, typography, and colors with immediate diff output.
* **Infinite canvas:** Multiple live app viewports appear side by side on a zoomable canvas. Teams compare responsive layouts inside one window.
* **AI-assisted tweaks:** Natural language prompts apply scoped edits to selected components. Results land as standard Git diffs for normal review.

---

## Architectural Trade-offs and Limitations

* **Electron RAM footprint:** Embedded Chromium plus live dev servers consume large memory budgets per project.
* **React/Tailwind lock-in:** Pre-processor instrumentation centers on React, Next.js, Vite, and Tailwind. Non-React stacks lack full AST write-back.
* **Instrumentation invasiveness:** Source-location transforms require build plugin hooks that can clash with custom bundler configs.
* **Single-agent scope:** Onlook lacks parallel CoW worktrees, crash-isolated PTY daemons, `Cedar` sandboxes, and blind `srx-oracle` proofs.
* **No non-desktop surfaces:** Teams lack SSH TUI, Mobile, Tablet, or TV controls.

---

## How Sharbh Surpasses or Uses This

### What Makes Onlook Effective Today

* Eliminates design-to-code handoff via direct edits to live React and Tailwind apps.
* Maps rendered DOM nodes back to exact JSX/TSX AST spans for clean Git diffs.
* Pairs familiar visual controls with scoped component AI prompts.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **`tree-sitter` AST write-back:** `srx-design` performs source-location mapping and deterministic AST edits in pure Rust without fragile bundler plugins.
* **Framework-neutral design layer:** Native Rust grammars extend visual inspection beyond React/Tailwind to HTML, Svelte, Vue, CSS, and native Sharbh layouts.
* **Low-RSS live preview:** `srx-ui` shares one `srxd` process with `srx-editor` and `ChangeId` stacked diffs instead of standalone Electron.
* **Isolated visual experiments:** CoW worktrees let agents and designers test parallel layout variants safely before merge.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Electron desktop shells tied to one web framework ecosystem.
* Invasive build-plugin transforms that alter user bundler pipelines.
* Visual editors detached from multi-agent orchestration, sandboxes, and verification gates.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

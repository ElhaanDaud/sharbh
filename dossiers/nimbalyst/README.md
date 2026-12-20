# Nimbalyst

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/nimbalyst/nimbalyst` (`https://nimbalyst.com`, 2,209 stars; active successor to deprecated `stravu/crystal`)
* **Access & License:** Open-source, **MIT** *(optional cloud sync or enterprise terms unverified)*
* **Language / Stack:** **TypeScript** desktop workspace, **Monaco** code editor, **WYSIWYG** Markdown/diagram editors, **Git worktrees**, companion **iOS/Android** apps
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nimbalyst/nimbalyst` | SPDX `MIT` | release `v0.86.4` | stars `2,209` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Wraps external agent CLIs such as Claude Code, Codex, OpenCode, and GitHub Copilot. |
| **TUI** | None | No terminal-based multiplexer or SSH TUI interface. |
| **Desktop GUI** | Native (wrapped web) | Cross-platform desktop app for macOS, Windows, and Linux with Kanban and visual editors. |
| **IDE** | Partial | Embeds Monaco for code, WYSIWYG Markdown, mockups, Mermaid, and Excalidraw diagrams. |
| **Web** | None | No standalone browser workspace client. |
| **Mobile** | Companion | iOS and Android companion apps monitor sessions and review diffs remotely. |
| **Tablet** | Partial | Mobile companion runs on tablets; no dedicated multi-pane tablet shell. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Session Kanban board:** Organizes parallel agent runs as cards across active, wait, and complete states. Links each card to edited files and plans.
* **One-click Git worktrees:** Deploys any session into an isolated Git worktree and branch so concurrent agents avoid file collisions.
* **Direct visual editing:** Combines Monaco code panes with WYSIWYG editors for Markdown specs, UI mockups, Mermaid charts, Excalidraw sketches, and data models.
* **Red/green block diffs:** Presents agent edits as inline diffs where users accept or reject changes block by block.
* **Local-first open files:** Stores plans, bug lists, and docs in local filesystem formats shared with the agents.
* **Lineage from Crystal:** Continues the visual worktree model after `stravu/crystal` ended maintenance in February 2026.

---

## Architectural Trade-offs and Limitations

* **Heavy web-view and Monaco footprint:** Bundled JS editors (Monaco, rich-text, Excalidraw) consume high RAM and slow cold start relative to native Rust.
* **Thin CLI wrapper model:** Delegates execution to third-party CLIs without an in-process sandbox, token router, or deterministic Task DAG kernel.
* **No TUI, Web, or TV surfaces:** Headless SSH sessions and browser-only teams lack a first-class client.
* **Manual diff review burden:** Block-level accept/reject aids readability but lacks blind `srx-oracle` proofs, property tests, or automated policy gates.
* **No native stacked-diff VCS:** Standard Git worktrees lack `ChangeId` stacked history and zero-copy CoW snapshots.

---

## How Sharbh Surpasses or Uses This

### What Makes Nimbalyst Effective Today

* Replaces chaotic terminal tabs with a clean Session Kanban board tied straight to files and docs.
* Pairs parallel Git worktrees with visual editors for Markdown, diagrams, and mockups.
* Keeps plans and task lists in local-first files and supports mobile session checks.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native pure-Rust workspace:** `srx-editor` (`ropey` + Tree-sitter) and `srx-ui` replace Monaco and heavy JS editors with low-RSS native rendering.
* **CoW worktrees and Task DAG IR:** `srx-vcs` builds instant CoW workspaces and `ChangeId` stacked diffs backed by structured `srx-kernel` Kanban state.
* **Six-surface delivery:** One `srxd` daemon powers CLI, TUI, Desktop, Web (`wasm32`), Mobile, Tablet, and TV with P2P `iroh` sync.
* **Automated trust layer:** `Cedar` capability policies, OS sandboxes, and blind `srx-oracle` checks validate edits before human merge review.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy JS editor stacks (`Monaco` plus canvas plugins) for local visual editing.
* Unsandboxed wrappers around external CLI binaries with no capability policy plane.
* Absence of SSH TUI, Web, and structured proof gates.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Nimbalyst.

---

## Cross-References

* [Crystal / Nimbalyst Dossier (Deprecated `stravu/crystal`)](../crystal-nimbalyst/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

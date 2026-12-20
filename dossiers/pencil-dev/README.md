# Pencil.dev (`pen.dev`)

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Pencil.dev](https://www.pencil.dev)
* **Access & License:** **Proprietary** core desktop app, IDE extensions, and CLI (free with BYOK models; exact EULA text unverified); `.pen` JSON file format is open and human-readable
* **Language / Stack:** Closed-source desktop/CLI runtime (implementation language unverified), local MCP server, Git-tracked `.pen` JSON design files
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Pencil.dev (`pen.dev`)**
<!-- srx:research:start -->
* **Verified Snapshot:** source `pencil.dev` (`pen.dev`) | license `Proprietary` (`.pen` JSON format open) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Bundled CLI assists local MCP binding and headless design file operations. |
| **TUI** | None | Vector canvas workflow requires a graphical display. |
| **Desktop GUI** | Full | Primary `pen.dev` desktop app editing local `.pen` vector design files beside source code. |
| **IDE** | Full | Connects to Claude Code, Cursor, Codex, and IDE workflows via local MCP server settings (**Settings > MCP**). |
| **Web** | None | Local-file-first desktop design model rather than cloud-blob canvas. |
| **Mobile** | None | No native mobile studio ships. |
| **Tablet** | None | No native tablet app ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local MCP registration:** Enabling client integration under **Settings > MCP** binds the Pencil MCP server into external agents (verifiable via `/mcp` or `claude mcp list`).
* **Bidirectional agentic `.pen` editing:** Coding agents both draw frames/boxes/text onto the open canvas via MCP and translate refined `.pen` trees back into React, Next.js, Tailwind, Vue, or Svelte code.
* **Git-native `.pen` JSON format:** Stores design specs as structured text files right next to source code so Git tracks diffs, branches, and PR reviews.
* **Open community counterpart:** Separate ecosystem efforts such as `openpencil.dev` explore open MCP-driven design canvases outside the proprietary binary.

---

## Core Concepts and Technical Mechanisms

* **Repo-local design artifacts (`.pen`):** Eliminates cloud-only Figma handoff silos by keeping structured JSON layout graphs inside the same Git commit history as code.
* **Two-way MCP canvas protocol:** Allows coding agents to create, inspect, and revise visual UI layouts programmatically while humans drag and polish on canvas.
* **Visual-to-code round-trip:** Exports adjusted design nodes into production framework components matching repository tokens and styles.
* **BYOK local-first model posture:** Avoids mandatory proprietary cloud AI subscriptions for basic canvas usage.

```mermaid
flowchart LR
    Git["Git Repo (.pen JSON + Source)"] --> App["pen.dev Desktop Canvas (Proprietary)"]
    App --> Mcp["Local MCP Server"]
    Mcp --> Agent["Claude Code / Cursor / Codex"]
    Agent -- "Draw / update frames" --> Mcp
    Agent -- "Generate UI code" --> Git
```

---

## Empirical Metrics and Benchmarks

* **Adoption and canvas frame rate:** Exact desktop active user counts, large-file JSON diff sizes, and canvas FPS remain `Undisclosed`.
* **JSON merge conflict rate:** Real-world Git merge-conflict frequency on concurrent `.pen` edits across teams remains `Unmeasured`.
* **Design-to-code fidelity:** Standardized component reuse scores versus raw visual inspection remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **No published CVEs verified:** Closed-source desktop/CLI binary prevents independent source auditing.
* **Unverified EULA and proprietary core:** Free BYOK access does not guarantee open redistribution, fork rights, or permanent local offline continuity.
* **Unconstrained MCP mutations:** Allowing external agents unrestricted write tools against open `.pen` documents risks clobbering manual visual edits unless undo/checkpointing is airtight.
* **JSON merge fragility:** Raw structured JSON layouts can generate noisy line-level Git merge conflicts without CRDT or semantic diffing.
* **External desktop window:** Switches focus out of the ADE rather than rendering design canvas and code editor in one unified window.

---

## Architectural Trade-offs and Limitations

* **Closed core binary:** Cannot embed directly inside Sharbh's `MIT` pure-Rust workspace.
* **No unified code + preview + DAG surface:** Separates the `.pen` canvas from live running DOM previews, compiler errors, and `srx-verify` checks.
* **No formal semantic merge:** Lacks `loro`-backed CRDT or AST-aware structural merging for collaborative visual edits.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Keeps UI design specs versioned right beside source code inside Git instead of isolated cloud blobs.
* Enables bidirectional agent-and-human visual layout iteration over local MCP.

### How Sharbh Outperforms or Uses It

* **First-party `srx-ui` Design Mode:** Embeds a repo-local vector/layout spec viewer and live preview inspector inside the same Rust GPU window alongside code and agent threads (`ADR-0001`, `ADR-0002`, `FF-UI-003`).
* **Semantic CRDT + `ChangeId` provenance:** Stores collaborative design-node edits cleanly with `loro` CRDT support and `srx-vcs` `ChangeId` attribution to cut raw JSON merge conflicts (`ADR-0003`, `ADR-0006`).
* **Capability-bounded local edits:** Confines agent design mutations inside `srx-sandbox` and `HolisticCheckpoint` manifests so every visual edit stays revertible atomically alongside code (`ADR-0004`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never rely on a closed-source proprietary canvas binary for repo-local design specifications.
* Never require switching to a separate desktop app disconnected from live DOM previews and compiler diagnostics.
* Never store collaborative layout edits without semantic merge or checkpoint safety.

---

## Primary Sources

* [Pencil.dev (`pen.dev`) Official Site](https://www.pencil.dev)
* [Pencil.dev Documentation & MCP Setup](https://docs.pencil.dev)
* [OpenPencil Site (Ecosystem Reference)](https://openpencil.dev)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Builder.io Dossier](../builder-io/README.md)
* [Figma MCP Dossier](../figma-mcp/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

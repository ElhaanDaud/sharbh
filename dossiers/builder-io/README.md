# Builder.io Fusion / Visual Copilot

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Builder.io](https://www.builder.io)
* **Access & License:** Fusion and Visual Copilot **Proprietary** commercial SaaS/plugins; `@builder.io/dev-tools` bridges proprietary Builder.io services (some sub-packages `MIT`); separate `@builder.io/mitosis` and `BuilderIO/agent-native` projects **MIT**
* **Language / Stack:** Cloud SaaS visual IDE, TypeScript/Node.js CLI and build plugins (Vite, Webpack), local MCP bridge in dev-tools, and Mitosis multi-framework JSX IR compiler
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Builder.io Fusion / Visual Copilot**
<!-- srx:research:start -->
* **Verified Snapshot:** source `builder.io` + `@builder.io/dev-tools` MCP | license `Proprietary` (`mitosis` `MIT`) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `@builder.io/dev-tools` runs local scaffolding, MCP bridging, and Figma sync helpers. |
| **TUI** | None | Visual editing targets browser canvases rather than terminal UIs. |
| **Desktop GUI** | None | Runs inside hosted web browsers or IDE MCP clients. |
| **IDE** | Full | Official local MCP server integrates with Cursor, Claude Code, and VS Code coding agents. |
| **Web** | Full | Primary Fusion visual IDE and Visual Copilot SaaS canvas connected to GitHub branches and PRs. |
| **Mobile** | None | Responsive previewing only; no native mobile studio ships. |
| **Tablet** | Partial | Usable via web browser tabs with reduced visual editing ergonomics. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local MCP bridge (`@builder.io/dev-tools`):** Connects IDE coding agents to live Builder spaces, branches, Figma structures, and design-system docs.
* **Design-to-Interactive (Visual Copilot 2.0 / Fusion):** Extends static Figma-to-code conversion with natural-language prompts that wire interactive tables, pagination, and state.
* **Multi-framework compiler (`@builder.io/mitosis`, `MIT`):** Compiles a single JSX-like intermediate representation to React, Vue, Solid, Svelte, Angular, and Qwik.
* **Cloud sync coupling:** Exact pricing tiers and API rate ceilings vary by workspace plan (`Undisclosed` in fixed public tables here).

---

## Core Concepts and Technical Mechanisms

* **Design-system-aware generation:** Maps Figma frames and visual edits directly onto an existing repository's React, Vue, Angular, or Svelte components and design tokens instead of raw HTML/CSS.
* **Branch and PR sync loop:** Translates visual canvas updates into GitHub pull requests so engineers review changes alongside application code.
* **MCP context exposure:** Serves live component schemas and design tokens to external agents (`Claude Code`, `Cursor`) without manual copy-paste.
* **Reusable MIT compilation pattern (`Mitosis`):** Separates canonical UI structure IR from framework-specific code emitters.

```mermaid
flowchart LR
    Figma["Figma Frame / Visual Canvas"] --> Copilot["Visual Copilot / Fusion (Cloud)"]
    Repo["Existing Repo Components + Tokens"] --> Mcp["@builder.io/dev-tools Local MCP"]
    Mcp --> Copilot
    Copilot --> Agent["IDE Agent (Cursor / Claude Code)"]
    Copilot --> Pr["GitHub Branch / PR Sync"]
    Mitosis["Mitosis IR (MIT)"] -. "Multi-framework target" .-> Pr
```

---

## Empirical Metrics and Benchmarks

* **Code-generation accuracy vs. raw LLM:** Exact benchmark pass rates on production design-system fidelity remain `Undisclosed` outside vendor marketing materials.
* **Round-trip latency vs. local AST mapping:** Cloud Fusion sync latency compared to in-process `tree-sitter` and `ast-grep-core` patching remains `Unmeasured`.
* **Token efficiency:** Exact context reduction from Builder MCP component indexing versus raw file reads remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **No published CVEs verified for Fusion cloud:** Closed-source SaaS runtime prevents independent static or binary audit.
* **Cloud source and design-token egress:** Visual Copilot and Fusion transmit component metadata and design tokens to Builder.io cloud servers.
* **Per-seat SaaS dependency:** Core visual-to-code editing requires active commercial accounts and hosted API availability.
* **Framework-frontend focus:** Does not address offline Rust, Go, C++, mobile native, or systems backend workflows.
* **Mixed-license repo hygiene:** `@builder.io/dev-tools` connects permissive sub-packages to proprietary Builder.io services, requiring careful license boundary checks.

---

## Architectural Trade-offs and Limitations

* **Closed cloud IDE runtime:** Cannot operate offline or inside `Airgap-Local` repositories.
* **Git-PR round-trip overhead:** Pushing visual changes through cloud branches bypasses local worktree verification and sequential merge queues.
* **External Node.js/npm tooling:** Pulls heavy JavaScript dependency graphs outside pure Rust single-binary ergonomics.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Reuses existing repository components and design tokens rather than emitting throwaway static markup.
* Exposes design-system schemas over MCP directly to coding agents.
* Pairs clean multi-framework IR compilation (`Mitosis`, `MIT`) with visual editing loops.

### How Sharbh Outperforms or Uses It

* **Local-first `srx-ui` Design Mode:** Maps live preview DOM nodes and Figma/SVG tokens directly onto local repository components via `tree-sitter` and `ast-grep-core` with zero cloud SaaS dependency (`ADR-0001`, `ADR-0002`, `FF-UI-003`).
* **Offline token and component index (`srx-index`):** Serves repository component metadata through compact local `SKILL.md` lookups instead of hosted cloud MCP bridges (`ADR-0005`).
* **Atomic worktree patching:** Applies visual-to-code updates directly inside CoW worktrees gated by `srx-verify` and Refinery (`ADR-0003`, `ADR-0004`, `ADR-0007`).
* **MIT-only ecosystem boundary:** Studies `Mitosis` (`MIT`) IR concepts clean-room while excluding proprietary Fusion services (`ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never transmit proprietary component libraries or design tokens to mandatory SaaS clouds for basic design-to-code mapping.
* Never require commercial SaaS accounts to sync visual edits into local Git branches.
* Never bundle Node.js visual-builder toolchains inside Sharbh's `MIT` pure-Rust core.

---

## Primary Sources

* [Builder.io Official Site](https://www.builder.io)
* [Builder.io Visual Copilot / Fusion Docs](https://www.builder.io/c/docs/visual-copilot)
* [BuilderIO/mitosis Repository (`MIT`)](https://github.com/BuilderIO/mitosis)
* [BuilderIO/dev-tools Repository](https://github.com/BuilderIO/this-is-learning)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Figma MCP Dossier](../figma-mcp/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

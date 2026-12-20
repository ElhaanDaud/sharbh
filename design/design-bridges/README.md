# Design-to-Code Bridges and Figma MCP Adapters

* **Category:** Section 11. Design-to-Code, Frontend, Mobile, and Game-Engine Surfaces (Domain C)
* **Access & License:** `Apache-2.0` and `MIT` (`design-os-figma-plugin` `PolyForm Shield` moved to `copyleft-audit-tools`)
* **Language / Stack:** TypeScript, WebSocket plugins, and local MCP servers for Figma and Google Stitch
* **Sharbh Verdict:** **Interop**
* **Scope:** 4 external bridge repositories that connect coding agents to proprietary design canvases

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Companion plugin bridges expose CLI workflows over local WebSockets. |
| **TUI** | None | Bridges operate as headless MCP servers or plugin relays. |
| **Desktop GUI** | Partial | Figma plugins run inside the proprietary Figma desktop client. |
| **IDE** | Partial | MCP servers connect to Cursor, Claude Code, Codex, and shell agents. |
| **Web** | Partial | Figma web plugins and Stitch MCP endpoints expose browser-hosted designs. |
| **Mobile** | None | No entry ships a native iOS or Android client. |
| **Tablet** | None | No entry ships an iPadOS or Android tablet layout. |
| **TV** | None | No entry ships a 10-foot monitor interface. |

---

## Core Concepts and Technical Mechanisms

This group covers four optional bridge adapters that link Sharbh or external coding agents to Figma and Google Stitch. Sharbh does not replace Figma or Stitch as primary runtimes and invokes these targets only as optional `Interop` bridges.

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stitch Skills** | `google-labs-code/stitch-skills` | `Apache-2.0` | TypeScript, MCP | Supplies skills and plugins that design and build UI screens via the Stitch MCP server. | `awesome-ai-design.md`, `topic-ai-design.json` (18,514 stars) |
| **Framelink Figma MCP** | `glips/figma-context-mcp` | `MIT` | TypeScript, MCP | Sends compact Figma layout and style context to coding agents over local MCP. | `awesome-ai-design.md` |
| **Cursor Talk to Figma MCP** | `grab/cursor-talk-to-figma-mcp` | `MIT` | TypeScript, MCP, Plugin | Pairs a Figma plugin with an MCP server so agents read and edit live Figma nodes. | `awesome-ai-design.md` |

---

## Architectural Trade-offs and Limitations

* **Proprietary canvas dependency:** Three of four bridges require a live Figma account, desktop or web host, and Figma plugin API stability.
* **Disqualified sibling note:** `design-os-figma-plugin` (`PolyForm Shield`) sits in [copyleft-audit-tools](../copyleft-audit-tools/README.md) so this cluster stays strictly permissive.
* **Context truncation loss:** Simplified layout dumps omit complex constraint math, variable modes, and nested component overrides.
* **Undo and mutation hazards:** Direct WebSocket edits on a live shared Figma file risk unintended mutations when agents lack strict approval gates.

---

## How Sharbh Surpasses or Uses This

### What Makes These Bridges Effective Today

* **Compact node serialization:** Framelink proves trimmed layout trees reduce token cost and keep layout and color hierarchy intact.
* **Reversible edits:** DESIGN:OS Bridge groups mutations into atomic undo steps so designers stay in control of live files.
* **Standard MCP transport:** All four tools attach cleanly to any MCP-compatible agent without custom IDE forks.

### How Sharbh Outperforms or Uses Them as Interop

* **Optional `Interop` adapter boundary:** `srx-mcp` connects to `MIT` or `Apache-2.0` bridges only when a user opts in for Figma or Stitch workflows.
* **Fail-closed write approvals:** Read access stays isolated from write calls; live Figma node edits require explicit `Cedar` policy approval.
* **First-party fallback:** For open design files, Sharbh prefers native `srx-design` DTCG tokens and Penpot MCP over proprietary vendor bridges.

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero mandatory Figma or Stitch subscriptions for core Sharbh design-to-code work.
* Zero copied source code or plugin bundles from `PolyForm Shield` repositories.
* Zero silent bulk edits against shared external design files without per-action approval.
* Zero runtime links between Sharbh core builds and proprietary design SaaS APIs.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Figma MCP Dossier](../figma-mcp/README.md)
* [Figma Code Connect Dossier](../figma-code-connect/README.md)
* [Penpot MCP Dossier](../penpot-mcp/README.md)
* [AI Design Tools Dossier](../ai-design-tools/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

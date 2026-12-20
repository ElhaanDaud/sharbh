# Design-to-Code Bridges and Figma MCP Adapters

* **Category:** Section 11. Design-to-Code, Frontend, Mobile, and Game-Engine Surfaces (Domain C)
* **Access & License:** `Apache-2.0` and `MIT` (`design-os-figma-plugin` `PolyForm Shield` moved to `copyleft-audit-tools`)
* **Language / Stack:** TypeScript, WebSocket plugins, and local MCP servers for Figma and Google Stitch
* **Sharbh Verdict:** **Interop**
* **Source / Distribution:** [google-labs-code/stitch-skills](https://github.com/google-labs-code/stitch-skills) | [glips/figma-context-mcp](https://github.com/glips/figma-context-mcp) | [grab/cursor-talk-to-figma-mcp](https://github.com/grab/cursor-talk-to-figma-mcp)
* **Scope:** 4 external bridge repositories that connect coding agents to proprietary design canvases
<!-- srx:research:start -->
* **Verified Snapshot:** umbrella `4` external bridge repositories (`MIT / Apache-2.0`; `PolyForm Shield` moved to `copyleft-audit-tools`) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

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

### Hidden Flags, Environment Variables, and Wrappers

* **Context trimming (`figma-context-mcp`):** Simplifies raw Figma REST JSON trees into compact layout/style summaries to cut prompt token bloat drastically.
* **WebSocket canvas mutations (`cursor-talk-to-figma-mcp`):** Bridges an MCP server to a local Figma plugin over WebSocket for live read/write node edits.
* **Google Stitch skills (`stitch-skills`):** Packages structured prompts and generation workflows targeting Google Stitch UI prototypes.
* **Quarantined companion note:** `PolyForm Shield`-licensed `design-os-figma-plugin` is excluded here and tracked under [`copyleft-audit-tools`](../copyleft-audit-tools/README.md).

---

## Core Concepts and Technical Mechanisms

This group covers four optional bridge adapters that link Sharbh or external coding agents to Figma and Google Stitch. Sharbh does not replace Figma or Stitch as primary runtimes and invokes these targets only as optional `Interop` bridges.

```mermaid
flowchart LR
    Agent["srx-agent"] --> Gate["Cedar Policy + Host Egress Proxy"]
    Gate --> Ctx["figma-context-mcp (Token-Trimmed REST)"]
    Gate --> Ws["cursor-talk-to-figma-mcp (Plugin WS)"]
    Gate --> Stitch["stitch-skills (Google Stitch Workflows)"]
    Ctx --> Canvas["External Design Canvas (Figma / Stitch)"]
    Ws --> Canvas
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stitch Skills** | `google-labs-code/stitch-skills` | `Apache-2.0` | TypeScript, MCP | Supplies skills and plugins that design and build UI screens via the Stitch MCP server. | `awesome-ai-design.md`, `topic-ai-design.json` (18,514 stars) |
| **Framelink Figma MCP** | `glips/figma-context-mcp` | `MIT` | TypeScript, MCP | Sends compact Figma layout and style context to coding agents over local MCP. | `awesome-ai-design.md` |
| **Cursor Talk to Figma MCP** | `grab/cursor-talk-to-figma-mcp` | `MIT` | TypeScript, MCP, Plugin | Pairs a Figma plugin with an MCP server so agents read and edit live Figma nodes. | `awesome-ai-design.md` |

---

## Empirical Metrics and Benchmarks

* **Payload compression:** Simplified Figma JSON nodes cut token consumption substantially versus raw REST exports (`Unmeasured` exact ratio inside Sharbh CI).
* **API rate-limit sensitivity:** Uncached Figma REST polling trips plan rate limits rapidly on large design systems (`Unmeasured`).
* **External runtime cost:** Running Node.js/TypeScript bridge processes adds memory outside `srxd` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Figma token custody:** Community MCP bridges often accept raw `FIGMA_API_KEY` env vars instead of host-side egress proxy injection.
* **Unauthenticated local WebSockets:** Plugin WebSocket bridges risk cross-origin local script injection if left open without token auth.
* **Canvas overwrite hazard:** Write-capable plugins can mutate shared team Figma documents unless gated read-only by `Cedar` policies.
* **Proprietary backend dependency:** Bridges still require paid cloud accounts and live internet connectivity.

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

## Primary Sources

* [google-labs-code/stitch-skills (`Apache-2.0`)](https://github.com/google-labs-code/stitch-skills)
* [glips/figma-context-mcp (`MIT`)](https://github.com/glips/figma-context-mcp)
* [grab/cursor-talk-to-figma-mcp (`MIT`)](https://github.com/grab/cursor-talk-to-figma-mcp)
* [Figma MCP Dossier](../figma-mcp/README.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Figma MCP Dossier](../figma-mcp/README.md)
* [Figma Code Connect Dossier](../figma-code-connect/README.md)
* [Penpot MCP Dossier](../penpot-mcp/README.md)
* [AI Design Tools Dossier](../ai-design-tools/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

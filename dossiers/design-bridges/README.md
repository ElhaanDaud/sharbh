# Design-to-Code Bridges and Figma MCP Adapters

* **Category:** Section 11. Design-to-Code, Frontend, Mobile, and Game-Engine Surfaces (Domain C)
* **Access & License:** `Apache-2.0` and `MIT` (`design-os-figma-plugin` `PolyForm Shield` moved to `copyleft-audit-tools`)
* **Language / Stack:** TypeScript, WebSocket plugins, and local MCP servers for Figma and Google Stitch
* **Sharbh Verdict:** **Interop**
* **Source / Distribution:** [google-labs-code/stitch-skills](https://github.com/google-labs-code/stitch-skills) | [glips/figma-context-mcp](https://github.com/glips/figma-context-mcp) | [grab/cursor-talk-to-figma-mcp](https://github.com/grab/cursor-talk-to-figma-mcp)
* **Scope:** 4 external bridge repositories that connect coding agents to proprietary design canvases
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google-labs-code/stitch-skills` | SPDX `Apache-2.0` | release `v1.0` | stars `18,610` | pushed `2026-12-16` | verified `2026-12-21` (`github-api`)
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

* **Context tree compression:** `figma-context-mcp` simplifies raw Figma `REST` `JSON` node trees into compact layout and style summaries.
* **Live WebSocket plugin relay:** `cursor-talk-to-figma-mcp` links an `MCP` server to a Figma desktop or web plugin over local `WebSocket`.
* **Read and write node API:** `cursor-talk-to-figma-mcp` exposes read and write node operations across active `Figma` documents.
* **Google Stitch skill packs:** `stitch-skills` (`v1.0`, `Apache-2.0`) bundles structured UI prompts and screen generation workflows for the Stitch `MCP` server.
* **REST credential custody:** Upstream `figma-context-mcp` processes read `FIGMA_API_KEY` from environment variables unless a host egress proxy injects headers.
* **Loopback bridge hardening:** Local `WebSocket` plugin relays require per-session token authentication on loopback interfaces to block cross-origin script injection.
* **Read-write policy split:** `Cedar` policies isolate read-only frame inspection from destructive live canvas mutations inside `srx-mcp`.
* **Response caching and throttling:** Workspace caching of trimmed `JSON` layout payloads prevents uncached `REST` polling from hitting Figma rate limits.
* **Permissive license boundary:** Isolates `PolyForm Shield` `design-os-figma-plugin` in `copyleft-audit-tools` so this cluster stays strictly `MIT` and `Apache-2.0`.
* **Open first-party fallback:** `srx-agent` defaults to local `srx-design` `DTCG` token files and `Penpot` `MCP` before invoking `Interop` SaaS bridges (`ADR-0001`, `ADR-0007`).

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stitch Skills** | `google-labs-code/stitch-skills` | `Apache-2.0` | TypeScript, MCP | Supplies skills and plugins that design and build UI screens via the Stitch MCP server. | `awesome-ai-design.md`, `topic-ai-design.json` (18,514 stars) |
| **Framelink Figma MCP** | `glips/figma-context-mcp` | `MIT` | TypeScript, MCP | Sends compact Figma layout and style context to coding agents over local MCP. | `awesome-ai-design.md` |
| **Cursor Talk to Figma MCP** | `grab/cursor-talk-to-figma-mcp` | `MIT` | TypeScript, MCP, Plugin | Pairs a Figma plugin with an MCP server so agents read and edit live Figma nodes. | `awesome-ai-design.md` |

```mermaid
flowchart LR
    Agent["srx-agent"] --> Gate["Cedar Policy + Host Egress Proxy"]
    Gate --> Ctx["figma-context-mcp (Token-Trimmed REST)"]
    Gate --> Ws["cursor-talk-to-figma-mcp (Plugin WS)"]
    Gate --> Stitch["stitch-skills (Google Stitch Workflows)"]
    Ctx --> Canvas["External Design Canvas (Figma / Stitch)"]
    Ws --> Canvas
```

---

## Release Notes and Feature Evolution

* **Umbrella snapshot (`2026-12-20`):** Groups external design-to-code bridges connecting coding agents to Figma and Google Stitch (`MIT` and `Apache-2.0`).
* **Context trimming (`glips/figma-context-mcp`):** Compresses verbose Figma REST JSON trees into compact layout and style summaries to cut token burn.
* **Live canvas edits (`grab/cursor-talk-to-figma-mcp`):** Connects a local `MCP` server to a Figma plugin over WebSocket for read/write node mutations.
* **Google Stitch skills (`google-labs-code/stitch-skills`):** Packages `Apache-2.0` UI design workflows and prompts (`18,514` stars) for Stitch `MCP`.
* **License quarantine:** Isolates `PolyForm Shield`-licensed `design-os-figma-plugin` inside `copyleft-audit-tools` so this cluster remains strictly permissive.

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Interop Boundary |
| --- | --- | --- | --- |
| `FIGMA_API_KEY` | REST auth | Authenticates `figma-context-mcp` requests against Figma REST APIs. | Held in host egress proxy, never inside raw child env vars. |
| Local WebSocket relay | Plugin bridge | Links `cursor-talk-to-figma-mcp` to the desktop/web Figma plugin. | Must require token auth and local loopback binding only. |
| Read vs write tool split | `Cedar` gate | Separates layout inspection from live shared-file node edits. | Read allowed on opt-in; writes require explicit approval. |
| `stitch-skills` pack | Prompt / skill | Guides UI screen generation through Google Stitch `MCP` server. | Loaded as opt-in skill outside Sharbh's core `MIT` runtime. |
| `srx-design` DTCG | First-party path | Uses open Design Tokens Community Group files without SaaS lock-in. | Preferred default alongside open-source Penpot `MCP`. |
| Quarantine list | License gate | Moves `PolyForm Shield` `design-os-figma-plugin` out of cluster. | Zero code or plugin bundles copied into Sharbh. |

## Developer Workflow Analysis

1. **Choose open or SaaS canvas:** Teams default to open `srx-design` DTCG tokens or Penpot `MCP`, enabling Figma/Stitch bridges only when required.
2. **Fetch trimmed context:** `srx-mcp` calls `figma-context-mcp` through the host egress proxy so API keys stay outside agent worker shells.
3. **Gate live canvas edits:** Before `cursor-talk-to-figma-mcp` mutates shared team documents, `Cedar` requires explicit per-action human approval.
4. **Verify layout fidelity:** Developers inspect complex constraints, variable modes, and nested overrides that trimmed JSON dumps omit.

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

## SWOT Analysis

* **Strengths:** Compact JSON context trimming reduces prompt tokens, standard `MCP` transport avoids IDE forks, and `stitch-skills` holds `18,514` stars (`Apache-2.0`).
* **Weaknesses:** Proprietary SaaS accounts required, uncached REST polling hits rate limits, trimmed dumps drop constraint math, and Node.js adds extra RAM.
* **Opportunities:** Combines cleanly with Sharbh's `Cedar` read/write split while encouraging open `srx-design` DTCG and Penpot `MCP` defaults.
* **Threats:** Unauthenticated local WebSockets invite cross-origin injection, and write-capable plugins can overwrite live shared Figma documents.

## STRIDE Threat Model

| Threat Category | Attack Surface | Impact | Sharbh Mitigation |
| --- | --- | --- | --- |
| Spoofing | Malicious local tab connects to unauthenticated plugin WebSocket. | Issues forged node edits against open Figma documents. | Require per-session token auth on loopback plugin bridges. |
| Tampering | Unapproved bulk write call alters shared design-system file. | Breaks production UI tokens across team components. | Separate read/write tools; gate writes behind `Cedar` approval. |
| Repudiation | Live WebSocket edits lack recorded PR or undo metadata. | Designers cannot trace which agent changed a frame. | Log write requests and require atomic reversible batches. |
| Information Disclosure | Raw `FIGMA_API_KEY` env var exposed to prompt-injected agent. | Leaks access to private company design repositories. | Inject Figma credentials strictly inside host egress proxy. |
| Denial of Service | Uncached REST polling exhausts team Figma API rate limits. | Blocks CI and designer plugin sync across the org. | Cache trimmed layout responses and throttle polling rates. |
| Elevation of Privilege | `PolyForm Shield` plugin code copied into `MIT` Sharbh repo. | Violates clean-room license boundary and redistribution rules. | Quarantine non-OSI repos inside `copyleft-audit-tools`. |

## Competitive Positioning and TCO

| Tool | License | Canvas Target | Write Safety | Cost & Footprint Profile |
| --- | --- | --- | --- | --- |
| **`figma-context-mcp`** | `MIT` | Figma REST API | Read-only trimmed tree | Requires paid Figma seat + Node.js RAM footprint. |
| **`cursor-talk-to-figma-mcp`** | `MIT` | Figma desktop/web plugin | Live WS read/write | Requires Figma seat + active host app; mutation risk. |
| **`stitch-skills`** | `Apache-2.0` | Google Stitch `MCP` | Guided UI workflows | Zero skill license cost; cloud Stitch dependency. |
| **`design-os-figma-plugin`** | `PolyForm Shield` | Figma (quarantined) | Atomic undo steps | Non-OSI license; excluded in `copyleft-audit-tools`. |
| **`srx-design` + Penpot `MCP`** | `MIT` / open | Open DTCG / Penpot | Local versioned files | Zero SaaS pricing; works offline with zero lock-in. |

## Jobs-to-be-Done, Personas, and Switching Costs

* **Frontend engineer:** Turns Figma frames into UI code with fewer tokens; trimmed REST dumps miss nested overrides, adding review friction.
* **Design-system team:** Protects shared team canvases from accidental overwrites; `Cedar` write gates reduce automation risk.
* **Open-source operator:** Avoids proprietary SaaS pricing and online lock-in by switching to `srx-design` DTCG tokens and Penpot `MCP`.
* **Compliance team:** Blocks `PolyForm Shield` bundles from `MIT` builds; quarantine tracking removes legal review friction.

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Live canvas overwrite | Write-capable plugin executes bulk edits unapproved. | Corrupts shared production Figma components silently. | Critical | Split read/write scopes; require `Cedar` approval for writes. |
| API key leakage | Bridge reads raw `FIGMA_API_KEY` from agent shell env. | Exposes private design files via prompt injection. | High | Strip raw tokens from child env; inject via egress proxy. |
| Layout truncation bug | Trimmed JSON omits variable modes or constraint math. | Generated code misaligns responsive breakpoints. | Medium | Flag trimmed summaries and verify UI visually before merge. |
| Rate-limit outage | Agent repeatedly polls uncached Figma REST endpoints. | Exhausts plan API quota for entire design team. | Low | Cache fetched frame payloads inside the task workspace. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend developers, design-system engineers, and AI product teams who translate live `Figma` frames or `Google Stitch` prototypes into production UI code. |
| **Positioning & Messaging** | Cluster of `4` external TypeScript/`MCP` bridges (`stitch-skills` `Apache-2.0` `v1.0`, `figma-context-mcp` `MIT`, `cursor-talk-to-figma-mcp` `MIT`). Quarantined `PolyForm Shield` `design-os-figma-plugin` sits outside this cluster. |
| **Distribution & Acquisition Channels** | High-momentum GitHub OSS (`google-labs-code/stitch-skills` at `18,610` stars snapshot), `awesome-ai-design.md`, `Cursor`/`Claude Code` `MCP` listings, and Figma plugin directories. |
| **Pricing, Packaging & Monetization** | The `3` permissive bridges are free `MIT` or `Apache-2.0` (`$0`), yet require paid `Figma` seats or cloud `Google Stitch` accounts (upstream SaaS tiers `Undisclosed` in dossier). |
| **Sales Motion & Adoption Loop** | Bottom-up `MCP` install: export `FIGMA_API_KEY` or attach loopback WebSocket plugin relays to `Cursor`, `Claude Code`, or `Codex`, trim JSON trees, and generate UI components. |
| **Ecosystem, Partnerships & Moats** | Token-trimmed Figma REST trees (`figma-context-mcp`), live plugin WebSocket node edits (`cursor-talk-to-figma-mcp`), and `Google Stitch` skill packs (`stitch-skills`). |
| **Retention, Expansion & Risks** | Proprietary SaaS lock-in, raw `FIGMA_API_KEY` custody risks, unauthenticated local WebSockets, silent live-canvas overwrites, and `PolyForm Shield` license quarantine hazards. |

### Sharbh Counter-GTM Playbook

* **Optional design-canvas bridge:** Connect `srx-mcp` to permissive `MIT` or `Apache-2.0` `Figma` and `Google Stitch` bridges strictly on user opt-in. Block quarantined `PolyForm Shield` bundles (`ADR-0001`, `ADR-0007`).
* **Zero-lock-in native workflow:** Default open design-to-code work to `srx-design` DTCG tokens and `Penpot` `MCP` offline. Inject `FIGMA_API_KEY` solely in host egress proxies and gate live writes with `Cedar`.
* **Optional-tool boundary:** Keep core `srx-agent` UI generation free of mandatory `Figma` seats, cloud `Stitch` logins, or Node.js bridge processes in local builds.

---

## How Sharbh Surpasses or Uses This

### What Makes These Bridges Effective Today

* **Compact node serialization:** Framelink proves trimmed layout trees reduce token cost and keep layout and color hierarchy intact.
* **Reversible edits:** DESIGN:OS Bridge groups mutations into atomic undo steps so designers stay in control of live files.
* **Standard MCP transport:** All four tools attach cleanly to any MCP-compatible agent without custom IDE forks.

### How Sharbh Outperforms or Uses Them as Interop

* **Optional `Interop` adapter boundary:** `srx-mcp` connects to `MIT` or `Apache-2.0` bridges only when a user opts in for Figma or Stitch workflows.
* **Fail-closed write approvals:** Read access stays isolated from write calls; live Figma node edits require explicit `Cedar` policy approval (`ADR-0001`, `ADR-0007`).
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
* [Desktop UI ADR](../../adr/0001-ui.md)
* [Sandbox Isolation ADR](../../adr/0007-sandbox.md)
* [Surfaces Specification](../../specs/surfaces.md)
* [Kernel Specification](../../specs/kernel.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

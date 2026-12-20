# Figma MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Figma MCP Server Docs](https://developers.figma.com/docs/figma-mcp-server/) | [figma/mcp-server-guide](https://github.com/figma/mcp-server-guide)
* **Access & License:** **Proprietary** — remote (`https://mcp.figma.com/mcp`) and desktop (`http://127.0.0.1:3845/mcp`) servers governed by Figma Developer Terms (`figma/mcp-server-guide` repo SPDX license unverified)
* **Language / Stack:** HTTP / JSON-RPC MCP endpoint (legacy `/sse` transport deprecated), OAuth 2.0 for remote read/write canvas access, read-only local desktop bridge on macOS and Windows
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Figma MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** endpoints `mcp.figma.com/mcp` (OAuth) + `127.0.0.1:3845/mcp` (desktop) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Consumed by terminal coding agents (Claude Code, Codex) over HTTP MCP. |
| **TUI** | None | No standalone terminal client ships. |
| **Desktop GUI** | Partial | Local bridge (`127.0.0.1:3845/mcp`) runs inside Figma Desktop on **macOS and Windows only** (no native Linux app). |
| **IDE** | Full | Connects directly to Cursor, VS Code, Windsurf, and MCP-compatible IDE clients. |
| **Web** | Full | Remote hosted MCP endpoint (`https://mcp.figma.com/mcp`) serves cloud Figma files via OAuth. |
| **Mobile** | None | Viewing only; MCP tooling targets desktop/web coding workflows. |
| **Tablet** | None | Same limitation. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Deprecated `/sse` transport:** Modern Figma MCP deployments use streamable HTTP/JSON-RPC at `/mcp`; legacy `/sse` endpoints are deprecated.
* **Paid seat gating (local bridge):** Read-only local endpoint (`http://127.0.0.1:3845/mcp`) requires a Professional, Organization, Enterprise, or Education plan with a Dev or Full seat.
* **Remote read/write rate limits:** OAuth-authenticated `https://mcp.figma.com/mcp` exposes both reading and canvas-node mutation subject to plan-tier rate limits.
* **Code Connect pairing:** Maps Figma component URLs directly to published repository component imports, variants, and prop templates.

---

## Core Concepts and Technical Mechanisms

* **Structured design metadata over screenshots:** Exposes auto-layout trees, spacing, typography, variables, and color tokens as JSON instead of forcing agents to guess pixel distances from PNG images.
* **Dual local/remote topology:** Lets teams choose read-only loopback inspection inside Figma Desktop (macOS/Windows) or OAuth cloud access (`mcp.figma.com/mcp`) on Linux and CI hosts.
* **Code Connect grounding:** Anchors generated React/Vue/SwiftUI/Kotlin snippets to real team component libraries instead of raw utility-div markup.
* **Standard MCP interoperability:** Works across any compliant MCP client without writing bespoke Figma REST scrapers.

```mermaid
flowchart LR
    Agent["Coding Agent (srx-agent)"] --> Policy["Cedar Policy + Host Egress Proxy"]
    Policy --> Local["Desktop Bridge 127.0.0.1:3845/mcp (macOS/Win, RO)"]
    Policy --> Remote["Remote mcp.figma.com/mcp (OAuth, RW)"]
    Local --> Tokens["Layout Trees + Variables + Code Connect"]
    Remote --> Tokens
    Tokens --> Code["Repo Component Implementation"]
```

---

## Empirical Metrics and Benchmarks

* **Design-to-code token savings:** Structured metadata reduces visual guessing and screenshot tokens relative to raw image prompts (`Unmeasured` quantitatively inside Sharbh harnesses).
* **Rate-limit ceilings:** Exact per-plan hourly/monthly tool-call quotas on `mcp.figma.com/mcp` vary by tier (`Undisclosed` fixed public baseline).
* **Local bridge latency:** Loopback JSON-RPC latency versus remote OAuth cloud hops remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **No native Linux desktop bridge:** Linux developers cannot use the local `127.0.0.1:3845/mcp` endpoint and must authenticate through the remote cloud server.
* **OAuth write blast radius:** Remote `mcp.figma.com/mcp` grants canvas write permissions; unguarded agents can mutate shared team design files unless scoped read-only by policy.
* **Seat and plan gate:** Paid Dev/Full seat requirements lock free/hobby contributors out of local Dev Mode MCP workflows.
* **Cloud data coupling:** Private Figma design systems live entirely on Figma's proprietary cloud rather than Git-tracked local specs.
* **Untrusted design text:** Text layers, comments, or component descriptions fetched via MCP represent external untrusted data vulnerable to indirect prompt injection.

---

## Architectural Trade-offs and Limitations

* **Proprietary cloud system of record:** Blocks offline `Airgap-Local` design inspection.
* **Split OS parity:** macOS/Windows enjoy loopback Desktop MCP while Linux relies on remote OAuth.
* **No unified ADE diff:** Design tokens do not version atomically inside the same `srx-vcs` `ChangeId` as application source.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Replaces brittle screenshot guessing with structured layout trees, design variables, and Code Connect mappings over standard MCP.
* Runs natively across major coding agents without custom per-IDE plugins.

### How Sharbh Outperforms or Uses It

* **Optional policy-gated `Interop` only:** Connects to `http://127.0.0.1:3845/mcp` or OAuth `https://mcp.figma.com/mcp` strictly as an optional external MCP target behind `Cedar` authorization (read-only by default, blocking unintended canvas writes) (`ADR-0004`, `ADR-0006`, `FF-UI-003`).
* **Host egress + `TrustRank` tagging:** Seals Figma OAuth tokens inside the host proxy and tags all imported Figma text layers as untrusted data to prevent prompt injection (`ADR-0005`, `ADR-0007`).
* **Local-first alternative (`srx-ui` Design Mode):** Offers offline Git-versioned visual layout editing and live DOM inspection without requiring paid Figma Dev seats (`ADR-0001`, `ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never make a proprietary cloud design tool mandatory for core ADE frontend workflows.
* Never grant unrestricted write access to shared design files without explicit policy approval.
* Never leave Linux developers without a local-first UI inspection path.

---

## Primary Sources

* [Figma MCP Server Developer Documentation](https://developers.figma.com/docs/figma-mcp-server/)
* [figma/mcp-server-guide Repository](https://github.com/figma/mcp-server-guide)
* [Figma Code Connect Documentation](https://www.figma.com/developers/code-connect)

---

## Cross-References

* [Builder.io Dossier](../builder-io/README.md)
* [Pencil.dev Dossier](../pencil-dev/README.md)
* [Storybook MCP Dossier](../storybook-mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

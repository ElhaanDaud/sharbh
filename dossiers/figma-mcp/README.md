# Figma MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Figma MCP Server Docs](https://developers.figma.com/docs/figma-mcp-server/) | [figma/mcp-server-guide](https://github.com/figma/mcp-server-guide)
* **Access & License:** **Proprietary** — remote (`https://mcp.figma.com/mcp`) and desktop (`http://127.0.0.1:3845/mcp`) servers governed by Figma Developer Terms (`figma/mcp-server-guide` repo SPDX license unverified)
* **Language / Stack:** HTTP / JSON-RPC MCP endpoint (legacy `/sse` transport deprecated), OAuth 2.0 for remote read/write canvas access, read-only local desktop bridge on macOS and Windows
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Figma MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `figma/mcp-server-guide` | release `v2.2.174-figquery.1` | stars `2,649` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Called by terminal coding agents (`Claude Code`, `Codex`) over `HTTP` `MCP`. |
| **TUI** | None | No standalone terminal client ships. |
| **Desktop GUI** | Partial | Local bridge (`127.0.0.1:3845/mcp`) runs on **macOS and Windows only** (no native Linux app). |
| **IDE** | Full | Connects to `Cursor`, `VS Code`, `Windsurf`, and `MCP` IDE clients. |
| **Web** | Full | Hosted endpoint (`https://mcp.figma.com/mcp`) serves cloud files via `OAuth`. |
| **Mobile** | None | Viewing only; `MCP` targets desktop/web coding flows. |
| **Tablet** | None | Same limitation. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Deprecated `/sse` transport:** Modern deployments use streamable `HTTP`/`JSON-RPC` at `/mcp`; legacy `/sse` endpoints are deprecated.
* **Paid seat gating (local):** Loopback `http://127.0.0.1:3845/mcp` needs a `Professional`, `Org`, `Enterprise`, or `Education` `Dev`/`Full` seat.
* **Remote read/write limits:** `OAuth` `https://mcp.figma.com/mcp` exposes reads and canvas writes under plan-tier rate limits.
* **Code Connect pairing:** Maps Figma component URLs straight to repo imports, variants, and prop templates.

---

## Core Concepts and Technical Mechanisms

`Figma MCP` (`Proprietary` Terms) connects coding agents over streamable `HTTP`/`JSON-RPC` `/mcp` to either a read-only desktop bridge (`127.0.0.1:3845/mcp`, macOS/Windows) or an `OAuth 2.0` cloud endpoint (`https://mcp.figma.com/mcp`).

* **Structured metadata over PNGs:** Returns auto-layout trees, spacing, typography, variables, and color tokens as `JSON`.
* **Streamable `/mcp` transport:** Replaces deprecated `/sse` endpoints with standard `HTTP`/`JSON-RPC`.
* **Local desktop bridge (`:3845`):** Serves read-only file context on `macOS` and `Windows` without leaving localhost.
* **Remote `OAuth 2.0` server:** Exposes cloud file read and write access at `mcp.figma.com/mcp` for `Linux` and `CI` hosts.
* **`Code Connect` grounding:** Links Figma components to real `React`/`Vue`/`SwiftUI`/`Kotlin` repo imports and props.
* **Design-token extraction:** Pulls semantic variables directly so agents avoid hard-coded hex values and pixel guesses.
* **Paid `Dev`/`Full` seat gate:** Blocks free hobby tiers from the local desktop bridge.
* **Canvas write blast radius:** Remote `OAuth` endpoint allows node mutations unless scoped read-only by policy.
* **No native `Linux` desktop app:** Leaves `Linux` devs dependent on remote `OAuth` cloud endpoints.
* **Untrusted text-layer surface:** Comments, names, and descriptions carry external text vulnerable to indirect prompt injection.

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

## Release Notes and Feature Evolution

* **`/sse` -> streamable `/mcp` migration:** Standardized `HTTP`/`JSON-RPC` at `/mcp` across desktop and hosted cloud servers.
* **`Code Connect` + remote `OAuth` write:** Added component-template mapping and remote canvas mutation under plan rate limits.
* **Sharbh intake status (verified `2026-12-20`):** Optional policy-gated **`Interop`** defaulting to read-only; local-first alternative in `srx-ui`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / URL | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `http://127.0.0.1:3845/mcp` | Desktop (mac/win) | Read-only local Dev Mode bridge | Preferred when available |
| `https://mcp.figma.com/mcp` | Remote cloud | `OAuth 2.0` read/write endpoint | Read-only `Cedar` default |
| `/sse` legacy path | Deprecated | Old SSE transport | Do not configure |
| `Code Connect` map | Repo config | Links URLs to component props | Improves generated UI |
| `TrustRank` taint tag | Sharbh | Marks text layers untrusted | Stops prompt injection |

---

## Developer Workflow Analysis

1. **Prefer local read-only bridge:** On `macOS`/`Windows` with a paid seat, connect to `127.0.0.1:3845/mcp`.
2. **Scope remote `OAuth` read-only:** On `Linux`/CI, seal `OAuth` tokens in the host proxy and block canvas writes via `Cedar`.
3. **Pull tokens + `Code Connect`:** Read structured variables and component mappings instead of guessing from screenshots.
4. **Tag text layers untrusted:** Treat Figma comments and text nodes as low-`TrustRank` data before code edits.
5. **Fallback offline (`srx-ui`):** Edit `Git`-versioned layouts locally offline without paid Figma seats.

---

## Empirical Metrics and Benchmarks

* **Design-to-code token savings:** Structured metadata cuts screenshot guessing and token spend (`Unmeasured` inside Sharbh harnesses).
* **Rate-limit ceilings:** Per-plan tool-call quotas on `mcp.figma.com/mcp` vary by tier (`Undisclosed` fixed public baseline).
* **Local bridge latency:** Loopback `JSON-RPC` vs. remote `OAuth` cloud hops stay `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **No native `Linux` desktop bridge:** `Linux` users cannot run `127.0.0.1:3845/mcp` and must use remote `OAuth`.
* **`OAuth` write blast radius:** Unguarded agents on `mcp.figma.com/mcp` can alter shared team design files.
* **Paid seat gate:** `Dev`/`Full` seat terms block free contributors from local Dev Mode `MCP`.
* **Proprietary cloud custody:** Design systems live on Figma's cloud rather than `Git`-tracked local specs.
* **Untrusted design text:** Text layers and comments create indirect prompt-injection risk.
* **CVEs and advisories:** Proprietary closed service; no specific NVD CVE identifier applies directly as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Structured layout/variable `JSON` beats PNG guessing; `Code Connect` library grounding; standard `/mcp` across IDEs. |
| **Weaknesses** | Proprietary cloud + paid seats; no native `Linux` desktop bridge; remote `OAuth` write risk; `0%` offline cloud files. |
| **Opportunities** | Attach read-only behind `Cedar` for teams on Figma while `srx-ui` delivers offline `Git`-tracked design mode (`FF-UI-003`). |
| **Threats** | Prompt-injected comments altering code and accidental writes to shared team design canvases. |

### Strategic Takeaways

* **SO:** Connect `127.0.0.1:3845/mcp` or `mcp.figma.com/mcp` optionally behind `Cedar` read-only defaults (`FF-UI-003`).
* **WO:** Ship offline `Git`-versioned visual editing inside `srx-ui` with zero paid seat gate (`ADR-0001`, `ADR-0002`, `ADR-0003`, `ADR-0008`).
* **ST:** Seal Figma `OAuth` tokens in the host proxy and tag text layers untrusted (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never make a proprietary cloud design tool mandatory for core frontend workflows (`ADR-0006`).

---

## Competitive Positioning and TCO

| Dimension | `Figma MCP` (`Proprietary` `Interop`) | `Penpot MCP` (OSS) | `Sharbh srx-ui` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Paid `Dev`/`Full` seat + Terms | Self-host OSS option | `MIT` core (`$0`) | Zero seat lock |
| **Idle Footprint** | Heavy desktop app or cloud | Self-host container | Native `srx-ui` pane | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Blocked (cloud system) | LAN self-host possible | Full `AirgapLocal` | Local-first |
| **Linux Support** | Remote `OAuth` cloud only | Browser / self-host | Full Linux parity | Cross-platform |
| **Sharbh Status** | Optional read-only `Interop` | Companion dossier | Built-in design mode | `Cedar`-gated |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Frontend Engineer** | Build pixel-true UI components. | Screenshots lose spacing/tokens. | Zero; reuse `Code Connect`. | Read-only `MCP` link. |
| **Linux Developer** | Inspect designs offline/locally. | No native Linux Figma app. | Low; use `srx-ui` Design Mode. | Offline `Git` layouts. |
| **Design Ops Lead** | Stop rogue writes to files. | Remote `OAuth` allows mutates. | Zero; `Cedar` read-only gate. | Proxy-sealed tokens. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local server on port `3845`. | Loopback binding. | Confirm target endpoint in `srx-mcp`. |
| **Tampering** | Agent mutates shared cloud canvas. | Read-only `Cedar` default. | Require explicit approval for writes. |
| **Repudiation** | Disputed generated UI token diff. | `Code Connect` URL refs. | Log Figma file ref in receipt. |
| **Information Disclosure** | `OAuth` token leaks to agent env. | Host egress proxy. | Zero bearer tokens in child env. |
| **Denial of Service** | Agent hits cloud API rate limits. | Local desktop bridge cache. | Cap tool-call rate per task. |
| **Elevation of Privilege** | Prompt injection in text comment. | `TrustRank` taint tag. | Require user review on actions. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Accidental shared canvas write** | High | Medium | Corrupted team design | `Cedar` read-only gate | Deny writes unless explicitly granted. |
| **Comment prompt injection** | High | Medium | Unsafe code generation | `TrustRank` tag | Review tainted instructions manually. |
| **Rate limit stalls CI/design sync** | Medium | High | Blocked UI task | HTTP `429` error | Cache tokens locally in repo. |
| **No Linux desktop bridge** | Low | High | Linux relies on cloud | OS check | Route Linux via `OAuth` or `srx-ui`. |
| **Deprecated `/sse` breaks client** | Low | Medium | Failed connection | Endpoint schema check | Pin streamable `/mcp` URL. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend engineers, product designers, and design-ops leads on paid Figma plans who connect `Cursor`, `VS Code`, `Windsurf`, `Claude Code`, or `Codex` to live design systems. |
| **Positioning & Messaging** | Markets `Figma MCP` (`figma/mcp-server-guide`, `v2.2.174-figquery.1`) as the streamable `/mcp` interface that replaces screenshot guessing with layout trees, variables, and `Code Connect` mappings. |
| **Distribution & Acquisition Channels** | Built into Figma Desktop on macOS/Windows (`http://127.0.0.1:3845/mcp`), hosted cloud endpoint (`https://mcp.figma.com/mcp`), `figma/mcp-server-guide` (`2,649` stars, pushed `2026-12-17`), and IDE client docs. |
| **Pricing, Packaging & Monetization** | Governed by **Proprietary** Figma Terms. Local desktop access needs paid `Professional`, `Org`, `Enterprise`, or `Education` `Dev`/`Full` seats, and remote `OAuth` rate ceilings remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Seat-expansion PLG motion: upgrade to paid `Dev`/`Full` seats for loopback `127.0.0.1:3845/mcp`, pair with `Code Connect`, and route Linux/CI agents via `OAuth`. |
| **Ecosystem, Partnerships & Moats** | Deep ownership of proprietary Figma design files, semantic token variables, and `Code Connect` templates creates strong ecosystem pull across third-party coding agents. |
| **Retention, Expansion & Risks** | Zero native Linux desktop app, `OAuth` write blast radius on shared canvases, paid seat walls, `0%` offline cloud files, and prompt-injected comments create operational friction. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Connect `http://127.0.0.1:3845/mcp` or remote `OAuth` `https://mcp.figma.com/mcp` strictly as optional `Interop` (`FF-UI-003`) behind `Cedar` read-only defaults (`ADR-0004`, `ADR-0006`).
* **Zero-lock-in expansion path:** Seal `OAuth` tokens inside the host proxy and apply `TrustRank` taint rules to imported text layers (`ADR-0005`, `ADR-0007`). Pair Figma imports with offline `Git`-versioned layout edits in `srx-ui` Design Mode on Linux, macOS, and Windows (`ADR-0001`, `ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Boundary messaging:** Give frontend teams structured Figma context when licensed. Guarantee full Linux parity and offline UI inspection inside `MIT` Sharbh with zero paid Dev seat lock-in.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Replaces screenshot guessing with structured layout trees, design variables, and `Code Connect` mappings over standard `MCP`.
* Works across major coding agents without custom per-IDE plugins.

### How Sharbh Outperforms or Uses It

* **Optional policy-gated `Interop` only:** Connects to `http://127.0.0.1:3845/mcp` or `OAuth` `https://mcp.figma.com/mcp` strictly as an optional external `MCP` target behind `Cedar` read-only defaults (`ADR-0004`, `ADR-0006`, `FF-UI-003`).
* **Host egress and `TrustRank` tagging:** Seals Figma `OAuth` tokens inside the host proxy and marks imported text layers untrusted to block prompt injection (`ADR-0005`, `ADR-0007`).
* **Local-first alternative (`srx-ui` Design Mode):** Offers offline `Git`-versioned visual layout editing and live DOM inspection without paid Figma Dev seats (`ADR-0001`, `ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never make a proprietary cloud design tool mandatory for core frontend workflows.
* Never grant unrestricted write access to shared design files without explicit policy approval.
* Never leave `Linux` developers without a local-first UI inspection path.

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

# Penpot MCP

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [penpot/penpot-mcp](https://github.com/penpot/penpot-mcp)
* **Access & License:** Open-source, **MPL-2.0** (file-level copyleft; free and self-hostable; incompatible with strict `MIT` source incorporation)
* **Language / Stack:** TypeScript MCP server (now merged into `penpot/penpot` under `mcp/`), browser-hosted Penpot MCP Plugin, WebSocket bridge
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Penpot MCP**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `penpot/penpot-mcp` | SPDX `MPL-2.0` | stars `540` | pushed `2026-03-19` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Local `TypeScript` `MCP` server launched via `Node.js`/`npx` from `penpot/penpot/mcp`. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | Browser `Penpot` canvas plus plugin side panel. |
| **IDE** | Partial | Connects through external `MCP` clients (`Claude Desktop`, `Cursor`, `VS Code`). |
| **Web** | Full | Needs an open `Penpot` web session with the `MCP` Plugin connected. |
| **Mobile** | None | No mobile plugin host or `MCP` support. |
| **Tablet** | None | No tablet plugin workflow. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Upstream migration path:** Active code lives under `penpot/penpot/tree/develop/mcp`; standalone `penpot/penpot-mcp` froze `2026-03-19`.
* **Transport and ports:** Local server binds a WebSocket port for the browser plugin plus an `MCP` `stdio` or `HTTP`/`SSE` port.
* **Browser pairing step:** Users must load the `Penpot MCP Plugin` URL inside the open file before tool calls run.
* **Community forks:** REST-only wrappers skip the browser tab for reads but cover fewer mutations.

---

## Core Concepts and Technical Mechanisms

`Penpot` is a self-hostable `SVG`/`CSS` design tool; archived standalone `penpot/penpot-mcp` (`539` stars, `MPL-2.0`) moved into `penpot/penpot` under `mcp/` and bridges `MCP` clients to open browser tabs over `WebSocket`.

* **Monorepo consolidation:** Future fixes and schemas ship in `penpot/penpot/tree/develop/mcp`, not the archived standalone repo.
* **`WebSocket` plugin bridge:** Browser-hosted `Penpot MCP Plugin` connects live to the local `TS` `MCP` server.
* **Plugin `API` sandbox:** Executes tool calls inside the `Penpot Plugin API` JS context to inspect layers, fonts, and layout rules.
* **Bidirectional mutation:** Supports read inspection plus AI-driven creation and edits of shapes, frames, colors, and tokens.
* **Standard `MCP` clients:** Speaks `stdio` or `HTTP`/`SSE` to `Claude Desktop`, `Cursor`, or `Sharbh`.
* **Self-hosted privacy:** Targets local `Docker` or on-prem `Penpot` servers with zero cloud lock-in.
* **Open `SVG`/`CSS` model:** Stores canvas layouts in `SVG`/`CSS Grid`/`Flexbox` structures instead of opaque binaries.
* **Design-token export:** Pulls semantic colors, spacing, and typography tokens for frontend code generation.
* **Archived repo boundary:** Read-only `2026-03-19` snapshot directs integrators to the main monorepo.
* **`MPL-2.0` copyleft wall:** File-level copyleft blocks vendoring or linking source inside Sharbh's `MIT` pure-Rust core.

```mermaid
flowchart LR
  Agent["MCP Client (Sharbh srx-mcp)"] --> Server["Penpot MCP Server (TypeScript, penpot/penpot/mcp)"]
  Server --> WS["Local WebSocket Bridge"]
  WS --> Plugin["Penpot MCP Plugin (Browser Sandbox)"]
  Plugin --> API["Penpot Plugin API"]
  API --> Canvas["Open Design File and Tokens"]
```

---

## Release Notes and Feature Evolution

* **Standalone archive (`2026-03-19`):** Archived `penpot/penpot-mcp` (`539` stars, `MPL-2.0`) after consolidating into `penpot/penpot` under `mcp/`.
* **Active monorepo line:** Tracks `penpot/penpot/tree/develop/mcp` alongside upstream Plugin `API` changes.
* **Sharbh intake status (verified `2026-12-20`):** Optional wire-only `MCP` **`Interop`** targeting the main monorepo; zero `MPL-2.0` source in core.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Path | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `penpot/penpot/tree/develop/mcp` | Source | Active upstream `MCP` dir | Replaces archived repo |
| `WebSocket` bridge port | IPC | Connects browser plugin tab | Scoped to loopback |
| `stdio` / `HTTP` transport | `MCP` | Client wire transport | Attached via `srx-mcp` |
| Plugin `API` JS context | Browser | Executes read/write canvas ops | Gated by `Cedar` policy |
| `MPL-2.0` boundary | Legal | File-level copyleft | Zero Cargo / source link |

---

## Developer Workflow Analysis

1. **Track active monorepo:** Point external installs at `penpot/penpot/mcp`, never the archived standalone repo.
2. **Pair browser tab:** Open target `Penpot` file and connect the `MCP Plugin` over loopback `WebSocket`.
3. **Wire `srx-mcp` externally:** Attach over `stdio`/`HTTP` with host egress restricted to loopback or self-hosted URLs.
4. **Gate mutating calls:** Require `Cedar` and `AgentPolicyGate` approvals before running Plugin `API` JS edits.
5. **Stay headless elsewhere:** Non-Penpot repos pay zero runtime cost and keep local offline Rust previews.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `539` GitHub stars, pushed `2026-03-19`, status `ARCHIVED`, license `MPL-2.0`.
* **Upstream successor:** Active code moved into `penpot/penpot` monorepo (`mcp/` directory).
* **Benchmark note:** No Sharbh-internal latency or token-efficiency benchmark compares `Penpot MCP` vs. `Figma MCP` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`MPL-2.0` copyleft wall:** Blocks vendoring, copying, or linking `Penpot MCP` source inside Sharbh's `Apache-2.0` core.
* **Open browser session need:** Headless CI cannot run plugin-backed ops without a live connected browser tab.
* **Arbitrary JS plugin risk:** LLM-authored JS run inside the Plugin `API` expands blast radius without user approval.
* **Archived repo drift:** Pinning `penpot/penpot-mcp` misses fixes shipped inside `penpot/penpot`.
* **`Node.js` sidecar weight:** Needs external `Node.js` outside Sharbh's native Rust binary graph.
* **CVEs and advisories:** No specific NVD CVE identifier is verified as of `2026-12-20`; unreviewed plugin JS execution stays top risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Free self-hostable `SVG`/`CSS` design tool; live bidirectional `MCP` + `WebSocket` bridge; zero proprietary cloud lock. |
| **Weaknesses** | `MPL-2.0` copyleft; archived standalone repo; requires open browser tab; `Node.js` sidecar; JS sandbox risk. |
| **Opportunities** | Let self-hosted OSS design teams connect `penpot/penpot/mcp` safely via `srx-mcp` (`FF-UI-004`). |
| **Threats** | Accidental `MPL-2.0` source incorporation into `MIT` core and unreviewed LLM JS mutating open canvases. |

### Strategic Takeaways

* **SO:** Connect user-managed `penpot/penpot/mcp` strictly across the `MCP` wire boundary via `srx-mcp` (`FF-UI-004`).
* **WO:** Keep non-Penpot repos free of `Node.js` and browser tabs using native local Rust previews (`ADR-0001`, `ADR-0002`).
* **ST:** Gate mutating Plugin `API` calls with `Cedar` and pin egress to loopback or explicit self-hosted URLs (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never vendor `MPL-2.0` source or require live browser tabs for headless CI design checks (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Penpot MCP` (`MPL-2.0` `Interop`) | `Figma MCP` (`Proprietary`) | `Sharbh srx-ui` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MPL-2.0` (self-host `$0`) | Paid `Dev`/`Full` seat | `MIT` core (`$0`) | Clean `MIT` core |
| **Idle Footprint** | `Docker` + browser + `Node.js` | Heavy desktop app or cloud | Native `srx-ui` pane | `<50 MB` idle RSS |
| **Offline / Air-Gap** | LAN/local self-host ok | Blocked (cloud system) | Full `AirgapLocal` | Local-first |
| **Headless CI Fit** | Needs open browser tab | Cloud `OAuth` API | Headless native checks | CI-friendly |
| **Sharbh Status** | Wire-only `MCP` `Interop` | Optional RO `Interop` | Built-in preview | Zero `MPL-2.0` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **OSS Designer** | Self-host designs with `MCP`. | Standalone repo archived. | Low; switch to monorepo `mcp/`. | Wire-only `srx-mcp`. |
| **Legal / Compliance** | Keep Sharbh strictly `MIT`. | `MPL-2.0` file copyleft. | Zero; hard wire boundary. | Zero source vendored. |
| **CI Engineer** | Check UI assets headlessly. | Plugin needs open browser. | Zero; native Rust checks. | Headless CI parity. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Stale archived pkg used in prod. | Upstream migration notice. | Target `penpot/penpot/mcp`. |
| **Tampering** | LLM JS mutates live canvas file. | `Cedar` + `AgentPolicyGate`. | Approve writes explicitly. |
| **Repudiation** | Disputed automated canvas edit. | `MCP` session logs. | Record action hash in receipt. |
| **Information Disclosure** | Plugin leaks tokens to third host. | Self-hosted loopback egress. | Pin allowed host URL in proxy. |
| **Denial of Service** | Heavy JS script freezes browser tab. | Browser sandbox limits. | Bound call rate and timeout. |
| **Elevation of Privilege** | Unsafe Plugin `API` escape. | Browser JS sandbox. | Deny untrusted JS snippets. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`MPL-2.0` code copied into core** | Critical | Low | `MIT` license breach | CI license scanner | Remove code; keep wire-only. |
| **Unreviewed JS edits open canvas** | High | Medium | Corrupted design file | `Cedar` mutate gate | Undo in `Penpot` / approve writes. |
| **Pinned to archived `2026-03-19` repo** | Medium | High | Stale bugs / broken schema | Repo URL check | Switch to `penpot/penpot/mcp`. |
| **Closed browser tab drops `MCP`** | Low | High | Failed live tool call | `WebSocket` error | Reconnect tab or use REST reads. |
| **Headless CI lacks browser host** | Medium | High | Blocked automated check | Environment check | Use headless native Rust preview. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Open-source design teams, self-hosted orgs, and `Linux` or `macOS` developers who avoid paid `Figma` seats. Legal teams audit `MPL-2.0` file-level copyleft boundaries before external integration. |
| **Positioning & Messaging** | Positions as the open-standards, self-hostable `SVG` and `CSS` design bridge that links live `Penpot` canvases to `MCP` coding agents. Messages zero cloud lock-in, semantic token export, and bidirectional shape edits. |
| **Distribution & Acquisition Channels** | Ships inside the `penpot/penpot` monorepo (`mcp/` directory) after standalone `penpot/penpot-mcp` (`540` stars) archived on `2026-03-19`, alongside `penpot.app` and `Node.js`/`npx`. Growth follows self-hosted `Penpot` adoption with `Claude Desktop`, `Cursor`, or `VS Code`. |
| **Pricing, Packaging & Monetization** | Distributes free open-source `MPL-2.0` code (`$0` self-hosted `Docker` or local runtime). Any commercial Penpot hosting tiers or revenue figures remain `Undisclosed` in this snapshot. |
| **Sales Motion & Adoption Loop** | Self-serve setup: run `penpot/penpot/tree/develop/mcp`, open a `Penpot` tab, pair the `MCP Plugin` over loopback `WebSocket`, and attach an `MCP` client. Usage expands as frontend teams automate token export. |
| **Ecosystem, Partnerships & Moats** | Ties closely to the `Penpot` `SVG`/`CSS Grid`/`Flexbox` model and `Penpot Plugin API` inside one monorepo. Open `MCP` and `SVG` formats prevent lock-in, while `MPL-2.0` blocks direct `MIT` source incorporation. |
| **Retention, Expansion & Risks** | Retention follows existing self-hosted `Penpot` design systems. Operational risks include stale pins to archived `penpot/penpot-mcp`, dropped `WebSocket` tabs, headless CI blocks, and unreviewed LLM JS plugin execution. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Expose `penpot/penpot/mcp` as an optional out-of-process `MCP` wire bridge via `srx-mcp` (`FF-UI-004`) for self-hosted `Penpot` teams. Keep `MPL-2.0` and `Node.js` outside the `MIT` Cargo graph (`ADR-0001`, `ADR-0006`).
* **Zero-lock-in land-and-expand path:** Attach over `stdio` or `HTTP` with loopback egress pinning, `Cedar`, and `AgentPolicyGate` approvals (`ADR-0004`, `ADR-0005`, `ADR-0007`). Expand teams into native `srx-ui` Rust previews for headless CI (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Boundary messaging:** Keep `Penpot MCP` strictly optional so non-Penpot repos pay zero `Node.js` or browser-tab runtime cost while strict `MIT` compliance holds.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Free, self-hostable, open-standards alternative to proprietary `Figma` workflows on `macOS` and `Linux`.
* Bidirectional canvas inspection and design-token generation over standard `MCP` and `WebSocket`.
* Consolidation into `penpot/penpot` aligns `MCP` updates with Plugin `API` releases.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Connects strictly over the `MCP` wire boundary to user-managed `penpot/penpot/mcp` via `srx-mcp`; zero `MPL-2.0` source or `TypeScript` deps enter Sharbh's `MIT` Cargo graph (`ADR-0001`, `ADR-0006`, `FF-UI-004`).
* **Policy-gated mutations:** Enforces `Cedar` and `AgentPolicyGate` approvals before mutating Plugin `API` calls, pinning egress to loopback or self-hosted URLs (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **Offline headless independence:** Non-Penpot repos pay zero runtime cost; native Rust preview panes inspect local assets without an open browser tab (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `MPL-2.0` copyleft source inside Sharbh's `MIT` codebase.
* No mandatory open browser tab for headless CI design checks.
* No unreviewed LLM-generated script execution in browser plugin contexts without policy gates.

---

## Primary Sources

* [penpot/penpot-mcp archived repository](https://github.com/penpot/penpot-mcp)
* [penpot/penpot main monorepo (mcp/ directory)](https://github.com/penpot/penpot/tree/develop/mcp)
* [Penpot official website](https://penpot.app/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Open Design

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [nexu-io/open-design](https://github.com/nexu-io/open-design) (distinct `MIT` sibling: [OpenCoworkAI/open-codesign](https://github.com/OpenCoworkAI/open-codesign), ~`8,363` stars)
* **Access & License:** Open-source, **Apache-2.0** (sibling `open-codesign` is `MIT`)
* **Language / Stack:** **Next.js 16**, **Electron**, local **Node.js / Express** `od` daemon, **SQLite**, **SSE**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`opendesign`** (`nexu-io/open-design`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nexu-io/open-design` | SPDX `Apache-2.0` | release `open-design-v0.27.4` | stars `112,974` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `od` CLI manages runtimes, local daemon state, and `MCP` setup (`od mcp install claude`). |
| **TUI** | None | No terminal interface ships upstream. |
| **Desktop GUI** | Full (Electron) | Electron shell wraps Next.js 16 canvas, direct CSS sliders, and iframe comment tools. |
| **IDE** | None | Standalone design workspace integrating externally through `MCP` only. |
| **Web** | Partial | Localhost web UI streamed from the `od` daemon over SSE. |
| **Mobile** | None | No native iOS or Android companion app exists. |
| **Tablet** | None | No dedicated tablet layout exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Daemon auth token:** Loopback Express `od` daemon validates requests using `OD_API_TOKEN`.
* **Agent CLI discovery:** Scans `PATH` automatically for installed coding agents and wires `od mcp install claude`.
* **Contract trio:** Loads `DESIGN.md` alongside `manifest.json` and `tokens.css` per project.
* **Distinct sibling:** `OpenCoworkAI/open-codesign` (`MIT`, ~`8,363` stars) targets collaborative design-to-code separately.

---

## Core Concepts & Technical Mechanisms

Open Design (`nexu-io/open-design`, `112,846` stars) is an `Apache-2.0` local-first collaborative AI design workspace pairing Next.js 16, Electron, SQLite, and the local Express `od` daemon around versioned `DESIGN.md` brand contracts.

* **`DESIGN.md` brand contract:** Loads portable `DESIGN.md` specs with `manifest.json` and `tokens.css` so agents obey typography, palette, spacing, and layout rules.
* **Local `od` daemon:** Express loopback service tracks state in SQLite, streams progress via SSE, discovers `PATH` agents, and checks `OD_API_TOKEN`.
* **Direct CSS sliders:** Adjusts spacing, radii, shadows, and color tokens live without extra LLM round-trips.
* **Pinpoint iframe comments:** Drops spatial review comments onto rendered DOM elements inside a sandboxed preview iframe mapped to components.
* **Multi-format export:** Exports prototypes and decks as HTML, PDF, and PPTX without mandatory proprietary cloud lock-in.
* **`MCP` bridge (`od mcp install claude`):** Connects external coding agents to local design tokens and spatial feedback.
* **Electron + Next.js 16 weight:** Bundled Chromium, Next.js 16, Node.js, and SQLite raise idle RAM and slow cold starts sharply.
* **Loopback HTTP trust risk:** Express endpoints require strict `OD_API_TOKEN` enforcement to prevent cross-origin local CSRF requests.
* **Export-first drift:** Detached HTML/PDF/PPTX prototypes drift away from real repository components unless synced manually.
* **Limited surface reach:** Omits SSH TUI, mobile review apps, tablet canvases, and native IDE editor integration.

```mermaid
flowchart LR
    Spec["DESIGN.md + manifest.json + tokens.css"] --> OD["od Daemon (Node.js / Express / SQLite / SSE)"]
    OD --> UI["Electron + Next.js 16 (Sliders + Sandboxed Iframe Comments)"]
    OD --> MCP["od mcp install claude (PATH Agent Discovery)"]
    UI --> Exp["HTML / PDF / PPTX Export (Drift Risk)"]
    Sharbh["Sharbh srx-design (Pure Rust + Zero-Drift ChangeId + Cedar)"] -.supersedes.-> OD
```

---

## Release Notes and Feature Evolution

* **`open-design-v0.27.4` (verified `2026-12-20`, `112,846` stars):** Massive community adoption pushed `2026-12-20` under `Apache-2.0`.
* **Design-system standardization:** Popularized pairing `DESIGN.md` with `tokens.css` and `manifest.json` for local coding agents.
* **Sibling tracking:** Distinct `MIT` project `OpenCoworkAI/open-codesign` (~`8,363` stars) evolves separately.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Artifact | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `DESIGN.md` / `tokens.css` | Contract | Palette, type, spacing, layout rules | First-party Rust `DESIGN.md` parser |
| `od` Express daemon | Runtime | Localhost HTTP + SSE + SQLite | `srxd` Unix socket + `Cedar` policy |
| `OD_API_TOKEN` | Auth | Protects local daemon endpoints | `SO_PEERCRED` peer auth (no bearer leak) |
| `od mcp install claude` | Integration | Connects external CLI agents | Built-in zero-setup `srx-design` `MCP` |
| Direct CSS sliders | Editing | Live token updates without LLM | Instant `ChangeId` token diffs |
| Iframe spatial comments | Review | Click-pinned DOM feedback | Multi-surface `srx-review` annotations |

---

## Developer Workflow Analysis

1. **Contract load:** Designer opens a workspace seeded with `DESIGN.md`, `manifest.json`, and `tokens.css`.
2. **Generate and tweak:** External coding agent produces HTML/UI via `od mcp`, then designer tunes spacing, radii, shadows, and colors with live sliders.
3. **Pinpoint review and export:** Reviewers drop spatial comments inside the sandboxed iframe and export HTML, PDF, or PPTX artifacts.
4. **Sharbh upgrade:** Pure-Rust `srx-design` parses `DESIGN.md` natively, emits zero-drift `ChangeId` diffs directly inside active worktrees, and replaces Express bearer-token HTTP with `SO_PEERCRED` + `Cedar` (`ADR-0001`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `112,846` GitHub stars on `nexu-io/open-design`, release `open-design-v0.27.4`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Distinct sibling snapshot:** `OpenCoworkAI/open-codesign` (~`8,363` stars, `MIT`).
* **Electron idle RSS:** Exact combined Electron, Next.js 16, Node.js, and SQLite memory footprint remains `Unmeasured`.
* **Export fidelity:** Token parity delta between exported HTML/PPTX and production components remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Loopback CSRF/token risk (pain point):** Localhost Express endpoints risk cross-origin local requests if `OD_API_TOKEN` leaks or is bypassed.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `nexu-io/open-design` `open-design-v0.27.4` as of `2026-12-20`.
* **Heavy runtime weight (pain point):** Electron + Chromium + Next.js 16 + Node.js slows startup and inflates RAM for local token tweaks.
* **Prototype-to-repo drift (pain point):** Detached HTML/PDF/PPTX canvases diverge rapidly from real production components.
* **Wrapped CLI gaps (pain point):** Discovering agents from `PATH` inherits external auth, latency, and sandbox weaknesses.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Extraordinary adoption (`112,846` stars, `open-design-v0.27.4`, `Apache-2.0`); portable `DESIGN.md`/`tokens.css` contracts; live CSS sliders; pinpoint iframe comments; HTML/PDF/PPTX export. |
| **Weaknesses** | Heavy Electron + Next.js 16 + Node.js footprint; loopback HTTP token exposure risks; prototype drift away from real repos; no TUI/Mobile/Tablet/IDE editor integration. |
| **Opportunities** | Parsing `DESIGN.md` and driving live token sliders plus spatial comments directly into real `ChangeId` repository diffs inside low-RSS Rust. |
| **Threats** | High Chromium/Next.js patch burden; teams abandoning detached design canvases once ADEs edit live repo tokens directly. |

### Strategic Takeaways

* **SO:** Build a pure-Rust `DESIGN.md` and `tokens.css` parser directly into `srx-design` so tokens feed live editor checks and UI previews.
* **WO:** Turn spatial comments and live sliders directly into `ChangeId` diffs inside active CoW worktrees with zero export drift.
* **ST:** Replace loopback Express + `OD_API_TOKEN` HTTP daemons with `SO_PEERCRED` Unix sockets and `Cedar` policies (`ADR-0001`).
* **WT:** Never bundle Electron and Next.js 16 merely to edit local design tokens and review iframe comments.

---

## Competitive Positioning and TCO

| Dimension | `Open Design` (`v0.27.4`) | `open-codesign` (Sibling) | `Sharbh` (`srx-design`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `MIT` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Electron + Next.js 16 + Node | JS desktop stack | Pure Rust inside `srx-ui` | Low native RSS |
| **Offline / Air-Gap** | Local `od` + SQLite | Local-first | Full `AirgapLocal` default | Zero cloud lock-in |
| **Repo Sync** | Detached HTML/PDF/PPTX | Collaborative export | Direct `ChangeId` repo diffs | Zero drift |
| **IPC Security** | Express + `OD_API_TOKEN` | Local web IPC | `SO_PEERCRED` + `Cedar` | Fail-closed daemon |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Design Engineer** | Tune spacing/color tokens visually without LLM wait. | Electron weight and export-to-code drift. | Low; `DESIGN.md` is portable. | Native sliders -> `ChangeId` diffs. |
| **Product Designer** | Drop spatial comments on live rendered UI. | Detached from real repo branches/PRs. | Low; standard DOM/CSS output. | Sandboxed `srx-review` annotations. |
| **Security Reviewer** | Keep local design daemons safe from CSRF. | Loopback HTTP + bearer token risk. | Zero; Unix socket IPC. | `SO_PEERCRED` + `Cedar` CSP. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Local webpage calls Express `od` endpoint via CSRF. | `OD_API_TOKEN` bearer check. | Unix socket IPC (`SO_PEERCRED`) eliminates HTTP CSRF. |
| **Tampering** | Malicious prototype script alters preview parent UI. | Sandboxed preview iframe. | Strict CSP + `Cedar` origin isolation. |
| **Repudiation** | Disputed visual token change before release. | SQLite workspace history. | Commit-bound `ChangeId` + `DSSE` receipts. |
| **Information Disclosure** | `OD_API_TOKEN` or brand assets leak in logs. | Localhost binding only. | Redact secrets + broker keys outside canvas. |
| **Denial of Service** | Electron/Chromium stalls on large multi-page decks. | Separate local app process. | Lightweight Rust rendering + bounded previews. |
| **Elevation of Privilege** | `PATH`-discovered agent executes unsandboxed. | External CLI permissions. | `srx-sandbox` + `Cedar` rules on agent actions. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prototype tokens drift from repo CSS** | Medium | High | Broken UI parity in prod | Manual check | Direct `ChangeId` edits to real repo tokens. |
| **`OD_API_TOKEN` leaked to local script** | High | Low | Unauthorized daemon calls | Auth failure | Replace loopback HTTP with `SO_PEERCRED`. |
| **Electron + Next.js RAM spike on laptop** | Low | High | Slow multitasking | Memory monitor | Native pure-Rust `srx-design` canvas. |
| **Iframe JS bypasses sandbox policy** | High | Low | Host UI/API hijack | CSP error | Separate worker origin + fail-closed CSP. |
| **PPTX/PDF export drops custom font** | Low | Medium | Visual fidelity regression | Export review | Versioned asset bundles checked in CI. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Design engineers, product designers, and AI frontend builders standardizing brand rules inside `DESIGN.md`, `manifest.json`, and `tokens.css`. |
| **Positioning & Messaging** | Local-first `Apache-2.0` AI design workspace (`112,974` stars, `open-design-v0.27.4`) combining live CSS sliders, iframe comments, and HTML/PDF/PPTX export. |
| **Distribution & Acquisition Channels** | GitHub (`nexu-io/open-design`), `open-design.ai`, Electron desktop packages, and `od mcp install claude` auto-discovery of `PATH` CLI agents. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open-source distribution (separate `MIT` sibling `open-codesign` holds `~8,363` stars); commercial pricing or ARR remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Designers drop `DESIGN.md` into a project, wire coding agents over `od mcp`, adjust spacing/color tokens live, and share exported decks. |
| **Ecosystem, Partnerships & Moats** | Viral `DESIGN.md` contract format, zero-LLM direct CSS sliders, and pinpoint iframe review create strong product-led frontend pull. |
| **Retention, Expansion & Risks** | Heavy Electron + Next.js 16 RAM (`Unmeasured`), `OD_API_TOKEN` loopback CSRF exposure, detached export drift (`Unmeasured`), and missing TUI/IDE/Mobile surfaces hurt retention. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target design-engineering teams tired of detached HTML/PPTX prototype drift, Electron + Next.js 16 RAM spikes, and loopback HTTP bearer-token risk.
* **Migration and proof-of-value:** Import existing `DESIGN.md` and `tokens.css` contracts into pure-Rust `srx-design`, converting CSS sliders and `srx-review` spatial comments straight into CoW `ChangeId` diffs behind `SO_PEERCRED` + `Cedar` (`ADR-0001`).
* **Counter-messaging:** Keep portable `DESIGN.md` contracts while driving live token edits directly inside real repository branches across all six surfaces with zero webview bloat.

---

## How Sharbh Surpasses or Uses This

### What Makes Open Design Effective Today

* Massive community validation (`112,846` stars, `open-design-v0.27.4`) proving demand for versioned `DESIGN.md` brand contracts.
* Combines live CSS sliders, pinpoint iframe comments, and HTML/PDF/PPTX exports inside one local-first workspace.
* Integrates external coding agents through a concise `od mcp install claude` setup flow.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native low-RSS canvas (`srx-design`):** Replaces Electron, Node.js, and Next.js 16 with a fast pure-Rust surface backed by `srxd` (`ADR-0001`).
* **First-party `DESIGN.md` parser and zero-drift diffs:** Parses `DESIGN.md` natively in Rust so sliders and spatial comments emit direct `ChangeId` diffs inside active CoW worktrees.
* **Capability-secured IPC:** Replaces bearer-token loopback HTTP daemons with `SO_PEERCRED` Unix sockets and `Cedar` policies across all six surfaces.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Electron, Node.js, and Next.js 16 runtime overhead for a local design surface.
* Detached generated prototypes separated from real repository VCS diffs and builds.
* Loopback HTTP daemons vulnerable to local CSRF or token leaks.
* Clean-room boundary: Sharbh copies zero source code from `nexu-io/open-design` or `OpenCoworkAI/open-codesign`.

---

## Primary Sources

* [nexu-io/open-design GitHub repository](https://github.com/nexu-io/open-design)
* [Open Design Releases (`open-design-v0.27.4`)](https://github.com/nexu-io/open-design/releases)
* [Open Design Website](https://open-design.ai/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Open Design

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** `https://github.com/nexu-io/open-design` (~112,844 stars; local `od` daemon and desktop app). Distinct MIT sibling: `https://github.com/OpenCoworkAI/open-codesign` (~8,363 stars).
* **Access & License:** **Open Source** (`Apache-2.0`; sibling `open-codesign` is `MIT`)
* **Language / Stack:** **Next.js 16**, **Electron**, local **Node.js/Express** `od` daemon, and **SQLite**
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nexu-io/open-design` | SPDX `Apache-2.0` | release `open-design-v0.27.4` | stars `112,846` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `od` CLI manages runtimes, local daemon state, and MCP setup (`od mcp install claude`). |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | Full (Electron) | Electron shell wraps Next.js 16 canvas, sliders, and iframe comment tools. |
| **IDE** | None | Standalone design workspace; integrates externally via MCP only. |
| **Web** | Partial | Localhost web UI streamed from the `od` daemon over SSE. |
| **Mobile** | None | No native iOS or Android app. |
| **Tablet** | None | No dedicated tablet layout. |
| **TV** | None | No wallboard view. |

---

## Core Concepts and Technical Mechanisms

* **`DESIGN.md` brand contract:** Every project loads a portable `DESIGN.md` file with `manifest.json` and `tokens.css`. Agents honor typography, palette, spacing, and layout rules on every generation pass.
* **Local `od` daemon:** A loopback Express service tracks workspace state in SQLite and streams progress via SSE. It discovers installed CLI agents on `PATH` and checks `OD_API_TOKEN`.
* **Direct CSS sliders:** Users tweak spacing, radii, shadows, and color tokens with live sliders. Visual adjustments update generated styles without extra LLM round-trips.
* **Pinpoint iframe comments:** Reviewers drop spatial comments directly on rendered DOM elements inside a sandboxed preview iframe. Targeted feedback maps to exact components for follow-up agent edits.
* **Multi-format export:** Workspaces export outputs as HTML, PDF, and PPTX decks. Teams share stakeholder artifacts without proprietary cloud lock-in.
* **Distinct sibling note:** `OpenCoworkAI/open-codesign` (`MIT`, ~8,363 stars) targets collaborative design-to-code workflows separately from `nexu-io/open-design`.

---

## Architectural Trade-offs and Limitations

* **Electron and Next.js 16 weight:** Embedded Chromium, Next.js 16, Node.js, and SQLite drive high idle RAM and slow cold starts.
* **Loopback HTTP trust risk:** Local daemon endpoints require strict `OD_API_TOKEN` enforcement to prevent cross-origin local requests.
* **Export-first separation:** Detached HTML/PDF/PPTX canvases drift from real repository components unless synced manually.
* **Third-party CLI coupling:** External agent wrappers via `PATH` inherit auth, latency, and sandbox gaps.
* **Limited surface reach:** No SSH TUI, mobile review app, tablet canvas, or native IDE editor integration.

---

## How Sharbh Surpasses or Uses This

### What Makes Open Design Effective Today

* Anchors visual output to versioned `DESIGN.md` contracts instead of ad-hoc prompt descriptions.
* Combines live CSS sliders, pinpoint iframe comments, and multi-format export in one local-first workspace.
* Bridges major external coding agents through a simple `od mcp` setup flow.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native low-RSS canvas:** `srx-design` replaces Electron and Next.js 16 with a fast Rust surface backed by `srxd`.
* **First-party `DESIGN.md` parser:** Sharbh parses `DESIGN.md` contracts natively in Rust and feeds tokens directly into editor previews and checks.
* **Zero-drift repo workflow:** Spatial comments and token sliders emit direct `ChangeId` diffs inside the active repository worktree.
* **Capability-secured daemon:** Local Unix sockets and `Cedar` policies replace bearer-token loopback HTTP endpoints.
* **Clean-room boundary:** Sharbh copies zero source code from `nexu-io/open-design` or `OpenCoworkAI/open-codesign`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Electron, Node.js, and Next.js 16 runtime overhead for a local design surface.
* Detached generated prototypes separated from real repository VCS diffs and builds.
* Loopback HTTP daemons vulnerable to local CSRF or token leaks.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

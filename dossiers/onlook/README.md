# Onlook

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** `https://github.com/onlook-dev/onlook` (~28,396 stars; desktop visual code editor)
* **Access & License:** **Open Source** (`Apache-2.0`)
* **Language / Stack:** **Electron**, **React**, **TypeScript**, **Vite**, and **Tailwind CSS** AST pre-processor
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `onlook-dev/onlook` | SPDX `Apache-2.0` | release `v2.0.2` | stars `28,429` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop-first workflow with no standalone headless CLI. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | Full (Electron) | Infinite visual canvas attaches to local React, Next.js, or Vite apps. |
| **IDE** | Partial | Visual style inspector writes AST edits directly to local JSX/TSX files. |
| **Web** | Partial | Cloud and web-hosted workspace support targets React and Tailwind repos. |
| **Mobile** | None | No native iOS or Android editor. |
| **Tablet** | None | No dedicated tablet app. |
| **TV** | None | No wallboard view. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config auto-discovery:** Reads standard `tailwind.config.js`, `tailwind.config.ts`, `postcss.config.js`, and CSS-first Tailwind v4 files without custom CLI preprocessor flags.
* **Supported dev servers:** Attaches its infinite viewport canvas directly to local React, Next.js, and Vite projects.
* **No headless CLI:** Primary authoring occurs inside the Electron visual canvas and web-hosted workspace.

---

## Core Concepts and Technical Mechanisms

* **Code-first source edits:** Opens local `React`, `Next.js`, and `Vite` projects so visual edits write directly to project source files.
* **Build-plugin source tags:** Uses compiler pre-processors during `Vite` and `PostCSS` builds to attach source locations to rendered `DOM` nodes.
* **DOM-to-AST write-back:** Maps visual selection, resize, and restyle actions back to exact `JSX` and `TSX` AST spans on disk.
* **Tailwind config discovery:** Reads `tailwind.config.js`, `tailwind.config.ts`, `postcss.config.js`, and CSS-first `Tailwind v4` rules automatically.
* **Tokenized style inspector:** Binds visual spacing, color, and typography controls directly to `Tailwind CSS` utility classes and `shadcn/ui` variants.
* **Infinite responsive canvas:** Displays multiple live app viewports side by side in one zoomable `Electron` window.
* **Scoped AI component prompts:** Applies natural-language prompt edits to one selected `DOM` element and writes standard `Git` diffs.
* **Desktop and web surfaces:** Pairs the `Electron` desktop app with a web-hosted workspace for browser-based `React` repositories.
* **Local runtime footprint:** Runs embedded `Chromium` alongside live `Node.js` dev servers on local loopback ports.
* **Framework and pipeline boundary:** Ties full AST write-back to `React`, `Next.js`, and `Vite` bundler plugins, which can clash with custom pipelines.
* **Sharbh supersession target:** Replaces bundler pre-processors with pure-Rust `tree-sitter` write-back in `srx-design`, `srx-ui`, `srxd`, `ChangeId` diffs, `srx-audit.db`, `PortLeaseRegistry`, and `srx-oracle` (`ADR-0001`, `ADR-0004`).

```mermaid
flowchart LR
    Canvas["Infinite Canvas (Electron, v2.0.2)"] --> View["Live React / Next.js / Vite Viewport"]
    View --> Map["DOM-to-AST Source Map"]
    Map --> Insp["Tailwind Inspector + Scoped AI Prompt"]
    Insp --> Diff["Direct JSX/TSX Git Diff"]
```

---

## Release Notes and Feature Evolution

* **`v2.0.2` (`pushed 2026-12-19`, `28,397` stars, `Apache-2.0`):** Active Electron and web-hosted visual canvas targeting React, Next.js, Vite, `shadcn/ui`, and Tailwind CSS v4 with direct JSX/TSX AST write-back.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Surface | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Tailwind config** | `tailwind.config.js`, `tailwind.config.ts` | Loads theme tokens and plugins | Framework-neutral `srx-design` |
| **CSS-first config** | Tailwind v4 CSS / `postcss.config.js` | Standard PostCSS pipeline | Native `tree-sitter` write-back |
| **Viewport canvas** | Zoomable infinite canvas | Side-by-side responsive live apps | Unified `srx-ui` preview pane |
| **AI component edits** | Scoped prompt on selected DOM node | Emits standard Git diffs | CoW worktrees + `ChangeId` diffs |

---

## Developer Workflow Analysis

1. **Open live app:** Developer loads a local React, Next.js, or Vite project inside Onlook's Electron canvas.
2. **Compare viewports:** Designer inspects responsive frames side by side with `tailwind.config.ts` tokens active.
3. **Edit or prompt:** Visual controls or scoped AI prompts modify Tailwind classes and `shadcn/ui` variants directly.
4. **Review source diff:** Changes write back to exact JSX/TSX AST spans as standard Git diffs.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `28,397` GitHub stars (`onlook-dev/onlook`, release `v2.0.2`, pushed `2026-12-19`).
* **Runtime footprint:** Electron Chromium plus live JS dev server RSS versus unified `srx-ui` / `srxd` remains `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Electron RAM cost (pain point):** Bundles Chromium alongside live Node.js dev servers per project.
* **Framework lock-in (pain point):** Full AST write-back centers on React, Next.js, Vite, and Tailwind.
* **Bundler friction:** Source-location pre-processors can conflict with custom build pipelines.
* **Missing agent safety:** Lacks CoW worktrees, `Cedar` gates, and `srx-oracle` verification for AI edits.

---

## Architectural Trade-offs and Limitations

* **Electron RAM footprint:** Embedded Chromium plus live dev servers consume large memory budgets per project.
* **React/Tailwind lock-in:** Pre-processor instrumentation centers on React, Next.js, Vite, and Tailwind. Non-React stacks lack full AST write-back.
* **Instrumentation invasiveness:** Source-location transforms require build plugin hooks that can clash with custom bundler configs.
* **Single-agent scope:** Onlook lacks parallel CoW worktrees, crash-isolated PTY daemons, `Cedar` sandboxes, and blind `srx-oracle` proofs.
* **No non-desktop surfaces:** Teams lack SSH TUI, Mobile, Tablet, or TV controls.

---

## SWOT Analysis

* **Strengths:** Edits real React/Next.js/Vite apps directly, DOM-to-AST JSX/TSX write-back, Tailwind v4 inspector, infinite responsive canvas, `Apache-2.0`, and `28,397` stars (`v2.0.2`).
* **Weaknesses:** Heavy `Electron` + live dev server RAM; React/Tailwind ecosystem lock-in; invasive build-plugin transforms; missing SSH TUI, Mobile/Tablet/TV, CoW worktrees, and `Cedar` safety.
* **Opportunities:** Pure-Rust `tree-sitter` AST write-back extends visual editing across HTML, Svelte, Vue, CSS, and native layouts without bundler plugins ([ADR-0001](../../adr/0001-ui.md), [ADR-0004](../../adr/0004-buffer.md)).
* **Threats:** Custom bundler configs frequently break when invasive source-location pre-processors clash with build pipelines.

---

## Competitive Positioning and TCO

| Dimension | Onlook (`v2.0.2`) | Sharbh `srx-design` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Idle footprint | `Electron` + Node dev server (`unmeasured`) | Shared `srxd` + `srx-ui` (`ADR-0001`) |
| AST write-back | Bundler pre-processor plugins | Pure-Rust `tree-sitter` (`ADR-0004`) |
| Framework reach | React / Next.js / Vite / Tailwind | HTML, Svelte, Vue, CSS, native |
| Variant testing | Single live checkout | CoW worktree parallel variants |
| Safety plane | No `Cedar` / `srx-oracle` gate | OS sandbox + `srx-oracle` checks |

* **Operational TCO:** Eliminating bundler plugin hooks and duplicate Chromium processes cuts setup friction and laptop RAM spend.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Frontend engineer:** Wants direct visual style edits landing as clean Git diffs without manual mockup translation.
* **UI designer:** Wants side-by-side responsive viewports with Tailwind/token controls and scoped AI tweaks.
* **Multi-stack team:** Wants visual editing that works beyond React/Next.js without modifying Vite/PostCSS builds.
* **Switching costs:** Low; existing Tailwind configs and Git repositories stay intact with zero lock-in during migration to `srx-design`.

---

## STRIDE Threat Model

| Category | Risk in Onlook (`v2.0.2`) | Mitigation in Sharbh (`srx-design`) |
| --- | --- | --- |
| **Spoofing** | Dev server URL hijacked across open local ports | Scoped loopback preview + `PortLeaseRegistry` |
| **Tampering** | Scoped AI prompt rewrites unapproved JSX/TSX | Isolate edits inside CoW worktrees + `ChangeId` |
| **Repudiation** | Visual drag tweaks lack provenance metadata | Log visual AST edits in `srx-audit.db` |
| **Information Disclosure** | Embedded Chromium exposes local env/cookies | Clean isolated preview profile |
| **Denial of Service** | `Electron` + multiple dev servers exhaust RAM | Single `srx-ui` GPU surface + resource broker |
| **Elevation of Privilege** | Bundler pre-processor runs arbitrary JS hooks | Zero-plugin pure-Rust `tree-sitter` parser |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Pre-processor clashes with bundler | Project fails to build/preview | Medium | Vite/PostCSS build error | Pure-Rust `tree-sitter` mapping (`ADR-0004`) |
| Non-React repo opened | AST write-back unavailable | Low | Framework check miss | Multi-grammar `tree-sitter` support |
| High Electron + dev server RAM | Slow multi-viewport canvas | Medium | RSS monitor alert | Native `srx-ui` renderer (`ADR-0001`) |
| Unverified AI component tweak | Visual or logic regression | Medium | Diff / visual check fail | CoW worktree + `srx-oracle` gate |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend engineers, UI designers, and React product teams that want direct visual DOM-to-AST edits in JSX/TSX and Tailwind CSS instead of static design handoffs. |
| **Positioning & Messaging** | Positions as a "code as truth" visual editor (`v2.0.2`, `28,429` stars) with an infinite responsive canvas, Tailwind v4 plus `shadcn/ui` inspector, scoped AI prompts, and clean Git diffs. |
| **Distribution & Acquisition Channels** | Distributed via `onlook-dev/onlook` GitHub (`28,429` stars), Electron desktop builds, and web-hosted workspace support for local `React`, `Next.js`, and `Vite` projects. |
| **Pricing, Packaging & Monetization** | Core desktop visual editor is `Apache-2.0` at `$0`; commercial cloud workspace pricing or SaaS tiers remain `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Self-serve desktop download attaches directly to `tailwind.config.ts` and local dev servers to produce instant JSX/TSX Git diffs; CLI, TUI, Mobile, Tablet, and TV surfaces are absent. |
| **Ecosystem, Partnerships & Moats** | Deep `React`, `Next.js`, `Vite`, `shadcn/ui`, and Tailwind CSS v4 AST source-map integration builds strong frontend designer-developer adoption. |
| **Retention, Expansion & Risks** | Heavy `Electron` plus live Node dev-server RAM consumption, invasive source-location bundler transforms that clash with custom pipelines, and React-only AST lock-in limit multi-stack expansion. |

### Sharbh Counter-GTM Playbook

* **Multi-framework & Electron-RAM displacement wedge:** Win frontend teams hit by Electron plus dev-server memory overhead, broken custom `Vite`/`PostCSS` bundler plugins, or non-React codebases locked out of AST write-back.
* **Pure-Rust `tree-sitter` migration path:** Keep Git repos and `tailwind.config.ts` tokens intact while visual edits move to `srx-design` pure-Rust `tree-sitter` write-back (`ADR-0004`). Support HTML, Svelte, Vue, CSS, and native layouts inside `srx-ui` plus `srxd` (`ADR-0001`) with CoW worktrees, `ChangeId` diffs, `srx-audit.db`, and `srx-oracle`.
* **Crisp counter-messaging:** Frame `Onlook` as a React-centric Electron canvas. `MIT` Sharbh unifies visual style control, `<16 ms` `srx-editor`, CoW layout experiments, and `Cedar`-sandboxed agent edits in one native GPU surface.

---

## How Sharbh Surpasses or Uses This

### What Makes Onlook Effective Today

* Eliminates design-to-code handoff via direct edits to live React and Tailwind apps.
* Maps rendered DOM nodes back to exact JSX/TSX AST spans for clean Git diffs.
* Pairs familiar visual controls with scoped component AI prompts.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **`tree-sitter` AST write-back:** `srx-design` performs source-location mapping and deterministic AST edits in pure Rust without fragile bundler plugins ([ADR-0004](../../adr/0004-buffer.md)).
* **Framework-neutral design layer:** Native Rust grammars extend visual inspection beyond React/Tailwind to HTML, Svelte, Vue, CSS, and native Sharbh layouts.
* **Low-RSS live preview:** `srx-ui` shares one `srxd` process with `srx-editor` and `ChangeId` stacked diffs instead of standalone Electron ([ADR-0001](../../adr/0001-ui.md)).
* **Isolated visual experiments:** CoW worktrees let agents and designers test parallel layout variants safely before merge.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Electron desktop shells tied to one web framework ecosystem.
* Invasive build-plugin transforms that alter user bundler pipelines.
* Visual editors detached from multi-agent orchestration, sandboxes, and verification gates.

---

## Primary Sources

* [onlook-dev/onlook GitHub Repository](https://github.com/onlook-dev/onlook)
* [Onlook Releases (`v2.0.2`)](https://github.com/onlook-dev/onlook/releases)
* [onlook-dev/onlook Issue Tracker](https://github.com/onlook-dev/onlook/issues)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# AI Design Tools, Token Extractors, and Motion Skills

* **Category:** Section 11. Design-to-Code, Frontend, Mobile, and Game-Engine Surfaces (Domain C)
* **Access & License:** Primarily `MIT` and `Apache-2.0`; unverified reference entry (`video-talkcraft`). `PolyForm Shield` `design-os-studio` moved to `copyleft-audit-tools`.
* **Language / Stack:** Rust, TypeScript, JavaScript, Python, HTML, CSS, and Shell across desktop canvases, browser extensions, MCP servers, and agent skills
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [opencoworkai/open-codesign](https://github.com/opencoworkai/open-codesign) | [zseven-w/op-studio](https://github.com/zseven-w/op-studio) | [cathrynlavery/diagram-design](https://github.com/cathrynlavery/diagram-design) | [nutlope/hallmark](https://github.com/nutlope/hallmark)
* **Scope:** 27 repositories for UI canvases, diagram generators, token extractors, motion skills, game studios, and simulator workspaces
<!-- srx:research:start -->
* **Verified Snapshot:** repo `OpenCoworkAI/open-codesign` | SPDX `MIT` | release `v0.4.0` | stars `8,367` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Token extractors (`design-extract`, `dembrandt`) and video builders run from CLI. |
| **TUI** | None | Design canvases and visual critique skills do not ship terminal UIs. |
| **Desktop GUI** | Partial | OP Studio, DESIGN:OS Studio, OhMyGame, and Chord ship desktop apps. |
| **IDE** | Partial | Most skill packs load inside Claude Code, Codex, Cursor, Copilot, or Windsurf. |
| **Web** | Partial | Open CoDesign, Diagram Design, HTML Video, and component registries emit web views. |
| **Mobile** | Partial | Apple Design Skill, Uizze, and Chord target iOS or cross-platform mobile UI checks. |
| **Tablet** | None | No entry ships a dedicated iPadOS or Android tablet authoring app. |
| **TV** | None | No entry ships a 10-foot monitor interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **DTCG token extraction:** Tools such as `design-extract` and `dembrandt` emit W3C Design Token Community Group (`DTCG`) JSON, `DESIGN.md`, Tailwind configs, SwiftUI, and Compose outputs straight from rendered sites.
* **Headless browser self-checks:** `hallmark`, `logo-design-skill`, and style reviewers invoke Playwright/Chromium or SVG validators inside agent loops to reject broken layouts before handoff.
* **MCP registry exposure:** Component libraries (`creativetimofficial/ui`) publish MCP feeds returning live block schemas so coding agents avoid hallucinating component props.
* **License isolation note:** `PolyForm Shield`-licensed `design-os-studio` is excluded here and tracked under [`copyleft-audit-tools`](../copyleft-audit-tools/README.md).

---

## Core Concepts and Technical Mechanisms

This group tracks twenty-seven AI design canvases, design-token extractors, diagram generators, motion skills, and specialized studio tools. Sharbh rebuilds their clean-room capabilities natively in Rust.

```mermaid
flowchart LR
    Brief["Prompt / Live Site / Design Spec"] --> Kind{"Tool Class"}
    Kind --> Canvas["Canvases (OP Studio / Open CoDesign)"]
    Kind --> Tokens["Token Extractors (design-extract / dembrandt)"]
    Kind --> Skills["Style & Anti-Slop Skill Packs"]
    Kind --> Media["Diagrams & Motion (diagram-design / Shotcraft)"]
    Canvas --> Out["Source Code / DTCG Tokens / SVG / Video"]
    Tokens --> Out
    Skills --> Out
    Media --> Out
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Open CoDesign** | `opencoworkai/open-codesign` | `MIT` | TypeScript | Converts prompts to prototypes, slides, and PDFs with BYOK multi-model support (sibling to OpenDesign). | `topic-ai-design.json` (8,363 stars) |
| **OP Studio** | `zseven-w/op-studio` | `MIT` | Rust | Runs a live vector design canvas with concurrent agent teams and design-as-code output. | `topic-ai-design.json` (7,671 stars) |
| **Diagram Design** | `cathrynlavery/diagram-design` | `MIT` | HTML, SVG | Draws 52 diagram types as standalone HTML and SVG files matched to site colors and fonts. | `awesome-ai-design.md`, `awesome-claude-code.md`, `awesome-cli-agents.md`, `topic-ai-design.json` (83,070 stars) |
| **Hallmark** | `nutlope/hallmark` | `MIT` | CSS, HTML | Picks themes from a 50-item catalog, builds pages, and checks output in a real browser. | `awesome-ai-design.md`, `topic-ai-design.json` (71,541 stars) |
| **UI UX Pro Max** | `nextlevelbuilder/ui-ux-pro-max-skill` | `MIT` | Markdown, Skills | Provides searchable UI styles, color palettes, font pairs, and UX rules for agents. | `awesome-ai-design.md`, `awesome-cli-agents.md` |
| **Huashu Design** | `alchaincyf/huashu-design` | `MIT` | HTML, Markdown | Produces web mockups, app screenshots, PPTX slides, and infographics from 92 style samples. | `topic-ai-design.json` (32,565 stars) |
| **Video Shotcraft** | `vincentwei1021/video-shotcraft` | `Apache-2.0` | TypeScript, Remotion | Combines 124 shot recipes, 150 motion previews, beat sync, and CapCut CN export. | `topic-ai-design.json` (28,010 stars) |
| **Creative Tim UI** | `creativetimofficial/ui` | `MIT` | TypeScript, MCP | Supplies open components, blocks, and registry MCP feeds for UI code workflows. | `topic-ai-design.json` (12,190 stars) |
| **Anti-Slop** | `miqdadbadjuber/anti-slop` | `MIT` | Python, Markdown | Adds rule sets that filter generic AI-style layouts, prose, and code patterns. | `topic-ai-coding-agent.json` (11,663 stars) |
| **Logo Design Skill** | `kaankiziltug/logo-design-skill` | `MIT` | HTML, SVG | Guides brief-to-SVG logo work with an SVG audit script and 1,400+ reference marks. | `awesome-ai-design.md`, `topic-ai-design.json` (9,678 stars) |
| **Apple Design Skill** | `dickwu/apple-design-skill` | `MIT` | JavaScript | Reviews UI layouts against Apple HIG rules across Flutter, Tauri, Electron, and React Native. | `topic-ai-design.json` (8,978 stars) |
| **Interface Design** | `dammyjay93/interface-design` | `MIT` | Shell, Markdown | Tracks UI craft rules, design memory, and consistency checks inside Claude Code. | `topic-ai-design.json` (6,167 stars) |
| **Design Extract** | `manavarya09/design-extract` | `MIT` | JavaScript, MCP | Extracts DTCG tokens from live sites and emits SwiftUI, Compose, Flutter, Tailwind, and Figma data. | `topic-ai-design.json` (5,366 stars) |
| **Dembrandt** | `dembrandt/dembrandt` | `MIT` | TypeScript, MCP | Extracts `DESIGN.md`, tokens, shadcn/ui, and Tailwind themes from URLs via CLI and MCP. | `topic-ai-design.json` (4,335 stars) |
| **HTML Video** | `nexu-io/html-video` | `Apache-2.0` | HTML, CSS | Renders HTML and CSS templates to local MP4 video with pluggable engines and 21 templates. | `topic-ai-design.json`, `topic-coding-agent.json` (5,038 stars) |
| **MG Styles 15** | `vincentwei1021/mg-styles-15` | `MIT` | Python, Code | Collects 15 code-authored motion design styles with prompts and full source examples. | `topic-ai-design.json` (4,990 stars) |
| **Motion Design Skill** | `lottiefiles/motion-design-skill` | `MIT` | Markdown | Documents timing, easing, and UI choreography rules for CSS, Framer Motion, GSAP, and Lottie. | `awesome-ai-design.md`, `topic-ai-design.json` (4,774 stars) |
| **Oil UI** | `oil-oil/oil-ui` | `MIT` | Python, Markdown | Explores distinct UI directions side by side and refines screens from real screenshots. | `topic-ai-design.json` (4,740 stars) |
| **UX UI Agent Skills** | `plugin87/ux-ui-agent-skills` | `MIT` | JavaScript | Bundles DTCG tokens, WCAG 2.2 checks, 2,144 design systems, 26 skills, and 52 build gates. | `topic-ai-design.json` (3,338 stars) |
| **DESIGN.md Chrome** | `bergside/design-md-chrome` | `MIT` | JavaScript | Runs a browser extension that extracts page styles into `DESIGN.md` and TypeUI skills. | `topic-ai-design.json` (3,281 stars) |
| **Nothing Design Skill** | `dominikmartn/nothing-design-skill` | `MIT` | Markdown | Encodes monochrome, typographic, industrial UI rules inspired by Nothing design style. | `topic-ai-design.json` (2,964 stars) |
| **Video Talkcraft** | `vincentwei1021/video-talkcraft` | Unverified (`NOASSERTION`) | HTML, Remotion | Syncs voiceover words to 109 motion recipes and Remotion camera moves. Reference only. | `topic-ai-design.json` (2,901 stars) |
| **Uizze** | `uizze/uizze` | `MIT` and `Apache-2.0` (freemium MCP) | Markdown, MCP | Combines web and iOS UI review skills with an optional MCP feed of app screens and icons. | `awesome-ai-design.md`, `awesome-opencode.md` |
| **Craft** | `diego3g/craft` | `MIT` | Markdown, MCP | Writes briefs, lists screen states, draws via canvas MCP tools or HTML, and critiques results. | `awesome-ai-design.md` (523 stars in desc) |
| **OhMyGame** | `whitetowerai/ohmygame` | `Apache-2.0` | TypeScript | Provides a BYOK game canvas studio for solo AI game creation workflows. | `topic-ai-coding-agent.json` (6,547 stars) |
| **Chord** | `pistifeju/chord` | `MIT` | Rust | Runs parallel agents in Git worktrees beside an embedded iOS Simulator window. | `topic-git-worktree-agent.json` (28 stars) |

---

## Release Notes and Feature Evolution

* **`2026-12-20` umbrella audit (`27` repos, `MIT`/`Apache-2.0` dominant):** Tracks top design-as-code canvases (`op-studio` `7,671`, `open-codesign` `8,363`), diagram/HTML builders (`diagram-design` `83,070`, `hallmark` `71,541`, `huashu-design` `32,565`), Remotion motion packs (`video-shotcraft` `28,010`), DTCG extractors (`design-extract`, `dembrandt`), `52`-gate `ux-ui-agent-skills`, and `chord` simulator panes — excluding `PolyForm Shield` `design-os-studio` to `copyleft-audit-tools` and holding `video-talkcraft` (`NOASSERTION`) read-only.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Tool Class / Format | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Vector canvases** | `OP Studio`, `Open CoDesign` | Structured vector trees + design-as-code | Native GPU `srx-design` canvas |
| **Token extractors** | `design-extract`, `dembrandt` | Emits W3C `DTCG` JSON + `DESIGN.md` | Built-in `srx-verify` DTCG checks |
| **Quality gates** | `ux-ui-agent-skills` (`52` gates), `hallmark` | WCAG 2.2, SVG, headless browser checks | Deterministic `srx-verify` gates |
| **Diagrams & motion** | `diagram-design`, `video-shotcraft` | Standalone SVG/HTML, Remotion MP4 | Pure-Rust `srx-media` emitter |
| **Simulator panes** | `chord` (Rust) | Parallel worktrees + iOS Simulator pane | `srx-ui` docked preview panes |

---

## Developer Workflow Analysis

1. **Extract tokens:** Developer runs `design-extract` or `dembrandt` to pull W3C `DTCG` JSON and `DESIGN.md` baselines.
2. **Compose UI or diagrams:** Agent edits live vector trees (`OP Studio`) or emits `52` SVG/HTML diagram types (`diagram-design`).
3. **Run automated gates:** `hallmark` and `ux-ui-agent-skills` run WCAG 2.2 contrast, SVG, and real-browser layout checks.
4. **Unify inside Sharbh:** Engineers replace 27 disconnected scripts with one `srx-design`, `srx-verify`, and `srx-media` stack.

---

## Empirical Metrics and Benchmarks

* **Harvest adoption range:** Top cluster entries carry high GitHub interest in harvest snapshots (`diagram-design` `83,070` stars, `hallmark` `71,541` stars, `huashu-design` `32,565` stars, `video-shotcraft` `28,010` stars).
* **Token-extraction accuracy:** Exact DTCG token parity across live multi-theme sites versus local `srx-ui` inspection remains `Unmeasured`.
* **Runtime footprint:** External Node.js, Python, and Remotion render stacks consume substantially more memory than pure-Rust `srx-ui` (`Unmeasured` side-by-side).

---

## Security Posture, CVEs, and User Pain Points

* **Unverified skill and script imports:** Skill packs bundle arbitrary shell, Python, and JS helpers executed without OS sandboxing or `sigstore` verification.
* **Non-permissive drift risk:** Adjacent studio apps occasionally adopt source-available terms (`PolyForm Shield`), requiring strict exclusion from Sharbh's `Apache-2.0` core.
* **Fragmented runtime sprawl:** Installing 27 separate tools pulls conflicting Node.js, Python, Chromium, and Remotion versions.
* **Visual-slop regression:** Ungated UI generators emit generic layouts and inaccessible color contrast without automated lint checks.

---

## Architectural Trade-offs and Limitations

* **Fragmented skill silos:** Teams stitch together dozens of prompt packs, browser extensions, and Node scripts with no shared token schema or undo graph.
* **Unverified reference entry:** `video-talkcraft` lacks a clear harvest license and stays read-only. `design-os-studio` (`PolyForm Shield`) sits in [copyleft-audit-tools](../copyleft-audit-tools/README.md).
* **Weak deterministic verification:** Many design skills ask models to judge screenshots rather than execute WCAG 2.2, SVG validity, contrast, and token build gates.
* **Browser and Electron overhead:** Remotion, Node registries, and Electron previews consume high memory compared to a GPU-native Rust canvas and headless renderer.

---

## SWOT Analysis

* **Strengths**
  * Rich ecosystem (`27` repos; top entries `diagram-design` `83k`, `hallmark` `71k` stars) covering canvases, tokens, and motion.
  * Proves deterministic gates (`52` build gates in `ux-ui-agent-skills`) beat subjective screenshot prompting.
  * Portable W3C `DTCG` JSON and `DESIGN.md` formats ground generated UI across frameworks.
* **Weaknesses**
  * Fragmented across 27 silos with conflicting Node.js, Python, Chromium, and Remotion versions.
  * Bundles arbitrary shell/JS/Python scripts inside skills without OS sandboxing or `sigstore`.
  * Adjacent tools drift into `PolyForm Shield` (`design-os-studio`) or unverified licenses (`video-talkcraft`).
* **Opportunities**
  * Sharbh unifies `srx-design`, `srx-verify` DTCG/WCAG gates, and `srx-media` under one `MIT` core.
  * Docks live web previews and external simulator panes cleanly beside worktree terminals.
* **Threats**
  * Ungated UI generators emit generic layouts and inaccessible contrast without automated lint gates.
  * Freemium cloud MCP catalogs lock core fonts, icons, and templates behind vendor accounts.

---

## STRIDE Threat Model

| Category | Threat in `AI Design Tools` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Compromised freemium MCP feed swaps component props | Malicious or broken UI code injected | Local-first verified assets; pinned `Interop` (`ADR-0007`) |
| **Tampering** | Skill pack bundles altered shell/Python helper | Silent repo or host tampering | `srx-sandbox` confinement + signed artifacts |
| **Repudiation** | Ad-hoc skill scripts lack WCAG/token audit record | Accessibility regressions slip unnoticed | Deterministic `srx-verify` receipts per `ChangeId` |
| **Information Disclosure** | Browser extractor uploads internal staging DOM | Private UI screens leak externally | Offline local `srx-ui` inspection (`ADR-0001`) |
| **Denial of Service** | Remotion + Chromium + Node stacks exhaust RAM | Slow previews on dev laptops | Native GPU `srx-design` + `srx-media` |
| **Elevation of Privilege** | Unsandboxed skill helper executes arbitrary shell | Host compromise from design skill | Default-deny `Cedar` + `srx-sandbox` (`ADR-0007`) |

---

## Competitive Positioning and TCO

| Dimension | `AI Design Tools` (`27` Repos) | Sharbh (`srx-design` + `srx-verify`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | Mixed `MIT`/`Apache-2.0` (`PolyForm`/unverified excluded) | `MIT` pure-Rust core | Auditable `MIT` |
| **Pricing / TCO** | Free OSS + high multi-runtime ops & freemium risk | Free unified Rust toolchain | Zero cloud catalog fee |
| **Idle RSS / Footprint** | Node + Python + Chromium + Remotion (`Unmeasured`) | Native GPU `srx-ui` + `srx-media` | Low native footprint |
| **Offline / Air-Gap** | Local skills offline; MCP catalogs need cloud | 100% offline local DTCG + assets | `AirgapLocal` default |
| **Verification Gates** | Scattered across prompt packs (`0`–`52` gates) | Mandatory DTCG + WCAG 2.2 + SVG gates | Built-in pre-merge |
| **License Hygiene** | Occasional `PolyForm Shield` / `NOASSERTION` | Clean-room `MIT` boundary enforced | Zero license drift |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Design-system engineer:** Extracts and enforces W3C `DTCG` tokens; switching to `srx-verify` removes fragmented script-maintenance friction.
* **Frontend accessibility team:** Blocks bad contrast and broken SVGs pre-merge; built-in WCAG 2.2 gates reduce manual audit friction.
* **Solo builder:** Stops juggling 27 conflicting Node/Python/Remotion installs; moving to `srx-design` cuts setup lock-in.
* **Security team:** Eliminates unsandboxed skill helper scripts; `srx-sandbox` confinement ends supply-chain review friction.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **Unsandboxed skill script** | Imported pack runs shell/JS helper directly | Host files read or altered | Critical | Default-deny `srx-sandbox` + `Cedar` (`ADR-0007`) |
| **Non-permissive license drift** | Tool adopts `PolyForm Shield` or `NOASSERTION` | Legal risk inside `MIT` stack | High | Exclude to `copyleft-audit-tools`; clean-room `MIT` |
| **Accessible contrast failure** | LLM self-judges screenshots subjectively | WCAG 2.2 failures ship to users | Medium | Deterministic contrast + SVG gates in `srx-verify` |
| **Runtime version sprawl** | 27 tools require mismatched Node/Python/Chrome | Broken local dev environments | Medium | Single native Rust `srx-design` + `srx-media` |
| **Cloud catalog lock-in** | Core fonts/icons depend on freemium MCP | Offline builds fail or lose assets | Low | Bundled open local assets (`AirgapLocal`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend developers, design-system engineers, indie builders, and AI agent users who seek canvases, W3C `DTCG` tokens, diagrams, and motion templates. |
| **Positioning & Messaging** | Competes through specialized workflows: prompt-to-UI canvases (`op-studio`), 52 diagram templates (`diagram-design`), browser checks (`hallmark`), and `52` build gates. |
| **Distribution & Acquisition Channels** | Driven by viral GitHub topic lists (`diagram-design` `83,070` stars, `hallmark` `71,541`, `huashu-design` `32,565`, `video-shotcraft` `28,010`), MCP registries, and Chrome extensions. |
| **Pricing, Packaging & Monetization** | Most of the 27 entries use `MIT` or `Apache-2.0`; `uizze` adds a freemium MCP catalog (`Undisclosed` prices), and `design-os-studio` uses `PolyForm Shield`. |
| **Sales Motion & Adoption Loop** | Zero-touch install: drop Markdown skill packs into `Claude Code` or `Cursor`, run `design-extract` or `dembrandt` CLI/MCP, and export `DESIGN.md` or SVG. |
| **Ecosystem, Partnerships & Moats** | Anchors on portable `W3C DTCG` JSON, `DESIGN.md`, Tailwind/shadcn registries (`creativetimofficial/ui`), Remotion video pipelines, and Apple HIG or WCAG 2.2 rule packs. |
| **Retention, Expansion & Risks** | Extreme fragmentation across `27` silos, mismatched Node/Python/Chromium/Remotion stacks, unsandboxed skill scripts, freemium MCP lock-in, and `PolyForm`/`NOASSERTION` license drift. |

### Sharbh Counter-GTM Playbook

* Target builders tired of broken local environments across `27` mismatched Node, Python, Chromium, and Remotion skill repositories.
* Consolidate vector authoring, W3C `DTCG` / WCAG 2.2 / SVG checks, SVG/media emission, and simulator panes into `MIT` `srx-design`, `srx-verify`, `srx-media`, and `srx-ui` (`ADR-0001`).
* Position Sharbh against freemium MCP lock-in and `PolyForm Shield` drift, and ship `AirgapLocal` bundled assets inside `srx-sandbox` and `Cedar` confinement (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes These Tools Effective Today

* **Design-as-code canvases:** OP Studio and Open CoDesign show how structured vector trees let humans and agents edit the same live surface.
* **Executable quality gates:** UX UI Agent Skills (52 gates) and Hallmark browser checks prove build-time checks beat subjective prompt advice.
* **Portable DTCG tokens:** Design Extract and Dembrandt turn real sites into reusable W3C token formats that ground generated UI.

### How Sharbh Outperforms and Replaces Them in Pure Rust

* **Native `srx-design` canvas:** Sharbh delivers an `MIT` GPU-accelerated vector and token canvas with concurrent agent edits and shared undo history.
* **Deterministic design gates:** `srx-verify` checks DTCG schemas, WCAG 2.2 contrast ratios, SVG structure, and screenshot diffs before merge.
* **First-party diagram and media output:** `srx-media` emits standalone SVG diagrams, Mermaid charts, and HTML-to-frame previews without heavy Node stacks.
* **Integrated simulator panes:** `srx-ui` docks live web previews and external simulator panes beside worktree-scoped agent terminals, inspired by Chord.

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero copied code, prompts, or assets from unverified (`video-talkcraft`) or disqualified repositories.
* Zero reliance on dozens of disconnected prompt packs that lack shared DTCG validation.
* Zero unverified claims about UI accessibility or responsiveness without automated layout gates.
* Zero mandatory cloud freemium MCP catalogs for core fonts, icons, or screen templates.

---

## Primary Sources

* [opencoworkai/open-codesign (`MIT`)](https://github.com/opencoworkai/open-codesign)
* [zseven-w/op-studio (`MIT`)](https://github.com/zseven-w/op-studio)
* [cathrynlavery/diagram-design (`MIT`)](https://github.com/cathrynlavery/diagram-design)
* [nutlope/hallmark (`MIT`)](https://github.com/nutlope/hallmark)
* [nextlevelbuilder/ui-ux-pro-max-skill (`MIT`)](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill)

---

## Cross-References

* [ADR-0001: Cross-Platform UI Architecture](../../adr/0001-ui.md)
* [ADR-0007: Sandbox and Isolation Policy](../../adr/0007-sandbox.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [OpenPencil Dossier](../openpencil/README.md)
* [Pencil.dev Dossier](../pencil-dev/README.md)
* [Iconography Standard](../../brand/ICONOGRAPHY.md)
* [Sharbh GUI Architecture](../../design/gui.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

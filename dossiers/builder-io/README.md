# Builder.io Fusion / Visual Copilot

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Builder.io](https://www.builder.io)
* **Access & License:** Fusion and Visual Copilot **Proprietary** commercial SaaS/plugins; `@builder.io/dev-tools` bridges proprietary Builder.io services (some sub-packages `MIT`); separate `@builder.io/mitosis` and `BuilderIO/agent-native` projects **MIT**
* **Language / Stack:** Cloud SaaS visual IDE, TypeScript/Node.js CLI and build plugins (Vite, Webpack), local MCP bridge in dev-tools, and Mitosis multi-framework JSX IR compiler
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Builder.io Fusion / Visual Copilot**
<!-- srx:research:start -->
* **Verified Snapshot:** source `builder.io` + `@builder.io/dev-tools` MCP | license `Proprietary` (`mitosis` `MIT`) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `@builder.io/dev-tools` runs local scaffolding, MCP bridging, and Figma sync helpers. |
| **TUI** | None | Visual editing targets browser canvases rather than terminal UIs. |
| **Desktop GUI** | None | Runs inside hosted web browsers or IDE MCP clients. |
| **IDE** | Full | Local MCP server connects with `Cursor`, `Claude Code`, and `VS Code` agents. |
| **Web** | Full | Primary `Fusion` visual IDE and `Visual Copilot` SaaS canvas linked to GitHub branches and PRs. |
| **Mobile** | None | Responsive previewing only; no native mobile studio ships. |
| **Tablet** | Partial | Usable via browser tabs with reduced visual editing ergonomics. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local MCP bridge (`@builder.io/dev-tools`):** Connects IDE coding agents to Builder spaces, branches, `Figma` structures, and design-system docs.
* **Design-to-Interactive (`Visual Copilot 2.0` / `Fusion`):** Extends Figma-to-code with prompts wiring interactive tables, pagination, and state.
* **Multi-framework compiler (`@builder.io/mitosis`, `MIT`):** Compiles one JSX-like `IR` to `React`, `Vue`, `Solid`, `Svelte`, `Angular`, and `Qwik`.
* **Cloud sync coupling:** Pricing tiers and API rate ceilings vary by workspace plan (`Undisclosed` fixed public tables).

---

## Core Concepts & Technical Mechanisms

* **Design-system-aware generation:** Maps `Figma` frames onto existing `React`, `Vue`, `Angular`, or `Svelte` components and design tokens.
* **Branch and PR sync loop:** Turns visual canvas updates into `GitHub` pull requests reviewed beside app code.
* **MCP context exposure:** Serves live component schemas and design tokens to `Claude Code`, `Cursor`, and `VS Code`.
* **Reusable `MIT` `IR` compiler (`Mitosis`):** Separates canonical `UI` structure `IR` from framework-specific emitters (`React`/`Vue`/`Solid`/`Svelte`/`Angular`/`Qwik`).
* **Local dev-tools bridge (`@builder.io/dev-tools`):** Runs `Node.js`, `Vite`, and `Webpack` plugins linking local repos to hosted Builder spaces.
* **Interactive state generation (`Fusion`):** Wires tables, pagination, and state logic from natural-language prompts.
* **Token fidelity mapping:** Prefers repository design tokens over emitting raw throwaway `HTML`/`CSS`.
* **Mixed-license repo boundary:** Pairs permissive `MIT` sub-packages (`mitosis`) with proprietary cloud `SaaS` services.
* **Cloud PR round-trip latency:** Pushes visual edits through hosted branches rather than local `CoW` worktrees.
* **Frontend-only domain scope:** Omits offline `Rust`, `Go`, `C++`, native mobile, and systems backend workflows.

```mermaid
flowchart LR
    Figma["Figma Frame / Visual Canvas"] --> Copilot["Visual Copilot / Fusion (Cloud)"]
    Repo["Existing Repo Components + Tokens"] --> Mcp["@builder.io/dev-tools Local MCP"]
    Mcp --> Copilot
    Copilot --> Agent["IDE Agent (Cursor / Claude Code)"]
    Copilot --> Pr["GitHub Branch / PR Sync"]
    Mitosis["Mitosis IR (MIT)"] -. "Multi-framework target" .-> Pr
```

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **`Visual Copilot` launch** | Mapped Figma frames to repo components and tokens. | Moved past raw static HTML/CSS codegen. |
| **`Visual Copilot 2.0` / `Fusion`** | Added interactive prompt-driven tables, state, and GitHub branch/PR sync. | Turned design import into a cloud visual IDE loop. |
| **`@builder.io/dev-tools` MCP bridge** | Exposed Builder spaces and component schemas to `Cursor`/`Claude Code`/`VS Code`. | Connected hosted visual context to external coding agents. |

* **Release cadence:** Exact public changelog dates and version tags remain `Undisclosed`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Package | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `@builder.io/dev-tools` | Repo / CLI | Installs local Vite/Webpack plugins and MCP bridge config. |
| Builder space / branch config | Cloud SaaS | Links hosted visual canvas edits to remote GitHub PRs. |
| `@builder.io/mitosis` config | Build-time | Targets `React`, `Vue`, `Solid`, `Svelte`, `Angular`, or `Qwik` outputs. |
| **Full config schema** | Cloud SaaS | Complete enterprise rate-limit and SSO flags remain `Undisclosed`. |

---

## Developer Workflow Analysis

1. **Connect repo & Figma:** Team links GitHub repo, design tokens, and `@builder.io/dev-tools` plugins.
2. **Import visual frame:** Designer opens a Figma frame inside `Fusion` or `Visual Copilot`.
3. **Map to existing components:** Cloud generator maps layouts to existing components and adds interactive state.
4. **Query via MCP:** Developer calls the local MCP bridge inside `Cursor`, `Claude Code`, or `VS Code`.
5. **Sync via remote PR:** Platform opens a GitHub branch/PR for review outside local worktrees.

---

## Empirical Metrics and Benchmarks

* **Design-system fidelity:** Exact pass rates versus raw LLM generation remain `Undisclosed` outside vendor claims.
* **Cloud sync vs. local AST latency:** `Fusion` round-trip timings vs. in-process `tree-sitter`/`ast-grep-core` remain `Unmeasured`.
* **Token reduction:** Component indexing savings versus raw file reads remain `Unmeasured`.
* **Pricing & rate ceilings:** Exact tier costs and API quotas remain `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Closed cloud runtime:** Proprietary `Fusion` SaaS blocks independent binary or source audits.
* **Source and token egress:** Component metadata and design tokens upload to third-party cloud servers.
* **Per-seat commercial rent:** Core visual-to-code editing requires active SaaS accounts and hosted uptime.
* **Mixed-license hygiene:** `@builder.io/dev-tools` links permissive sub-packages to proprietary services, requiring strict boundary checks.
* **Heavy Node.js/npm stack:** Pulls large JS dependency trees incompatible with pure-Rust single binaries.
* **CVE record:** No published CVE advisory was confirmed for `Fusion` cloud (`Undisclosed`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Reuses repo components and tokens; exposes schemas via MCP; clean `MIT` `Mitosis` multi-framework IR concept. |
| **Weaknesses** | Proprietary closed cloud SaaS; source/token egress; no offline `Airgap-Local` mode; heavy Node/npm stack; remote PR latency. |
| **Opportunities** | Developers want local design-token indexing and DOM-to-component patching inside one ADE window. |
| **Threats** | Local pure-Rust engines (`srx-ui` Design Mode + `srx-index` + `tree-sitter`) patch components offline with zero SaaS egress. |

### Strategic Takeaways

* Replicate design-system-aware mapping and `Mitosis`-style UI IR concepts clean-room inside `srx-ui` and `srx-index`.
* Eliminate mandatory cloud SaaS accounts and source/token uploads.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Builder.io `Fusion`** | Proprietary SaaS (`mitosis` `MIT`) | Cloud IDE + Node/npm plugins; zero offline `Airgap-Local` | Per-seat commercial pricing `Undisclosed`; SaaS lock-in |
| **OpenPencil (`v0.18.0`)** | `MIT` Tauri + dual WASM | Heavy webview heap; local-first `.fig` | Zero license fee; webview maintenance cost |
| **Sharbh (`srx-ui` Design Mode)** | Pure-Rust **`MIT`** native pane | `tree-sitter` + `ast-grep-core` + `srx-index`; full `Airgap-Local` | Zero license cost; zero cloud egress |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Frontend engineer** | Turn visual specs into clean PRs using existing repo components. | Low switching cost: export `MIT` `Mitosis` patterns and repo tokens to `srx-index`. |
| **Design systems lead** | Keep exported code aligned with canonical design tokens. | Moderate migration from hosted Builder spaces to Git-tracked `brand/tokens.toml`. |
| **Security / platform lead** | Stop proprietary component libraries leaving local/internal repos. | Strong pull away from cloud SaaS toward local `Airgap-Local` `srx-ui` Design Mode. |

---

## STRIDE Threat Model

| Threat | Mechanism in Builder.io | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Local MCP bridge connects local repos to hosted cloud workspaces. | Authenticate local MCP tools via `SO_PEERCRED` sockets in `srxd`. |
| **Tampering** | Cloud PR syncs bypass local worktree `VerifyLane 0` checks. | Apply visual patches inside CoW worktrees gated by `srx-verify`. |
| **Repudiation** | Hosted canvas edits lack unified `ChangeId` commit provenance. | Record design and code mutations together via `ChangeId`. |
| **Information Disclosure** | Component libraries and tokens upload to third-party SaaS clouds. | Keep component indexing strictly local inside `srx-index`. |
| **Denial of Service** | Hosted outages or rate limits stall frontend editing loops. | Run DOM-to-AST mapping offline in `srx-ui` with zero SaaS dependency. |
| **Elevation of Privilege** | Mixed-license npm plugins run unsandboxed inside Node build hosts. | Exclude Node visual-builder plugins from pure-Rust `MIT` core. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Private tokens leak to SaaS cloud** | High | High | Egress proxy log | Index design tokens locally inside `srx-index` (`Airgap-Local`). |
| **Generated code ignores repo component** | Medium | Medium | AST / token lint | Map nodes with `tree-sitter` + `ast-grep-core` against local index. |
| **Mixed-license npm package imported** | High | Low | `cargo-deny` / audit | Study `Mitosis` (`MIT`) concepts clean-room; block proprietary deps. |
| **Cloud outage halts visual workflow** | Medium | Low | HTTP timeout | Keep editing and preview 100% functional offline in `srx-ui`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend engineering teams, design-systems leads, and product squads building `React`, `Vue`, `Angular`, or `Svelte` web apps who convert `Figma` frames into GitHub PRs. |
| **Positioning & Messaging** | Design-system-aware visual IDE (`Fusion` / `Visual Copilot`) reusing real repository components and design tokens instead of generating throwaway static `HTML`/`CSS`. |
| **Distribution & Acquisition Channels** | Commercial `builder.io` SaaS web IDE, `npm` `@builder.io/dev-tools` (`Vite`/`Webpack` plugins + local MCP bridge for `Cursor`/`Claude Code`/`VS Code`), and `MIT` OSS funnels (`@builder.io/mitosis`, `BuilderIO/agent-native`). |
| **Pricing, Packaging & Monetization** | Proprietary per-seat commercial SaaS and enterprise plans (`Undisclosed` fixed public tier tables and rate ceilings); peripheral `Mitosis` and `agent-native` repos stay `MIT`. |
| **Sales Motion & Adoption Loop** | Frontend teams try `@builder.io/dev-tools` MCP or `Mitosis` locally, connect GitHub branches plus `Figma` spaces in `Fusion`, and expand into paid multi-seat cloud workspaces. |
| **Ecosystem, Partnerships & Moats** | `Figma`-to-component token mapping, `Mitosis` multi-framework JSX `IR` (`React`, `Vue`, `Solid`, `Svelte`, `Angular`, `Qwik`), and automated GitHub branch/PR sync. |
| **Retention, Expansion & Risks** | Mandatory proprietary cloud SaaS uploads private component metadata and tokens, blocks `Airgap-Local` workflows, pulls heavy Node/npm trees, and limits scope to web frontends. |

### Sharbh Counter-GTM Playbook

* Displace `Fusion` SaaS rent and cloud token uploads when design-system teams hit `Airgap-Local` privacy policies or remote GitHub PR latency during rapid UI iteration.
* Deliver visual-to-code editing inside pure-Rust `MIT` `srx-ui` Design Mode (`FF-UI-003`) and `srx-index` (`tree-sitter` + `ast-grep-core`). Index `brand/tokens.toml` locally, patch inside CoW worktrees via `ChangeId`, and gate edits with `srx-verify` + `Refinery` (`ADR-0001`–`ADR-0008`).
* Counter cloud-locked visual IDEs with offline ownership. Study `MIT` `Mitosis` patterns clean-room while excluding proprietary `Fusion` and Node.js plugins behind `SO_PEERCRED` `srxd` sockets.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Reuses existing repository components and design tokens instead of emitting throwaway static markup.
* Exposes design-system schemas over MCP directly to coding agents.
* Pairs clean multi-framework IR compilation (`Mitosis`, `MIT`) with visual editing loops.

### How Sharbh Outperforms or Uses It

* **Local-first `srx-ui` Design Mode:** Maps live preview DOM nodes and Figma/SVG tokens directly onto local repository components via `tree-sitter` and `ast-grep-core` with zero cloud SaaS dependency (`ADR-0001`, `ADR-0002`, `FF-UI-003`).
* **Offline token and component index (`srx-index`):** Serves repository component metadata through compact local `SKILL.md` lookups instead of hosted cloud MCP bridges (`ADR-0005`).
* **Atomic worktree patching & `MIT` boundary:** Applies visual-to-code updates inside CoW worktrees gated by `srx-verify` and `Refinery`, studying `Mitosis` (`MIT`) clean-room while excluding proprietary `Fusion` (`ADR-0003`, `ADR-0004`, `ADR-0006`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never transmit proprietary component libraries or design tokens to mandatory SaaS clouds for design-to-code mapping.
* Never require commercial SaaS accounts to sync visual edits into local Git branches.
* Never bundle Node.js visual-builder toolchains inside Sharbh's `MIT` pure-Rust core.

---

## Primary Sources

* [Builder.io Official Site](https://www.builder.io)
* [Builder.io Visual Copilot / Fusion Docs](https://www.builder.io/c/docs/visual-copilot)
* [BuilderIO/mitosis Repository (`MIT`)](https://github.com/BuilderIO/mitosis)
* [BuilderIO/dev-tools Repository](https://github.com/BuilderIO/this-is-learning)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Figma MCP Dossier](../figma-mcp/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

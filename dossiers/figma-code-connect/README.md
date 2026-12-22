# Figma Code Connect

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [figma/code-connect](https://github.com/figma/code-connect)
* **Access & License:** Open-source CLI/repo, **MIT** (`@figma/code-connect`); publishing and rendering inside Figma UI requires paid Organization or Enterprise plan with Full Design or Dev Mode seat
* **Language / Stack:** TypeScript / `Node.js` CLI (`npx figma connect`), framework-agnostic `.figma.ts` / `.figma.js` templates emitting `figma.code` literals (`v2.2.0`), `Figma MCP` integration
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Figma Code Connect** (`@figma/code-connect`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `figma/code-connect` | SPDX `MIT` | release `v2.2.0` | stars `1,628` | pushed `2026-12-09` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `@figma/code-connect` `Node.js`/TS CLI (`parse`, `publish`, `unpublish`, `create`, `wizard`). |
| **TUI** | Partial | Interactive `wizard` setup prompts in terminal; no persistent TUI. |
| **Desktop GUI** | Partial | Published snippets display inside Figma Desktop Dev Mode (paid tier). |
| **IDE** | Partial | Surfaced indirectly inside IDEs via `Figma MCP` and VS Code Dev Mode extension. |
| **Web** | Full | Rendered inside Figma Web Dev Mode (Organization/Enterprise seats required). |
| **Mobile** | None | Targets mobile codebases (`SwiftUI`/`Compose`) as outputs; no mobile CLI app. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Auth env var:** `FIGMA_ACCESS_TOKEN` authenticates `publish`/`unpublish` CLI runs in CI; keep strictly inside host secret proxies, never inside agent sandboxes.
* **Dry-run inspection:** `--dry-run` validates `.figma.ts` templates locally without contacting Figma cloud servers.
* **Config file (`figma.config.json`):** Declares include/exclude globs, parser paths, label overrides, and import path rewrites.
* **Version pinning:** Avoid floating `npx figma connect` calls; pin exact `@figma/code-connect` versions in lockfiles.

---

## Core Concepts and Technical Mechanisms

`Figma Code Connect` (`v2.2.0`, `MIT`, `1,628` stars) links Figma design-library components straight to production code components so Dev Mode and `Figma MCP` return canonical imports, props, and snippets instead of generic generated CSS/HTML.

* **Template-based `v2.0+` architecture:** Replaced deprecated framework-specific parsers with framework-agnostic `.figma.ts` and `.figma.js` templates emitting `figma.code` literals.
* **Cross-stack UI support:** Maps variants, booleans, enums, and text slots to `React`, `Vue`, `SwiftUI`, `Jetpack Compose`, `HTML`, and custom UI frameworks.
* **Canonical import and prop mapping:** Grounds generated code directly in exact team component names, import paths, and typed prop shapes to stop component drift.
* **`Figma MCP` amplification (`<CodeConnectSnippet>`):** When published to Figma, the official Figma `MCP` server injects real Code Connect snippets right into context sent to `Claude Code`, `Cursor`, `VS Code`, or `Gemini CLI`.
* **CLI-managed version control:** Stores mappings inside Git-tracked `.figma.ts` files enabling PR review, diffing, and CI checks alongside component source code.
* **Custom instructions per component:** Embeds usage guidance directly in templates so AI coding agents respect design-system conventions automatically.
* **Granular CLI vs UI setup:** Offers programmatic CLI workflows covering complex prop transforms unavailable in simple UI-only binding forms.
* **Paid seat publishing gate:** While `@figma/code-connect` stays `MIT`, publishing and displaying live snippets inside Figma requires Organization/Enterprise plans plus Dev Mode/Full Design seats.
* **Design-token alignment:** Pairs with Figma Variables and spacing/typography tokens returned over `MCP` to keep styling consistent.
* **No headless offline Figma canvas:** Live remote publishing and full Dev Mode rendering depend on Figma's proprietary cloud platform.

```mermaid
flowchart LR
  Code["Repo Components + .figma.ts Templates"] --> CLI["@figma/code-connect CLI (Node.js, MIT)"]
  CLI --> Dry["Local Parse / Dry-Run Validation"]
  CLI --> Pub["Publish (FIGMA_ACCESS_TOKEN, Org/Ent Plan)"]
  Pub --> Cloud["Figma Cloud Dev Mode"]
  Cloud --> MCP["Figma MCP Server"]
  MCP --> Agent["Coding Agent (Injected Canonical Imports & Props)"]
```

---

## Release Notes and Feature Evolution

* **`v2.0+` template pivot:** Moved away from rigid framework-specific AST parsers toward portable `.figma.ts` / `.figma.js` template literals.
* **`v2.2.0` (`1,628` stars, pushed `2026-12-09`):** Active `MIT` release pairing CLI publishing with `<CodeConnectSnippet>` payloads inside `Figma MCP`.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process **`Interop`** only; zero `Node.js`/TS inside `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `figma.config.json` | Repo config | Globs, parser paths, label overrides | Checked by CI `Interop` |
| `*.figma.ts` / `*.figma.js` | Template | Emits `figma.code` canonical snippets | Read-only context input |
| `--dry-run` | CLI flag | Local parse/validation, zero network | Safe sandboxed worker run |
| `FIGMA_ACCESS_TOKEN` | Env var | Authenticates remote `publish`/`unpublish` | Host proxy only; `Cedar` gate |
| `npx figma connect` | CLI invoke | Runs `@figma/code-connect` | Pin version in lockfile |

---

## Developer Workflow Analysis

1. **Authoring templates:** Engineers write `.figma.ts` files mapping Figma component properties to production imports and props, checked via `--dry-run` in CI.
2. **Publishing to Dev Mode:** Release CI runs `publish` with `FIGMA_ACCESS_TOKEN` (requires Org/Enterprise seat).
3. **Agent consumption:** Coding agents query `Figma MCP` and receive `<CodeConnectSnippet>` blocks referencing canonical design-system components.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,628` GitHub stars, release `v2.2.0`, pushed `2026-12-09`, license `MIT`.
* **Runtime footprint:** External `Node.js`/TypeScript CLI outside Sharbh's pure-Rust binary graph (`Unmeasured` CLI RSS in repo).
* **Benchmark note:** Sharbh contains no internal accuracy benchmark comparing design-to-code output with vs without Code Connect templates.

---

## Security Posture, CVEs, and User Pain Points

* **Paid Enterprise publishing gate:** Full live publishing and Dev Mode rendering require Organization or Enterprise Figma plans plus paid seats despite the `MIT` CLI license.
* **`Node.js`/TS CLI dependency:** Requires external `Node.js` / `npm` tooling outside Sharbh's pure-Rust runtime.
* **Template drift cost:** `.figma.ts` mappings rot silently when component props or Figma variants change unless checked inside CI.
* **Cloud SaaS dependency:** Requires Figma Cloud reachability and `FIGMA_ACCESS_TOKEN` for remote sync—breaking offline air-gapped workflows.
* **Token exposure risk:** Giving untrusted agents direct write access to `FIGMA_ACCESS_TOKEN` permits unauthorized overwriting of shared design-system bindings.
* **CVE status:** `Undisclosed` in repo snapshot; floating `npx` calls introduce supply-chain drift if unpinned.

---

## SWOT Analysis

* **Strengths:** Solves component-drift in design-to-code; `MIT` CLI; framework-agnostic `v2.x` templates; amplifies `Figma MCP` context quality.
* **Weaknesses:** Publishing gated behind paid Org/Enterprise seats; requires `Node.js`/TS; cloud-only live rendering; silent template drift without CI.
* **Opportunities:** Adopt declarative node-to-code mapping locally for `.fig`/`.pen` assets inside Sharbh without paid SaaS tiers.
* **Threats:** Token leakage if agents hold `FIGMA_ACCESS_TOKEN`; vendor lock-in to Figma Cloud Dev Mode; unpinned `npx` supply-chain risk.

### Strategic Takeaways

* Split read-only `--dry-run` parsing (allowed in sandboxed workers) from remote `publish` (gated by `Cedar` and host-proxy secret injection).
* Pin exact `@figma/code-connect` versions in lockfiles and treat Code Connect strictly as optional external `Interop`.

---

## Competitive Positioning and TCO

| Dimension | `Figma Code Connect` (`MIT` CLI + SaaS) | Raw `Figma MCP` (no bindings) | Local `.pen` / token map | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` CLI + paid Org/Ent seat | Paid Figma seat | `$0` local OSS | Zero seat gate locally |
| **Runtime Deps** | `Node.js` + `npm` | Remote `MCP` server | Pure Rust / local file | Zero `Node.js` in `srxd` |
| **Component Fidelity** | High (canonical imports/props) | Low (generic CSS/JSX) | High (local schema) | Canonical component reuse |
| **Offline / Air-Gap** | `--dry-run` only | None (cloud SaaS) | Full offline | Local-first |
| **Sharbh Status** | Optional CI/CLI `Interop` | Companion `MCP` target | Planned native pattern | Fail-closed secret proxy |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Design-System Lead** | Keep generated UI on real components. | Agents emit throwaway CSS/JSX. | High on Figma Org/Ent plans. | Reuse `.figma.ts` via `Interop`. |
| **Frontend Engineer** | Sync props with Figma variants. | Templates drift silently on refactors. | Low; add `--dry-run` to CI. | `srx-verify` CI check lane. |
| **Security Engineer** | Protect org design-system publishes. | Raw `FIGMA_ACCESS_TOKEN` in dev env. | Zero; move token to proxy. | `Cedar`-gated host proxy publish. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Floating `npx` pulls trojanized package. | Lockfile pinning guidance. | Block floating `npx` inside `srx` rules. |
| **Tampering** | Compromised agent overwrites shared bindings. | Token scoping on Figma side. | Gate `publish` behind `Cedar` approval. |
| **Repudiation** | Unreviewed binding change pushed locally. | Git-tracked `.figma.ts` files. | Publish only from verified CI commits. |
| **Information Disclosure** | `FIGMA_ACCESS_TOKEN` leaked in logs. | Manual env hygiene. | Inject strictly via host egress proxy. |
| **Denial of Service** | Cloud API outage breaks Dev Mode sync. | Local `--dry-run` validation. | Keep local token/component maps cached. |
| **Elevation of Privilege** | Broad token modifies unrelated org files. | Figma token scopes. | Issue least-privilege CI-only tokens. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Silent `.figma.ts` prop drift** | Medium | High | Broken generated snippets | `--dry-run` CI failure | Update template in same component PR. |
| **Token leaked to agent sandbox** | Critical | Low | Unauthorized org publish | Proxy/env audit | Revoke token; enforce host proxy. |
| **Seat tier blocks publish** | Low | Medium | Team cannot view Dev Mode snippets | CLI HTTP 403 error | Keep local `--dry-run` + OSS fallback. |
| **Unpinned `npx` version skew** | Medium | Medium | Broken template parse in CI | Lockfile diff check | Pin `@figma/code-connect` `v2.2.0`. |
| **Offline outage stalls sync** | Low | Medium | Stale remote `MCP` snippets | Network timeout | Fall back to local repo docs/tokens. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise design-system leads, frontend engineering teams, and platform UI groups that standardize `React`, `Vue`, `SwiftUI`, and `Jetpack Compose` component reuse across Figma Dev Mode. |
| **Positioning & Messaging** | Positions `Figma Code Connect` (`@figma/code-connect`, `v2.2.0`) as the `MIT` template bridge that stops AI agents from emitting generic CSS by injecting canonical `<CodeConnectSnippet>` imports and props. |
| **Distribution & Acquisition Channels** | Distributes via `npm` (`@figma/code-connect` / `npx figma connect`), GitHub (`figma/code-connect`, `1,628` stars, pushed `2026-12-09`), Figma Developer Docs, and `Figma MCP` integration. |
| **Pricing, Packaging & Monetization** | CLI tool is free `MIT` (`$0`). Live publishing (`FIGMA_ACCESS_TOKEN`) and Dev Mode require paid Figma Organization or Enterprise seats (`Undisclosed` custom quotes). |
| **Sales Motion & Adoption Loop** | Enterprise expansion wedge: teams author Git-tracked `.figma.ts` templates (`--dry-run` locally), buy Org/Enterprise seats to publish in CI, and boost `Figma MCP` output. |
| **Ecosystem, Partnerships & Moats** | Connects Figma Variables, Dev Mode, and `Figma MCP` across major coding agents, so `.figma.ts` mappings become sticky design-system infrastructure. |
| **Retention, Expansion & Risks** | Paid Org/Enterprise seat gates, `Node.js`/`npm` dependency, silent `.figma.ts` prop drift without CI checks, and `FIGMA_ACCESS_TOKEN` exposure risk limit adoption outside large paid Figma shops. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Run version-pinned `@figma/code-connect` as optional out-of-process CI/CLI `Interop` (`FF-UI-003`). Keep `Node.js` and TypeScript outside `<50 MB` `MIT` `srxd` (`ADR-0001`, `ADR-0006`).
* **Zero-lock-in expansion path:** Permit local `--dry-run` checks in sandboxed `srx-verify` workers, and gate remote `publish` behind `Cedar` approval and host-proxy `FIGMA_ACCESS_TOKEN` injection (`ADR-0003`, `ADR-0004`, `ADR-0008`). Apply the same declarative node-to-code pattern locally for `.fig` and `.pen` assets (`ADR-0002`, `ADR-0005`).
* **Boundary messaging:** Reuse `.figma.ts` bindings when teams pay for Figma Dev Mode, yet never gate core Sharbh design-to-code workflows behind paid Enterprise seats.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Solves design-to-code's toughest practical gap: grounding generated UI in real team component APIs, imports, and props instead of generic markup.
* Clean `MIT` CLI license and framework-agnostic `.figma.ts`/`.figma.js` template model span web and mobile stacks.
* Multiplies `Figma MCP` output quality cleanly across coding agents.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Runs version-pinned `@figma/code-connect` externally for repos already maintaining Figma bindings—zero `Node.js`/TS inside `srxd` (`ADR-0001`, `ADR-0006`, `FF-UI-003`).
* **Policy-gated publish vs dry-run:** Allows local read-only parsing and `--dry-run` checks inside sandboxed workers while gating remote `publish` behind `Cedar` approval and host-proxy `FIGMA_ACCESS_TOKEN` injection (`ADR-0003`, `ADR-0004`, `ADR-0008`).
* **Local-first binding pattern:** Adopts the same declarative node-to-code mapping concept natively for local `.fig`/`.pen` assets without requiring paid Figma Enterprise seats (`ADR-0002`, `ADR-0005`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No coupling of core design-to-code reuse to Organization/Enterprise SaaS seat tiers.
* No `Node.js`/TypeScript CLI bundled inside `<50 MB` idle `srxd`.
* No unchecked drift between component APIs and binding templates lacking CI verification.

---

## Primary Sources

* [figma/code-connect GitHub repository](https://github.com/figma/code-connect)
* [Figma Code Connect documentation](https://developers.figma.com/docs/code-connect/)
* [figma/code-connect releases (v2.2.0)](https://github.com/figma/code-connect/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

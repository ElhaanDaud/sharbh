# Figma Code Connect

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [figma/code-connect](https://github.com/figma/code-connect)
* **Access & License:** Open-source CLI/repo, **MIT** (`@figma/code-connect`); publishing and rendering inside Figma UI requires paid Organization or Enterprise plan with Full Design or Dev Mode seat
* **Language / Stack:** TypeScript / `Node.js` CLI (`npx figma connect`), framework-agnostic `.figma.ts` / `.figma.js` templates emitting `figma.code` literals (`v2.2.0`), `Figma MCP` integration
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Figma Code Connect** (`@figma/code-connect`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `figma/code-connect` | SPDX `MIT` | release `v2.2.0` | stars `1,628` | pushed `2026-12-09` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Figma Code Connect (`v2.2.0`) links Figma design-library components straight to real production code components in a repository so Dev Mode and `Figma MCP` return canonical imports, props, and snippets instead of generic generated CSS/HTML.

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

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `@figma/code-connect` `Node.js`/TS CLI (`parse`, `publish`, `unpublish`, `create`, `wizard`). |
| TUI | Partial | Interactive `wizard` setup prompts in terminal; no persistent TUI. |
| Desktop GUI | Partial | Published snippets display inside Figma Desktop Dev Mode (paid tier). |
| IDE | Partial | Surfaced indirectly inside IDEs via `Figma MCP` and VS Code Dev Mode extension. |
| Web | Full | Rendered inside Figma Web Dev Mode (Organization/Enterprise seats required). |
| Mobile | None | Targets mobile codebases (`SwiftUI`/`Compose`) as outputs; no mobile CLI app. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Auth env var:** `FIGMA_ACCESS_TOKEN` authenticates `publish`/`unpublish` CLI runs in CI; keep strictly inside host secret proxies, never inside agent sandboxes.
* **Dry-run inspection:** `--dry-run` validates `.figma.ts` templates locally without contacting Figma cloud servers.
* **Config file (`figma.config.json`):** Declares include/exclude globs, parser paths, label overrides, and import path rewrites.
* **Version pinning:** Avoid floating `npx figma connect` calls; pin exact `@figma/code-connect` versions in lockfiles.

---

## Architecture

```mermaid
flowchart LR
  Code["Repo Components + .figma.ts Templates"] --> CLI["@figma/code-connect CLI (Node.js, MIT)"]
  CLI --> Dry["Local Parse / Dry-Run Validation"]
  CLI --> Pub["Publish (FIGMA_ACCESS_TOKEN, Org/Ent Plan)"]
  Pub --> Cloud["Figma Cloud Dev Mode"]
  Cloud --> MCP["Figma MCP Server"]
  MCP --> Agent["Coding Agent (Injected Canonical Imports & Props)"]
```

* Injecting exact `<CodeConnectSnippet>` records through `Figma MCP` stops coding agents from reinventing throwaway CSS/JSX around an existing design system.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `1,628` GitHub stars, release `v2.2.0`, pushed `2026-12-09`, license `MIT`.
* **Runtime footprint:** External `Node.js`/TypeScript CLI outside Sharbh's pure-Rust binary graph.
* **Benchmark note:** Sharbh contains no internal accuracy benchmark comparing design-to-code output with vs without Code Connect templates.

---

## Architectural Trade-offs, Security & User Pain Points

* **Paid Enterprise publishing gate:** Full live publishing and Dev Mode rendering require Organization or Enterprise Figma plans plus paid seats despite the `MIT` CLI license.
* **`Node.js`/TS CLI dependency:** Requires external `Node.js` / `npm` tooling outside Sharbh's pure-Rust runtime.
* **Template drift cost:** `.figma.ts` mappings rot silently when component props or Figma variants change unless checked inside CI.
* **Cloud SaaS dependency:** Requires Figma Cloud reachability and `FIGMA_ACCESS_TOKEN` for remote sync—breaking offline air-gapped workflows.
* **Token exposure risk:** Giving untrusted agents direct write access to `FIGMA_ACCESS_TOKEN` permits unauthorized overwriting of shared design-system bindings.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Solves design-to-code's toughest practical gap: grounding generated UI in real team component APIs, imports, and props instead of generic markup.
* Clean `MIT` CLI license and framework-agnostic `.figma.ts`/`.figma.js` template model span web and mobile stacks.
* Multiplies `Figma MCP` output quality cleanly across coding agents.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Runs version-pinned `@figma/code-connect` externally for repos already maintaining Figma bindings—zero `Node.js`/TS inside `srxd`.
* **Policy-gated publish vs dry-run:** Allows local read-only parsing and `--dry-run` checks inside sandboxed workers while gating remote `publish` behind `Cedar` approval and host-proxy `FIGMA_ACCESS_TOKEN` injection.
* **Local-first binding pattern:** Adopts the same declarative node-to-code mapping concept natively for local `.fig`/`.pen` assets without requiring paid Figma Enterprise seats.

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

# Figma Code Connect

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [figma/code-connect](https://github.com/figma/code-connect)
* **Access & License:** CLI/repository code **MIT** (`figma/code-connect`, `@figma/code-connect`); native publication/display inside Figma requires Organization or Enterprise plan with Full Design or Dev Mode seat
* **Language / Stack:** TypeScript CLI (`npx figma connect`), framework-agnostic `.figma.ts` / `.figma.js` templates emitting `figma.code` literals (Code Connect v2.0+)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Figma Code Connect** (`@figma/code-connect`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `figma/code-connect` | SPDX `MIT` | release `v2.2.0` | stars `1,628` | pushed `2026-12-09` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Code Connect links Figma component node URLs to actual production component code so design-to-code outputs reuse real repository libraries instead of generating duplicate markup.

* **Template-Based v2.0+ Model:** Replaced deprecated framework-specific parsers with framework-agnostic `.figma.ts` and `.figma.js` files emitting `figma.code` literals for React, SwiftUI, Jetpack Compose, HTML, and other UI targets.
* **Canonical Import & Prop Mapping:** Maps Figma variant properties and design tokens directly to typed component imports, props, and example invocations.
* **MCP Amplification:** When published to Figma, Figma MCP returns these exact production code snippets alongside layout metadata so agents emit repository-idiomatic UI code.

---

## Architectural Trade-offs & Limitations

* **Paid Enterprise Publishing Gate:** Although the CLI package is `MIT`, publishing and rendering Code Connect bindings inside Figma requires an Organization or Enterprise plan with a Full Design or Dev Mode seat.
* **Node.js / TypeScript CLI Dependency:** Requires `npx` / Node.js tooling outside a pure-Rust ADE runtime.
* **Manual Template Maintenance:** Teams must author and update `.figma.ts` templates whenever component APIs or Figma variant schemas evolve, creating drift if unchecked in CI.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Solves one of design-to-code's hardest problems: grounding generated UI in an organization's real component APIs, imports, and props rather than inventing throwaway CSS/JSX.
* Permissive `MIT` CLI license and clean framework-agnostic `.figma.ts` / `.figma.js` template model targeting web and mobile stacks alike.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Sharbh invokes `@figma/code-connect` as an external CLI tool when a workspace already maintains Figma design-system bindings, keeping Node.js/TypeScript strictly outside `srxd`.
* **Policy-gated publishing & sync:** Read-only local parsing or dry-run validation works inside sandboxed workers, while remote publication commands require explicit `Cedar` authorization and host egress proxy credentials.
* **Clean-room inspiration for native bindings:** For local `.fig` and `.pen` repositories without Figma Enterprise seats, Sharbh's native design-token and component-mapping layer can adopt the same declarative node-to-code mapping concept without requiring paid cloud publication.

### Structural Weaknesses Sharbh Refuses to Inherit
* Tying core design-to-code component reuse to Organization/Enterprise SaaS seat tiers.
* Bundling Node.js/TypeScript CLIs inside Sharbh's `<50 MB` idle Rust core.
* Unchecked drift between component signatures and design-binding templates without `VerificationEnvelope` checks.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

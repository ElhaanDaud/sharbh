# Impeccable

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** `https://github.com/pbakaus/impeccable` (~128,629 stars; `npx impeccable detect` CLI and agent skill)
* **Access & License:** **Open Source** (`Apache-2.0`)
* **Language / Stack:** **Rust** Cargo workspace (`impeccable-detect`, `impeccable-html`) plus **npm** CLI wrapper and agent skill
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pbakaus/impeccable` | SPDX `Apache-2.0` | release `loop-v0.3.2` | stars `128,647` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `npx impeccable detect src/` scans local files or live URLs for UI anti-patterns. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No native desktop viewer. |
| **IDE** | Partial | Runs through agent hooks in Claude Code, Copilot, and Codex workflows. |
| **Web** | None | Scans web outputs and URLs but ships no web app UI. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No wallboard view. |

---

## Core Concepts and Technical Mechanisms

* **Zero-token Rust detector:** The Cargo workspace runs deterministic UI quality checks locally with zero LLM calls or API keys. Fast execution fits save-time hooks and CI gates.
* **`impeccable-html` parser:** This crate parses HTML, CSS, JSX, Vue, Svelte, and Astro fragments without a full browser. It builds queryable node and style trees for static inspection.
* **`impeccable-detect` engine:** The rule engine evaluates markup and live pages against dozens of anti-pattern rules. It flags cliché purple-blue gradients, default Inter-only stacks, nested cards, and contrast errors.
* **Agent guardrail skill:** Bundled skills steer agents away from generic layouts before final output. Detection reports feed concrete fixes straight back into the edit loop.

---

## Architectural Trade-offs and Limitations

* **Node/npm wrapper friction:** Distribution of a Rust engine via `npx` adds Node.js runtime friction for pure-native toolchains.
* **Heuristic false positives:** Fixed anti-slop rules can penalize intentional brand choices without a `DESIGN.md` exception layer.
* **Separate from visual editor:** Findings print as text logs rather than inline editor squiggles or live preview overlays.
* **Static-only default blind spots:** File scans miss dynamic runtime CSS cascade and responsive overflow without a rendered pass.
* **Point-solution scope:** Impeccable checks UI style only and lacks `Cedar` security policy, `srx-oracle` verification, or multi-surface ADE integration.

---

## How Sharbh Surpasses or Uses This

### What Makes Impeccable Effective Today

* Proves fast, zero-token deterministic Rust checks catch visual anti-patterns more reliably than LLM critics.
* Parses HTML, CSS, JSX, Vue, Svelte, and Astro cleanly without mandatory browser overhead.
* Plugs cleanly into save hooks and CI pipelines to stop generic UI regressions early.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party `srx-design` linter:** Sharbh builds a clean-room `MIT` Rust UI anti-pattern engine directly inside `srxd` with zero `npx` wrapper.
* **`DESIGN.md`-aware rules:** Every rule reads active `DESIGN.md` tokens first so intentional brand styles never trigger false positives.
* **SARIF and inline editor diagnostics:** Findings emit `SARIF` reports, `srx-editor` gutter markers, and live preview overlays in one pipeline.
* **Unified `srx-oracle` gate:** UI quality checks run beside accessibility, layout, contrast, and test gates before task acceptance.

### Structural Weaknesses Sharbh Refuses to Inherit

* Rust analyzers hidden behind `npm` and `npx` launch wrappers.
* Context-blind aesthetic heuristics disconnected from project `DESIGN.md` contracts.
* Standalone CLI linters isolated from inline editor diagnostics and preview overlays.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

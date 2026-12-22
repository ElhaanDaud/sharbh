# Impeccable

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [pbakaus/impeccable](https://github.com/pbakaus/impeccable)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** Cargo workspace (`impeccable-detect`, `impeccable-html`) plus **npm** CLI wrapper (`npx impeccable detect`) and agent skill vocabulary
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Impeccable** (`pbakaus/impeccable`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pbakaus/impeccable` | SPDX `Apache-2.0` | release `loop-v0.3.2` | stars `129,051` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | `npx impeccable detect src/` scans files or live URLs, emitting text, `--json`, or `--sarif`. |
| **TUI** | None | No interactive terminal UI ships upstream. |
| **Desktop GUI** | None | No standalone desktop viewer or overlay ships upstream. |
| **IDE** | Partial | Integrates through agent hooks/skills inside `Claude Code`, `Cursor`, `Codex`, and `Gemini CLI`. |
| **Web** | None | Scans web code and live URLs; ships no hosted web workspace. |
| **Mobile** | None | No native iOS or Android client. |
| **Tablet** | None | No dedicated tablet layout. |
| **TV** | None | No 10-foot wallboard view. |

### Hidden Flags, Environment Variables, and Wrappers

* **CI output modes (`--json`, `--sarif`):** Emits machine-readable reports (`npx impeccable detect --sarif src/ > impeccable.sarif`) for GitHub Code Scanning and CI gates.
* **Rule inventory (`--list-rules`):** Lists `60+` deterministic zero-token UI/accessibility/anti-pattern checks built into the Rust detector.
* **Design context files (`PRODUCT.md`, `DESIGN.md`):** Reads project context and design tokens to ground agent skills before editing.
* **Skill vocabulary commands:** Installs slash-command prompts (`/polish`, `/audit`, `/critique`, `/bolder`) via `npx impeccable install`.

---

## Core Concepts & Technical Mechanisms

Impeccable (`pbakaus/impeccable`) is an `Apache-2.0`, widely adopted (`128,647` stars) design-quality skill and zero-token Rust lint engine built to eliminate generic "AI slop" in generated frontends.

* **Zero-token deterministic detector:** Runs `60+` static UI/accessibility rules locally with zero LLM calls, zero API keys, and fast save-hook latency.
* **`impeccable-html` parser:** Parses `HTML`, `CSS`, `JSX`, `TSX`, `Vue`, `Svelte`, and `Astro` fragments without launching a full browser, producing queryable node/style trees.
* **`impeccable-detect` rule engine:** Flags cliché purple-blue gradients, default `Inter`-only font stacks, nested cards, low-contrast pairs, and layout anti-patterns.
* **Non-circular evaluation:** Eliminates the flaw of asking the same LLM that generated a page to grade its own aesthetic quality.
* **`PRODUCT.md` + `DESIGN.md` grounding:** Stores product intent and active design-token contracts so agent edits match team branding.
* **Command vocabulary skill:** Equips coding agents with `/polish`, `/audit`, `/critique`, and `/bolder` prompts guiding targeted UI refinements.
* **Standard `SARIF` output:** Exports `--sarif` and `--json` reports directly into CI pipelines and code-scanning tabs.
* **Live URL scanning:** Supports scanning rendered URLs in addition to static source trees.
* **`npx` wrapper friction:** Wraps a fast pure-Rust engine inside an `npm` / `npx` launcher adding Node.js runtime overhead.
* **Static-only blind spots:** File scans without a rendered pass miss dynamic CSS cascade collisions, font fallback glitches, and responsive overflow.

```mermaid
flowchart LR
    Src["HTML / CSS / JSX / TSX / Vue / Svelte"] --> Design["DESIGN.md + brand/tokens.toml"]
    Design --> Engine["srx-design Clean-Room MIT Rust Linter (No npx)"]
    Engine --> SARIF["SARIF 2.1.0 + srxd Inline Gutter Diagnostics"]
    Engine --> Oracle["srx-oracle Gate (Contrast + Layout + A11y + Tests)"]
```

---

## Release Notes and Feature Evolution

* **`loop-v0.3.2` (verified `2026-12-20`, `128,647` stars):** Rapid `Apache-2.0` growth uniting the Rust detector workspace (`impeccable-detect`, `impeccable-html`) with agent-skill workflows.
* **`--sarif` / `--json` / `--list-rules` CLI:** Standardized CI-friendly reporting across `60+` deterministic checks.
* **Multi-framework parser expansion:** Broadened `impeccable-html` across `HTML`, `CSS`, `JSX`, `TSX`, `Vue`, `Svelte`, and `Astro`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `npx impeccable detect src/` | CLI | Scans directory with `60+` deterministic rules | Native pure-Rust `srx-design` (zero `npx`) |
| `--sarif` / `--json` | CLI flag | Outputs `SARIF` or JSON report | Ingested directly into `srx-editor` & CI |
| `--list-rules` | CLI flag | Prints active rule catalog | `srx design rules` catalog |
| `PRODUCT.md` / `DESIGN.md` | Repo docs | Project intent & design tokens | `brand/DESIGN.md` + `brand/tokens.toml` |
| `/polish`, `/audit`, `/critique` | Agent skill | Guides targeted UI refinement passes | Clean-room `SKILL.md` playbooks |
| `npx impeccable install` | Installer | Writes skill files into agent dirs | Avoid unpinned `npx`; CAS-pinned `SKILL.md` |

---

## Developer Workflow Analysis

1. **Token contract setup:** Team captures palette, typography, and spacing rules in `DESIGN.md` / `brand/tokens.toml`.
2. **Instant save-time lint:** Developer or agent saves UI markup; Sharbh's native `srx-design` linter executes zero-token rules in milliseconds with zero `npx` spawn.
3. **Inline editor feedback:** Findings show directly as `srx-editor` gutter markers, `SARIF 2.1.0` reports, and live preview overlays.
4. **Unified `srx-oracle` gate:** Static checks run alongside rendered contrast/CVD checks, accessibility trees, and layout overflow tests before merge.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `128,647` GitHub stars on `pbakaus/impeccable`, release `loop-v0.3.2`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Rule breadth:** `60+` deterministic zero-token checks spanning `HTML`, `CSS`, `JSX`, `TSX`, `Vue`, `Svelte`, and `Astro`.
* **Latency & false-positive rate:** Exact scan milliseconds and false-positive rate against `DESIGN.md`-aware `srx-design` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Unpinned `npx` distribution (pain point):** Launching a Rust binary through `npx impeccable` pulls npm wrappers and introduces Node.js runtime + supply-chain friction.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `pbakaus/impeccable` `loop-v0.3.2` as of `2026-12-20`; track npm wrapper supply-chain risks and live URL SSRF exposure when scanning untrusted URLs.
* **Context-blind false positives (pain point):** Hardcoded anti-slop rules penalize intentional brand tokens unless tightly wired to active `DESIGN.md` contracts.
* **Static-only blind spots (pain point):** Source scans miss dynamic CSS cascade conflicts, viewport overflow, and color-vision-deficiency (`CVD`) contrast bugs seen only at render time.
* **CLI-only UX (pain point):** Prints text logs outside inline editor squiggles and live preview overlays.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Explosive adoption (`128,647` stars, `Apache-2.0`); fast zero-token Rust detector (`60+` rules); multi-framework parser (`HTML`/`CSS`/`JSX`/`TSX`/`Vue`/`Svelte`/`Astro`); `--sarif` output; non-circular design eval. |
| **Weaknesses** | Rust binary wrapped behind `npm`/`npx`; static anti-slop rules risk false positives without token awareness; misses dynamic rendered overflow/cascade; CLI-only logs. |
| **Opportunities** | First-party clean-room `MIT` `srx-design` built directly into `srxd` pairs token-aware (`brand/tokens.toml` / `DESIGN.md`) linting with inline editor markers and `srx-oracle` rendered gates. |
| **Threats** | High brand mindshare locking teams into `npx impeccable` hooks; aesthetic rule drift lagging real design trends. |

### Strategic Takeaways

* **SO:** Ship pure-Rust `srx-design` directly inside `srxd` with zero `npx`/Node.js wrapper overhead.
* **WO:** Ground every rule in active `DESIGN.md` and `brand/tokens.toml` tokens (including `CVD` delta-E checks already active in Sharbh) so intentional styles never false-positive.
* **ST:** Pair static markup checks with rendered `srx-oracle` contrast, accessibility, and overflow verification.
* **WT:** Never rely on unpinned `npx` wrappers to invoke pure-Rust analyzers.

---

## Competitive Positioning and TCO

| Dimension | `Impeccable` (`loop-v0.3.2`) | LLM-Only Design Critique | `srx-design` (Native) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | Token cost per check | `MIT` (`$0`) | `MIT` core, zero token tax |
| **Idle Footprint** | Rust binary via `npx`/Node | Cloud API call | In-process Rust inside `srxd` | Zero Node/npm dependency |
| **Offline / Air-Gap** | Local source scans | Cloud-only LLM | Fully offline | `AirgapLocal` default |
| **Extensibility** | `60+` rules + `DESIGN.md` skill | Prompt tweaks | Token-aware `brand/tokens.toml` | Static + rendered `srx-oracle` |
| **IDE Integration** | CLI text / `--sarif` | Chat reply | Gutter markers + overlay | Unified `SARIF` + preview |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Frontend Engineer** | Catch generic AI layouts and contrast bugs on save. | `npx` lag and noisy rules fighting intentional brand tokens. | Low; `DESIGN.md` / `SARIF` carry over cleanly. | Native `srx-design` wired to `brand/tokens.toml` + gutter markers. |
| **Design-System Lead** | Enforce typography, spacing, and `CVD` accessibility in CI. | Static scanners miss rendered contrast/overflow issues. | Low; declarative token files. | Static rules + rendered `srx-oracle` gates. |
| **Agent Operator** | Give agents objective UI feedback without wasting tokens. | Self-grading LLM loops burn tokens with circular bias. | Zero; zero-token deterministic checks. | Built-in `srx-design` returning structured `SARIF`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Typosquatted `npx` package mimics `impeccable`. | Official npm package name + open repo. | Avoid `npx` auto-fetch; ship signed Rust binary. |
| **Tampering** | Malicious repo weakens `DESIGN.md` to silence contrast errors. | Code review on token files. | Enforce `UserGlobal` accessibility floor (`WCAG` / `CVD`). |
| **Repudiation** | UI checks skipped locally before merge with no receipt. | `--sarif` artifacts in CI. | Record `srx-design` pass/fail in `srx-audit.db`. |
| **Information Disclosure** | Live-URL scan mode hits internal loopback/cloud metadata SSRF. | Local file mode default. | Sandbox URL scans and block private IP ranges. |
| **Denial of Service** | Giant minified HTML/CSS bundle stalls static parser. | Fast Rust parser (`impeccable-html`). | Bound file sizes and run with timeouts. |
| **Elevation of Privilege** | npm `postinstall` script inside wrapper runs arbitrary JS. | Minimal CLI wrapper. | Pure-Rust `srx-design` removes npm lifecycle entirely. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **False positive on intentional brand token** | Low | High | Alert fatigue; engineers mute linter | Rule override audit | Read active `DESIGN.md` / `brand/tokens.toml` first. |
| **Node/`npx` missing or slow in CI** | Low | High | Broken or sluggish lint hook | CI error / timing | Ship native Rust `srx-design` binary directly. |
| **Live URL SSRF on untrusted target** | High | Low | Internal endpoint probe | Egress proxy deny | Block loopback/RFC1918 targets inside `srx-sandbox`. |
| **Dynamic overflow missed by static scan** | Medium | High | Broken mobile/narrow layout | Rendered `srx-oracle` check | Pair static pass with headless visual/layout gate. |
| **Parser crash on novel JSX/Svelte syntax** | Low | Medium | Skipped file diagnostic | Error log / `CoverageGap` | Surface explicit parse warning; update grammar. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend engineers, design-system leads, and AI agent operators (`Claude Code`, `Cursor`, `Codex`, `Gemini CLI`) who remove generic AI UI anti-patterns cleanly. |
| **Positioning & Messaging** | Markets `Impeccable` (`loop-v0.3.2`) as a zero-token deterministic Rust lint engine (`60+` rules) plus slash-command skill words (`/polish`, `/audit`, `/critique`, `/bolder`) that cure "AI slop". |
| **Distribution & Acquisition Channels** | Viral GitHub adoption (`pbakaus/impeccable`, `129,051` stars), `impeccable.style`, one-command `npx impeccable detect` / `install`, and `--sarif` CI gates for GitHub Code Scanning. |
| **Pricing, Packaging & Monetization** | Pure open-source `Apache-2.0` (`$0`) CLI, Rust workspace (`impeccable-detect`, `impeccable-html`), and agent skill pack. Commercial services or ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developers run `npx impeccable install` to drop `DESIGN.md` slash commands into coding agents, then wire `--sarif` into PR CI pipelines across teams. |
| **Ecosystem, Partnerships & Moats** | Massive `129,051`-star mindshare, multi-framework parsing (`HTML`, `CSS`, `JSX`, `TSX`, `Vue`, `Svelte`, `Astro`), and non-circular zero-token checks build a huge community moat. |
| **Retention, Expansion & Risks** | `PRODUCT.md`/`DESIGN.md` hooks embed into repos. Unpinned `npx` Node.js supply-chain friction, context-blind false positives, and missed rendered CSS overflow hurt trust. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target frontend teams frustrated by `npx` Node.js supply-chain exposure, context-blind rule noise that fights brand tokens, and missed dynamic layout/contrast bugs.
* **Migration & proof-of-value motion:** Carry `DESIGN.md` contracts and `SARIF` CI flows into first-party `MIT` `srx-design` inside `srxd`. Pair `brand/tokens.toml` and `CVD` delta-E checks with `srx-editor` gutters, `srx-sandbox`, `srx-audit.db`, and rendered `srx-oracle` gates (`ADR-0001`).
* **Counter-messaging:** Zero `npx` wrappers and zero circular LLM grading. Sharbh delivers native pure-Rust UI checks wired to active design tokens and real headless render verification.

---

## How Sharbh Surpasses or Uses This

### What Makes Impeccable Effective Today

* Proves deterministic, zero-token Rust checks (`60+` rules across `HTML`, `CSS`, `JSX`, `TSX`, `Vue`, `Svelte`, `Astro`) catch UI anti-patterns faster and more objectively than circular LLM self-critique (`128,647` stars, `Apache-2.0`).

### How Sharbh Outperforms or Uses It

* **First-party `srx-design` linter (`MIT`):** Builds a clean-room Rust UI anti-pattern engine directly inside `srxd` with zero `npm`/`npx` wrapper overhead (`ADR-0001`).
* **`DESIGN.md` & `brand/tokens.toml`-aware rules:** Reads active design tokens (including `CVD` delta-E checks) before firing so intentional styles never trigger noise.
* **Unified editor & `srx-oracle` gate:** Emits `SARIF 2.1.0`, `srx-editor` gutter markers, and live preview overlays beside rendered accessibility, layout, contrast, and test gates.

### Structural Weaknesses Sharbh Refuses to Inherit

* Hiding pure-Rust analyzers behind `npm` and `npx` launch wrappers.
* Context-blind aesthetic heuristics disconnected from project `DESIGN.md` contracts.
* Standalone CLI linters isolated from inline editor diagnostics and rendered preview checks.

---

## Primary Sources

* [pbakaus/impeccable GitHub repository](https://github.com/pbakaus/impeccable)
* [Impeccable Official Site](https://impeccable.style/)
* [Impeccable Releases (`loop-v0.3.2`)](https://github.com/pbakaus/impeccable/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# `DESIGN.md` (`google-labs-code/design.md`)

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [google-labs-code/design.md](https://github.com/google-labs-code/design.md)
* **Access & License:** Open-source specification, **`Apache-2.0`** (Google Labs / Google Stitch open visual-contract format)
* **Language / Stack:** **Markdown** prose with structured **YAML front matter** specification (`colors`, `typography`, `rounded`, `spacing`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`DESIGN.md`** (`google-labs-code/design.md`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google-labs-code/design.md` | SPDX `Apache-2.0` | release `0.4.0` | stars `30,140` | pushed `2026-12-10` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Format specification only; no standalone validator CLI ships inside the spec repo. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | None | Consumed by external desktop ADEs and design tools. |
| **IDE** | Partial | Read natively as context by Cursor, Windsurf, Kiro, Claude Code, and Google Stitch workflows. |
| **Web** | Partial | Community profile registries host shareable `DESIGN.md` templates online. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Google Stitch native contract:** Google Stitch exports and reads `DESIGN.md` directly as the source-of-truth design contract accompanying infinite-canvas prototypes ("vibe design").
* **Dual-layer YAML + prose schema:** Machine-readable YAML front matter declares exact tokens (`colors`, `typography`, `rounded`, `spacing`) while Markdown prose explains hierarchy, mood, and explicit do/do-not rules.
* **Parallel repo trio:** Sits cleanly alongside `README.md` (humans) and `AGENTS.md` (agent behavior) as plain UTF-8 Git-tracked documentation.
* **No official validator:** Upstream repository omits a schema linter, contrast checker, or typed code emitter.

---

## Core Concepts and Technical Mechanisms

* **Single-file visual contract (`DESIGN.md`):** Anchors project design tokens and visual rules inside one `UTF-8` Git-tracked file under the `Apache-2.0` license.
* **Parallel repository trio:** Pairs `DESIGN.md` beside `README.md` for humans and `AGENTS.md` for agent behavior inside `google-labs-code/design.md`.
* **Structured `YAML` front matter:** Declares exact machine-readable values under `colors`, `typography`, `rounded`, and `spacing` keys at the top of `DESIGN.md`.
* **Semantic `Markdown` constraints:** Documents hierarchy, surface elevation, and explicit do/do-not guidance in `Markdown` prose so agents avoid blind token reuse.
* **Visual drift prevention:** Supplies exact hex values, font weights, radii, and spacing scales so ADE agents keep consistent UI layouts across edits.
* **Native `Google Stitch` integration:** Exports and consumes `DESIGN.md` directly as the source-of-truth contract for `Google Stitch` infinite-canvas prototypes.
* **Broad editor literacy:** Works offline across `Cursor`, `Windsurf`, `Kiro`, `Claude Code`, and `srx-agent` with zero proprietary binaries or SaaS plugins.
* **Upstream validator omission:** Ships format documentation only, with zero schema linter, `WCAG` contrast checker, or typed theme emitter inside `google-labs-code/design.md`.
* **Multi-brand `W3C DTCG` trade-off:** Keeps schemas simpler than `W3C DTCG` JSON files, while manual `Figma`, `design-extract`, and `dembrandt` sync stays external.
* **Native `srx-lint` gate (`VerifyLane 0`):** Parses `YAML` front matter in under `200 ms` inside `VerifyLane 0` to catch invalid hex tokens and `WCAG` contrast failures.
* **Typed theme emission (`srx-ui` and `FF-UI-003`):** Generates typed Rust `srx-ui` theme structs, `CSS` custom properties, and `Tailwind` tokens from validated `DESIGN.md` contracts.
* **Untrusted prose isolation (`TrustRank`):** Downgrades third-party `DESIGN.md` prose with lower `TrustRank` metadata so external templates cannot inject agent policy overrides.

```mermaid
flowchart LR
    File["DESIGN.md (YAML Tokens + Markdown Rules)"] --> Stitch["Google Stitch / Visual Canvas"]
    File --> Agents["Cursor / Windsurf / Claude Code / srx-agent"]
    File --> Val["Sharbh srx-lint + Contrast Validator"]
    Val --> Emit["Typed Rust Theme / CSS Vars / Tailwind"]
```

---

## Release Notes and Feature Evolution

* **`google-labs-code/design.md` (`~30,116` stars, `Apache-2.0`, verified `2026-12-20`):** Standardizes a single-file Markdown + YAML front-matter visual contract alongside `README.md` and `AGENTS.md`.
* **Google Stitch native export:** Acts as the versioned token source exported and consumed by Google Stitch infinite-canvas workflows.
* **Dual-layer format:** Pairs structured YAML tokens (`colors`, `typography`, `rounded`, `spacing`) with prose guidance on hierarchy and do/do-not rules.
* **Validator gap:** Upstream ships format docs only, omitting schema linting, WCAG contrast checks, and typed code emitters.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| YAML front matter (`colors`, `typography`, `rounded`, `spacing`) | Repo `DESIGN.md` | Machine-readable visual token values | Parsed natively by `srx-ui` / `srx-lint` |
| Markdown prose rules | Repo `DESIGN.md` | Explains token usage and layout constraints | Tagged lower `TrustRank` if external |
| WCAG contrast gate | Validator | Absent upstream (`0%` automated) | `<200 ms` `VerifyLane 0` check (`srx-lint`) |
| Typed emitters | Build step | Absent upstream | Emits Rust theme, CSS vars, Tailwind |

---

## Developer Workflow Analysis

1. **Repo-local design source:** Teams commit `DESIGN.md` beside `AGENTS.md` and `README.md` so visual rules stay versioned in Git.
2. **Tier 0 token + contrast audit:** `srx-lint` parses front matter in under `200 ms` to catch invalid hex codes, WCAG contrast fails, and token drift.
3. **Typed theme codegen:** Sharbh emits Rust `srx-ui` theme structs, CSS custom properties, and Tailwind tokens directly from validated front matter.
4. **Trust-scoped ingestion:** External community `DESIGN.md` templates load as untrusted `TrustRank` data so prose cannot inject agent instructions.

---

## Empirical Metrics and Benchmarks

* **Community adoption:** `~30,116` GitHub stars recorded on `google-labs-code/design.md` (snapshot baseline).
* **Token-drift reduction:** Quantified visual consistency gains comparing `DESIGN.md`-grounded edits versus unguided prompts remain `Unmeasured` inside Sharbh CI.
* **WCAG contrast compliance:** Spec itself enforces `0%` automated contrast checks without an external validator.

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted prose injection:** `DESIGN.md` fetched from third-party repos or template registries carries free-form Markdown vulnerable to indirect prompt injection unless tagged lower `TrustRank`.
* **Silent YAML-vs-prose drift:** Without automated parsing checks, Markdown instructions routinely contradict front-matter hex tokens over time.
* **No typed build binding:** Raw files do not automatically emit CSS variables, Tailwind configs, or Rust UI theme structs.
* **Missing accessibility checks:** Omits automated WCAG contrast-ratio validation between foreground and background tokens.

---

## Architectural Trade-offs and Limitations

* **Format-only scope:** Ships zero Rust parser, schema validator, linter, or codegen toolchain.
* **Manual sync burden:** Teams must keep `DESIGN.md`, Figma variables, and production stylesheets aligned via external tooling (`design-extract`, `dembrandt`, or Sharbh).
* **Lightweight relative to DTCG:** Simpler than full W3C Design Token Community Group JSON specs for multi-brand enterprise token aliasing.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Simple UTF-8 Git-tracked contract (`~30,116` stars, `Apache-2.0`); prevents agent hex/radius drift; vendor-neutral alongside `README.md` and `AGENTS.md`. |
| **Weaknesses** | Format-only (zero parser, linter, contrast checker, or emitter); YAML-vs-prose drift; lighter than full W3C DTCG JSON for multi-brand aliasing. |
| **Opportunities** | Lets Sharbh add native Rust parsing, WCAG validation, and typed theme emission inside `<200 ms` `VerifyLane 0` (`ADR-0001`, `ADR-0004`, `FF-UI-003`). |
| **Threats** | Indirect prompt injection inside third-party template Markdown; manual sync drift against Figma variables and CSS. |

### Strategic Takeaways

* **SO:** Parse `DESIGN.md` YAML front matter natively in `srx-ui` + `srx-lint` (`ADR-0001`, `ADR-0004`, `FF-UI-003`) to emit typed Rust/CSS/Tailwind themes.
* **WO:** Add `<200 ms` WCAG contrast checks and YAML-vs-prose consistency checks inside `VerifyLane 0`.
* **ST:** Tag third-party `DESIGN.md` files as lower `TrustRank` data (`ADR-0005`–`ADR-0008`) so prose never overrides policy.
* **WT:** Keep no dependency on proprietary cloud design tools to consume or validate project themes.

---

## Competitive Positioning and TCO

| Dimension | `DESIGN.md` (`Apache-2.0`) | Alternatives (Figma cloud tokens, W3C DTCG JSON, unguided prompts) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free open spec (`Apache-2.0`) | Figma seats costly; unguided prompts cause rework | Zero fee; repo-local contract |
| **Idle Footprint** | Plain UTF-8 Markdown file (`0 MB`) | Cloud SaaS sync plugins | Zero daemon; `<200 ms` lint |
| **Offline / Air-Gap** | `100%` offline Git file | Cloud design tools need internet | `AirgapLocal` native |
| **Extensibility** | Human prose + YAML front matter | DTCG handles complex multi-brand aliases | Validated Rust/CSS/Tailwind emit |
| **Governance / License** | `Apache-2.0` (Google Labs) | Proprietary cloud lock-in | `MIT` validator + `TrustRank` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Frontend / Design Engineer** | Stop agents inventing off-brand colors/radii | Spreadsheets and Figma lag code changes | Zero; plain UTF-8 Git file | Native Rust emitter + `srx-lint` |
| **Accessibility Reviewer** | Catch low-contrast token pairs early | Upstream spec runs `0%` contrast checks | Low; automated in `VerifyLane 0` | `<200 ms` WCAG contrast gate |
| **Security-Conscious Team** | Use external themes without prompt injection | Free-form Markdown carries hidden rules | Low; automatic `TrustRank` downgrade | Front-matter-only trusted tokens |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Community template claims official brand spec | Content provenance + `TrustRank` tagging | Human copies untrusted template |
| **Tampering** | Prose silently contradicts YAML hex tokens | Consistency lint inside `srx-lint` | Ambiguous natural-language rules |
| **Repudiation** | Unreviewed visual token override | Git commit history on `DESIGN.md` | Manual ad-hoc CSS edits |
| **Information Disclosure** | External template tricks agent via prose | Lower `TrustRank` blocks policy/tool edits | Subtle styling distraction |
| **Denial of Service** | Giant YAML anchor/alias bomb in front matter | Bounded YAML parser inside `srx-lint` | Slow parse near size cap |
| **Elevation of Privilege** | Prompt injection inside `DESIGN.md` prose | Treated strictly as untrusted data | Model follows weak hint in UI text |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **YAML vs. prose token contradiction** | Medium | High | Off-brand UI edits | `srx-lint` consistency check | Flag drift; treat YAML as canonical |
| **Low-contrast token pair ships** | Medium | Medium | Accessibility regression | `VerifyLane 0` WCAG gate | Reject PR; suggest compliant shade |
| **Prompt injection in external file** | High | Low | Unintended agent text | `TrustRank` data tagging | Strip instruction weight; gate tools |
| **No multi-brand alias support** | Low | Medium | Enterprise token reuse | Spec gap review | Map optional DTCG import later |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend engineers, solo builders, and AI-native product teams who want Git-tracked visual rules without Figma enterprise seats or spreadsheet token drift. |
| **Positioning & Messaging** | Google Labs / Google Stitch (`0.4.0`) single-file UTF-8 contract (`DESIGN.md`) beside `README.md` and `AGENTS.md`. Pairs YAML front matter (`colors`, `typography`, `rounded`, `spacing`) with agent prose. |
| **Distribution & Acquisition Channels** | Viral GitHub adoption (`30,140` stars snapshot on `google-labs-code/design.md`), `Google Stitch` exports, and community template registries. `Cursor`, `Windsurf`, `Kiro`, and `Claude Code` read it natively. |
| **Pricing, Packaging & Monetization** | Completely free `Apache-2.0` open specification (`0 MB` runtime, zero CLI/SaaS fees) that serves as an open on-ramp alongside Google Stitch workflows. |
| **Sales Motion & Adoption Loop** | Zero-friction file-standard loop: drop `DESIGN.md` into repo root next to `AGENTS.md` (or export from Stitch), point coding agents at it, and standardize UI generation offline. |
| **Ecosystem, Partnerships & Moats** | Parallel trio positioning (`README.md` + `AGENTS.md` + `DESIGN.md`), broad multi-IDE agent literacy, and native `Google Stitch` export support. |
| **Retention, Expansion & Risks** | Format-only repo ships zero schema linter, WCAG contrast checker, or typed emitter. Teams face YAML-vs-prose drift, third-party Markdown prompt injection, and multi-brand alias gaps vs `W3C DTCG`. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution:** Parse `Apache-2.0` `DESIGN.md` YAML front matter inside `srx-ui` and `srx-lint` (`FF-UI-003`, `ADR-0001`, `ADR-0004`) with upstream attribution. Emit typed Rust, CSS, and Tailwind themes.
* **Fallback hedge and governance:** Enforce `<200 ms` `VerifyLane 0` WCAG contrast and YAML-vs-prose checks, and downgrade external templates via `TrustRank` (`ADR-0005`–`ADR-0008`). Map optional `W3C DTCG` imports for multi-brand aliases.
* **Foundation boundary messaging:** Adopt and validate the open `30k`-star `DESIGN.md` contract natively rather than forking an incompatible proprietary Markdown format prematurely.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Simple, human-and-agent-readable single-file visual contract paralleling `AGENTS.md`.
* Zero vendor lock-in under permissive `Apache-2.0` licensing.

### How Sharbh Outperforms or Uses It

* **First-party `Foundation` format support (`srx-ui` + `srx-lint`):** Parses `DESIGN.md` YAML front matter natively in pure Rust, validating token schemas and WCAG contrast ratios inside `<200 ms` `VerifyLane 0` checks (`ADR-0001`, `ADR-0004`, `FF-UI-003`).
* **Typed theme emission:** Generates Rust `srx-ui` theme structs, CSS custom properties, and Tailwind tokens directly from validated `DESIGN.md` contracts (`ADR-0002`, `ADR-0003`).
* **Trust-scoped ingestion:** Tags external template `DESIGN.md` files as lower `TrustRank` data to block injected prose rules (`ADR-0005`, `ADR-0006`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never accept unvalidated prose rules contradicting front-matter tokens.
* Never treat third-party template Markdown as trusted system instructions.
* Never require proprietary cloud design tools to consume or emit project themes.

---

## Primary Sources

* [google-labs-code/design.md Repository (`Apache-2.0`)](https://github.com/google-labs-code/design.md)
* [google-labs-code/design.md README](https://github.com/google-labs-code/design.md/blob/main/README.md)
* [google-labs-code/design.md Releases (`0.4.0`)](https://github.com/google-labs-code/design.md/releases)
* [Google Stitch / Design Agent Overview](https://blog.google)
* [AI Design Tools Dossier](../ai-design-tools/README.md)

---

## Cross-References

* [AI Design Tools Dossier](../ai-design-tools/README.md)
* [Builder.io Dossier](../builder-io/README.md)
* [AGENTS.md Dossier](../agents-md/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

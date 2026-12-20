# `DESIGN.md` (`google-labs-code/design.md`)

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [google-labs-code/design.md](https://github.com/google-labs-code/design.md)
* **Access & License:** Open-source specification, **`Apache-2.0`** (Google Labs / Google Stitch open visual-contract format)
* **Language / Stack:** **Markdown** prose with structured **YAML front matter** specification (`colors`, `typography`, `rounded`, `spacing`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`DESIGN.md`** (`google-labs-code/design.md`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google-labs-code/design.md` (~30,116 stars, Google Labs spec) | SPDX `Apache-2.0` | verified `2026-12-20` (`manual`)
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

* **Single-file visual contract:** Eliminates fragmented design-token spreadsheets and cloud-only Figma handoffs by anchoring visual identity inside one versioned repo file.
* **Visual drift prevention:** Gives coding agents exact hex values, font weights, radii, and spacing tokens so generated screens avoid shade/radius drift.
* **Semantic rationale:** Prose constraints tell agents *when* to apply primary accents or surface elevation instead of blindly pasting token names.
* **Vendor-neutral portability:** Plain UTF-8 Markdown works offline in every IDE, CLI agent, and CI pipeline without proprietary binaries or cloud APIs.

```mermaid
flowchart LR
    File["DESIGN.md (YAML Tokens + Markdown Rules)"] --> Stitch["Google Stitch / Visual Canvas"]
    File --> Agents["Cursor / Windsurf / Claude Code / srx-agent"]
    File --> Val["Sharbh srx-lint + Contrast Validator"]
    Val --> Emit["Typed Rust Theme / CSS Vars / Tailwind"]
```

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

# DESIGN.md

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** `https://github.com/google-labs-code/design.md` (~30,116 stars; open format specification from Google Labs)
* **Access & License:** **Open Source** (`Apache-2.0`)
* **Language / Stack:** **Markdown** prose with structured **YAML front matter** specification
* **Sharbh Verdict:** **Foundation**

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Format specification only; no standalone CLI runtime. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | None | Consumed by external desktop ADEs and design tools. |
| **IDE** | Partial | Read natively as context by Cursor, Windsurf, Kiro, and Claude Code. |
| **Web** | Partial | Community profile registries host shareable `DESIGN.md` templates online. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No wallboard view. |

---

## Core Concepts and Technical Mechanisms

* **Single-file visual contract:** `DESIGN.md` captures a project visual identity in one repository-resident Markdown file. It parallels `README.md` for humans and `AGENTS.md` for agent logic.
* **Dual-layer schema:** YAML front matter declares machine-readable tokens such as `colors`, `typography`, `rounded`, and `spacing`. Markdown prose explains intent, hierarchy, and explicit do and do-not rules.
* **Drift prevention:** Agents read exact hex values, font weights, and radii from one authoritative file. This prevents inconsistent buttons, shades, and spacing across generated screens.
* **Semantic rationale:** Prose sections tell agents when to apply primary accents or surface layers. Models avoid blind token reuse that violates brand mood.
* **Ecosystem portability:** Any agent, IDE, or CI checker can consume plain UTF-8 Markdown without proprietary design binaries or cloud APIs.

---

## Architectural Trade-offs and Limitations

* **Format only, no validator:** The specification repository ships no Rust parser, schema linter, or contrast checker.
* **Unchecked prose drift:** Free-form Markdown rules can contradict YAML token values without automated validation.
* **No build-time binding:** Raw `DESIGN.md` files do not emit typed CSS variables, Tailwind config, or UI theme structs automatically.
* **Untrusted repo risk:** Hostile repositories could hide prompt injections inside `DESIGN.md` prose sections.
* **Static snapshot scope:** The format does not model interactive motion curves, responsive breakpoints, or multi-theme state machines deeply.

---

## How Sharbh Surpasses or Uses This

### What Makes DESIGN.md Effective Today

* Gives coding agents a minimal, versionable, open visual contract under `Apache-2.0`.
* Combines exact machine-readable YAML tokens with clear human rationale in one file.
* Works across editors and agents without vendor lock-in or cloud design subscriptions.

### How Sharbh Uses It as Foundation

* **Format spec only:** Sharbh adopts `DESIGN.md` as a `Foundation` open format specification instead of a custom file standard.
* **Clean-room Rust parser (`srx-design`):** Sharbh implements a strict `MIT` Rust parser behind an internal trait to validate YAML front matter and semantic sections.
* **Deterministic token sync:** `srx-design` compiles validated tokens into CSS variables, native UI theme structs, and WCAG contrast checks.
* **Prompt-injection boundary:** Sharbh treats `DESIGN.md` prose from untrusted repos as untrusted data and strips control instructions before agent context assembly.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unvalidated `DESIGN.md` files where YAML tokens conflict silently with prose rules.
* Raw Markdown injection directly into privileged system prompts.
* Manual copy-paste sync between design documentation and production stylesheets.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

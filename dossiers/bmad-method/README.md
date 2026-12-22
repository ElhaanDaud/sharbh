# BMAD-Method

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [bmad-code-org/BMAD-METHOD](https://github.com/bmad-code-org/BMAD-METHOD)
* **Access & License:** Open-source, **MIT** *(GitHub API returns `NOASSERTION`; trademark guidelines restrict commercial reuse of the "BMad" mark)*
* **Language / Stack:** Node.js installer CLI, open `Agent Skills` format (`v7.2.1` redesign), layered `TOML` config (`_bmad/custom/`), Markdown persona/checklist workflows
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **BMAD-Method** (`bmad-code-org/BMAD-METHOD`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bmad-code-org/BMAD-METHOD` | SPDX `NOASSERTION` | release `v7.2.1` | stars `57,108` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

BMAD-Method (`v7.2.1`) packages agile software delivery roles and workflows into open `Agent Skills` modules and layered `TOML` configurations. Redesigning from earlier YAML templates, `v7` replaces unstructured "vibe coding" with a repeatable cross-functional agile pipeline scaling from solo prototypes to team repositories.

* **Ground-up `v7` `Agent Skills` adoption:** Migrated older custom YAML trees onto the open `Agent Skills` format so presets install across compatible coding tools (`Claude Code`, `GitHub Copilot CLI`, `Cursor`, `OpenAI Codex`, `Qwen Code`).
* **"Chief of Staff" coordinator (`bmad`):** Adds a single entry-point coordinating agent managing module updates, config overrides, specialist routing, and workflow sequencing.
* **Specialist persona library:** Defines distinct roles covering business analysis, product management, UX design, system architecture, product ownership, development, and QA.
* **Layered `TOML` configuration:** Replaced legacy YAML settings with layered `TOML` configs supporting per-project and per-user customization under `_bmad/custom/` without forking upstream templates.
* **Just-in-time scale-adaptive planning:** Uses modular epic folders and incremental story tracking rather than forcing heavy upfront waterfall specs onto small changes.
* **Modular optional ecosystem:** Ships add-on modules including `Toolsmith` (custom skill authoring and evals), `Test Architect` (risk/QA strategy), `Founder`, and `Creative`.
* **Four-stage delivery loop:** Guides humans and agents sequentially through *Clarify/Brainstorm -> Plan/Spec -> Build & Verify -> Learn/Retrospect*.
* **Story sharding:** Splits large architecture documents into focused per-story files to reduce context-window bloat during implementation.
* **Retrospective memory:** Captures lessons from completed epics back into planning inputs for future cycles.
* **Trademark boundary:** While code and templates carry `MIT` terms, upstream trademark guidelines restrict naming built-in third-party presets under the "BMad" mark.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Node.js installer/updater CLI scaffolding `_bmad/` configs and `Agent Skills` commands. |
| TUI | None | Invoked through host coding-agent chat/slash commands. |
| Desktop GUI | None | No standalone desktop app. |
| IDE | Partial | Installs skill files read by `Cursor`, `VS Code` / `Copilot`, `Claude Code`, and `Codex`. |
| Web | Partial | External documentation portal (`bmad-method.org`); workflows execute inside host agent repos. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Override directory (`_bmad/custom/`):** Stores local `TOML` overrides and project tailoring separate from upstream installed templates so updates do not clobber customizations.
* **Coordinator command (`bmad`):** Acts as the central v7 router inspecting installed modules and suggesting the right next workflow stage.
* **Optional module packs:** `Toolsmith`, `Test Architect`, `Founder`, and `Creative` extend baseline SDLC tracks on demand.
* **SPDX `NOASSERTION` note:** GitHub API returns `NOASSERTION` because repo legal files pair `MIT` text with trademark notices governing the "BMad" name.

---

## Architecture

```mermaid
flowchart LR
  User["Developer Request"] --> CoS["Coordinator (bmad Chief of Staff)"]
  TOML["Layered TOML (_bmad/custom/)"] --> CoS
  CoS --> Skills["Agent Skills (Analyst / PM / Architect / Dev / QA)"]
  Skills --> P1["Clarify and Brainstorm"]
  P1 --> P2["Plan and Shard Epics"]
  P2 --> P3["Build and Verify"]
  P3 --> P4["Retrospect / Lessons"]
```

* Encoding agile roles as prompt skills improves planning consistency, yet remains advisory Markdown rather than compiled DAG dependencies with deterministic verification.

---

## Release Notes and Feature Evolution

* **`v7.2.1` (`pushed 2026-12-20`, `57,047` stars, `MIT` with BMad trademark notice):** Redesigns legacy YAML templates into open `Agent Skills` modules, adds the `bmad` "Chief of Staff" coordinator, introduces layered `TOML` overrides under `_bmad/custom/`, and ships optional `Toolsmith`, `Test Architect`, `Founder`, and `Creative` packs.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Command / Pack | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Layered overrides** | `_bmad/custom/` (`TOML`) | Project and user tailoring without forking templates | Typed `.srx/config.toml` layers |
| **Coordinator router** | `bmad` | Inspects modules and recommends next SDLC stage | `srx flow` typed Task DAG |
| **Optional module packs** | `Toolsmith`, `Test Architect`, `Founder`, `Creative` | Extends baseline planning and QA tracks | Opt-in `.agents/skills/` bundles |
| **Host roots** | `Claude Code`, `Copilot CLI`, `Cursor`, `Codex`, `Qwen Code` | Installs `Agent Skills` across coding tools | Canonical `.agents/` 6-runtime sync |
| **Epic sharding** | Per-story sharded Markdown files | Splits large architecture specs for smaller context | `srx-index` symbol-sliced context |

---

## Developer Workflow Analysis

1. **Install and override:** Developer installs `v7` modules and places project-specific `TOML` rules inside `_bmad/custom/`.
2. **Route via coordinator:** Developer invokes `bmad` to pick the right specialist track for the current feature size.
3. **Shard and execute:** Workflow splits epics into per-story files across Clarify, Plan, Build, and Retrospect phases.
4. **Watch token overhead:** Teams weigh multi-persona prompt chains against direct typed Task DAG stages for routine fixes.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `57,047` GitHub stars, release `v7.2.1`, pushed `2026-12-20`, GitHub API SPDX `NOASSERTION` (`MIT` license + trademark notice).
* **Token overhead:** Multi-persona prompt switching increases system-prompt tokens and round-trip latency on routine bugfixes compared to concise typed Task DAG schemas.
* **Benchmark note:** Sharbh contains no measured defect-rate or token-cost comparison between BMAD `v7.2.1` presets and Sharbh's native DAG workflows.

---

## Architectural Trade-offs, Security & User Pain Points

* **Persona-theater token tax:** Routing small repository fixes through multi-persona role-play chains multiplies prompt tokens, duplication, and turnaround time.
* **Node.js scaffolding friction:** Relies on external JS installers writing template trees into target repositories.
* **Advisory-only checklists:** Markdown checklists rely on LLM compliance rather than programmatic CI gates; generated specs drift quickly from live symbols once coding begins.
* **No native execution sandbox or oracle:** Supplies prompt instructions only—zero OS sandboxing, `Cedar` policy enforcement, CoW worktrees, or blind holdout verification (`srx-oracle`).
* **Trademark constraints:** External tools must avoid branding derivative built-in presets under the protected "BMad" name.

---

## SWOT Analysis

* **Strengths:** Scale-adaptive agile loop, open `Agent Skills` format (`v7.2.1`), `bmad` coordinator, layered `TOML` overrides (`_bmad/custom/`), epic sharding, and `57,047` stars.
* **Weaknesses:** **SPDX `NOASSERTION` watch-item** (`MIT` + "BMad" trademark notice); multi-persona prompt token tax; `Node.js` `npx` installer friction; advisory-only checklists.
* **Opportunities:** Imports compatible Markdown/`TOML` presets cleanly into concise typed Task DAG stages and continuous `egm-drift-report` checks ([ADR-0006](../../adr/0006-transport.md), [ADR-0007](../../adr/0007-sandbox.md)).
* **Threats:** Heavy multi-persona workflows bloat routine bugfix costs and risk trademark conflicts if presets reuse the protected "BMad" name.

---

## Competitive Positioning and TCO

| Dimension | BMAD-Method (`v7.2.1`) | Sharbh `srx-flow` Task DAG |
| --- | --- | --- |
| Primary license | `MIT` + trademark (`NOASSERTION`) | Clean-room `MIT` core |
| Idle footprint | `Node.js` `npx` installer + prose | Pure-Rust `srx` binary |
| Stage model | Multi-persona role-play prompts | Concise typed DAG stages (`ADR-0006`) |
| Config layering | `_bmad/custom/` `TOML` overrides | Typed `.srx/config.toml` layers |
| QA enforcement | Advisory Markdown checklists | `srx-oracle` + `egm-drift-report` |
| Execution sandbox | None (host agent only) | `Cedar` + OS sandbox (`ADR-0007`) |

* **Operational TCO:** Replacing verbose multi-persona role-play chains with typed DAG stages cuts prompt token spend on everyday fixes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Agile delivery team:** Wants structured `Clarify -> Plan -> Build & Verify -> Learn` stages scaling from prototypes to large repos.
* **Customizing engineer:** Wants layered `TOML` overrides (`_bmad/custom/`) that survive upstream updates cleanly.
* **Compliance engineer:** Wants trademark-clean `MIT` workflows without unpinned `npx` installers.
* **Switching costs:** Low; Sharbh's pure-Rust importer reads compatible Markdown/`TOML` presets into `.srx/` with zero trademark or installer lock-in.

---

## STRIDE Threat Model

| Category | Risk in BMAD-Method (`v7.2.1`) | Mitigation in Sharbh (`srx-flow` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Derivative preset infringes "BMad" mark | Clean Sharbh preset naming; zero mark reuse |
| **Tampering** | Advisory checklist marked pass without tests | Require `srx-oracle` receipts on DAG edges |
| **Repudiation** | Missing audit trail of persona handoffs | Log stage transitions in `srx-audit.db` |
| **Information Disclosure** | `npx` JS installer pulls unvetted packages | Pure-Rust `CAS`-tracked importer (`ADR-0006`) |
| **Denial of Service** | Persona-theater chains multiply token burn | Adaptive typed DAG sizing for small tasks |
| **Elevation of Privilege** | Template skill asks host agent for unsafe ops | Enforce `Cedar` policy above all skill prose |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Heavy PRD forced on small fix | Slow turnaround and token waste | Low | Cost/stage alert | Route single-file edits through direct mode |
| Static checklist drifts from code | Stale QA sign-off | Medium | `egm-drift-report` check | Bind specs continuously to live symbols |
| Unpinned `npx` scaffold update | Unexpected repo template churn | Medium | Hash / lock mismatch | Pin imported templates via `CAS` hashes |
| Trademark reuse in preset | Legal / branding conflict | High | SPDX / legal review | Keep Sharbh branding strictly independent |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agile engineering teams, solo builders escaping unstructured prompting, and AI-enabled product leads working inside `Claude Code`, `Cursor`, `GitHub Copilot CLI`, `Codex`, and `Qwen Code`. |
| **Positioning & Messaging** | Structured, scale-adaptive agile delivery framework (*Clarify -> Plan -> Build & Verify -> Learn*) packaged as open `Agent Skills` (`v7.2.1`) with layered `TOML` overrides. |
| **Distribution & Acquisition Channels** | Viral GitHub repository (`bmad-code-org/BMAD-METHOD`, `57,108` stars, `v7.2.1`), `Node.js` `npx` installer CLI, `bmad-method.org` docs, and cross-agent `Agent Skills` adoption. |
| **Pricing, Packaging & Monetization** | Free open-source `MIT` templates (`GitHub API` reports `NOASSERTION` due to "BMad" trademark rules restricting commercial preset branding; `Undisclosed` paid training or services). |
| **Sales Motion & Adoption Loop** | Developers run the `npx` installer to scaffold `_bmad/custom/` and the `bmad` coordinator, then expand into optional `Toolsmith`, `Test Architect`, `Founder`, and `Creative` modules. |
| **Ecosystem, Partnerships & Moats** | Massive `57,108`-star community brand, native compatibility across `5` major coding CLIs/IDEs, and modular epic-sharding workflows. |
| **Retention, Expansion & Risks** | Multi-persona role-play chains inflate token costs on small fixes, advisory Markdown checklists drift from live code symbols, and `npx` scaffolding lacks execution sandboxes. |

### Sharbh Counter-GTM Playbook

* Displace persona-theater token burn and drifting Markdown checklists. Target teams running heavy agile ceremonies on routine bugfixes and single-file edits.
* Offer an opt-in pure-Rust importer reading Markdown/`TOML` presets into `.srx/config.toml` and `.agents/skills/` 6-runtime sync without `npx`. Compile workflows into `srx-flow` Task DAGs with `srx-index`, `egm-drift-report`, `srx-oracle`, `Cedar`, and `srx-audit.db` (`ADR-0006`, `ADR-0007`).
* Counter with deterministic verification and trademark cleanliness. Sharbh replaces advisory role-play prose with enforceable DAG gates and `MIT` presets free of "BMad" mark constraints.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clear, scale-adaptive agile progression (*Clarify -> Plan -> Build & Verify -> Learn*) prevents chaotic one-shot edits on complex greenfield features.
* `v7` layered `TOML` overrides (`_bmad/custom/`) and open `Agent Skills` adoption improve portability across coding agents.
* Sharding large epics into focused files cuts context overload during implementation.

### How Sharbh Outperforms or Uses It
* **Opt-in pure-Rust template importer:** Imports compatible Markdown/`TOML` workflow presets into `.srx/` and Sharbh's Task DAG IR under `CAS` hash tracking—zero Node.js `npx` installer required ([ADR-0006](../../adr/0006-transport.md)).
* **Typed DAG stages replacing persona theater:** Replaces verbose role-play prompts with concise typed stages (`Discover -> Spec -> Shard -> Implement -> Verify`), using fresh-context adversarial review passes and `srx-oracle` objective verification.
* **Live doc-to-code drift detection:** Replaces static QA checklists with continuous symbol-linked drift checks (`egm-drift-report`) inside `srx-verify` ([ADR-0007](../../adr/0007-sandbox.md)).
* **Clean branding boundary:** Never ships built-in Sharbh presets under the "BMad" trademark.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory multi-persona ceremony or heavy PRD workflow forced onto bugfixes or single-file edits.
* No unpinned `npx`/Node.js installers scaffolding template trees into user repos.
* No advisory Markdown checklists substituting for compiled DAG gates and automated `srx-oracle` checks.

---

## Primary Sources

* [bmad-code-org/BMAD-METHOD GitHub repository](https://github.com/bmad-code-org/BMAD-METHOD)
* [BMAD Method official documentation](https://bmad-method.org/)
* [bmad-code-org/BMAD-METHOD releases (v7.2.1)](https://github.com/bmad-code-org/BMAD-METHOD/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

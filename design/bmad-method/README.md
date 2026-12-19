# BMAD-Method

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Access & License:** Open-source, **MIT** *(with trademark guidelines governing use of the "BMad" name)*
* **Language / Stack:** Node.js installer + Markdown/YAML persona, checklist, and agile workflow definitions
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **BMAD-Method** (`bmad-code-org/BMAD-METHOD`)

---

## Core Concepts & Technical Mechanisms

BMAD-Method packages agile software delivery roles into versioned Markdown and YAML workflow templates that scale planning depth from lightweight task checklists up to full PRDs, architecture docs, and epics:

* **Role-persona library:** Defines distinct Analyst, PM, Architect, Developer, and QA personas, each paired with structured document templates and handoff checklists.
* **Artifact-chained agile phases:** Guides agents sequentially from discovery briefs -> PRD -> architecture spec -> sharded story files -> implementation -> QA checklists.
* **Scale-adaptive tracks:** Lets teams pick lighter templates for small enhancements versus full multi-persona tracks for greenfield systems.

---

## Architectural Trade-offs & Limitations

* **Heavy prompt & document overhead:** Switching across five simulated personas multiplies system-prompt tokens, context duplication, and latency on routine repository engineering.
* **Node.js installer friction:** Ships an external JS scaffolding CLI that writes large Markdown template trees into user repositories.
* **Waterfall drift & advisory gates:** Checklists rely on LLM adherence rather than programmatic validation; generated PRDs drift from code once implementation starts unless re-audited.
* **Trademark boundary:** MIT covers code/templates, but Sharbh must avoid branding its built-in workflow presets under the "BMad" mark.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clear separation of discovery, requirements, architecture, story sharding, and QA checklists gives teams a repeatable agile artifact chain.
* Sharding large architecture docs into per-story files reduces context overload during implementation.

### How Sharbh Outperforms or Uses It
* **Opt-in template importer behind `.ade/`:** Sharbh imports BMAD-style Markdown/YAML workflow templates as optional user-selected presets mapped into `.ade/` and the Rust Task DAG IR—never forcing heavyweight multi-persona ceremonies on bugfixes or single-file edits.
* **Zero persona theater overhead:** Replaces verbose role-play prompts with concise, typed DAG stage schemas (`Discover -> Spec -> Shard -> Implement -> Verify`), using fresh-context EGM Goldfish passes for adversarial QA and `ade-oracle` for objective verification.
* **Live doc-to-code drift detection:** Replaces static QA checklists with `ade-sf-worker`'s continuous `egm-drift-report` check linked to `ade-index-worker` symbols.
* **No Node.js installer:** Imports templates directly via pure-Rust file ingestion under CAS hash tracking.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never bakes rigid multi-persona role-play chains or mandatory PRD ceremony into Sharbh's core execution loop.
* Never invokes external Node.js installers (`npx`) to scaffold unpinned templates into user repositories.
* Never relies on Markdown checklists as a substitute for compiled DAG dependencies and automated `ade-oracle` checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

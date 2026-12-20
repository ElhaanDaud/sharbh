# OpenSpec

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [Fission-AI/OpenSpec](https://github.com/Fission-AI/OpenSpec)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **TypeScript / Node.js CLI** (`@fission-ai/openspec`) + Markdown/YAML delta-spec directory (`openspec/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenSpec** (`Fission-AI/OpenSpec`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Fission-AI/OpenSpec` | SPDX `MIT` | release `v2.4.1` | stars `77,450` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenSpec (`Fission-AI/OpenSpec`, `v2.4.1`) targets **brownfield repositories** with lightweight **delta specification tracking** stored under `openspec/` so features record concise requirement changes instead of rewriting giant system specs.

* **Canonical source-of-truth specs (`openspec/specs/`):** Stores active, verified system behavior blueprints across repository modules.
* **Per-change delta folders (`openspec/changes/<name>/`):** Scaffolds `proposal.md` (why/what), `specs/` (`ADDED`/`MODIFIED`/`REMOVED` deltas), `design.md` (technical approach), and `tasks.md` (checklist).
* **v2.4 Presets (`openspec preset`):** Shares standard schemas, context files, rules, and actions cleanly across multiple team repositories.
* **v2.4 Dedicated Store Checkouts (`openspec store`):** Separates planning artifacts into isolated checkouts so parallel agent sessions avoid colliding on shared planning files.
* **Core CLI command suite:** Provides `init`, `update`, `new`, `status`, `validate`, `list`, `show`, `view` (terminal dashboard), `archive`, `store`, and `preset`.
* **Five-step agent skill loop:** Ships `/openspec-explore` -> `/openspec-propose` -> `/openspec-apply-change` -> `/openspec-verify-change` -> `/openspec-archive-change`.
* **Atomic-intent archival (`openspec archive`):** Moves completed changes to `openspec/changes/archive/` and folds delta clauses back into `openspec/specs/`.
* **Broad multi-editor compatibility:** Installs skill definitions across `Claude Code`, `Cursor`, `GitHub Copilot`, `Gemini CLI`, and `Zed`.
* **Minimal per-change prompt footprint:** Feeds agents only active proposal deltas instead of bloating context windows with historical drafts.
* **NPM global distribution:** Ships via `npm install -g @fission-ai/openspec@latest` under permissive `MIT` licensing.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Node.js CLI (`openspec init`, `new`, `validate`, `archive`, `store`, `preset`). |
| TUI | Dashboard (`view`) | Built-in terminal status viewer launched by `openspec view`. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Skill / plugin | Installs slash-command skills into `Claude Code`, `Cursor`, `Copilot`, `Gemini CLI`, `Zed`. |
| Web | Docs only | Documentation site (`openspec.dev`); no hosted cloud IDE. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **CLI commands:** `init`, `update`, `new <change>`, `status`, `validate`, `list`, `show`, `view`, `archive <change>`, `store`, and `preset`.
* **Agent skills:** `/openspec-explore`, `/openspec-propose`, `/openspec-apply-change`, `/openspec-verify-change`, `/openspec-archive-change`.
* **Install channel:** `npm install -g @fission-ai/openspec@latest`; stores artifacts under `openspec/specs/` and `openspec/changes/`.

---

## Architecture

```mermaid
flowchart LR
    Explore["/openspec-explore"] --> Propose["openspec new (proposal / specs / design / tasks)"]
    Propose --> Apply["/openspec-apply-change"]
    Apply --> Verify["/openspec-verify-change + openspec validate"]
    Verify --> Archive["openspec archive"]
    Archive --> Specs["openspec/specs/ (Canonical Source)"]
    Archive --> Hist["openspec/changes/archive/"]
```

---

## Release Notes and Feature Evolution

* **`v2.4.1` (`pushed 2026-12-19`, `77,450` stars, `MIT`):** Introduces `openspec preset` cross-repo schema sharing and `openspec store` dedicated planning checkouts atop `openspec/specs/` and per-change `openspec/changes/<name>/` delta folders.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Path / Skill | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **CLI lifecycle** | `init`, `update`, `new`, `status`, `validate`, `list`, `show`, `view`, `archive` | Scaffolds, checks, views, and archives delta folders | Pure-Rust `srx-flow` importer |
| **Multi-repo features** | `openspec preset`, `openspec store` | Shares schemas or isolates planning checkouts | Repo-coupled `ChangeId` specs |
| **Delta directory layout** | `openspec/changes/<name>/` | `proposal.md`, `specs/` (`ADDED`/`MODIFIED`/`REMOVED`), `design.md`, `tasks.md` | Atomic Refinery spec folding |
| **Five agent skills** | `/openspec-explore`, `/openspec-propose`, `/openspec-apply-change`, `/openspec-verify-change`, `/openspec-archive-change` | Drives end-to-end brownfield change workflow | Canonical `.agents/` doors |
| **Package install** | `npm install -g @fission-ai/openspec@latest` | Global Node.js CLI distribution | Zero-Node native `srx` binary |

---

## Developer Workflow Analysis

1. **Explore and propose:** Developer runs `/openspec-explore` and `openspec new` to draft `proposal.md`, delta `specs/`, `design.md`, and `tasks.md`.
2. **Apply change:** Agent executes `/openspec-apply-change` against minimal active delta files instead of full historical specs.
3. **Validate and view:** Developer runs `openspec validate` and the `openspec view` terminal dashboard to check progress.
4. **Archive delta:** Developer runs `openspec archive` to move completed work into `archive/` and fold deltas into `openspec/specs/`.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v2.4.1` holds `77,450` GitHub stars with daily-active commits pushed `2026-12-19`.
* **Workflow artifact count:** Each change scaffolds `4` structured items (`proposal.md`, `specs/`, `design.md`, `tasks.md`).
* **Measured drift benchmarks:** Upstream publishes no quantitative spec-drift rate or parallel-branch conflict metrics across large monorepos (`unmeasured` manual-archival drift rate).

---

## Architectural Trade-offs, Security & User Pain Points

* **Manual archival discipline:** Code PRs routinely merge while delta specs sit unarchived or conflict silently across parallel branches unless VCS gates enforce folding.
* **No symbol-level AST grounding:** Markdown prose clauses lack automatic bindings to exact Rust traits, AST symbols, or test IDs—allowing specs to drift silently during refactors.
* **Prompt-only task enforcement:** `tasks.md` checkboxes cannot enforce isolated CoW worktrees, ACID file leases, or `srx-oracle` verification receipts.
* **Node.js CLI wrapper overhead:** Requires installing and updating `@fission-ai/openspec` via npm solely to manage Markdown delta directories.
* **Store-checkout fragmentation:** External `openspec store` checkouts split specs away from atomic code commits inside the target repo.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Best-in-class brownfield delta-spec model (`ADDED` / `MODIFIED` / `REMOVED`), clean `v2.4` `preset` sharing, and compact diffable Markdown proposals.

### How Sharbh Outperforms or Uses It

* **Native Rust importer + atomic Refinery folding (`Supersede`):** Parses `proposal.md`, `spec.md` deltas, and `tasks.md` natively inside Sharbh's `MIT` core—zero Node/npm dependency.
* **VCS-coupled archival:** Ties delta-spec folding directly to **Refinery** merges and immutable `ChangeId` provenance—if code lands, the spec folds in the same transaction; if reverted, canonical specs remain clean.
* **Symbol-grounded drift checks:** Binds requirement IDs to `srx-oracle` holdout tests and `srx-index` symbols so `egm-drift-report` flags unimplemented clauses immediately.

### Structural Weaknesses Sharbh Refuses to Inherit

* Relying on manual developer/agent discipline to archive delta specs after merging code.
* Decoupling specification deltas from atomic `ChangeId` commits and test receipts.
* Requiring an external Node.js CLI solely to scaffold Markdown delta directories.

---

## Primary Sources

* [Fission-AI/OpenSpec GitHub repository](https://github.com/Fission-AI/OpenSpec)
* [OpenSpec official website and CLI docs](https://openspec.dev)
* [OpenSpec v2.4.1 releases](https://github.com/Fission-AI/OpenSpec/releases)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Superpowers Dossier](../superpowers/README.md)
* [Traycer Dossier](../traycer/README.md)
* [Design Directory Index](../README.md)

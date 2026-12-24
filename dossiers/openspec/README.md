# OpenSpec

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [Fission-AI/OpenSpec](https://github.com/Fission-AI/OpenSpec)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **TypeScript / Node.js CLI** (`@fission-ai/openspec`) + Markdown/YAML delta-spec directory (`openspec/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenSpec** (`Fission-AI/OpenSpec`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Fission-AI/OpenSpec` | SPDX `MIT` | release `v2.4.1` | stars `77,518` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## SWOT Analysis

* **Strengths:** Clean brownfield `ADDED`/`MODIFIED`/`REMOVED` delta-spec model, `v2.4` `preset` sharing, `openspec view` terminal dashboard, multi-editor skills, `MIT`, and `77,450` stars (`v2.4.1`).
* **Weaknesses:** Relies on manual archival discipline; lacks AST/symbol grounding; flat `tasks.md` cannot lock parallel worktrees; requires `Node.js`/npm CLI.
* **Opportunities:** VCS-coupled delta folding inside Refinery and `ChangeId` provenance eliminate stale unarchived specs ([ADR-0002](../../adr/0002-crdt.md), [ADR-0006](../../adr/0006-transport.md)).
* **Threats:** External `openspec store` checkouts split planning history away from atomic code commits inside target repos.

---

## Competitive Positioning and TCO

| Dimension | OpenSpec (`v2.4.1`) | Sharbh `srx-flow` + Refinery |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Idle footprint | `Node.js` CLI (`@fission-ai/openspec`) | Pure-Rust `srx` binary |
| Delta archival | Manual `openspec archive` | Atomic Refinery merge fold (`ADR-0002`) |
| Drift detection | Markdown prose only | `srx-index` symbols + `egm-drift-report` |
| Parallel execution | External `openspec store` checkout | CoW worktrees + SQLite leases |
| Task enforcement | Prompt `tasks.md` checklist | Compiled Task DAG + `srx-oracle` |

* **Operational TCO:** Folding specs atomically on merge removes manual reconciliation work and cuts stale-spec bugs across parallel branches.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Brownfield engineer:** Wants compact delta proposals (`proposal.md`, `specs/`, `design.md`, `tasks.md`) instead of rewriting giant system specs.
* **Team lead:** Wants shared schemas (`preset`) folded atomically when pull requests land or revert.
* **Parallel agent operator:** Wants isolated spec state that stays tied to exact code commits and test receipts.
* **Switching costs:** Low; Sharbh's native Rust importer parses `openspec/` folders cleanly with zero `Node.js` lock-in.

---

## STRIDE Threat Model

| Category | Risk in OpenSpec (`v2.4.1`) | Mitigation in Sharbh (`srx-flow` / `ADR-0002`) |
| --- | --- | --- |
| **Spoofing** | External `store` checkout diverges from repo tip | Bind spec state to `ChangeId` inside target repo |
| **Tampering** | Code merges while delta spec stays unarchived | Atomic Refinery fold commits code and spec together |
| **Repudiation** | Missing proof linking clause to test receipt | Attach `srx-oracle` receipt hashes to `ChangeId` |
| **Information Disclosure** | Global `npm` CLI widens JS dependency surface | Pure-Rust zero-Node importer (`ADR-0006`) |
| **Denial of Service** | Parallel delta conflicts stall manual archival | CoW worktree isolation + sequential Refinery |
| **Elevation of Privilege** | Unchecked `tasks.md` marks unverified work done | Enforce oracle and policy checks before fold |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Merged PR forgets `openspec archive` | Canonical spec drifts from code | High | `egm-drift-report` mismatch | Fold deltas atomically in Refinery (`ADR-0002`) |
| Refactor renames referenced API | Silent prose clause rot | Medium | Symbol lookup miss | Bind clauses to `srx-index` symbols |
| Parallel branches edit same delta | Merge conflict during archival | Medium | Git conflict on `specs/` | Sequential Refinery landing queue |
| `store` checkout lags code revert | Ghost requirement remains | Medium | `ChangeId` mismatch | Revert delta and code in same transaction |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Brownfield software engineers, team leads, and parallel agent operators replacing heavyweight greenfield PRDs with compact delta specs. |
| **Positioning & Messaging** | Lightweight `MIT` Node.js CLI (`v2.4.1`, `77,518` stars) structuring brownfield changes under `openspec/changes/` (`ADDED`/`MODIFIED`/`REMOVED`) and `openspec preset`. |
| **Distribution & Acquisition Channels** | GitHub (`Fission-AI/OpenSpec`), `openspec.dev`, global npm installs (`@fission-ai/openspec@latest`), and slash-command skills for `Claude Code`, `Cursor`, `Copilot`, `Gemini CLI`, and `Zed`. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source CLI and skill templates; commercial enterprise support or revenue remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developers run `openspec init`, adopt the five-step `/openspec-explore` to `/openspec-archive-change` loop, and share `v2.4` `preset` schemas across repos. |
| **Ecosystem, Partnerships & Moats** | Cross-editor skill portability, `openspec view` TUI dashboard, and low-token per-change delta folders drive massive brownfield adoption. |
| **Retention, Expansion & Risks** | Unarchived PR spec drift (`unmeasured` rate), zero AST/symbol grounding, flat `tasks.md` without worktree locks, Node.js overhead, and split `openspec store` checkouts hurt reliability. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target brownfield teams suffering stale unarchived `openspec/changes/` specs after PR merges or symbol drift during codebase refactors.
* **Migration and proof-of-value:** Parse existing `openspec/` folders (`proposal.md`, `spec.md`, `tasks.md`) natively inside pure-Rust `srx-flow` with zero Node.js, binding deltas to `ChangeId` atomic Refinery folds, `srx-index` symbols, `srx-oracle` holdouts, and `egm-drift-report` (`ADR-0002`, `ADR-0006`).
* **Counter-messaging:** Keep compact brownfield delta workflows while folding specs atomically inside the exact code commit transaction so specs never lag merged or reverted branches.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Focused brownfield delta-spec model (`ADDED` / `MODIFIED` / `REMOVED`), clean `v2.4` `preset` sharing, and compact diffable Markdown proposals.

### How Sharbh Outperforms or Uses It

* **Native Rust importer + atomic Refinery folding (`Supersede`):** Parses `proposal.md`, `spec.md` deltas, and `tasks.md` natively inside Sharbh's `Apache-2.0` core—zero Node/npm dependency ([ADR-0006](../../adr/0006-transport.md)).
* **VCS-coupled archival:** Ties delta-spec folding directly to **Refinery** merges and immutable `ChangeId` provenance—if code lands, the spec folds in the same transaction; if reverted, canonical specs remain clean ([ADR-0002](../../adr/0002-crdt.md)).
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

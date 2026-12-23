# CodeMachine CLI

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [moazbuilds/CodeMachine-CLI](https://github.com/moazbuilds/CodeMachine-CLI) | [codemachine.co](https://codemachine.co/)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript / Bun** multi-agent workflow orchestrator (`bun.lock`, `config/`, `prompts/`, `templates/`, `docker/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **CodeMachine CLI** (`moazbuilds/CodeMachine-CLI`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `moazbuilds/CodeMachine-CLI` | SPDX `Apache-2.0` | release `v0.8.0` | stars `2,520` | pushed `2026-02-25` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs repeatable, long-running multi-agent workflows from the terminal (`bin/`, `src/`). |
| **TUI** | Partial | Terminal workflow control and monitoring without a full pane multiplexer. |
| **Desktop GUI** | None | CLI-first workflow orchestrator. |
| **IDE** | None | No built-in editor or IDE extension. |
| **Web** | None | No browser workbench documented in the root README. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Template and prompt layout:** Centralizes workflow definitions across `config/`, `prompts/`, and `templates/` directories.
* **Container packaging:** Ships a `docker/` directory for reproducible workflow execution environments.
* **Telemetry plan artifact:** Repository root includes `TELEMETRY_MIGRATION_PHASE_PLAN.md` tracking instrumentation changes.

---

## Core Concepts and Technical Mechanisms

* **Repeatable multi-step orchestration:** CodeMachine sequences external coding CLIs into deterministic extended engineering pipelines instead of single ad-hoc prompts.
* **Bun and TypeScript runtime:** Source trees under `bin/` and `src/` execute on `Bun` and `TypeScript` pinned by `bun.lock`, `bunfig.toml`, `tsconfig.json`, and `eslint.config.js`.
* **Multi-engine CLI dispatch:** Command `codemachine` routes workflow stages across external engines such as `Claude Code`, `Codex`, and `opencode` via `--engine`.
* **Centralized context directories:** Separating `config/`, `prompts/`, and `templates/` controls exact prompt inputs and rules passed to each stage.
* **Template-driven workflow specs:** Built-in scaffolding templates such as `specification.md` and `workflow.md` standardize task validation formats and repeatable step definitions.
* **Parallel stage execution:** The orchestrator dispatches independent workflow stages simultaneously and pipes serialized task outputs across subsequent agent steps.
* **Autonomous controller and steering:** A controller agent coordinates step handoffs while interactive prefixes let operators pause, resume, and steer active runs.
* **Configurable loops and fallbacks:** Configuration rules define iterative test-fix loop triggers and fallback agents when a primary engine stalls or times out.
* **Local XDG state directory:** Session history and engine settings persist under `~/.codemachine/` for resumable multi-step execution inside host terminals.
* **Containerized execution and telemetry:** Repository directories include `docker/` for reproducible container runs alongside `TELEMETRY_MIGRATION_PHASE_PLAN.md` for instrumentation updates.
* **Open `Apache-2.0` distribution (`v0.8.0`):** Release `v0.8.0` on `codemachine.co` packages the workflow orchestrator under `Apache-2.0` terms.

```mermaid
flowchart LR
    Cfg["config/ + prompts/ + templates/"] --> Orch["CodeMachine CLI (Bun / TS)"]
    Orch --> P1["Parallel Agent Stage A"]
    Orch --> P2["Parallel Agent Stage B"]
    P1 --> Comm["Inter-Agent Handoff & Context Control"]
    P2 --> Comm
    Comm --> Out["Repeatable Workflow Output"]
```

---

## Release Notes and Feature Evolution

* **`v0.8.0` (`2026-02-02`, pushed `2026-02-25`, `2,520` stars, `230` forks, `Apache-2.0`):** Active multi-agent workflow orchestrator built on Bun/TypeScript with parallel stage execution, inter-agent communication, centralized prompt/template context control, and Docker support.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration root:** Stores workflow configuration under `config/` with reusable prompt specs in `prompts/` and `templates/`.
* **Runtime lockfile:** Targets Bun via `bun.lock` and `bunfig.toml` alongside TypeScript (`tsconfig.json`, `eslint.config.js`).
* **Container setup:** Uses optional `docker/` definitions for isolated execution.

---

## Developer Workflow Analysis

1. **Install CLI:** Operator installs CodeMachine CLI on a Bun/Node-capable machine or Docker environment.
2. **Define workflow:** Developer composes step prompts, templates, and agent roles under `config/`, `prompts/`, and `templates/`.
3. **Run parallel stages:** Orchestrator executes assigned coding agents in parallel and passes narrowed context between steps.
4. **Inspect outcomes:** Developer reviews generated code and logs produced across the repeatable workflow.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Bun/TypeScript runtime orchestrating external agent subprocesses).
* **GitHub traction:** `2,520` stars and `230` forks on `moazbuilds/CodeMachine-CLI` (`Apache-2.0`), release `v0.8.0`.

---

## Security Posture, CVEs, and User Pain Points

* **External agent inheritance:** Delegating workflow steps to external coding CLIs inherits each child binary's sandbox, credential, and ToS posture.
* **Slowing commit cadence:** Last push recorded `2026-02-25`, risking drift against newer `MCP`/`ACP` protocol revisions.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Requires Bun runtime setup, lacks native CoW Git worktree merge queues, and provides no GUI diff review surface.

---

## Architectural Trade-offs and Limitations

* **Bun wrapper vs native daemon:** Adds JS runtime overhead and lacks a single pure-Rust control plane (`srxd`).
* **No built-in `Refinery` or `Blind Oracle`:** Coordinates prompt handoffs without deterministic CI gate promotion or cryptographic approval receipts.
* **Single CLI surface:** Offers no Desktop GUI, native editor, Web dashboard, or Mobile approval surface.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` workflow abstraction, centralized `prompts/`/`templates/` context engineering, parallel stage execution, and `2,520` stars (`v0.8.0`).
* **Weaknesses:** Bun/TS runtime, slowing 2026 maintenance (`2026-02-25`), no CoW Git worktree isolation, and no GUI or `Refinery` merge queue.
* **Opportunities:** Validates step-scoped context engineering and repeatable multi-agent DAG templates inside `srx-kernel` (`ADR-0005`).
* **Threats:** Orchestrators built purely over external CLIs lose differentiation as native multi-agent ADEs bundle scheduling, sandboxing, and review directly.

---

## Competitive Positioning and TCO

| Dimension | CodeMachine CLI (`v0.8.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Orchestrator runtime | TypeScript / Bun | Pure Rust (`srx-kernel` + `srxd`) |
| Step isolation | Optional `docker/` | CoW Git worktrees + `Landlock`/`Seatbelt` |
| Context handoff | Centralized `prompts/` + `templates/` | Scoped DAG step envelopes + `CAS` |
| Verification gate | Prompt-level review | `Refinery` CI gate + `Blind Oracle` |
| Surface parity | CLI / TUI only | CLI, TUI, Desktop, IDE, Web, Mobile |

* **Operational TCO:** Native Rust DAG scheduling removes Bun overhead and cuts failed handoffs through deterministic step contracts.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Workflow architect:** Wants repeatable, version-controlled multi-agent pipelines instead of manual copy-paste prompting.
* **Platform engineer:** Wants strict control over which prompt and context files each agent step receives.
* **Team lead:** Wants parallel execution backed by real worktree isolation and auditable merge gates.
* **Switching costs:** Low; Markdown prompt templates migrate cleanly into Sharbh workflow definitions.

---

## STRIDE Threat Model

| Category | Risk in CodeMachine CLI (`v0.8.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | External CLI impersonation or path drift | Verified first-party `srx-agent` + pinned `ACP` |
| **Tampering** | Untrusted repo alters `prompts/` or `templates/` | Repo-vs-user trust gate on workflow specs |
| **Repudiation** | Missing signed trail for agent handoffs | Immutable `srx-audit.db` wave lineage |
| **Information Disclosure** | Context templates leak secrets across stages | `ByoProxyInjected` + secret redaction |
| **Denial of Service** | Parallel stages spawn runaway token burn | Per-wave token and concurrency budgets |
| **Elevation of Privilege** | Child agent writes outside assigned files | Default-deny CoW worktree + `Cedar` policy |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Parallel agents edit same file | Merge conflicts or lost edits | High | Dirty tree collision | Isolate each agent in a CoW worktree |
| Stale prompt template drops constraint | Silent quality regression | Medium | Workflow schema validation | Pin versioned contracts + `Blind Oracle` |
| Slow upstream maintenance | Unpatched dependency risk | Low | Refresh staleness check | Implement workflows natively in Rust |
| Runaway retry loop in stage | Unexpected API spend | High | Budget watermark alert | Hard retry/cost caps inside `srx-kernel` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Workflow architects and platform engineers who sequence external coding CLIs into repeatable, version-controlled multi-stage pipelines. |
| **Positioning & Messaging** | Bun/TypeScript orchestrator turns ad-hoc prompts into repeatable parallel stages with centralized `config/`, `prompts/`, and `templates/` context control. |
| **Distribution & Acquisition Channels** | Open-source `Apache-2.0` GitHub repo (`2,520` stars, `230` forks, `v0.8.0`), `codemachine.co`, and `docker/` container templates. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` CLI (`$0`); operators bring Bun, optional Docker environments, and external agent API subscriptions (`Undisclosed` commercial plans). |
| **Sales Motion & Adoption Loop** | Architects clone the repo, define scoped `prompts/` and `templates/` stages, and standardize repeatable multi-agent pipelines across teams. |
| **Ecosystem, Partnerships & Moats** | Clean `config/`/`prompts/`/`templates/` separation and Docker configs ease repeatable handoffs across external coding CLIs. |
| **Retention, Expansion & Risks** | Versioned pipeline folders retain teams; slowing commits (`2026-02-25`), shared-tree edit collisions, and Bun setup friction push migration. |

### Sharbh Counter-GTM Playbook

* Displace `CodeMachine CLI` where parallel stages collide on one working tree, upstream cadence stalls (`2026-02-25`), and Bun lacks GUI observability.
* Migrate `prompts/` and `templates/` pipelines into `MIT` `srx-kernel` DAGs inside `srxd` (`ADR-0001`, `ADR-0005`) with `srx-vcs` CoW worktrees and `Refinery` + `Blind Oracle` (`ADR-0007`, `ADR-0008`).
* Deliver step-scoped `CAS` context envelopes, `ByoProxyInjected` secrets, `srx-audit.db` wave receipts, and full six-surface state tracking without Bun wrappers.

---

## How Sharbh Surpasses or Uses This

### What Makes CodeMachine CLI Effective Today

* Turns ad-hoc coding-agent prompts into repeatable, versioned multi-agent workflows with parallel execution and centralized context control (`prompts/`, `templates/`, `config/`).
* Uses clean `Apache-2.0` licensing with optional Docker support (`2,520` stars).

### How Sharbh Outperforms or Uses It

* **Native Rust `srx-kernel` DAGs:** Replaces Bun-wrapped CLI orchestration with deterministic, budget-bounded parallel stages inside `srxd` (`ADR-0001`, `ADR-0005`).
* **CoW worktree isolation and `Refinery`:** Isolates every parallel stage on its own worktree and validates outputs through CI gates plus sealed `Blind Oracle` checks (`ADR-0007`, `ADR-0008`).
* **Full six-surface observability:** Tracks stage state across CLI, TUI, Desktop, IDE, Web, and Mobile under pure `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Orchestrating un-isolated parallel agents against one shared working tree.
* Depending on Bun/TypeScript wrappers over third-party CLIs as the primary runtime.
* Lacking cryptographic audit receipts or deterministic merge verification.

---

## Primary Sources

* [moazbuilds/CodeMachine-CLI Repository (Apache-2.0)](https://github.com/moazbuilds/CodeMachine-CLI)
* [CodeMachine Official Site](https://codemachine.co/)
* [moazbuilds/CodeMachine-CLI Releases](https://github.com/moazbuilds/CodeMachine-CLI/releases)

---

## Cross-References

* [Archon Dossier](../archon/README.md)
* [Bernstein Dossier](../bernstein/README.md)
* [Fleet Swarms Cluster](../fleet-swarms/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

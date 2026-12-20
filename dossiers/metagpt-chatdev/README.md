# MetaGPT / ChatDev

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [FoundationAgents/MetaGPT](https://github.com/FoundationAgents/MetaGPT) (companion: [OpenBMB/ChatDev](https://github.com/OpenBMB/ChatDev))
* **Access & License:** Open-source — **MetaGPT `MIT`**; **ChatDev `Apache-2.0`**
* **Language / Stack:** **Python** multi-agent SOP simulation frameworks (`Role`, `Action`, `Team`, `Environment`, `AFlow` workflow generation)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **MetaGPT / ChatDev** (`FoundationAgents/MetaGPT`, `OpenBMB/ChatDev`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `FoundationAgents/MetaGPT` | SPDX `MIT` | release `v0.8.1` | stars `71,813` | pushed `2026-01-21` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

MetaGPT and ChatDev pioneered role-playing multi-agent **Python** frameworks that simulate an entire software company (PM, Architect, Engineer, QA) through **Standard Operating Procedures (`SOPs`)** or phase-gated chat chains.

* **`Code = SOP(Team)` paradigm (MetaGPT):** Mandates structured intermediate artifacts (PRDs, data flows, API specs, sequence diagrams) rather than free-form chat to curb drift.
* **Publish-subscribe `Environment` pool:** Roles observe shared messages via `_watch([...])` subscriptions and trigger bound `Action` classes asynchronously.
* **Core Python class hierarchy:** Separates `Action` (`_aask`), `Role` (`_observe` / `set_actions`), `Team` (`hire`, `invest`, `run_project`), and shared memory pools.
* **Budget cap helper (`team.invest`):** Accepts a dollar investment limit (e.g., `investment=3.0`) inside simulation runs to cap API spend.
* **ChatDev Chat Chain phases:** Splits greenfield synthesis sequentially into `Designing`, `Coding`, `Testing`, and `Documenting` dialogue checkpoints.
* **Role-playing persona prompts:** Initializes `CEO`, `CTO`, `Programmer`, and `Reviewer` agents with explicit constraints and background instructions.
* **Self-correction traceback loops:** Feeds execution tracebacks from `QAEngineer` or `Tester` back upstream to `Engineer` for iterative code rewrites.
* **Dynamic workflow evolution (`AFlow` / `MGX`):** Later FoundationAgents iterations shifted from rigid waterfall scripts toward LLM-generated workflow graphs and natural-language app builders.
* **Greenfield batch orientation:** Optimizes for generating small standalone apps from a single prompt idea rather than surgical patches in large monorepos.
* **Zero native ADE/VCS primitives:** Ships no incremental `tree-sitter` indexing, CoW Git worktrees, LSP diagnostics, or `Cedar` sandbox isolation.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Python scripts and CLI runners executing batch project simulations. |
| TUI | Not shipped | Plain stdout simulation logs. |
| Desktop GUI | Not shipped | No native desktop ADE. |
| IDE | Not shipped | No VS Code, JetBrains, or native editor integration. |
| Web | SaaS spin-off (`MGX`) | Separate web natural-language app platform outside local ADE workflows. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Config file (`config2.yaml`):** Configures LLM providers, API keys, and proxy URLs inside `~/.metagpt/config2.yaml`.
* **Budget knob:** `team.invest(investment=<usd>)` bounds simulation spend in MetaGPT scripts.
* **Research ecosystem:** Widely referenced alongside `LangGraph`, `CrewAI`, and `AFlow` in multi-agent benchmark papers.

---

## Architecture

```mermaid
flowchart LR
    Idea["Single-Prompt Project Idea"] --> Env["MetaGPT Environment (Pub/Sub Pool)"]
    Env --> PM["ProductManager (PRD Action)"]
    PM --> Arch["Architect (API & Sequence Specs)"]
    Arch --> Eng["Engineer (Code Generation)"]
    Eng --> QA["QaEngineer (Traceback Feedback Loop)"]
    QA -. "Rework on Failure" .-> Eng
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** `FoundationAgents/MetaGPT` `v0.8.1` holds `71,813` GitHub stars (last pushed `2026-01-21`, nearly 11 months without active release push).
* **Measured ADE benchmarks:** Upstream evaluates greenfield synthetic datasets rather than large-monorepo edit latency, idle RSS, or rebase-safe merge quality (`unmeasured` brownfield engineering performance).
* **Token overhead:** Multi-role waterfall dialogue multiplies input/output token counts relative to single-loop tool-calling agents backed by compiler checks.

---

## Architectural Trade-offs, Security & User Pain Points

* **Rigid waterfall batch model:** Poor fit for brownfield debugging, multi-branch refactoring, and interactive diff review inside existing codebases.
* **High persona token tax:** Conversational role-play (`CEO` <-> `CTO` <-> `Programmer`) burns context and tokens with lower signal than direct LSP/compiler/test tool loops.
* **Python runtime & dependency sprawl:** Pulls heavy Python async stacks disconnected from pure-Rust `srxd` and OS sandboxes.
* **Stalling core release cadence:** Last push `2026-01-21` signals focus shifting away from the core `v0.8.1` OSS framework toward commercial `MGX` products.
* **Weak execution isolation:** Generated Python code executes locally unless operators configure external Docker sandboxes manually.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Early academic proof points confirming structured artifact handoffs (specs, API contracts, diagrams) beat unguided single-prompt greenfield generation.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes MetaGPT and ChatDev completely from its `MIT` core workspace and runtime dependencies.
* **Iterative brownfield verification:** Replaces waterfall chat-chains with CoW Git worktrees (`srx-vcs`), typed Task DAG IR (`srx-kernel`), live LSP/`SCIP` context, and blind `srx-oracle` verification loops.
* **Bounded cost enforcement:** Enforces `5` persistent SQLite circuit breakers directly inside `srx-kernel.db` rather than soft Python `invest()` helpers.

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding Python role-play chat-chain simulators inside interactive coding workflows.
* Spending tokens on simulated corporate personas instead of deterministic compiler, AST, and test feedback.

---

## Primary Sources

* [FoundationAgents/MetaGPT GitHub repository](https://github.com/FoundationAgents/MetaGPT)
* [OpenBMB/ChatDev GitHub repository](https://github.com/OpenBMB/ChatDev)
* [MetaGPT paper: Meta Programming for A Multi-Agent Collaborative Framework (arXiv)](https://arxiv.org/abs/2308.00352)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

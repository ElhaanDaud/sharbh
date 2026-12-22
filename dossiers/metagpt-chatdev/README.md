# MetaGPT / ChatDev

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [FoundationAgents/MetaGPT](https://github.com/FoundationAgents/MetaGPT) (companion: [OpenBMB/ChatDev](https://github.com/OpenBMB/ChatDev))
* **Access & License:** Open-source — **MetaGPT `MIT`**; **ChatDev `Apache-2.0`**
* **Language / Stack:** **Python** multi-agent SOP simulation frameworks (`Role`, `Action`, `Team`, `Environment`, `AFlow` workflow generation)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **MetaGPT / ChatDev** (`FoundationAgents/MetaGPT`, `OpenBMB/ChatDev`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `FoundationAgents/MetaGPT` | SPDX `MIT` | release `v0.8.1` | stars `71,829` | pushed `2026-01-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Python scripts and CLI runners execute batch project simulations. |
| **TUI** | None | Plain stdout simulation logs only. |
| **Desktop GUI** | None | No native desktop ADE. |
| **IDE** | None | No VS Code, JetBrains, or native editor integration. |
| **Web** | Partial | Separate `MGX` SaaS natural-language app builder outside local ADE workflows. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config file (`config2.yaml`):** Configures LLM providers, API keys, and proxy URLs inside `~/.metagpt/config2.yaml`.
* **Budget knob:** `team.invest(investment=<usd>)` bounds simulation spend in MetaGPT scripts.
* **Research ecosystem:** Referenced alongside `LangGraph`, `CrewAI`, and `AFlow` in multi-agent benchmark papers ([arXiv:2308.00352](https://arxiv.org/abs/2308.00352)).

---

## Core Concepts & Technical Mechanisms

MetaGPT and ChatDev simulate a software company (PM, Architect, Engineer, QA) in **Python** through **Standard Operating Procedures (`SOPs`)** or phase-gated chat chains for greenfield batch generation.

* **`Code = SOP(Team)` paradigm (MetaGPT):** Requires structured intermediate artifacts (PRDs, data flows, API specs, sequence diagrams) rather than free-form chat to reduce drift.
* **Publish-subscribe `Environment` pool:** Roles observe shared messages via `_watch([...])` subscriptions and trigger bound `Action` classes asynchronously.
* **Core Python class hierarchy:** Separates `Action` (`_aask`), `Role` (`_observe` / `set_actions`), `Team` (`hire`, `invest`, `run_project`), and shared memory pools.
* **Budget cap helper (`team.invest`):** Accepts a dollar investment limit (for example, `investment=3.0`) inside simulation runs to cap API spend.
* **ChatDev Chat Chain phases:** Splits greenfield synthesis sequentially into `Designing`, `Coding`, `Testing`, and `Documenting` dialogue checkpoints.
* **Role-playing persona prompts:** Initializes `CEO`, `CTO`, `Programmer`, and `Reviewer` agents with explicit constraints and background instructions.
* **Self-correction traceback loops:** Sends execution tracebacks from `QAEngineer` or `Tester` back upstream to `Engineer` for iterative code rewrites.
* **Dynamic workflow shift (`AFlow` / `MGX`):** Later FoundationAgents work moved from rigid waterfall scripts toward LLM-generated workflow graphs and SaaS app builders.
* **Greenfield batch orientation:** Optimizes for small standalone apps from one prompt idea rather than surgical patches in large monorepos.
* **Zero native ADE/VCS primitives:** Ships no incremental `tree-sitter` indexing, CoW Git worktrees, `LSP` diagnostics, or `Cedar` sandbox isolation.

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

## Release Notes and Feature Evolution

* **Paper & early wave ([arXiv:2308.00352](https://arxiv.org/abs/2308.00352)):** Established structured SOP artifact handoffs across simulated software roles.
* **`v0.8.1` (`71,813` stars, pushed `2026-01-21`):** Nearly 11 months without active release push on the core `MIT` OSS framework as of `2026-12-20`.
* **Commercial pivot (`MGX` / `AFlow`):** Focus shifted away from interactive OSS framework maintenance toward workflow research and the separate `MGX` web platform.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / API | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `~/.metagpt/config2.yaml` | Config | Provider keys, models, proxy URLs | `.srx/` config + OS keychain |
| `team.invest(investment=...)` | Budget | Soft Python USD spend limit | `5` persistent SQLite circuit breakers |
| `_watch([...])` | Pub/Sub | Role subscription to message types | Typed Task DAG IR (`srx-kernel`) |
| `Action` / `Role` / `Team` | Framework | Python persona simulation classes | Sandboxed `srx-agent` tool workers |
| `Designing`..`Documenting` | ChatDev | Sequential waterfall chat phases | CoW worktree + `srx-oracle` loop |

---

## Developer Workflow Analysis

1. **Setup:** User configures API keys in `~/.metagpt/config2.yaml` and installs heavy Python async dependencies.
2. **Batch run:** Operator supplies a greenfield app prompt and a `team.invest` dollar budget.
3. **Simulated waterfall:** Persona roles emit PRDs, specs, code, and tracebacks in sequential chat loops with high token spend.
4. **Sharbh approach:** Replaces role-play chat chains with CoW Git worktrees (`srx-vcs`), typed Task DAG IR (`srx-kernel`), live `LSP`/`SCIP` context, and blind `srx-oracle` checks.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** `FoundationAgents/MetaGPT` `v0.8.1` holds `71,813` GitHub stars (last pushed `2026-01-21`, nearly 11 months without active release push).
* **Measured ADE benchmarks:** Upstream evaluates greenfield synthetic datasets rather than large-monorepo edit latency, idle RSS, or rebase-safe merge quality (`Unmeasured` brownfield engineering performance).
* **Token overhead:** Multi-role waterfall dialogue multiplies input/output token counts relative to single-loop tool-calling agents backed by compiler checks.

---

## Security Posture, CVEs, and User Pain Points

* **Rigid waterfall batch model (pain point):** Poor fit for brownfield debugging, multi-branch refactoring, and interactive diff review inside existing codebases.
* **High persona token tax (pain point):** Conversational role-play (`CEO` <-> `CTO` <-> `Programmer`) burns context and tokens with lower signal than direct `LSP`/compiler/test tool loops.
* **Python runtime & dependency sprawl:** Pulls heavy Python async stacks disconnected from pure-Rust `srxd` and OS sandboxes.
* **Stalling core release cadence:** Last push `2026-01-21` signals focus shifting away from core `v0.8.1` OSS toward commercial `MGX` products.
* **Weak execution isolation:** Generated Python code runs locally unless operators configure external Docker sandboxes manually.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `MetaGPT` `v0.8.1` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Validated structured artifact handoffs ([arXiv:2308.00352](https://arxiv.org/abs/2308.00352)); massive historical adoption (`71,813` stars); permissive `MIT` / `Apache-2.0` licenses. |
| **Weaknesses** | Rigid waterfall role-play burns tokens with poor brownfield fit; stalling OSS cadence (no push since `2026-01-21`); heavy Python stack; weak default sandboxing. |
| **Opportunities** | Preserving structured typed artifact handoffs (specs, contracts, verification receipts) inside `srx-kernel` Task DAG IR without persona chatter. |
| **Threats** | Cost blowups from unbounded role-play loops and arbitrary local execution of LLM-generated Python code. |

### Strategic Takeaways

* **SO:** Encode artifact handoffs cleanly as typed Task DAG IR nodes in `srx-kernel`, backed by live `LSP`/`SCIP` and compiler checks.
* **WO:** Replace soft Python `team.invest()` helpers with `5` persistent SQLite circuit breakers in `srx-kernel.db`.
* **ST:** Keep generated code execution strictly inside `srx-sandbox` Tier 1/2 OS isolation rather than bare host Python.
* **WT:** Exclude role-play chat-chain simulators from interactive pure-Rust ADE workflows.

---

## Competitive Positioning and TCO

| Dimension | `MetaGPT / ChatDev` | `MGX` (SaaS Spin-off) | `Sharbh` (`srx-kernel`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` / `Apache-2.0` + token tax | Proprietary SaaS | `MIT` core (`$0`) | Low token burn |
| **Idle Footprint** | Heavy Python async stack | Cloud web app | `<50 MB` local `srxd` | Zero Python tax |
| **Offline / Air-Gap** | Local only with manual setup | `0%` cloud SaaS | Full `AirgapLocal` default | Local-first |
| **Brownfield Edit Fit** | Weak (greenfield batch) | Greenfield app builder | Strong (CoW worktrees + `LSP`) | Monorepo-grade |
| **Sharbh Status** | **Disqualified** | Excluded SaaS | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Brownfield Engineer** | Patch and refactor existing monorepos. | Waterfall role-play ignores repo state. | Low; adopt worktree-native agent. | CoW worktrees + `LSP`/`SCIP` + `srx-oracle`. |
| **Cost-Conscious Lead** | Bound token spend per task reliably. | Persona chatter multiplies tokens. | Low; replace Python harness. | `5` persistent SQLite circuit breakers. |
| **AI Researcher** | Study multi-agent SOP artifact flows. | Stalling `v0.8.1` core cadence. | Medium if tied to custom `Action`s. | Typed Task DAG IR (`srx-kernel`). |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue agent persona impersonates QA pass. | Separate `Role` classes. | Blind out-of-band `srx-oracle` verifier. |
| **Tampering** | Generated code rewrites test/config files. | Optional manual Docker. | Immutable holdouts + `srx-sandbox`. |
| **Repudiation** | Disputed spend or code origin in chat log. | Plain stdout transcripts. | Signed `srx-audit.db` + `ChangeId` logs. |
| **Information Disclosure** | `config2.yaml` keys leaked in logs/prompts. | Manual key hygiene. | OS keychain + `srx-redact` masking. |
| **Denial of Service** | Infinite `QA` <-> `Engineer` rework loop. | Soft `team.invest()` cap. | Hard SQLite circuit breakers in `srxd`. |
| **Elevation of Privilege** | Generated Python executes host shell cmds. | None by default. | Fail-closed `Cedar` + `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Runaway role-play rework loop** | High | High | Rapid API spend drain | Budget cap hit | `5` persistent SQLite circuit breakers. |
| **Unsafe local execution of gen code** | Critical | High | Host file/secret compromise | OS audit | Mandatory `srx-sandbox` jail by default. |
| **Poor brownfield patch accuracy** | High | High | Broken existing repo code | Compiler/test fail | Direct `LSP`/`SCIP` + CoW worktree loop. |
| **Stalling OSS maintenance (`2026-01-21`)** | Medium | Medium | Broken deps/provider SDKs | CI failures | First-party pure-Rust `srx-kernel`. |
| **Leaked API keys in `config2.yaml`** | High | Medium | Unauthorized provider spend | Secret scan | OS keychain storage + `srx-redact`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI researchers, hackathon builders, and non-production prototypers who generate small greenfield apps from one natural-language prompt. |
| **Positioning & Messaging** | Multi-agent software-company simulation (`Code = SOP(Team)` in MetaGPT; sequential `Chat Chain` in ChatDev) across `PM`, `Architect`, `Engineer`, and `QA` personas. |
| **Distribution & Acquisition Channels** | Two academic/OSS GitHub repos (`FoundationAgents/MetaGPT`, `71,829` stars, `v0.8.1`; `OpenBMB/ChatDev`), PyPI, [arXiv:2308.00352](https://arxiv.org/abs/2308.00352), and the `MGX` SaaS web app. |
| **Pricing, Packaging & Monetization** | Free OSS (`MIT` MetaGPT; `Apache-2.0` ChatDev) plus user LLM API spend via `team.invest`. Commercial `MGX` web platform pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Viral greenfield demos pull developers into `~/.metagpt/config2.yaml` Python scripts. Later FoundationAgents efforts funnel users toward `MGX` cloud app generation. |
| **Ecosystem, Partnerships & Moats** | Academic citation gravity (`AFlow`, `LangGraph`/`CrewAI` benchmarks) and recognizable role-play abstractions (`Role`, `Action`, `Team`, `Environment`). |
| **Retention, Expansion & Risks** | Stalled OSS maintenance (`2026-01-21` last push), high persona token burn, weak brownfield monorepo fit, and bare host execution risk erode retention. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Disqualify MetaGPT, ChatDev, and `MGX` SaaS completely to remove stalled Python async stacks, `config2.yaml` plaintext keys, and un-sandboxed code execution.
* **Migration to `MIT` Rust crates:** Replace waterfall persona chatter with `srx-kernel` Typed Task DAG IR and `srx-vcs` CoW Git worktrees. Add live `LSP`/`SCIP` context, blind `srx-oracle` checks, `srx-sandbox`, and `5` SQLite circuit breakers in `srx-kernel.db`.
* **Auditability and governance messaging:** Keep every artifact handoff, spend cap, and patch receipt signed inside `srx-audit.db` + `ChangeId` under `MIT` with `srx-redact` and `Cedar` default-deny gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Early academic proof points confirming structured artifact handoffs (specs, API contracts, diagrams) beat unguided single-prompt greenfield generation.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes MetaGPT and ChatDev completely from its `MIT` core workspace and runtime dependencies.
* **Iterative brownfield verification:** Replaces waterfall chat chains with CoW Git worktrees (`srx-vcs`), typed Task DAG IR (`srx-kernel`), live `LSP`/`SCIP` context, and blind `srx-oracle` verification loops.
* **Bounded cost enforcement:** Enforces `5` persistent SQLite circuit breakers directly inside `srx-kernel.db` rather than soft Python `invest()` helpers.

### Structural Weaknesses Sharbh Refuses to Inherit

* Embedding Python role-play chat-chain simulators inside interactive coding workflows.
* Spending tokens on simulated corporate personas instead of deterministic compiler, AST, and test feedback.

---

## Primary Sources

* [FoundationAgents/MetaGPT GitHub repository](https://github.com/FoundationAgents/MetaGPT)
* [OpenBMB/ChatDev GitHub repository](https://github.com/OpenBMB/ChatDev)
* [MetaGPT paper: Meta Programming for A Multi-Agent Collaborative Framework (arXiv)](https://arxiv.org/abs/2308.00352)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

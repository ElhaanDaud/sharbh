# Pydantic Deep Agents

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [vstorm-co/pydantic-deepagents](https://github.com/vstorm-co/pydantic-deepagents) | [Pydantic Deep Agents Docs](https://vstorm-co.github.io/pydantic-deepagents/)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python** type-safe agent SDK (`pydantic-deep`) and terminal TUI (`pydantic-deep[cli]`, `uv` installer)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Pydantic Deep Agents** (`vstorm-co/pydantic-deepagents`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vstorm-co/pydantic-deepagents` | SPDX `MIT` | release `0.5.1` | stars `1,143` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships terminal assistant installed via `install.sh` (`uv` + CLI) or `pip install "pydantic-deep[cli]"`. |
| **TUI** | Full | Interactive terminal coding assistant supporting arbitrary model providers. |
| **Desktop GUI** | None | Repository includes `apps/` utilities without a native GPU desktop IDE. |
| **IDE** | None | No built-in editor or IDE extension documented in the root README. |
| **Web** | Partial | Documentation hosted via MkDocs (`mkdocs.yml`, GitHub Pages). |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **One-call SDK constructor:** `create_deep_agent(model="anthropic:claude-sonnet-4-6")` builds a typed agent in one Python call.
* **Live Run Forking flag:** Passing `forking=True` injects `fork_run` and `inspect_branches` tools so the agent explores parallel strategies inside one run.
* **Automated `uv` bootstrap:** `install.sh` installs `uv` plus the CLI automatically to hide Python setup friction.

---

## Core Concepts and Technical Mechanisms

* **Single-call typed constructor:** `create_deep_agent` builds a type-safe agent graph in one Python call with explicit `model` selection and `forking=True` control.
* **Mid-run branch creation:** The `forking=True` flag injects `fork_run` so an active session spawns parallel solution branches inside one run.
* **Branch outcome selector:** `inspect_branches` compares branch test pass counts against model confidence scores and returns the selected winner to `agent.run`.
* **Dual SDK and CLI layout:** One `vstorm-co/pydantic-deepagents` repository ships both the lean `pydantic-deep` Python library and the `pydantic-deep[cli]` terminal package.
* **Zero-friction CLI bootstrap:** `install.sh` installs `uv` and the terminal assistant in one step, while `pip install "pydantic-deep[cli]"` supports standard environments.
* **Lean library extra split:** Teams that embed the SDK install `pip install pydantic-deep` without terminal UI dependencies.
* **Model-agnostic provider strings:** The constructor accepts `provider:model` identifiers such as `anthropic:claude-sonnet-4-6` across arbitrary LLM endpoints.
* **Asynchronous execution API:** Applications invoke `await agent.run("<prompt>")` to drive typed agent loops inside async Python services.
* **Repository quality gates:** Maintainers enforce static checks and release hygiene with `.pre-commit-config.yaml`, `Makefile`, and `CHANGELOG.md`.
* **Governance and review ledgers:** Root files `SECURITY.md`, `GOVERNANCE.md`, `CODE_QUALITY_REPORT.md`, `SYSTEM_REVIEW.md`, and `CLAUDE.md` document policy and audit status.
* **Examples and MkDocs site:** Runnable workflows live under `examples/`, `apps/`, and `jobs/`, while `mkdocs.yml` builds `docs/` into GitHub Pages.

```mermaid
flowchart LR
    Sdk["create_deep_agent(model, forking=True)"] --> Run["Primary Agent Run"]
    Cli["Terminal TUI (pydantic-deep[cli])"] --> Run
    Run --> Fork["fork_run (Parallel Solution Branches)"]
    Fork --> BrA["Branch A (Test Suite + Confidence)"]
    Fork --> BrB["Branch B (Test Suite + Confidence)"]
    BrA --> Insp["inspect_branches (Select Winner)"]
    BrB --> Insp
```

---

## Release Notes and Feature Evolution

* **`0.5.1` (`2026-12-19`, pushed `2026-12-19`, `1,143` stars, `156` forks, `MIT`):** Active Python release combining a `uv`-bootstrapped terminal TUI with the `pydantic-deep` SDK. Highlighted **Live Run Forking** (`forking=True`, `fork_run`, `inspect_branches`) with branch test-pass and confidence comparison, plus `SECURITY.md` and `GOVERNANCE.md`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Library entry:** `create_deep_agent(model=..., forking=True)` configures model routing and run-forking capabilities in Python.
* **Packaging extras:** Separates lean SDK (`pip install pydantic-deep`) from CLI extras (`pip install "pydantic-deep[cli]"`).
* **Repo quality gates:** Uses `.pre-commit-config.yaml`, `Makefile`, `mkdocs.yml`, and `CHANGELOG.md`.
* **Examples and jobs:** Ships runnable recipes under `examples/`, `docs/`, and `jobs/`.

---

## Developer Workflow Analysis

1. **Install CLI or SDK:** Engineer runs `install.sh` (bootstraps `uv` + CLI) or installs `pydantic-deep` inside a Python project.
2. **Start coding task:** Developer invokes the terminal TUI or runs `await agent.run("<prompt>")`.
3. **Fork competing approaches:** With `forking=True`, the agent calls `fork_run` to test alternative implementations.
4. **Compare branches:** Agent calls `inspect_branches` to evaluate test pass counts and confidence scores before finishing.

---

## Empirical Metrics and Benchmarks

* **Branch comparison UX:** Illustrative README workflow tracks branch test pass counts (for example, `6/8`) alongside confidence scores (for example, `0.42`) during `inspect_branches`.
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python + `uv` runtime).
* **GitHub traction:** `1,143` stars and `156` forks on `vstorm-co/pydantic-deepagents` (`MIT`), release `0.5.1`.

---

## Security Posture, CVEs, and User Pain Points

* **Forked-branch filesystem collision:** Parallel `fork_run` branches require strict CoW filesystem isolation so losing branches cannot corrupt the working tree.
* **Token multiplication:** Mid-run forking multiplies API spend linearly with branch count unless capped by hard budget ceilings.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Python/`uv` runtime weight and absence of native CoW Git worktree merge queues or GPU diff review UI.

---

## Architectural Trade-offs and Limitations

* **Python runtime vs native Rust:** Higher cold start and RSS than a single pure-Rust daemon (`srxd`).
* **Self-judged confidence scores:** Relying on agent-reported confidence alongside unit tests risks reward-hacking without a sealed `Blind Oracle` (`ADR-0008`).
* **No full ADE surface:** Lacks native editor, Desktop GUI, Web workbench, and Mobile approvals.

---

## SWOT Analysis

* **Strengths:** Standout **Live Run Forking** (`fork_run`, `inspect_branches`) UX, clean `MIT` dual CLI + SDK design, type-safe API, strong governance docs (`SECURITY.md`, `GOVERNANCE.md`), and active cadence (`0.5.1`, `1,143` stars).
* **Weaknesses:** Python/`uv` footprint, token multiplication risk on un-capped forks, self-judged confidence risk, and no native GUI or CoW worktree `Refinery`.
* **Opportunities:** Directly validates first-class parallel speculative branching inside CoW Git worktrees with deterministic `Refinery` scoring in Sharbh (`ADR-0005`).
* **Threats:** Speculative forking without strict budgets and isolated worktrees can cause runaway bills and cross-branch file corruption.

---

## Competitive Positioning and TCO

| Dimension | Pydantic Deep Agents (`0.5.1`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime stack | Python + `uv` | Pure Rust (`srxd` target `<15 MB` RSS) |
| Speculative branching | `fork_run` / `inspect_branches` | Parallel CoW Git worktree forks (`ADR-0005`) |
| Winner selection | Tests + agent confidence score | Deterministic `Refinery` + `Blind Oracle` |
| Budget enforcement | Opt-in caller configuration | Hard per-fork token/time caps in `srxd` |
| Surface parity | CLI / TUI + Python SDK | CLI, TUI, Desktop, IDE, Web, Mobile |

* **Operational TCO:** Hardware-backed CoW worktrees and hard per-branch token budgets capture the upside of speculative forking without corrupting repos or blowing API spend.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Refactoring engineer:** Wants an agent to test two competing approaches and keep the one that passes tests cleanly.
* **Python SDK team:** Wants a single typed constructor (`create_deep_agent`) instead of wiring boilerplate agent graphs.
* **Cost-conscious operator:** Wants hard token caps whenever parallel speculative branches run.
* **Switching costs:** Low; `provider:model` specs and speculative-branch workflows map naturally to Sharbh CoW worktrees.

---

## STRIDE Threat Model

| Category | Risk in Pydantic Deep Agents (`0.5.1`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Spoofed branch winner confidence score | Sealed `Blind Oracle` evaluates diffs blind |
| **Tampering** | Losing branch leaves partial edits on disk | Ephemeral CoW worktree discarded atomically |
| **Repudiation** | Unrecorded branch selection reasoning | Immutable `srx-audit.db` tournament ledger |
| **Information Disclosure** | Env-var API keys shared across branches | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Recursive `fork_run` explodes token spend | Hard fork-depth and cost limits in `srxd` |
| **Elevation of Privilege** | Forked branch runs unsandboxed shell tests | `Landlock` / `Seatbelt` / `Cedar` per branch |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Un-capped recursive `fork_run` | Runaway API bill | High | Fork-depth watermark | Enforce max depth and total token budget |
| Branch edits leak to main tree | Broken repository state | High | Dirty-worktree check | Force one CoW worktree per branch |
| Agent inflates confidence score | Suboptimal patch wins | Medium | Oracle mismatch check | Rank strictly by deterministic test + diff gates |
| Python/`uv` install blocked offline | CLI unavailable | Low | Preflight check | Ship static pure-Rust binaries |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python AI engineers and terminal developers who want typed `create_deep_agent` ergonomics and speculative branch exploration inside one session. |
| **Positioning & Messaging** | Dual `MIT` Python SDK and terminal TUI (`0.5.1`) highlighted by **Live Run Forking** (`forking=True`, `fork_run`, `inspect_branches`) across arbitrary `provider:model` endpoints. |
| **Distribution & Acquisition Channels** | `vstorm-co/pydantic-deepagents` (`1,143` stars, `156` forks), `install.sh` (`uv` bootstrap), `pip install "pydantic-deep[cli]"`, and MkDocs documentation. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source SDK and `[cli]` extra; commercial services or hosted monetization around `vstorm-co` remain `Undisclosed` in the repository. |
| **Sales Motion & Adoption Loop** | One-call `create_deep_agent(model, forking=True)` and runnable `examples/` hook Python teams; `inspect_branches` test comparisons drive repeat CLI use. |
| **Ecosystem, Partnerships & Moats** | Rides `Pydantic` ecosystem trust, concise `provider:model` strings, and visible governance docs (`SECURITY.md`, `GOVERNANCE.md`, `SYSTEM_REVIEW.md`). |
| **Retention, Expansion & Risks** | Python/`uv` runtime weight, linear token-spend multiplication on un-capped forks, self-judged confidence reward-hacking, and missing CoW Git isolation cap enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams burned by linear API bill spikes on un-capped `fork_run` calls, dirty working-tree collisions, or self-judged confidence bias.
* **Migration & proof-of-value:** Replace Python `fork_run` loops with `srx-kernel` atomic CoW Git worktree forks (`ADR-0005`), hard per-branch token/depth caps in `srxd`, and sealed `Blind Oracle` + `Refinery` gates (`ADR-0008`).
* **Counter-messaging:** Deliver speculative branching natively across CLI, TUI, Desktop, IDE, Web, and Mobile under `MIT` with `<15 MB` target Rust RSS and zero `uv` dependency.

---

## How Sharbh Surpasses or Uses This

### What Makes Pydantic Deep Agents Effective Today

* Pioneers ergonomic **Live Run Forking** (`forking=True`, `fork_run`, `inspect_branches`), letting an agent compare competing implementations by test results inside one session.
* Pairs a clean `MIT` dual CLI + typed Python SDK with exemplary repo governance docs (`0.5.1`, `1,143` stars).

### How Sharbh Outperforms or Uses It

* **CoW worktree speculative forks:** Brings `fork_run`/`inspect_branches` natively to `srx-kernel`, isolating every candidate branch on an atomic copy-on-write Git worktree with hard depth and token caps (`ADR-0005`).
* **Sealed `Blind Oracle` ranking:** Replaces self-reported branch confidence scores with reproducible `Refinery` CI gates and blind test evaluation (`ADR-0008`).
* **Pure-Rust speed across six surfaces:** Delivers speculative branching across CLI, TUI, Desktop, IDE, Web, and Mobile under `MIT` with zero Python runtime dependency.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python/`uv` startup and memory overhead for core terminal workflows.
* Self-reported LLM confidence scores as a merge-selection signal.
* Unbounded fork recursion without hard cost and depth caps.

---

## Primary Sources

* [vstorm-co/pydantic-deepagents Repository (MIT)](https://github.com/vstorm-co/pydantic-deepagents)
* [Pydantic Deep Agents Documentation](https://vstorm-co.github.io/pydantic-deepagents/)
* [vstorm-co/pydantic-deepagents Releases](https://github.com/vstorm-co/pydantic-deepagents/releases)

---

## Cross-References

* [Agent Duel Dossier](../agent-duel/README.md)
* [Agentless Dossier](../agentless/README.md)
* [Cross-Lang Agent SDKs Cluster](../cross-lang-agent-sdks/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# AutoCodeRover

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [AutoCodeRoverSG/auto-code-rover](https://github.com/AutoCodeRoverSG/auto-code-rover) | [autocoderover.dev](https://autocoderover.dev/) | [Paper (arXiv:2404.05427)](https://arxiv.org/abs/2404.05427)
* **Access & License:** Source-available, **SONAR Source-Available License v1.0** *(GitHub API reports `NOASSERTION`; prohibits competing substitutes for SonarQube — excluded from Sharbh reuse)*
* **Language / Stack:** **Python** (Dockerized SWE-bench harness, AST/program-structure search APIs)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **AutoCodeRover** (`AutoCodeRoverSG/auto-code-rover`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `AutoCodeRoverSG/auto-code-rover` | SPDX `NOASSERTION` | release `v1.1.0` | stars `3,106` | pushed `2026-11-01` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Executes issue localization and program-repair runs via `ACR.py` and Docker workflows. |
| **TUI** | None | Batch research/CI runner rather than an interactive terminal UI. |
| **Desktop GUI** | None | No desktop editor or ADE shell. |
| **IDE** | None | No IDE extension; ships `demo_vis/` visualization artifacts. |
| **Web** | Partial | Commercial cloud product promoted via `autocoderover.dev` (acquired/licensed under Sonar terms). |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **GitHub Action wrapper:** Repository root includes `action.yml` for automated CI issue triage and repair.
* **Docker variants:** Ships `Dockerfile`, `Dockerfile.experiment`, `Dockerfile.minimal`, and `Dockerfile.scratch` plus `SWE-bench-docker/`.
* **Fix-location mode:** Added a mode (`2024-07-18`) that emits ranked potential fix locations without generating a patch.

---

## Core Concepts and Technical Mechanisms

* **Program-structure AST retrieval:** Replaces blind `grep` scans with AST APIs inside `app/` that query classes, methods, and symbols ([arXiv:2404.05427](https://arxiv.org/abs/2404.05427)).
* **Class-level symbol lookup:** Invokes `search_class` to inspect class signatures, member fields, and inner methods without full-file prompt dumps.
* **Scoped method retrieval:** Exposes `search_method`, `search_method_in_file`, and `search_method_in_class` so the agent fetches exact symbol definitions.
* **Snippet fallback search:** Provides `search_code` and `search_code_in_file` when structural class or method bounds require raw snippet context.
* **Spectrum-based fault localization (`SBFL`):** Scores suspect methods from test-suite pass/fail spectra before the agent constructs a patch.
* **Two-stage retrieve-then-patch loop:** Separates iterative AST context search from patch synthesis via `ACR.py` and `app/main.py` (`github-issue`).
* **Fix-location output mode:** Emits ranked candidate bug locations (`2024-07-18`) for human triage or external repair pipelines without patch emission.
* **Containerized Docker profiles:** Executes repository analysis inside `Dockerfile`, `Dockerfile.experiment`, `Dockerfile.minimal`, `Dockerfile.scratch`, and `SWE-bench-docker/`.
* **Runtime configuration and Conda:** Reads presets from `conf/` and pins host environments via `environment.osx-arm64.yml` and `environment.windows.yml`.
* **Provider and CI wrappers:** Connects `OpenAI`, `Gemini`, and `Groq` models and exposes `action.yml` and `demo_vis/` for CI triage and visual output.
* **Source-available license blocker:** Prohibits SonarQube substitutes under `SONAR Source-Available License v1.0` (`LICENSE`), which disqualifies reuse inside Sharbh.

```mermaid
flowchart LR
    Issue["GitHub Issue + Repo"] --> Ast["AST / Symbol Search APIs (No Raw Grep)"]
    Issue --> Sbfl["Spectrum-Based Fault Localization (SBFL)"]
    Ast --> Ctx["Narrowed Classes / Methods Context"]
    Sbfl --> Ctx
    Ctx --> Mode["Fix-Location Mode OR Patch Synthesis"]
    Mode --> Dock["Dockerized Test Validation"]
```

---

## Release Notes and Feature Evolution

* **`v1.1.0` (`2024-09-10`, tag `v2.0.0`, pushed `2026-11-01`, `3,106` stars, `326` forks, `NOASSERTION` / `SONAR Source-Available License v1.0`):** Published SWE-bench milestones (`v20240408`, `v20240620`) reaching `30.67%` on SWE-bench Lite (`pass@1`), `46.20%` on SWE-bench Verified, and `24.89%` on full SWE-bench. Added Gemini/Groq providers, fix-location output mode, and `SONAR Source-Available License v1.0` terms.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration directory:** Stores runtime presets under `conf/` and Conda environment specs (`environment.osx-arm64.yml`, `environment.windows.yml`).
* **Execution isolation:** Runs repository analysis and test suites inside Docker containers (`Dockerfile.minimal`, `Dockerfile.scratch`).
* **Provider support:** Supports OpenAI, Gemini, and Groq models through environment credentials.
* **CI integration:** Exposes `action.yml` for GitHub Actions automation.

---

## Developer Workflow Analysis

1. **Select container image:** Operator prepares a Docker runtime (`Dockerfile.minimal` or `SWE-bench-docker`).
2. **Submit issue description:** Runner ingests the problem statement and optional failing test suite.
3. **Localize fault:** System queries AST class/method structures and `SBFL` scores to narrow candidate symbols.
4. **Emit locations or patch:** Runner outputs ranked fix locations or synthesizes and validates a candidate patch.

---

## Empirical Metrics and Benchmarks

* **Reported SWE-bench scores (self-reported in README):** `30.67%` (`pass@1`) on SWE-bench Lite (`v20240620`), `46.20%` on SWE-bench Verified (`v20240620`), and `24.89%` on full SWE-bench.
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python + Docker runtime).
* **GitHub traction:** `3,106` stars and `326` forks on `AutoCodeRoverSG/auto-code-rover`.

---

## Security Posture, CVEs, and User Pain Points

* **Source-available license blocker:** Root `LICENSE` is **`SONAR Source-Available License v1.0`** (dated `2024-11-13`), prohibiting products marketed as substitutes for SonarQube functionality. Sharbh strictly excludes this repo from code, prompt, template, and schema reuse.
* **Docker setup overhead:** Requires prebuilt container images and Conda environments for full reproducibility.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Public repo lags behind commercial `autocoderover.dev` releases; restrictive source-available terms block commercial OSS forks.

---

## Architectural Trade-offs and Limitations

* **Strict license disqualification:** `SONAR Source-Available License v1.0` violates Sharbh's permissive Cargo/code allowlist (`AGENTS.md`).
* **Batch repair vs interactive ADE:** Built for automated issue-to-patch pipelines rather than live editing, multi-agent worktree orchestration, or mobile review.
* **Language/tooling weight:** Python plus Docker plus Conda yields heavy setup latency compared to native Rust `Tree-sitter` + `SCIP`.

---

## SWOT Analysis

* **Strengths:** Proven AST/symbol-level retrieval concept, optional `SBFL` test-spectrum localization, fix-location-only mode, and published peer-reviewed methodology ([arXiv:2404.05427](https://arxiv.org/abs/2404.05427)).
* **Weaknesses:** **`SONAR Source-Available License v1.0`** (`Disqualified`), heavy Python/Docker/Conda footprint, and stale public release tag (`v1.1.0` from `2024-09-10`).
* **Opportunities:** Public paper concepts validate Sharbh's clean-room `Tree-sitter` + `SCIP` index (`srx-index`) and location-first triage workflow.
* **Threats:** Non-compete phrasing in `SONAR Source-Available License v1.0` creates legal exposure if any code or prompt template crosses the clean-room boundary.

---

## Competitive Positioning and TCO

| Dimension | AutoCodeRover (`v1.1.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | **SONAR Source-Available v1.0 (`Disqualified`)** | Clean-room `MIT` core |
| Code retrieval | Python AST search APIs | Pure-Rust `Tree-sitter` + `SCIP` (`srx-index`) |
| Fault localization | Optional `SBFL` test spectra | Deterministic test + symbol graph ranking |
| Runtime stack | Python + Conda + Docker | Native Rust binary + `srx-sandbox` |
| Fix-location mode | Dedicated ranked output mode | Native `srx locate` read-only triage |
| Code reuse status | Excluded strictly | Zero code, prompt, or schema reuse |

* **Operational TCO:** Pure-Rust `Tree-sitter` and `SCIP` indexing avoids Conda/Docker startup overhead and removes all source-available license liability.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Bug-triage engineer:** Wants ranked suspect classes and methods before paying LLM tokens to edit code.
* **Research scientist:** Wants structured AST retrieval and `SBFL` ablation baselines from [arXiv:2404.05427](https://arxiv.org/abs/2404.05427).
* **OSS/enterprise buyer:** Needs unambiguous `MIT` or `Apache-2.0` tooling without SonarQube non-compete clauses.
* **Switching costs:** Zero for Sharbh users; clean-room `srx-index` exposes equivalent symbol search natively with permissive licensing.

---

## STRIDE Threat Model

| Category | Risk in AutoCodeRover (`v1.1.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | GitHub API displays `NOASSERTION` hiding license | Mandatory root `LICENSE` inspection gate |
| **Tampering** | Accidental source-available code reuse | Clean-room `Disqualified` boundary |
| **Repudiation** | Automated patches lack human approval trail | Signed `Refinery` wave receipts |
| **Information Disclosure** | Provider keys injected into Docker runner | Host-side `ByoProxyInjected` vault |
| **Denial of Service** | Unbounded Docker build/test loops | Per-task CPU/time budgets in `srxd` |
| **Elevation of Privilege** | Broad container mounts in `action.yml` | Least-privilege `srx-sandbox` policies |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Contributor copies `SONAR` code/prompts | Legal non-compete breach | High | License audit & PR review | Mark `Disqualified`; clean-room papers only |
| No test suite available for `SBFL` | Localization degrades to LLM guess | Medium | Empty coverage report | Fall back to `SCIP` call-graph + BM25/RRF |
| Stale Docker image breaks eval | Reproducibility failure | Medium | Digest verification check | Pin toolchains inside native worktree |
| High-token loop on large repo | Runaway API spend | Medium | Token budget watermark | Cap retrieval turns; use symbol index first |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Software-maintenance engineers, SWE-bench researchers, and commercial DevSecOps buyers (`autocoderover.dev`) focused on automated GitHub issue repair. |
| **Positioning & Messaging** | Differentiates on AST program-structure retrieval and `SBFL` test-spectrum localization ([arXiv:2404.05427](https://arxiv.org/abs/2404.05427)) that beats naive text grep on SWE-bench (`46.20%` Verified). |
| **Distribution & Acquisition Channels** | Spreads via `AutoCodeRoverSG/auto-code-rover` (`3,106` stars, `326` forks, `v1.1.0`), `action.yml`, Docker images, and Sonar-backed `autocoderover.dev` channels. |
| **Pricing, Packaging & Monetization** | Public repo uses `SONAR Source-Available License v1.0` (non-compete against SonarQube; GitHub SPDX `NOASSERTION`); commercial `autocoderover.dev` pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-benchmark credibility funnel: teams test `ACR.py` or `action.yml` in Docker on SWE-bench tasks and evaluate commercial cloud offerings on `autocoderover.dev`. |
| **Ecosystem, Partnerships & Moats** | Academic citations, published two-stage retrieve-then-patch architecture, fix-location-only triage mode, and commercial association with Sonar. |
| **Retention, Expansion & Risks** | `SONAR Source-Available License v1.0` blocks OSS commercialization; Conda and Docker setup adds friction; public tag `v1.1.0` (`2024-09-10`) lags commercial cloud releases. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Mark `AutoCodeRoverSG/auto-code-rover` `Disqualified` to prevent `SONAR Source-Available License v1.0` non-compete contamination hidden behind GitHub's `NOASSERTION` SPDX report.
* **Migration to `MIT` pure-Rust Sharbh crates:** Deliver zero-Docker AST symbol retrieval, `SBFL` test ranking, and location-first triage natively in `MIT` `srx-index` (`Tree-sitter` + `SCIP`) and `srx locate` (`ADR-0005`, `ADR-0007`).
* **Auditability & governance counter-messaging:** Pair permissive `MIT` licensing with native `Landlock`/`Seatbelt` confinement, `ByoProxyInjected` vaults, CoW worktrees, and signed `Refinery` receipts with zero Conda/Docker weight.

---

## How Sharbh Surpasses or Uses This

### What Makes AutoCodeRover Effective Today

* Proves that AST/program-structure retrieval and spectrum-based fault localization (`SBFL`) outperform blind string search for issue resolution.
* Introduces a clean fix-location-only output mode suitable for triage and downstream patch review.

### How Sharbh Outperforms or Uses It

* **Clean-room `Tree-sitter` + `SCIP` index (`srx-index`):** Rebuilds structural symbol retrieval and call-graph ranking in pure Rust under `MIT` without touching any source-available code (`AGENTS.md`).
* **Zero-Docker laptop baseline:** Pairs local test-coverage ranking with native `Landlock`/`Seatbelt` sandboxing instead of mandatory Conda/Docker stacks (`ADR-0007`).
* **Full interactive ADE:** Connects location-first triage directly to CoW worktrees, live diffs, and `Refinery` verification (`ADR-0005`).

### Structural Weaknesses Sharbh Refuses to Inherit

* **`SONAR Source-Available License v1.0`** non-compete restrictions.
* Heavy Python + Conda + Docker setup required for basic AST search.
* Closed-source divergence between public repo and hosted product.

---

## Primary Sources

* [AutoCodeRoverSG/auto-code-rover Repository (SONAR Source-Available v1.0)](https://github.com/AutoCodeRoverSG/auto-code-rover)
* [AutoCodeRover Paper (arXiv:2404.05427)](https://arxiv.org/abs/2404.05427)
* [AutoCodeRover Official Site](https://autocoderover.dev/)

---

## Cross-References

* [Agentless Dossier](../agentless/README.md)
* [Mini-SWE-Agent Dossier](../mini-swe-agent/README.md)
* [SCIP Dossier](../scip/README.md)
* [Tree-sitter Dossier](../tree-sitter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

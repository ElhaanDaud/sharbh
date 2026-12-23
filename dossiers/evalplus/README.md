# EvalPlus

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [evalplus/evalplus](https://github.com/evalplus/evalplus) *(`evalplus.github.io`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** code-synthesis benchmark suite (`HumanEval+`, `MBPP+`, `EvalPerf`, Docker image `ganler/evalplus`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **EvalPlus** (`evalplus/evalplus`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `evalplus/evalplus` | SPDX `Apache-2.0` | release `v0.3.1` | stars `1,853` | pushed `2025-10-02` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | One-command generation, post-processing, and evaluation pipeline added in `v0.3.1` (`pip install evalplus` or Docker `ganler/evalplus`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Offline evaluation harness. |
| **Web** | Partial | Public leaderboard at `evalplus.github.io/leaderboard.html` and Hugging Face datasets. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Expanded test suites:** Augments `HumanEval` (`HumanEval+`, with mini subset for fast iteration) and `MBPP` (`MBPP+` `v0.2.0` with `378` cleaned tasks after removing broken tasks).
* **Efficiency evaluation (`EvalPerf`):** Added in `v0.3.1` (COLM 2024) to measure algorithmic efficiency of synthesized code beyond binary correctness.
* **Multi-backend runners:** Supports OpenAI, Anthropic, Google Gemini, vLLM, and Hugging Face backends, plus integration with `bigcode-evaluation-harness`.
* **Conservative timeout defaults:** Introduced configurable timeout controls in `v0.1.6` to contain infinite loops inside untrusted generated Python code.

---

## Core Concepts and Technical Mechanisms

* **Expanded correctness oracle:** Augments `HumanEval` and `MBPP` into `HumanEval+` and `MBPP+` with denser unit tests and contract checks that catch brittle code.
* **Cleaned `MBPP+` task set:** Ships `MBPP+` `v0.2.0` with `378` verified coding tasks after an audit dropped broken items from the `399`-task pool.
* **Algorithmic efficiency grading (`EvalPerf`):** Measures execution efficiency on correct solutions to expose slow brute-force algorithms synthesized by language models.
* **Unified `v0.3.1` CLI pipeline:** Combines generation, sanitization, and evaluation into one command installed via `pip install evalplus` or `ganler/evalplus`.
* **Dockerized untrusted execution:** Isolates LLM-generated Python snippets inside `Dockerfile` containers (`ganler/evalplus`) with configurable timeout bounds from `v0.1.6`.
* **Multi-backend model adapters:** Connects to `OpenAI`, `Anthropic`, `Google Gemini`, `vLLM`, and `Hugging Face` endpoints alongside `bigcode-evaluation-harness`.
* **Modular repository layout:** Separates core evaluators in `evalplus/` from `tests/`, `tools/`, `docs/`, `pyproject.toml`, and `setup.cfg`.
* **Split dependency profiles:** Maintains dedicated dependency manifests in `requirements.txt`, `requirements-evalperf.txt`, and `requirements-gaudi.txt` for distinct hardware targets.
* **Public leaderboard and datasets:** Publishes `pass@1` rankings on `evalplus.github.io/leaderboard.html` and distributes benchmark suites via `Hugging Face` datasets.
* **Frontier-lab benchmark baseline:** Reports scores from `Llama 3.1`, `Qwen2.5-Coder`, `DeepSeek-Coder V2`, `StarCoder2`, `Snowflake Arctic`, and `TULU 1/2/3`.
* **Why Sharbh uses it as Interop:** Invokes `evalplus` out-of-process from `srx-eval` and `srx-bench` to score `srx-llm` routers inside `srx-sandbox` (`ADR-0008`).

```mermaid
flowchart LR
    Srx["Sharbh srx-eval / srx-bench"] -.->|"Optional Interop"| Ep["evalplus v0.3.1 (Python / Docker)"]
    Ep --> Bench["HumanEval+ / MBPP+ / EvalPerf"]
    Bench --> Oracle["Contract + Unit Tests + Timeouts"]
    Oracle --> Score["pass@1 and Efficiency Report"]
```

---

## Release Notes and Feature Evolution

* **`v0.3.1` (`2024-10-20`, pushed `2025-10-02`, `1,853` stars, `217` forks, `Apache-2.0`):** Adds `EvalPerf` code efficiency evaluation, unified one-command generation/post-processing/evaluation CLI, Google Gemini and Anthropic backends, and cleaned `MBPP+` `v0.2.0` (`378` tasks).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** Houses package source in `evalplus/`, docs in `docs/`, tests in `tests/`, helper scripts in `tools/`, `Dockerfile`, `pyproject.toml`, `setup.cfg`, and split requirements (`requirements.txt`, `requirements-evalperf.txt`, `requirements-gaudi.txt`).

---

## Developer Workflow Analysis

1. **Pull container or package:** Operator installs `evalplus` via PyPI or pulls Docker image `ganler/evalplus`.
2. **Select suite and backend:** Engineer runs the unified `v0.3.1` command targeting `humaneval`, `mbpp`, or `evalperf` with a model backend.
3. **Execute sandboxed checks:** Harness runs synthesized functions against expanded test inputs with conservative timeouts.
4. **Compare scores:** Team compares `pass@1` and `EvalPerf` scores against `evalplus.github.io/leaderboard.html`.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (offline Python/Docker evaluation suite).
* **GitHub traction:** `1,853` stars, `217` forks, and `115` open issues on `evalplus/evalplus` (`Apache-2.0`), release `v0.3.1`.
* **Dataset note:** `MBPP+` `v0.2.0` contains `378` cleaned tasks (reduced from `399`).

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted code execution:** Evaluating LLM-synthesized Python functions executes arbitrary model-generated code; running directly on a bare host without Docker or `srx-sandbox` risks filesystem or credential damage.
* **Benchmark saturation and Python skew:** Function-level Python synthesis benchmarks (`HumanEval+`, `MBPP+`) do not measure multi-file Rust refactoring, security, or IDE workflows.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `115` open issues; slower commit velocity since late 2025; Docker image requirement for safe execution; occasional ground-truth oracle revisions required across versions.

---

## SWOT Analysis

* **Strengths:** Gold-standard rigor for function-level code synthesis (`Apache-2.0`, NeurIPS 2023 + COLM 2024 `EvalPerf`), wide frontier-lab adoption, and active leaderboard.
* **Weaknesses:** Python-only single-function scope, requires Docker for safe evaluation, and lower maintenance cadence since `v0.3.1` (`2024-10-20`).
* **Opportunities:** Complements repository-level benchmarks (`SWE-bench`, `OSWorld`) as a fast unit-level smoke gate for Sharbh's local model router (`srx-llm`).
* **Threats:** Repo-scale agentic benchmarks and contamination-resistant private evals supersede static `HumanEval+`/`MBPP+` tasks for ADE comparisons.

---

## Competitive Positioning and TCO

| Dimension | EvalPlus (`v0.3.1`) | Sharbh `srx-eval` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python + Docker (`ganler/evalplus`) | Pure-Rust harness + optional `Interop` |
| Task granularity | Single-function Python synthesis | Multi-file Rust/polyglot ADE workflows |
| Efficiency metric | `EvalPerf` (COLM 2024) | Latency, RSS, token cost, and patch pass rate |
| Execution safety | Relies on Docker + timeouts | Mandatory `srx-sandbox` / external container |
| Model coverage | OpenAI, Anthropic, Gemini, vLLM | All `srx-llm` local and BYO routes |

* **Operational TCO:** Treating EvalPlus purely as an optional CI benchmark avoids shipping Python or Docker with Sharbh while retaining comparability against public model cards.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Model routing engineer:** Wants reproducible `HumanEval+`/`MBPP+` pass rates when tuning local versus cloud model tiers in `srx-llm`.
* **Benchmark operator:** Wants one-command Dockerized execution plus `EvalPerf` efficiency signals without writing custom test runners.
* **Sharbh maintainer:** Wants both unit-level sanity checks (`EvalPlus`) and repo-scale checks (`SWE-bench`) kept cleanly outside the shipped binary.
* **Switching costs:** Low; `EvalPlus` runs completely out-of-process against HTTP inference endpoints with zero core code coupling.

---

## STRIDE Threat Model

| Category | Risk in EvalPlus (`v0.3.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Leaderboard score confusion from task-version drift | Pin exact dataset version (`MBPP+ v0.2.0`) in receipts |
| **Tampering** | Generated code mutates host files or test oracle | Run inside networkless read-only sandbox container |
| **Repudiation** | Unrecorded temperature/decoding params skew runs | Store prompt hash, seed, and version in `srx-audit.db` |
| **Information Disclosure** | Host API keys readable by evaluated Python snippet | Never inject provider secrets into sandbox executor |
| **Denial of Service** | Synthesized infinite loop or fork bomb hangs runner | Enforce strict CPU, RAM, and wall-clock timeouts |
| **Elevation of Privilege** | Bare-host eval runs arbitrary synthesized Python | Mandate Docker or `srx-sandbox` isolation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Eval executed outside container | Arbitrary code execution on host | Critical | Pre-flight isolation check | Refuse host execution; require sandbox |
| Training-data contamination inflates score | Misleading model-router choice | Medium | Private holdout comparison | Pair with private repo-level evals |
| Ground-truth oracle bug breaks task | Noisy `pass@1` deltas | Low | Dataset pin | Pin EvalPlus release tag (`v0.3.1`) |
| Synthesized code leaks env secrets | Key exposure | High | Empty-env sandbox | Strip secrets before test invocation |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | LLM coding-model researchers, model-router engineers, and AI evaluation operators who benchmark Python code-synthesis accuracy (`pass@1`) and efficiency (`EvalPerf`). |
| **Positioning & Messaging** | Markets EvalPlus (`evalplus/evalplus`, `evalplus.github.io`) as the `Apache-2.0` gold-standard correctness and efficiency oracle for `HumanEval+` and `MBPP+` (`v0.2.0`, `378` tasks). |
| **Distribution & Acquisition Channels** | Distributes via PyPI (`pip install evalplus`), Docker Hub (`ganler/evalplus`), Hugging Face datasets, public leaderboards, and GitHub (`1,853` stars, `217` forks, `v0.3.1`). |
| **Pricing, Packaging & Monetization** | Ships free under `Apache-2.0` (`$0`); operators pay compute and container costs; commercial ARR or sponsorship figures remain `Undisclosed` (`Unmeasured` RSS/cold start). |
| **Sales Motion & Adoption Loop** | Frontier labs (Meta `Llama 3.1`/`3.3`, `Qwen2.5-Coder`, `DeepSeek-Coder V2`, `StarCoder2`, `Snowflake Arctic`, Allen AI `TULU 1/2/3`) publish scores on `evalplus.github.io`. |
| **Ecosystem, Partnerships & Moats** | Supports OpenAI, Anthropic, Google Gemini, vLLM, Hugging Face, and `bigcode-evaluation-harness`, anchored by COLM 2024 `EvalPerf` and NeurIPS 2023 credibility. |
| **Retention, Expansion & Risks** | Python-only scope, Docker overhead, `115` open issues, and slower commits since late 2025 push ADE teams toward repo-scale suites (`SWE-bench`, `OSWorld`). |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Invoke `evalplus` `v0.3.1` strictly as an optional out-of-process `Interop` smoke gate from `srx-eval` and `srx-bench` to benchmark `srx-llm` model tiers.
* **Zero-lock-in expansion path:** Run generated Python tests inside networkless `srx-sandbox` or Docker containers with stripped secrets (`ADR-0008`). Record seeds in `srx-audit.db` and add multi-file Rust, security, and RSS checks.
* **Boundary messaging:** Keep Python and Docker outside Sharbh's `MIT` binary while teams retain leaderboard comparability (`MBPP+ v0.2.0`).

---

## How Sharbh Surpasses or Uses This

### What Makes EvalPlus Effective Today

* Strengthens standard Python code-synthesis benchmarks (`HumanEval+`, `MBPP+` `v0.2.0`) with rigorous contract tests and adds algorithmic efficiency grading (`EvalPerf`), earning adoption from Meta, Qwen, DeepSeek, StarCoder2, and Allen AI (`Apache-2.0`, `v0.3.1`).

### How Sharbh Outperforms or Uses It

* **Optional `Interop` benchmark target:** Runs out-of-process from `srx-eval` to compare local quantized models and cloud routes against published model leaderboards.
* **Broader ADE evaluation scope:** Supplements EvalPlus's single-function Python checks with multi-file Rust refactoring, security, latency, and idle-RSS benchmarks.
* **Zero bare-host execution:** Enforces strict container/sandbox isolation and stripped environments around every generated-code run.

### Structural Weaknesses Sharbh Refuses to Inherit

* Making Python or Docker a dependency of the core ADE runtime.
* Relying solely on static single-function Python synthesis to judge real engineering agents.
* Running untrusted synthesized code with access to host credentials.

---

## Primary Sources

* [evalplus/evalplus Repository (Apache-2.0)](https://github.com/evalplus/evalplus)
* [evalplus/evalplus Releases](https://github.com/evalplus/evalplus/releases)
* [EvalPlus Leaderboard and Docs](https://evalplus.github.io/)
* [EvalPlus Public Leaderboard](https://evalplus.github.io/leaderboard.html)

---

## Cross-References

* [SWE-bench Dossier](../swe-bench/README.md)
* [OSWorld Dossier](../osworld/README.md)
* [Ragas Dossier](../ragas/README.md)
* [DeepEval Dossier](../deepeval/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

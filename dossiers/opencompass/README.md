# OpenCompass

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [open-compass/opencompass](https://github.com/open-compass/opencompass) *(`opencompass.org.cn/`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** LLM and multimodal evaluation platform (`run.py`, `opencompass/cli`, `opencompass/datasets`, `opencompass/evaluator`, `opencompass/models`, `opencompass/runners`, `opencompass/summarizers`, `dataset-index.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenCompass** (`open-compass/opencompass`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-compass/opencompass` | SPDX `Apache-2.0` | release `0.5.5` | stars `7,711` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Entrypoint `run.py` -> `opencompass.cli.main:main` driving benchmark configs and runners. |
| **TUI** | None | Console progress logs and summarized evaluation tables (`opencompass/summarizers`). |
| **Desktop GUI** | None | Headless Python CLI and cluster job runners. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | Partial | Companion public portals `CompassHub` (`hub.opencompass.org.cn`) and `CompassRank` (`rank.opencompass.org.cn`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Indexed benchmark catalog:** `dataset-index.yml` maps canonical benchmarks (`IFEval`, `Inverse IFEval`, `NPHardEval`, `PMMEval`, `PI-LLM`) to Python config files under `opencompass/configs/datasets/`.
* **Agent and ICL subsystems:** Ships `opencompass/lagent` and `opencompass/openicl` directly inside the main package tree.
* **Multimodal VLMEvalKit bridge (`0.5.4`):** Integrates `VLMEvalKit` for native multimodal dataset loading, OpenAI-compatible inference, and official evaluation metrics (`#2586`).
* **Install-time NLTK hook:** `setup.py` defines `DownloadNLTK`, calling `nltk.download('punkt')` during legacy `egg_install` runs.

---

## Core Concepts and Technical Mechanisms

* **Modular registry architecture:** Organizes evaluation pipelines into `registry.py`, `partitioners/`, `runners/`, `tasks/`, `models/`, `datasets/`, `metrics/`, `evaluator/`, and `summarizers/`.
* **Broad provider and dataset coverage:** Evaluates OpenAI, Anthropic, Gemini, Qwen, GLM, and DeepSeek models across `100+` datasets spanning knowledge, reasoning, coding, science, long-context, and safety.
* **Multi-round generation (`0.5.4`):** Upgrades `GenInferencer` to execute multi-round interactive evaluations rather than single-turn prompts only.
* **Rapid 2026 benchmark cadence:** `0.5.3`–`0.5.5` add `AIME2026`, `HMMT Feb 2026`, `SimpleQA-Verified`, `AdvancedIF`, `HLE-Verified`, `MRCR-V2`, `CritPt`, `General365`, `AA-OmniScience v1.0`/`v1.1`, `AA-LCR v1.1`, `HLE-Diamond`, `arena-hard-v2`, `ReasonZoo`, and `LG-Bench`.
* **Partitioned distributed runners:** `opencompass/partitioners` splits large benchmark suites into parallelizable tasks dispatched by `opencompass/runners`.
* **Why Sharbh uses it as Interop:** Sharbh keeps core eval receipts and verification harnesses pure Rust, while allowing operators to invoke OpenCompass (`Apache-2.0`) optionally via `srx-sandbox` when comparing model checkpoints against `100+` external Python benchmarks.

```mermaid
flowchart LR
    Model["Target Model Endpoint"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| OC["OpenCompass 0.5.5 (Python CLI)"]
    OC --> Part["partitioners + runners (100+ Datasets)"]
    Part --> Sum["evaluator + summarizers (CSV/Rank)"]
```

---

## Release Notes and Feature Evolution

* **`0.5.5` (`2026-11-06`, pushed `2026-12-22`, `7,711` stars, `968` forks, `Apache-2.0`):** Adds `CritPt`, `General365`, `AA-OmniScience v1.0`/`v1.1`, `AA-LCR v1.1`, `HLE-Diamond`, `arena-hard-v2`, `ReasonZoo`, and `LG-Bench`.
* **`0.5.4` (`2026-08-26`):** Integrates `VLMEvalKit` multimodal evaluation (`#2586`) and adds multi-round evaluation to `GenInferencer`.
* **`0.5.3` (`2026-06-29`):** Adds `AIME2026`, `HMMT Feb 2026`, `SimpleQA-Verified`, `AdvancedIF`, `HLE-Verified`, `MRCR-V2`, `Molecular-IQ`, `SciReasoner 1.5`, and `MP20`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Entrypoint (`run.py`):** Minimal launcher delegating directly to `opencompass.cli.main.main`.
* **Package tree (`opencompass/`):** `cli`, `configs`, `datasets`, `evaluator`, `lagent`, `metrics`, `models`, `openicl`, `partitioners`, `registry.py`, `runners`, `summarizers`, `tasks`, and `utils`.
* **Dataset metadata (`dataset-index.yml`):** Lists each benchmark key, `name`, `category`, `paper` link, `configpath`, and optional `configpath_llmjudge`.

---

## Developer Workflow Analysis

1. **Provision Python environment:** Operator installs OpenCompass (`Apache-2.0`) inside an isolated virtual environment (`uv` or conda) outside Sharbh core.
2. **Select benchmark configs:** Engineer selects dataset entries from `dataset-index.yml` and pairs them with target model endpoints.
3. **Run partitioned evals:** `run.py` invokes `partitioners`, `runners`, and `GenInferencer` (or `VLMEvalKit` for multimodal runs) against target endpoints.
4. **Aggregate receipts:** `opencompass/summarizers` exports scores, which Sharbh can attach as external `Interop` evidence in `srx-audit.db`.

---

## Empirical Metrics and Benchmarks

* **Dataset breadth claim:** `100+` datasets across reasoning, coding, science, long-context, multimodal, and safety; `Unmeasured` inside Sharbh's harness.
* **GitHub traction:** `7,711` stars, `968` forks, and `378` open issues on `open-compass/opencompass` (`Apache-2.0`), release `0.5.5`.

---

## Security Posture, CVEs, and User Pain Points

* **Remote dataset execution risk:** Downloading third-party benchmark datasets and running `python` config modules executes arbitrary Python code unless isolated inside `srx-sandbox`.
* **Install-time network fetch:** `setup.py` `DownloadNLTK` triggers `nltk.download('punkt')`, which fails in offline air-gapped environments.
* **LLM-judge cost and bias:** `dataset-index.yml` supports `configpath_llmjudge` entries that send model outputs to external judge APIs, creating privacy and cost exposure.
* **User pain points:** `378` open issues; heavy Python dependency matrix across `requirements/`; frequent benchmark drift across third-party dataset mirrors.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license, wide `100+` dataset catalog (`dataset-index.yml`), fast 2026 benchmark updates (`AIME2026`, `HLE-Diamond`, `CritPt`), multi-round `GenInferencer`, and `VLMEvalKit` integration.
* **Weaknesses:** Heavy Python environment footprint, install-time `nltk` downloads, and arbitrary Python config execution.
* **Opportunities:** Gives Sharbh a broad external `Interop` benchmark runner without duplicating `100+` third-party dataset loaders in Rust.
* **Threats:** Competes with `lm-eval-harness`, `evalplus`, and domain-specific Rust evaluation harnesses.

---

## Competitive Positioning and TCO

| Dimension | OpenCompass (`0.5.5`) | Sharbh Eval Harness (`srx`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Python + dynamic config scripts | Pure Rust (`srx-sandbox` isolated) |
| Dataset breadth | `100+` external datasets (`dataset-index.yml`) | Focused deterministic verification gates |
| Multimodal bridge | `VLMEvalKit` (`0.5.4+`) | Optional external `Interop` invocation |
| Network posture | Downloads datasets + `nltk` `punkt` | Offline-capable by default |
| Execution role | Optional external model benchmark | First-party coding-agent verification |

* **Operational TCO:** Avoids porting `100+` rapidly changing academic Python benchmarks into Rust while keeping Sharbh's core ADE dependency-free.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Evaluation engineer:** Wants one `Apache-2.0` CLI (`run.py`) comparing OpenAI, Anthropic, Gemini, Qwen, GLM, and DeepSeek across `100+` benchmarks.
* **Research team:** Wants rapid access to 2026 datasets (`CritPt`, `AA-OmniScience`, `HLE-Diamond`, `arena-hard-v2`) and `VLMEvalKit` multimodal scoring.
* **MLOps operator:** Wants `partitioners` and `runners` to parallelize heavy evaluation suites across cluster nodes.
* **Switching costs:** Low; outputs are standard CSV/summary reports and benchmark names shared with `lm-eval-harness`.

---

## STRIDE Threat Model

| Category | Risk in OpenCompass (`0.5.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | External API judge endpoint spoofed | Pin judge URLs and API keys per eval run |
| **Tampering** | Dataset mirror altered mid-benchmark | Pin dataset revisions and record hashes |
| **Repudiation** | Missing model/config hash hides score drift | Store exact config + tag in `srx-audit.db` |
| **Information Disclosure** | `configpath_llmjudge` sends private code externally | Require explicit approval for external judges |
| **Denial of Service** | Unbounded parallel `runners` exhaust GPU/API quota | Cap concurrency and token budgets |
| **Elevation of Privilege** | Python config / `setup.py` executes arbitrary code | Run OpenCompass strictly inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Offline runner triggers `nltk.download` | Install/run failure | Medium | Network error | Pre-cache `punkt` outside air-gapped jobs |
| Unpinned dataset changes prompt formatting | Invalid comparison | Medium | Dataset hash check | Pin release tag (`0.5.5`) and cache snapshot |
| Coding benchmark runs untrusted model output | Host compromise | High | Sandbox policy | Force execution inside `srx-sandbox` |
| LLM-judge rate-limit interrupts suite | Partial scores | Low | Runner exit code | Resume via partitioned task checkpoints |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | LLM evaluation engineers, academic research labs, and MLOps teams benchmarking OpenAI, Anthropic, Gemini, Qwen, GLM, and DeepSeek models across `100+` datasets. |
| **Positioning & Messaging** | Markets an `Apache-2.0` Python evaluation platform (`0.5.5`) with rapid 2026 benchmarks (`CritPt`, `HLE-Diamond`, `AIME2026`), `VLMEvalKit`, and public leaderboards. |
| **Distribution & Acquisition Channels** | Distributed via `open-compass/opencompass` (`7,711` stars, `968` forks, `0.5.5`), `CompassHub`, `CompassRank`, and `opencompass.org.cn/`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source platform (`$0`). Commercial evaluation services and revenue are `Undisclosed` (none verified). |
| **Sales Motion & Adoption Loop** | Research-led open-source adoption driven by leaderboard visibility (`CompassRank`), rapid new benchmark coverage, and modular `dataset-index.yml` configs. |
| **Ecosystem, Partnerships & Moats** | Integrates `VLMEvalKit`, `opencompass/lagent`, and `opencompass/openicl`; competes directly with `lm-eval-harness` and `evalplus`. |
| **Retention, Expansion & Risks** | Heavy Python dependency matrix, offline-breaking `nltk.download` install hooks, `378` open issues, and arbitrary Python config execution complicate enterprise reuse. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Invoke OpenCompass optionally as an isolated external `Interop` evaluation runner inside `srx-sandbox` when comparing model checkpoints against external `100+` Python suites.
* **Zero-lock-in land-and-expand path:** Keep routine patch verification, static checks, and receipts 100% pure Rust and offline-safe while attaching exported OpenCompass summaries to `srx-audit.db` under `MIT` core (`ADR-0008`).
* **Boundary messaging:** Block unapproved `configpath_llmjudge` external egress and never pull Python config execution or `nltk` download hooks into Sharbh's core ADE verification path.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenCompass Effective Today

* Provides an active `Apache-2.0` Python evaluation platform (`7,711` stars, `0.5.5`) spanning `100+` datasets, `VLMEvalKit` multimodal scoring, multi-round `GenInferencer`, and partitioned distributed execution.

### How Sharbh Outperforms or Uses It

* **Optional external eval `Interop`:** Calls OpenCompass inside `srx-sandbox` when teams want broad academic benchmark scores for local or hosted model routers.
* **Pure-Rust verification core:** Sharbh keeps routine patch checks, static analysis, and receipt verification 100% Rust and offline-safe.
* **Strict data-egress guardrails:** Blocks external `configpath_llmjudge` calls unless explicitly approved.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring Python config execution (`run.py`) and `nltk.download` hooks for basic ADE verification.
* Running unvetted third-party benchmark datasets without container or OS sandboxing.
* Sending proprietary code snippets to external LLM judges silently.

---

## Primary Sources

* [open-compass/opencompass Repository (Apache-2.0)](https://github.com/open-compass/opencompass)
* [OpenCompass `0.5.5` Release Notes](https://github.com/open-compass/opencompass/releases/tag/0.5.5)
* [OpenCompass `dataset-index.yml`](https://github.com/open-compass/opencompass/blob/main/dataset-index.yml)
* [OpenCompass Official Portal](https://opencompass.org.cn/)

---

## Cross-References

* [lm-eval-harness Dossier](../lm-eval-harness/README.md)
* [EvalPlus Dossier](../evalplus/README.md)
* [SGLang Dossier](../sglang/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

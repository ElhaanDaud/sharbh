# Ragas

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [vibrantlabsai/ragas](https://github.com/vibrantlabsai/ragas) *(transferred from `explodinggradients/ragas`; `docs.ragas.io`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** evaluation & synthetic test-data library (`src/`, `tests/`, `pyproject.toml`, `ragas quickstart` CLI)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ragas** (`vibrantlabsai/ragas`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vibrantlabsai/ragas` | SPDX `Apache-2.0` | release `v0.4.4` | stars `16,657` | pushed `2026-11-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `ragas quickstart` template scaffolding CLI (`rag_eval`, planned `agent_evals` / `workflow_eval`). |
| **TUI** | None | Console output only. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | None | Python package integrated into external CI and notebooks. |
| **Web** | None | Docs site at `docs.ragas.io` only. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Quickstart templates:** `ragas quickstart rag_eval -o ./my-project` scaffolds a RAG evaluation project (with `agent_evals`, `benchmark_llm`, `prompt_evals`, and `workflow_eval` marked coming soon in README).
* **Python tooling:** Uses `pyproject.toml`, `Makefile`, `mkdocs.yml`, `mkdocs-pdf.yml`, and `.readthedocs.yml`.
* **Agent guidance files:** Root layout includes `.claude/`, `.cursor/`, `CLAUDE.md`, and `SECURITY.md`.

---

## Core Concepts and Technical Mechanisms

* **Objective RAG and LLM evaluation:** Combines LLM-based judge metrics (such as Aspect Critique) with deterministic metrics to replace manual checks.
* **Synthetic test-data generation:** Builds production-aligned evaluation datasets when teams lack labeled golden sets.
* **Production feedback loops:** Feeds live application traces back into regression datasets to evaluate prompt and retrieval changes.
* **Optional external CI `Interop`:** Runs Ragas only in optional external CI jobs to score `sqlite-vec` retrieval without bundling Python into `srx`.
* **CLI quickstart workflow:** Installs via `pip install ragas` (`v0.4.4`) and scaffolds projects via `ragas quickstart rag_eval -o ./my-project`.
* **Built-in evaluation templates:** Includes `rag_eval`, `agent_evals`, `benchmark_llm`, `prompt_evals`, and `workflow_eval`.
* **Repository layout:** Stores code under `src/`, tests under `tests/`, samples in `examples/`, docs in `docs/`, and helpers in `scripts/`.
* **Build and docs configs:** Ships `pyproject.toml`, `Makefile`, `.dockerignore`, `.pre-commit-config.yaml`, `.readthedocs.yml`, `mkdocs.yml`, and `mkdocs-pdf.yml`.
* **Provenance and agent metadata:** Tracks `vibrantlabsai/ragas` (formerly `explodinggradients/ragas`, `docs.ragas.io`) plus `.claude/`, `.cursor/`, `CLAUDE.md`, and `SECURITY.md`.
* **Sharbh parity boundary:** Ships under `Apache-2.0` (`Interop` under `ADR-0007`) and connects optionally to `srx-verify`, `srx-audit.db`, and `Lane0`.

```mermaid
flowchart LR
    Data["RAG Traces / Synthetic Test Set"] --> Cli["ragas quickstart / Python Library (v0.4.4)"]
    Cli --> Met["LLM Judge (Aspect Critique) + Traditional Metrics"]
    Met --> Gate["External CI Regression Score"]
```

---

## Release Notes and Feature Evolution

* **`v0.4.4` (`2026-11-14`, pushed `2026-11-14`, `16,657` stars, `1,952` forks, `Apache-2.0`):** Active evaluation framework transferred from `explodinggradients/ragas` to `vibrantlabsai/ragas`, adding `ragas quickstart rag_eval` project scaffolding, Aspect Critique, synthetic dataset generation, and LangChain/observability hooks.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package structure:** Houses source code in `src/`, tests in `tests/`, docs in `docs/`, examples in `examples/`, and scripts in `scripts/`.
* **Build files:** Managed via `pyproject.toml`, `Makefile`, `.pre-commit-config.yaml`, and `.dockerignore`.

---

## Developer Workflow Analysis

1. **Install library:** Engineer runs `pip install ragas` inside a dedicated Python CI or eval environment.
2. **Scaffold project:** Developer runs `ragas quickstart rag_eval -o ./my-project`.
3. **Generate or load dataset:** Operator generates synthetic test data or loads scrubbed production retrieval traces.
4. **Score retrieval quality:** Team evaluates Aspect Critique and RAG metrics alongside Sharbh's deterministic `Lane0` checks.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python eval library executed externally in CI).
* **GitHub traction:** `16,657` stars, `1,952` forks, and `722` open issues on `vibrantlabsai/ragas` (`Apache-2.0`), release `v0.4.4`.

---

## Security Posture, CVEs, and User Pain Points

* **Judge-model cost and injection risk:** Running LLM-based Aspect Critique on untrusted documents risks prompt injection against the judge and high API token bills.
* **Synthetic dataset leakage:** Generating test data from production traces risks copying secrets or PII into versioned eval fixtures unless scrubbed first.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `722` open issues; several `quickstart` templates still listed as coming soon; Python runtime overhead.

---

## Architectural Trade-offs and Limitations

* **RAG metrics vs code correctness:** Specializes in retrieval and answer-quality scoring, complementing rather than replacing compiler/test `Blind Oracle` checks.
* **External Python CI boundary:** Keeping Ragas strictly as `Interop` preserves Sharbh's zero-Python pure-Rust ADE binaries.
* **Probabilistic judge variance:** Score drift across model versions requires pairing with deterministic recall/precision metrics.

---

## SWOT Analysis

* **Strengths:** Popular `Apache-2.0` RAG evaluation standard (`16,657` stars, `v0.4.4`), synthetic dataset generation, `ragas quickstart` scaffolding, and hybrid traditional + LLM metrics.
* **Weaknesses:** `722` open issues, Python-only dependency stack, several planned templates still incomplete, and judge-model cost/variance.
* **Opportunities:** Clean external CI `Interop` suite for evaluating Sharbh's embedded SQLite FTS5/`sqlite-vec` RAG retrieval quality.
* **Threats:** Built-in deterministic retrieval benchmarks and lighter Rust harnesses trim reliance on heavyweight Python evaluation libraries.

---

## Competitive Positioning and TCO

| Dimension | Ragas (`v0.4.4`) | Sharbh `srx-verify` Role |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python (`pip install ragas`) | Pure-Rust `srx-verify` + CI `Interop` |
| Core focus | RAG metrics + synthetic datasets | Deterministic `Lane0` + `Blind Oracle` |
| Secret handling | Caller responsibility | Scrubbed `srx-audit.db` exports |
| Data locality | Local Python + chosen LLM API | Local-first SQLite default |
| Execution gate | Optional CI scoring | Mandatory pre-merge verification |

* **Operational TCO:** Using Ragas strictly inside optional CI jobs scores RAG retrieval quality with zero bloat added to Sharbh's core runtime.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **RAG engineer:** Wants objective retrieval and answer-quality metrics plus automated synthetic test sets when golden data is missing.
* **CI operator:** Wants quickstart evaluation templates plugged into regression pipelines without rewriting metric code.
* **Security team:** Needs production traces scrubbed for secrets and PII before generating synthetic eval fixtures.
* **Switching costs:** Low; Ragas consumes standard JSON/CSV trace exports cleanly.

---

## STRIDE Threat Model

| Category | Risk in Ragas (`v0.4.4`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Manipulated RAG passage deceives judge metric | Combine judge checks with deterministic recall |
| **Tampering** | Eval fixture drift alters baseline silently | Pin dataset hashes in Git / `srx-audit.db` |
| **Repudiation** | Unlogged judge version hides metric change | Stamp model IDs on every eval run |
| **Information Disclosure** | Production trace leaks secrets into synthetic data | Scrub traces via `ByoProxyInjected` filters |
| **Denial of Service** | Synthetic test generation spikes LLM billing | Cap dataset size and token spend in CI |
| **Elevation of Privilege** | Un-sandboxed Python eval runs untrusted hooks | Isolate CI eval runner inside containers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Secrets copied into synthetic eval fixture | Sensitive data committed to Git | High | Pre-commit secret scanner | Scrub production traces before generation |
| Judge model upgrade shifts scores | False CI regression alerts | Medium | Version pin | Pin judge model and track deterministic metrics |
| Token budget overrun during dataset gen | Unexpected API cost | Medium | Spend cap | Bound row count and token limits |
| Missing template (`agent_evals`) | Setup friction | Low | Docs check | Rely on stable `rag_eval` or custom JSON export |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | RAG engineers, ML platform teams, and CI operators who benchmark retrieval relevance and generate synthetic test sets when golden labels are scarce. |
| **Positioning & Messaging** | Open-source `Apache-2.0` Python evaluation toolkit (`v0.4.4`) that pairs deterministic metrics, LLM Aspect Critique, and `ragas quickstart` scaffolding. |
| **Distribution & Acquisition Channels** | `vibrantlabsai/ragas` (`16,657` stars, `1,952` forks), PyPI (`pip install ragas`), `docs.ragas.io`, and LangChain/observability integrations. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` Python library; commercial platform offerings or revenue from `vibrantlabsai` remain `Undisclosed` in the open repository. |
| **Sales Motion & Adoption Loop** | `ragas quickstart rag_eval -o ./my-project` gets teams running in minutes; production trace feedback loops embed Ragas into recurring CI checks. |
| **Ecosystem, Partnerships & Moats** | Deep Python ML ecosystem mindshare, `.claude`/`.cursor` guidance artifacts, and synthetic dataset generation build habit before golden sets exist. |
| **Retention, Expansion & Risks** | `722` open issues, incomplete `quickstart` templates (`agent_evals`, `workflow_eval`), judge-model API cost, and PII leak risks in synthetic datasets challenge scale. |

### Sharbh Counter-GTM Playbook

* **Bridge compatibility:** Support Ragas strictly as an optional external CI `Interop` scorer (`ADR-0007`) consuming scrubbed JSON/CSV exports from `srx-audit.db` and `sqlite-vec` retrieval runs.
* **Zero-lock-in path:** Gate code merges on deterministic pure-Rust `srx-verify`, `Lane0`, and `Blind Oracle` checks while reserving LLM Aspect Critique for non-blocking RAG quality audits.
* **Boundary messaging:** Scrub secrets via `ByoProxyInjected` filters before synthetic generation and keep Python eval dependencies outside Sharbh's `MIT` developer binary.

---

## How Sharbh Surpasses or Uses This

### What Makes Ragas Effective Today

* Offers a mature `Apache-2.0` RAG evaluation and synthetic test-generation toolkit (`16,657` stars, `v0.4.4`) uniting traditional metrics, Aspect Critique, and `ragas quickstart` templates.

### How Sharbh Outperforms or Uses It

* **Optional CI `Interop`:** Exports scrubbed retrieval traces from Sharbh's SQLite FTS5/`sqlite-vec` index to Ragas in CI with zero Python bundled into `srx`.
* **Deterministic-first gates:** Reserves LLM-judge RAG scoring for subjective checks while gating code merges strictly on `Lane0` and `Blind Oracle`.
* **Secret-scrubbed datasets:** Redacts credentials before any production trace enters synthetic test generation (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Python dependency weight inside the core developer ADE binary.
* Un-scrubbed production trace ingestion into synthetic datasets.
* Relying on probabilistic LLM judges as the sole regression gate.

---

## Primary Sources

* [vibrantlabsai/ragas Repository (Apache-2.0)](https://github.com/vibrantlabsai/ragas)
* [Ragas Documentation](https://docs.ragas.io)

---

## Cross-References

* [DeepEval Dossier](../deepeval/README.md)
* [SWE-bench Dossier](../swe-bench/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

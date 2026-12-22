# DeepEval

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [confident-ai/deepeval](https://github.com/confident-ai/deepeval) (`deepeval.com`)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** evaluation framework (`deepeval/`, `pyproject.toml`, `poetry.lock`, `.claude-plugin/`, `.cursor-plugin/`, `skills/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **DeepEval** (`confident-ai/deepeval`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `confident-ai/deepeval` | SPDX `Apache-2.0` | release `python-v4.2.4` | stars `20,380` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Pytest-style CLI runner executing local unit-test evals for LLM apps and agents. |
| **TUI** | None | Console test output only. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Partial | Ships `.claude-plugin/`, `.cursor-plugin/`, and `skills/` integration assets. |
| **Web** | Partial | Optional hosted dashboard at `confident-ai.com`; core evals run locally on-machine. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Agent plugin manifests:** Includes root `.claude-plugin/`, `.cursor-plugin/`, `skills/`, and `setup-wizard/`.
* **Citation and governance files:** Maintains `CITATION.cff`, `LICENSE.md`, `MAINTAINERS.md`, `DOCS.md`, and `SECURITY.md` / `CONTRIBUTING.md`.
* **Local SQLite support:** Root layout includes `sqlite/` alongside `deepeval/`, `examples/`, and `pyproject.toml` / `poetry.lock`.

---

## Core Concepts and Technical Mechanisms

* **Pytest-like LLM unit testing:** Adapts familiar unit-test ergonomics to evaluate AI agents, voice agents, multi-turn chatbots, and RAG pipelines.
* **Local-first metric suite:** Implements research-backed metrics including G-Eval, task completion, answer relevancy, and hallucination checks on the local workstation.
* **LLM-as-a-judge and NLP models:** Combines `LLM-as-a-judge` evaluators with local NLP checks and optional hosted tracking via `confident-ai.com` (`deepeval.com`).
* **Optional external CI `Interop`:** Consumes Sharbh traces or agent outputs in external CI jobs without embedding Python into `srx`.
* **Python package layout:** Stores framework code in `deepeval/`, examples in `examples/`, and sample agent tests in `test_pydantic_agent.py`.
* **Dependency and build manifests:** Declares packages in `pyproject.toml`, `poetry.lock`, and `MANIFEST.in` alongside release `python-v4.2.4`.
* **Onboarding and plugin tooling:** Ships `setup-wizard/`, `skills/`, `.claude-plugin/`, `.cursor-plugin/`, and `.env.example` inside `confident-ai/deepeval`.
* **Documentation and governance files:** Maintains `DOCS.md`, `CONTRIBUTING.md`, `MAINTAINERS.md`, `SECURITY.md`, `CITATION.cff`, and `LICENSE.md` (`Apache-2.0`).
* **Sharbh parity boundary:** Maps evaluation runs to `srx-verify`, `srx-agent`, `srx-audit.db`, and `OTLP` telemetry instead of a mandatory Python runtime.
* **Security and license posture:** Classifies `deepeval` as `Interop` under `ADR-0007` and isolates external execution with `Landlock` (`Lane0`).

```mermaid
flowchart LR
    Out["Sharbh srx-agent / RAG Outputs"] --> Py["DeepEval Test Suite (Python / Pytest)"]
    Py --> Met["G-Eval / Task Completion / Relevancy / Hallucination"]
    Met --> Ci["Local Machine / CI Pass-Fail Gate"]
    Met --> Cloud["Optional Confident AI Cloud"]
```

---

## Release Notes and Feature Evolution

* **`python-v4.2.4` (`2026-09-22`, pushed `2026-12-21`, `20,379` stars, `2,490` forks, `Apache-2.0`):** Release titled *"Introducing Jev in DeepEval"*, maintaining active daily commits across agent plugins (`.claude-plugin/`, `.cursor-plugin/`), `skills/`, voice-agent evals, and RAG metrics.

---

## Application Settings, Keybindings, and Configuration Schema

* **Python packaging:** Managed via `pyproject.toml`, `poetry.lock`, and `MANIFEST.in`.
* **Environment template:** Uses root `.env.example` for optional judge-model keys and Confident AI tokens.
* **Test samples:** Ships `test_pydantic_agent.py` and `examples/` at repo root.

---

## Developer Workflow Analysis

1. **Install Python eval harness:** Engineer installs `deepeval` inside an isolated CI or eval Python environment.
2. **Author metric test cases:** Developer writes Pytest-style assertions covering G-Eval, task completion, answer relevancy, and hallucination.
3. **Run local evals:** Operator executes evals locally on-machine against recorded `srx-agent` outputs or RAG traces.
4. **Gate merges in CI:** Team combines DeepEval semantic checks with Sharbh's deterministic `Lane0`/`Blind Oracle` verification gates.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python eval framework running out-of-process in CI).
* **GitHub traction:** `20,379` stars, `2,490` forks, and `1,199` open issues on `confident-ai/deepeval` (`Apache-2.0`), release `python-v4.2.4`.

---

## Security Posture, CVEs, and User Pain Points

* **Judge-model prompt injection:** Evaluated untrusted agent outputs can manipulate LLM-as-a-judge scores unless inputs are framed and sanitized.
* **Optional cloud telemetry risk:** Teams handling proprietary code must keep eval runs local and disable optional Confident AI uploads explicitly.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `1,199` open issues; heavy Python/NLP dependency tree; `LLM-as-a-judge` scores carry variance and API cost.

---

## Architectural Trade-offs and Limitations

* **Probabilistic judge vs deterministic oracle:** Useful for RAG/chatbot quality, yet secondary to deterministic compiler, unit-test, and `Blind Oracle` checks for coding tasks.
* **Python CI dependency:** Running outside `srx` keeps Sharbh's core pure-Rust binary tiny and free of Python runtime bloat.
* **Open-source plus cloud funnel:** Readme prominently promotes `confident-ai.com`, requiring careful opt-out of cloud uploads in regulated environments.

---

## SWOT Analysis

* **Strengths:** Widely adopted `Apache-2.0` eval suite (`20,379` stars), familiar Pytest ergonomics, local-first execution option, rich metrics (G-Eval, hallucination, relevancy), and agent plugin support.
* **Weaknesses:** `1,199` open issues, Python dependency weight, variance/cost in LLM-as-a-judge scoring, and optional SaaS promotion.
* **Opportunities:** Clean external `Interop` target for teams already running DeepEval in CI alongside Sharbh's `OTLP` spans and `Blind Oracle`.
* **Threats:** Deterministic Rust eval suites and structured verification lanes reduce dependence on expensive Python LLM-as-a-judge pipelines.

---

## Competitive Positioning and TCO

| Dimension | DeepEval (`python-v4.2.4`) | Sharbh `srx-verify` Role |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python / Pytest / local NLP | Pure-Rust `srx-verify` + optional CI `Interop` |
| Evaluation style | LLM-as-a-judge + NLP metrics | Deterministic `Lane0` + `Blind Oracle` |
| Data locality | Local default + optional SaaS | Strictly local `srx-audit.db` by default |
| Cost profile | Judge-model token spend | Zero-LLM `Lane0` first, opt-in judge |
| Plugin reach | Claude / Cursor plugins, Skills | Standard `OTLP` / JSON export |

* **Operational TCO:** Consuming DeepEval as an optional CI `Interop` suite avoids bundling Python NLP libraries inside `srx` while supporting existing team evals.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Eval engineer:** Wants Pytest-style automated checks for G-Eval, task completion, relevancy, and hallucination inside CI.
* **ML operator:** Wants local-first evaluation execution without mandatory cloud trace uploads to third-party SaaS.
* **Engineering team:** Needs deterministic build/test checks first, reserving LLM-as-a-judge evals for subjective RAG or voice outputs.
* **Switching costs:** Low; DeepEval reads standard JSON/OTLP outputs exported cleanly by Sharbh.

---

## STRIDE Threat Model

| Category | Risk in DeepEval (`python-v4.2.4`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Manipulated output tricks LLM-as-a-judge into passing | Pair with deterministic `Blind Oracle` checks |
| **Tampering** | Eval script modifies test fixtures silently | Run evals on immutable snapshots in CoW worktrees |
| **Repudiation** | Local judge runs omit model/seed versions | Stamp eval receipts inside `srx-audit.db` |
| **Information Disclosure** | Optional cloud upload sends private code traces | Keep `OTLP` local-first; block unintended egress |
| **Denial of Service** | Large judge sweeps burn API quotas | Enforce hard token budgets per CI job |
| **Elevation of Privilege** | Un-sandboxed Python eval executes repo code | Isolate CI runners with `Landlock`/containers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Judge-model drift changes pass scores | Flaky CI gates | Medium | Version pin + baseline | Pin judge model IDs; gate merges deterministically |
| Accidental Confident AI upload | Private trace exfiltration | High | Egress policy gate | Local-only mode by default |
| Python NLP install breaks CI runner | Failed eval pipeline | Medium | Lockfile check | Isolate DeepEval in dedicated CI job |
| Output injects instructions to judge | Inflated hallucination/pass score | High | Framing + secondary check | Treat evaluated output as untrusted data |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python ML engineers, RAG/chatbot developers, and eval teams who want Pytest-style unit tests for LLM outputs, voice agents, and multi-turn bots. |
| **Positioning & Messaging** | Frames `DeepEval` (`python-v4.2.4`) as the familiar Pytest unit-test framework for LLMs with local-first G-Eval, task completion, answer relevancy, and hallucination metrics. |
| **Distribution & Acquisition Channels** | High-velocity GitHub (`20,380` stars snapshot, `2,490` forks), `deepeval.com`, PyPI/Poetry installs, `.claude-plugin/`, `.cursor-plugin/`, and `skills/` bundles. |
| **Pricing, Packaging & Monetization** | Core framework is free `Apache-2.0` for local execution; README funnels users toward hosted tracking at `confident-ai.com` (commercial SaaS tiers `Undisclosed` in dossier). |
| **Sales Motion & Adoption Loop** | Developer-led PLG: install via `pyproject.toml`, run `test_pydantic_agent.py`-style local Pytest assertions with `.env.example` keys, then optionally connect Confident AI dashboards. |
| **Ecosystem, Partnerships & Moats** | Broad academic metric library (G-Eval, hallucination), local `sqlite/` option, `setup-wizard/`, and direct `.claude-plugin/` plus `.cursor-plugin/` integrations. |
| **Retention, Expansion & Risks** | Heavy Python and NLP package tree, `1,199` open issues, probabilistic `LLM-as-a-judge` API cost and variance, prompt-injection sensitivity, and accidental cloud upload risk. |

### Sharbh Counter-GTM Playbook

* **Optional CI eval bridge:** Export structured JSON and `OTLP` spans from `srx-agent` into external `DeepEval` CI jobs for teams that run Pytest-style RAG or voice evaluations (`ADR-0007`).
* **Zero-lock-in native workflow:** Execute deterministic zero-LLM `Lane0` compiler checks and sealed `Blind Oracle` checks in pure-Rust `srx-verify` before any probabilistic `LLM-as-a-judge` sweep.
* **Optional-tool boundary:** Keep Python NLP libraries out of `srx` binaries and store default receipts locally inside `srx-audit.db` with zero accidental SaaS trace uploads.

---

## How Sharbh Surpasses or Uses This

### What Makes DeepEval Effective Today

* Makes LLM evaluation approachable (`20,379` stars, `Apache-2.0`, `python-v4.2.4`) with Pytest-style assertions, local-first G-Eval/relevancy/hallucination metrics, and Claude/Cursor plugin support.

### How Sharbh Outperforms or Uses It

* **Zero-bloat CI `Interop`:** Exports structured JSON and `OTLP` traces into external DeepEval CI suites without embedding Python into `srx`.
* **Deterministic-first gating:** Runs zero-LLM `Lane0` and sealed `Blind Oracle` verification before spending tokens on probabilistic LLM judges.
* **Local-only default:** Stores receipts in `srx-audit.db` with zero accidental SaaS trace uploads (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Python and NLP package overhead inside the primary developer IDE runtime.
* Relying on probabilistic LLM-as-a-judge scores as the sole gate for code correctness.
* `1,199`-issue monolithic eval framework bundling SaaS upsell paths.

---

## Primary Sources

* [confident-ai/deepeval Repository (Apache-2.0)](https://github.com/confident-ai/deepeval)
* [DeepEval Documentation (deepeval.com)](https://deepeval.com)

---

## Cross-References

* [SWE-bench Dossier](../swe-bench/README.md)
* [Helicone Dossier](../helicone/README.md)
* [OpenTelemetry GenAI Dossier](../opentelemetry-genai/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

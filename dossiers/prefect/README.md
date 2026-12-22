# Prefect

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [PrefectHQ/prefect](https://github.com/PrefectHQ/prefect) *(`prefect.io`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** (`>=3.11,<3.16`) workflow orchestration framework (`pyproject.toml`, `src/prefect/`, `client/`, `ui-v2/`, `formal/`, `uv.lock`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prefect** (`PrefectHQ/prefect`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `PrefectHQ/prefect` | SPDX `Apache-2.0` | release `3.9.8` | stars `24,368` | pushed `2026-12-22` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `prefect` Python CLI (`click>=8.0,<9`) managing servers, workers, deployments, and flows. |
| **TUI** | None | CLI output and logs; no full-screen TUI. |
| **Desktop GUI** | None | Browser dashboard (`ui/`, `ui-v2/`). |
| **IDE** | Partial | Ships `AGENTS.md`, `.claude`, `REVIEW.md`, and `schemas/` for developer/agent tooling. |
| **Web** | Full | Self-hosted dashboard (`ui/`, `ui-v2/`) and Prefect Cloud SaaS. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | Responsive web UI only. |
| **TV** | Partial | Flow-run observability dashboard usable on status displays. |

### Hidden Flags, Environment Variables, and Wrappers

* **Formal verification folder:** Repository root includes `formal/` alongside `benches/`, `compat-tests/`, `integration-tests/`, and `load_testing/`.
* **Modern Python packaging:** Uses `hatchling` + `versioningit`, `uv.lock`, `justfile`, `pyrightconfig-ci.json`, and targets Python `3.11`–`3.15` (`requires-python = ">=3.11,<3.16"`).
* **Dual storage backends:** `pyproject.toml` pulls both `aiosqlite` (local) and `asyncpg` + `alembic` (Postgres server deployments).
* **Active AI-assisted PR hygiene:** Recent `3.9.9.dev*` releases integrate `prefect-aws` (`0.8.3`), `prefect-dbt`, and automated test-flakiness fixes.

---

## Core Concepts and Technical Mechanisms

* **Code-first Python DAG orchestration:** Decorates standard Python functions to schedule, retry, observe, and recover data/ML/infrastructure pipelines (`src/prefect/`).
* **Decoupled server and worker model:** Separates API/metadata persistence (`aiosqlite`, `asyncpg`, `alembic`) from execution workers (`docker>=4.0,<8.0`, cloud integrations like `prefect-aws`).
* **Event and notification hooks:** Bundles `apprise>=2.2.0,<3.0.0`, `jinja2>=3.1.6,<4.0.0`, and `cryptography>=36.0.1` for alerts, templating, and encrypted secrets.
* **Schema-driven API boundary:** Ships `client/` and `schemas/` alongside dual frontend trees (`ui/`, `ui-v2/`) for REST orchestration control.
* **Compatibility and load testing:** Maintains dedicated `compat-tests/`, `load_testing/`, and `formal/` suites verifying server/client behavior across releases.
* **Why Sharbh uses it as Interop:** Sharbh runs its own build, sync, and multi-agent DAG orchestration natively in pure Rust (`srx-xtask`, `srxd`), while treating Prefect (`Apache-2.0`) strictly as an optional `Interop` target for repos that already orchestrate Python data pipelines.

```mermaid
flowchart LR
    Pipe["Target Python Flows (prefect)"] --> Sbx["srx-sandbox (Pure Rust)"]
    Sbx -.->|"Optional Interop"| Pref["Prefect 3.9.x (Apache-2.0 Python)"]
    Pref --> DB["aiosqlite / asyncpg + alembic"]
    Pref --> Work["Workers (docker / prefect-aws)"]
```

---

## Release Notes and Feature Evolution

* **`3.9.9.dev6` (`2026-12-22`, stable `3.9.8` `2026-12-10`, `24,367` stars, `2,770` forks, `Apache-2.0`):** Fixes flaky test-project `copytree` race by ignoring `__pycache__` (`#24529`) and fixes `hosted_api_server` startup.
* **`3.9.9.dev5` (`2026-12-19`):** Updates `prefect-aws` integration pin (`#24476`) and reuses computed defaults/decorator context during flow loading.
* **`3.9.9.dev4` (`2026-12-18`):** Adds release notes for `prefect-aws==0.8.3` (`#24420`) and updates `prefect-dbt` pin.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build config (`pyproject.toml`):** `hatchling` + `versioningit`, `requires-python = ">=3.11,<3.16"`, `license = { text = "Apache-2.0" }`, `uv.lock`.
* **Key dependencies:** `aiosqlite`, `alembic`, `apprise`, `asyncpg`, `click`, `cryptography`, `dateparser`, `docker`, `jinja2`.
* **Repository layout:** `src/prefect/`, `client/`, `schemas/`, `ui/`, `ui-v2/`, `formal/`, `benches/`, `compat-tests/`, `load_testing/`, `integration-tests/`, `Dockerfile.sqlite-builder`, `justfile`, and `uv.lock`.

---

## Developer Workflow Analysis

1. **Install in isolated venv:** Operator installs `prefect` inside a repo-local `uv` virtual environment (`>=3.11,<3.16`).
2. **Author flows locally:** Engineer tests Python flows and retries against `aiosqlite`-backed ephemeral server runs.
3. **Verify in sandbox:** Sharbh runs Prefect unit/integration checks inside `srx-sandbox` without exposing host Docker sockets automatically.
4. **Deploy externally:** MLOps team runs production workers against external Postgres (`asyncpg`) or Prefect Cloud outside Sharbh.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `24,367` stars, `2,770` forks, and `833` open issues on `PrefectHQ/prefect` (`Apache-2.0`), stable `3.9.8` / dev `3.9.9.dev6`.
* **Runtime benchmarks:** Repo tracks `benches/` and `load_testing/`; `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Arbitrary Python + Docker execution:** Flow workers execute arbitrary Python code and depend on `docker>=4.0,<8.0`, so untrusted repos must stay isolated inside `srx-sandbox`.
* **Template rendering surface:** Bundled `jinja2>=3.1.6` requires safe sandboxing when rendering user-supplied templates or notifications (`apprise`).
* **External credential scope:** Integrations (`prefect-aws`, `prefect-dbt`) carry cloud IAM credentials that must never leak into untrusted agent runs.
* **User pain points:** `833` open issues; heavy Python dependency footprint (`alembic`, `asyncpg`, `docker`, `apprise`); `ui` / `ui-v2` transition complexity.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license (`24,367` stars), Python `3.11`–`3.15` support, `uv.lock` hygiene, `formal/` + `compat-tests/` + `load_testing/`, and rich ecosystem integrations (`prefect-aws`, `prefect-dbt`).
* **Weaknesses:** Heavy Python/Docker runtime footprint; `833` open issues; dual `ui`/`ui-v2` maintenance overhead.
* **Opportunities:** Gives Sharbh a clean `Apache-2.0` `Interop` target for Python data/ML orchestration repositories.
* **Threats:** Competes with `temporal`, `dagster`, and lightweight Rust/WASI workflow engines for reliability-critical agent graphs.

---

## Competitive Positioning and TCO

| Dimension | Prefect (`3.9.x`) | Sharbh Orchestrator (`srxd` / `srx-xtask`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Python `3.11`–`3.15` + optional Docker | Pure Rust (`Edition 2024`) |
| Metadata store | `aiosqlite` / `asyncpg` + `alembic` | Embedded local audit/state store |
| Target domain | Data / ML / ETL pipelines | Multi-agent ADE & repo verification |
| Web UI | Self-hosted `ui/` + `ui-v2/` + Cloud | Native Desktop/TUI/Web surfaces |
| Role in Sharbh | Optional external pipeline `Interop` | First-party orchestration core |

* **Operational TCO:** Keeps Sharbh's core Python-free and lightweight while supporting enterprise Python data teams running existing Prefect flows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants resilient Python flow retries, `prefect-aws`/`prefect-dbt` integrations, and `aiosqlite` local testing.
* **MLOps team:** Wants observable `ui-v2/` dashboards and `alembic`-backed Postgres server deployments.
* **Platform operator:** Wants `uv.lock` reproducibility and isolated worker execution without Docker-socket privilege escalation.
* **Switching costs:** Medium to high for large flow graphs tied to Prefect decorators and deployment blocks; zero for Sharbh core.

---

## STRIDE Threat Model

| Category | Risk in Prefect (`3.9.x`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged worker token calls Prefect API | Pin endpoint URLs + scoped secrets externally |
| **Tampering** | Malicious `jinja2` or Python flow edit | Review diffs + isolate execution in `srx-sandbox` |
| **Repudiation** | Ad-hoc flow rerun obscures lineage | Record flow ID + exit status in `srx-audit.db` |
| **Information Disclosure** | `apprise` alert leaks sensitive payload | Block outbound notification webhooks by default |
| **Denial of Service** | Unbounded retries/concurrency exhaust host | Apply timeouts and worker caps |
| **Elevation of Privilege** | Worker mounts host Docker socket | Deny Docker socket passthrough in `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Untrusted flow accesses host Docker socket | Container/host escape | Critical | Sandbox mount check | Block Docker socket inside `srx-sandbox` |
| `hosted_api_server` startup flake | Local test failure | Low | Startup health check | Pin `3.9.9.dev6+` / stable patch releases |
| `__pycache__` race during `copytree` | Flaky CI tests | Low | Test failure log | Ignore `__pycache__` per `#24529` |
| External `prefect-aws` leaks creds | Cloud exposure | High | Secret scanner | Keep cloud credentials out of agent env |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data engineers, MLOps teams, and Python platform operators orchestrating scheduled, retried, and observable data/infrastructure pipelines. |
| **Positioning & Messaging** | Markets code-first resilient Python workflow orchestration (`prefect.io`, `3.9.8` / `3.9.9.dev6`, Python `3.11`–`3.15`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `PrefectHQ/prefect` (`24,367` stars, `2,770` forks), PyPI (`prefect`), `uv.lock`, Docker images, `ui-v2/`, and Prefect Cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` self-hosted orchestrator (`$0`) paired with managed Prefect Cloud tiers. Commercial pricing and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up Python developer adoption via `aiosqlite` local runs and decorator ergonomics, expanding into Postgres (`asyncpg`) or managed cloud workers. |
| **Ecosystem, Partnerships & Moats** | Integration pins (`prefect-aws`, `prefect-dbt`), `formal/` + `compat-tests/` suites, and `ui-v2/` observability dashboards across Python data teams. |
| **Retention, Expansion & Risks** | Heavy Python/Docker worker footprint, `833` open issues, and dual `ui/` + `ui-v2/` complexity leave room for lightweight pure-Rust agent orchestration. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Run tests and dry-runs for external Python Prefect repos optionally inside `srx-sandbox` without adding Python to Sharbh core.
* **Zero-lock-in land-and-expand path:** Let data teams keep existing Prefect flows while Sharbh orchestrates coding-agent DAGs natively in pure-Rust `srxd` and `srx-xtask` with `srx-audit.db` receipts.
* **Boundary messaging:** Deny ambient host Docker socket mounts and outbound `apprise` webhooks by default during untrusted workflow runs (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Prefect Effective Today

* Provides an `Apache-2.0` Python workflow orchestrator (`24,367` stars, `3.9.8` / `3.9.9.dev6`) with Python `3.11`–`3.15` support, `uv.lock` packaging, `aiosqlite`/`asyncpg` flexibility, `formal/` tests, and strong `prefect-aws`/`prefect-dbt` integrations.

### How Sharbh Outperforms or Uses It

* **Optional pipeline `Interop`:** Runs tests and dry-runs for external Prefect repos inside `srx-sandbox` without installing Python into Sharbh core.
* **Pure-Rust agent DAGs:** Uses `srxd` and `srx-xtask` for low-latency coding-agent orchestration with zero Docker or Python server overhead.
* **Fail-closed socket policy:** Denies host Docker socket and outbound `apprise` webhooks during untrusted repo execution.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring Python `3.11`+, `alembic`, and Docker workers to orchestrate local coding agents.
* Exposing host Docker sockets to unvetted workflow scripts.
* Carrying dual legacy/new web UI trees (`ui/` + `ui-v2/`) inside the core runtime.

---

## Primary Sources

* [PrefectHQ/prefect Repository (Apache-2.0)](https://github.com/PrefectHQ/prefect)
* [Prefect Official Website](https://prefect.io)
* [Prefect `pyproject.toml`](https://github.com/PrefectHQ/prefect/blob/main/pyproject.toml)
* [Prefect `3.9.9.dev6` Release Notes](https://github.com/PrefectHQ/prefect/releases/tag/3.9.9.dev6)

---

## Cross-References

* [Temporal Dossier](../temporal/README.md)
* [just Dossier](../just/README.md)
* [uv Dossier](../uv/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

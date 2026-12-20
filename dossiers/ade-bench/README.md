# ADE-bench (`dbt-labs/ade-bench`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses (cross-references Section 10 Domain B)
* **Source / Distribution:** [dbt-labs/ade-bench](https://github.com/dbt-labs/ade-bench)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Python CLI (`ade run`), `Docker` / `Docker Compose` sandboxes, real `dbt` projects, `DuckDB` and `Snowflake` backends
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`ade-bench`** (`dbt-labs/ade-bench`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dbt-labs/ade-bench` | SPDX `Apache-2.0` | release `databases` | stars `129` | pushed `2026-09-30` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

ADE-bench (`dbt-labs/ade-bench`), created by Benn Stancil in collaboration with `dbt Labs`, is an `Apache-2.0` analytics and data-engineering benchmark adapting `Terminal-Bench`-style sandboxing to layered `dbt` projects and SQL warehouses.

* **Full layered `dbt` repositories:** Evaluates agents inside multi-layer `dbt` projects (staging, intermediate, marts, macros, third-party packages, configs) rather than isolated one-line SQL prompts.
* **`DuckDB` and `Snowflake` targets:** Supports zero-cost local `DuckDB` files alongside cloud `Snowflake` warehouses for realistic analytics coverage.
* **`Docker Compose` task isolation:** Runs every evaluation task inside a fresh disposable container preventing state leaks across benchmark trials.
* **Realistic friction setup (`setup.sh`):** Injects pre-execution defects such as deleted intermediate models, altered upstream schemas, or subtle semantic bugs before the agent runs.
* **Ticket-shaped prompts:** Tests whether agents inspect data lineage, resolve ambiguity, and modify dependent models under messy real-world requests.
* **Deterministic `dbt test` grading:** Grades solutions by executing real `dbt` tests and comparing result-table outputs against expected data invariants instead of LLM judges.
* **`MCP` and skill ablation:** Measures lift from `dbt-mcp` servers and custom agent skills versus raw prompt baselines.
* **Modular `ade` CLI:** Drives task selection, container setup, model/agent execution, and pass/fail scoring reproducibly.
* **Distinct from `adebench-memory`:** Separate project from `adecubed/adebench`, which grades deterministic agent memory recall rather than analytics engineering.
* **Domain-B evaluation role:** Complements `Terminal-Bench` and `SWE-bench` with real warehouse transformation tasks.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Python `ade` CLI (`ade run`) managing `Docker Compose` sandboxes, task setup, and `dbt test` grading. |
| TUI | None | Batch stdout progress logs and summary tables. |
| Desktop GUI | None | No desktop app. |
| IDE | None | External CI/eval suite only; no IDE extension. |
| Web | None | No built-in web service or dashboard. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Local vs cloud warehouse flags:** Tasks run offline locally on `DuckDB` or target `Snowflake` when cloud warehouse credentials are supplied.
* **Task setup scripts:** Each benchmark scenario bundles a `setup.sh` mutating seed data or model files deterministically before invoking the agent harness.
* **`MCP` harness integration:** Supports attaching `dbt-mcp` servers or custom data-agent configs to compare raw vs tool-augmented completion rates.
* **Container prerequisite:** Requires `Docker` / `Docker Compose` and Python tooling installed outside Sharbh's native runtime.

---

## Architecture

```mermaid
flowchart LR
  CLI["ade run CLI (Python, Apache-2.0)"] --> Box["Docker Compose Sandbox"]
  Setup["setup.sh (Broken Models / Schema Drift)"] --> Box
  Box --> DBT["dbt Project + DuckDB or Snowflake"]
  DBT --> Agent["Agent Under Test (+ Optional dbt-mcp)"]
  Agent --> Test["dbt test + Result-Table Invariants"]
  Test --> Score["Deterministic Pass / Fail Report"]
```

* Grading finished warehouse tables via real `dbt test` runs eliminates noisy LLM-judge variance while testing full multi-file lineage reasoning.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `129` GitHub stars, release tag `databases`, pushed `2026-09-30`, license `Apache-2.0`.
* **Cost split:** `DuckDB` tasks execute locally with zero warehouse spend; full `Snowflake` tasks require external cloud credentials and compute budgets.
* **Benchmark note:** Sharbh contains no committed `ade-bench` pass-rate table for `srx-agent` yet.

---

## Architectural Trade-offs, Security & User Pain Points

* **Docker and Python weight:** Requires `Docker Compose` and Python tooling outside Sharbh's pure-Rust workspace—unsuitable inside desktop binaries.
* **Narrow domain scope:** Covers `dbt` and SQL warehouse engineering only, missing Rust compilation, PTY multiplexing, UI latency, and security policies.
* **Cloud warehouse billing risk:** Running `Snowflake` eval matrices can burn cloud credits unless tightly scoped to `DuckDB` smoke sets in routine CI.
* **Credential exposure:** Passing static `Snowflake` keys into agent containers risks leakage without short-lived host proxy tokens.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Replaces subjective LLM grading with deterministic `dbt test` and result-table assertions.
* Tests authentic analytics workflows spanning multi-file DAGs, macros, lineage, and ambiguous tickets.
* Pairs cleanly with local `DuckDB` and `Apache-2.0` `dbt-mcp` for reproducible offline runs.

### How Sharbh Outperforms or Uses It
* **Out-of-process Domain B eval (`Interop`):** Invokes `ade-bench` strictly from CI or `srx-verify` Tier 2 evals covering `duckdb`, `dbt-mcp`, and `DbBranchProvider`.
* **Zero Python/Docker in core:** Keeps Python and `Docker Compose` completely outside Sharbh's `<50 MB` idle pure-Rust `srxd`.
* **Proxy-isolated warehouse creds:** Routes any `Snowflake` eval calls through short-lived host proxy credentials rather than plaintext worker env vars.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory `Docker` daemon for daily local `DuckDB` development.
* No subjective LLM-judge scoring replacing deterministic test assertions.
* No plaintext cloud warehouse secrets exposed inside agent containers.

---

## Primary Sources

* [dbt-labs/ade-bench GitHub repository](https://github.com/dbt-labs/ade-bench)
* [dbt Labs ADE-bench announcement](https://www.getdbt.com/)
* [Apache License 2.0 specification](https://www.apache.org/licenses/LICENSE-2.0)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [dbt OSS Dossier](../dbt-oss/README.md)
* [Design Directory Index](../README.md)

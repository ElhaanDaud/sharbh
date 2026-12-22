# ADE-bench (`dbt-labs/ade-bench`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses (cross-references Section 10 Domain B)
* **Source / Distribution:** [dbt-labs/ade-bench](https://github.com/dbt-labs/ade-bench)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Python CLI (`ade run`), `Docker` / `Docker Compose` sandboxes, real `dbt` projects, `DuckDB` and `Snowflake` backends
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`ade-bench`** (`dbt-labs/ade-bench`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dbt-labs/ade-bench` | SPDX `Apache-2.0` | release `databases` | stars `129` | pushed `2026-09-30` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `Python` `ade` CLI (`ade run`) drives `Docker Compose` sandboxes, setup, and `dbt test` grading. |
| **TUI** | None | Batch stdout logs and summary tables only. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | External CI/eval suite only; no IDE extension. |
| **Web** | None | No built-in web service or dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local vs. cloud warehouse flags:** Runs offline on `DuckDB` or targets `Snowflake` when cloud creds are supplied.
* **Task setup scripts:** Each scenario ships a `setup.sh` that injects seed mutations or broken models before the agent starts.
* **`MCP` harness integration:** Attaches `dbt-mcp` or custom skills to measure lift over raw prompt baselines.
* **Container prerequisite:** Needs `Docker`/`Docker Compose` and `Python` outside Sharbh's pure-Rust runtime.

---

## Core Concepts and Technical Mechanisms

`ADE-bench` (`dbt-labs/ade-bench`, release `databases`, `Apache-2.0`) adapts `Terminal-Bench`-style sandboxing to layered `dbt` analytics repos on `DuckDB` and `Snowflake` with deterministic `dbt test` grading.

* **Layered `dbt` repos:** Tests agents inside real staging, intermediate, and mart layers with macros and packages—not one-line `SQL`.
* **`DuckDB` and `Snowflake`:** Pairs zero-cost local `DuckDB` files with optional cloud `Snowflake` warehouses.
* **`Docker Compose` isolation:** Runs each task in a fresh disposable container to prevent cross-trial leaks.
* **Friction setup (`setup.sh`):** Deletes intermediate models, shifts upstream schemas, or plants subtle bugs pre-run.
* **Ticket-shaped prompts:** Checks lineage inspection, ambiguity handling, and multi-model fixes under realistic requests.
* **Deterministic `dbt test`:** Grades final result tables against exact data invariants instead of noisy LLM judges.
* **`MCP` and skill ablation:** Measures lift from `dbt-mcp` and agent skills against raw prompt baselines.
* **Modular `ade` CLI:** Automates task selection, container spin-up, agent runs, and pass/fail scoring.
* **Distinct from `adebench-memory`:** Separate repo from `adecubed/adebench`, which grades memory recall rather than analytics.
* **Domain B eval role:** Complements `Terminal-Bench` and `SWE-bench` with real warehouse transformation tasks.

```mermaid
flowchart LR
  CLI["ade run CLI (Python, Apache-2.0)"] --> Box["Docker Compose Sandbox"]
  Setup["setup.sh (Broken Models / Schema Drift)"] --> Box
  Box --> DBT["dbt Project + DuckDB or Snowflake"]
  DBT --> Agent["Agent Under Test (+ Optional dbt-mcp)"]
  Agent --> Test["dbt test + Result-Table Invariants"]
  Test --> Score["Deterministic Pass / Fail Report"]
```

---

## Release Notes and Feature Evolution

* **Data-engineering benchmark launch:** Adapted `Terminal-Bench` sandboxing onto layered `dbt` projects with `setup.sh` friction scripts.
* **Tag `databases` (`129` stars, pushed `2026-09-30`):** Active `Apache-2.0` release supporting `DuckDB`, `Snowflake`, and `dbt-mcp` ablations.
* **Sharbh intake status (verified `2026-12-20`):** Out-of-process Domain B CI eval **`Interop`** inside `srx-verify` Tier 2.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / File | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `ade run` | CLI cmd | Executes benchmark task suite | External CI eval only |
| `setup.sh` | Task hook | Injects schema drift/bugs | Pre-run container setup |
| `DuckDB` backend | Warehouse | Zero-cost offline local grading | Default routine CI mode |
| `Snowflake` creds | Secret | Enables cloud warehouse runs | Host proxy short-lived token |
| `dbt-mcp` attach | Harness | Tests tool-augmented lift | Evaluated in Tier 2 CI |

---

## Developer Workflow Analysis

1. **Default CI to `DuckDB`:** Run routine Domain B smoke checks offline on `DuckDB` at zero warehouse cost.
2. **Isolate in `Docker Compose`:** Spin up disposable task containers inside CI runners, never desktop installs.
3. **Run `setup.sh` fixture:** Seed broken models or schema drift before launching the agent under test.
4. **Grade with `dbt test`:** Score final tables deterministically against expected invariants (no LLM judges).
5. **Proxy cloud creds:** Route optional `Snowflake` tokens via short-lived host proxy credentials.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `129` GitHub stars, release tag `databases`, pushed `2026-09-30`, license `Apache-2.0`.
* **Cost split:** `DuckDB` tasks run locally at zero warehouse spend; `Snowflake` runs require external cloud creds and compute budgets.
* **Benchmark note:** Sharbh holds no committed `ade-bench` pass-rate table for `srx-agent` yet (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`Docker` and `Python` weight:** Needs `Docker Compose` and `Python` outside Sharbh's pure-Rust workspace—unfit for desktop bundling.
* **Narrow domain scope:** Covers `dbt` and `SQL` only, missing Rust builds, PTY muxing, UI latency, and security policies.
* **Cloud billing risk:** Running `Snowflake` matrices burns credits unless routine CI stays on `DuckDB`.
* **Credential exposure:** Static `Snowflake` keys inside containers risk leaks without short-lived host proxy tokens.
* **CVEs and advisories:** No specific NVD CVE identifier is verified as of `2026-12-20`; static warehouse creds and Docker access dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `Apache-2.0` (`129` stars, `databases`); deterministic `dbt test` grading; real layered `dbt` repos; zero-cost `DuckDB` mode. |
| **Weaknesses** | `Docker Compose` + `Python` weight; `dbt`/`SQL`-only scope; `Snowflake` credit burn; container cred risks. |
| **Opportunities** | Benchmark `duckdb`, `dbt-mcp`, and `DbBranchProvider` deterministically in CI without LLM-judge noise (`FF-EVL-002`). |
| **Threats** | Static `Snowflake` credentials leaking inside eval containers and surprise cloud compute bills. |

### Strategic Takeaways

* **SO:** Invoke `ade-bench` out-of-process from CI or `srx-verify` Tier 2 evals for Domain B checks (`FF-EVL-002`).
* **WO:** Keep `Python` and `Docker Compose` completely outside `<50 MB` idle pure-Rust `srxd` (`ADR-0001`, `ADR-0002`).
* **ST:** Default routine CI to offline `DuckDB` and route any `Snowflake` auth via short-lived host proxy tokens (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never swap deterministic `dbt test` checks for subjective LLM-judge scoring (`ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `ADE-bench` (`Apache-2.0` `Interop`) | `SWE-smith` (`MIT` `Interop`) | `Sharbh srx-oracle` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` on `DuckDB`) | `MIT` (`$0` + compute) | `MIT` core (`$0`) | Open eval |
| **Idle Footprint** | `Docker Compose` + `Python` | `10s-100s GB` `Docker` | Zero daemon `CoW` | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Full offline with `DuckDB` | Pre-pulled images | Full `AirgapLocal` | Local-first |
| **Grading Method** | Deterministic `dbt test` | Deterministic unit test | Blind test holdouts | Zero judge noise |
| **Sharbh Status** | Domain B CI `Interop` | Domain A/Code `Interop` | Built-in local verifier | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Data Eval Engineer** | Grade `dbt` agents deterministically. | One-line `SQL` evals miss DAGs. | Zero; run `ade run` in CI. | Offline `DuckDB` lane. |
| **Security Engineer** | Protect warehouse test creds. | Static keys enter containers. | Low; host proxy tokens. | Short-lived auth gate. |
| **Solo Developer** | Work on `DuckDB` with no Docker. | `Docker Compose` adds bloat. | Zero; keep CI-only. | Native local `duckdb`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Wrong repo confuses `adebench`. | Explicit `dbt-labs/ade-bench` ref. | Pin commit SHA in CI config. |
| **Tampering** | Agent alters `dbt test` assertions. | Disposable grading pass. | Run grading tests read-only. |
| **Repudiation** | Disputed Domain B eval score. | Pass/fail stdout report. | Record SHA + `DuckDB` hash in receipt. |
| **Information Disclosure** | Static `Snowflake` key leaked. | Env var scoping. | Use short-lived host proxy tokens. |
| **Denial of Service** | `Snowflake` loop burns cloud budget. | `DuckDB` local default. | Cap cloud query timeouts/credits. |
| **Elevation of Privilege** | Container escape via Docker sock. | Ephemeral CI runners. | Never mount host Docker socket. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Static `Snowflake` cred leak** | Critical | Medium | Cloud warehouse breach | Secret scanner | Rotate key; switch to proxy token. |
| **`Snowflake` credit burn spike** | High | Medium | Unexpected CI bill | Cloud budget alert | Default routine CI to `DuckDB`. |
| **Agent modifies grading `dbt test`** | High | Medium | False-green eval score | Immutable test mount | Re-run fresh grader outside agent. |
| **Name mix-up with `adecubed/adebench`** | Low | High | Wrong benchmark pulled | Repo slug check | Pin `dbt-labs/ade-bench` explicitly. |
| **`Docker` missing on dev laptop** | Low | High | Local eval skipped | `srx doctor` probe | Keep suite in CI runners only. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Analytics engineers, AI eval leads, and `dbt` platform teams that benchmark coding agents on multi-layer warehouse transformations. |
| **Positioning & Messaging** | Deterministic Domain B benchmark (`Apache-2.0`, tag `databases`) that grades real `dbt` DAGs on `DuckDB` and `Snowflake` with `dbt test` instead of LLM judges. |
| **Distribution & Acquisition Channels** | GitHub (`dbt-labs/ade-bench`, `129` stars, pushed `2026-09-30`), `getdbt.com` ecosystem docs, and `ade run` Python CLI paired with `Docker Compose`. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` harness with free offline `DuckDB` mode; cloud `Snowflake` matrix runs incur external warehouse compute spend (`Undisclosed` CI matrix cost). |
| **Sales Motion & Adoption Loop** | Developer runs `ade run` locally on `DuckDB` with `setup.sh` drift fixtures, measures `dbt-mcp` lift over prompt baselines, and scales into `Snowflake` CI gates. |
| **Ecosystem, Partnerships & Moats** | Backed by `dbt Labs`; authentic staging/intermediate/mart project fixtures and `dbt-mcp` integration give Domain B realism beyond toy SQL tests. |
| **Retention, Expansion & Risks** | Deterministic `dbt test` scoring retains data-eval teams; `Python` + `Docker Compose` weight, `dbt`-only scope, `Snowflake` credit burn, and static secret risk restrict non-data adoption. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position `ade-bench` strictly as an out-of-process Domain B CI evaluation target for `duckdb`, `dbt-mcp`, and `DbBranchProvider` (`FF-EVL-002`).
* **Zero-lock-in land-and-expand path:** Default routine CI smoke runs to zero-cost offline `DuckDB` and proxy `Snowflake` tokens via the host (`ADR-0004`, `ADR-0005`, `ADR-0007`). Pair Domain B scores with native `srx-oracle` verification.
* **Clear boundary messaging:** Keep `Python` and `Docker Compose` completely outside Sharbh's `<50 MB` idle pure-Rust `srxd` desktop runtime (`ADR-0001`, `ADR-0002`, `ADR-0003`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Replaces subjective LLM grading with deterministic `dbt test` and result-table assertions.
* Tests authentic analytics workflows across multi-file DAGs, macros, lineage, and ambiguous tickets.
* Pairs cleanly with local `DuckDB` and `Apache-2.0` `dbt-mcp` for reproducible offline runs.

### How Sharbh Outperforms or Uses It

* **Out-of-process Domain B eval (`Interop`):** Invokes `ade-bench` strictly from CI or `srx-verify` Tier 2 evals covering `duckdb`, `dbt-mcp`, and `DbBranchProvider` (`ADR-0001`, `ADR-0006`, `FF-EVL-002`).
* **Zero `Python`/`Docker` in core:** Keeps `Python` and `Docker Compose` completely outside Sharbh's `<50 MB` idle pure-Rust `srxd` (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Proxy-isolated warehouse creds:** Routes any `Snowflake` eval calls through short-lived host proxy credentials rather than plaintext worker env vars (`ADR-0004`, `ADR-0005`, `ADR-0007`).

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

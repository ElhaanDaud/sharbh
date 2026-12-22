# Opik (Comet)

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [comet-ml/opik](https://github.com/comet-ml/opik) | [Opik Docs](https://www.comet.com/docs/opik/)
* **Access & License:** **`Apache-2.0`** (`comet-ml/opik`, covering backend, frontend UI, evaluation engine, Python SDK, and npm packages; full subdirectory `ee/` audit unverified at HEAD)
* **Language / Stack:** **Java** backend (Dropwizard, Jetty/Jersey/Jackson, JDBI, Liquibase, virtual threads, Guava `AsyncEventBus`), **Python** evaluator (Flask + Gunicorn), **React/TS** SPA (TanStack Query/Router, Zustand behind Nginx); stores: **ClickHouse** (`ReplacingMergeTree`), **MySQL**, **Redis Streams**, **MinIO/S3**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Opik** (Comet)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `comet-ml/opik` | SPDX `Apache-2.0` | release `2.5.9` | stars `23,686` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python SDK/CLI runners execute eval datasets and Docker Compose local stacks. |
| **TUI** | None | Browser-based observability console only. |
| **Desktop GUI** | None | Web SPA served behind Nginx. |
| **IDE** | Indirect | Traces emitted from Python/TS agents and `OTLP` clients edited in any IDE. |
| **Web** | Full | Primary Opik UI for nested agent traces, prompt versions, LLM-as-a-judge evals, and cost charts. |
| **Mobile** | None | Not applicable. |
| **Tablet** | Partial | Responsive web viewing only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Full `Apache-2.0` multi-service stack (`2.5.7`):** Open-sources backend, React UI, evaluator service, and Python/TS SDKs without the closed *Brainstore* trap found in Braintrust.
* **Heavy data-plane topology:** Self-hosting needs `ClickHouse`, `MySQL`, `Redis Streams`, `MinIO`/`S3`, Java `Dropwizard`, Python `Flask`, and `Nginx` (`7+` services).
* **OpenTelemetry compatibility:** Accepts standard `gen_ai.*` `OTLP` span exports directly from external runtimes like `srx-telemetry`.
* **LLM-as-a-judge suites:** Scores agent reasoning chains, hallucination checks, and dataset diffs in CI or production.

---

## Core Concepts and Technical Mechanisms

Opik (`2.5.7`, `Apache-2.0`) is Comet's self-hostable LLM observability and evaluation stack built from `Java`, `Python`, `React`, `ClickHouse`, `MySQL`, `Redis Streams`, and `MinIO`/`S3`.

* **`Java` virtual-thread ingestion:** `Dropwizard` backend handles concurrent trace writes with virtual threads and Guava `AsyncEventBus`.
* **`Redis Streams` write buffer:** Smooths ingestion spikes before asynchronous flush into analytical tables.
* **`ClickHouse` `ReplacingMergeTree`:** Stores high-volume nested agent spans for fast cost and latency rollups.
* **`MySQL` + `MinIO`/`S3` metadata:** Persists project configs, prompt templates, and large attachment payloads.
* **`Python` evaluator service:** Runs `Flask` + `Gunicorn` LLM-as-a-judge scoring and CI dataset comparisons.
* **`React`/`TS` observability SPA:** Serves nested trace trees, prompt diffs, and cost dashboards behind `Nginx`.
* **Standard `OTLP` `gen_ai.*` ingest:** Accepts open telemetry spans straight from `srx-telemetry` without vendor SDK lock-in.
* **Prompt-to-eval linkage:** Connects production trace failures directly to versioned prompt templates and regression datasets.
* **Full `Apache-2.0` core stack:** Avoids proprietary trace-store traps (note `ee/` subdirectory audit caveat at HEAD).
* **`7+`-service ops footprint:** Requires multi-container orchestration far outside solo developer laptop budgets.

```mermaid
flowchart LR
    Agent["srx-telemetry (OTLP Opt-In)"] --> Java["Opik Java Backend (Dropwizard, Apache-2.0)"]
    Java --> Redis["Redis Streams"]
    Java --> MySql["MySQL + MinIO / S3"]
    Redis --> Ch["ClickHouse (ReplacingMergeTree)"]
    Java --> Py["Python Evaluator (Flask / Gunicorn)"]
    Ch --> Ui["React SPA (Traces + LLM Judge Evals)"]
```

---

## Release Notes and Feature Evolution

* **Open-source observability suite (`Apache-2.0`):** Published backend, React UI, Python evaluator, and Python/TS SDKs under `comet-ml/opik`.
* **`2.5.7` (`23,676` stars, pushed `2026-12-19`):** Active release powered by `ClickHouse` `ReplacingMergeTree`, `Redis Streams`, `Java` virtual threads, and `OTLP` ingestion.
* **Sharbh intake status (verified `2026-12-20`):** Optional opt-in `OTLP` **`Interop`** sink for teams; solo laptops use local `duckdb` + `JSONL`/`Parquet`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `OTLP` `gen_ai.*` endpoint | Exporter | Ships redacted spans over HTTP/gRPC | Opt-in in `srx-telemetry` |
| Raw prompt capture | Privacy | Trace-everything SDK defaults | **OFF** by default in Sharbh |
| `ClickHouse` / `MySQL` DSNs | Server | Self-hosted `7+` service topology | External team cluster only |
| `Redis Streams` buffer | Server | Async trace ingest queue | Never bundled in `srxd` |
| `ee/` subdirectory check | Legal | Confirm absence of proprietary paths | Periodic audit before self-host |

---

## Developer Workflow Analysis

1. **Log locally by default:** Solo laptops write redacted `AdeSpanEvent` `JSONL`/`SQLite`/`Parquet` files queried in-process by `duckdb`.
2. **Scrub secrets before emit:** `srx-telemetry` keeps raw prompts **OFF** and strips tokens before any network export.
3. **Export opt-in `OTLP`:** Teams with self-hosted Opik point `srx-telemetry` at its `gen_ai.*` `OTLP` sink.
4. **Run CI regression evals:** Team inspects nested traces and LLM-as-a-judge diffs inside Opik's React SPA.
5. **Isolate trace data:** External viewer snippets never feed privileged agent prompts without low-`TrustRank` tags.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `23,676` GitHub stars (`comet-ml/opik`, release `2.5.7`, pushed `2026-12-19`).
* **Self-hosted stack RAM:** Running `Java`, `ClickHouse`, `MySQL`, `Redis`, `MinIO`, `Python`, and `Nginx` needs gigabytes of RAM, far above solo laptop ADE budgets (`Unmeasured` exact minimal RSS).
* **Local query overhead vs. `duckdb`:** Zero-daemon local `JSONL`/`SQLite`/`DuckDB` traces skip network hops and Docker Compose overhead (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Multi-service ops and CVE surface:** Maintaining `7+` runtime containers multiplies patching burden for small teams.
* **Prompt and secret egress risk:** Unredacted spans copy source context and pasted secrets into `ClickHouse`/`MySQL` unless scrubbed locally.
* **Raw-prompt-off contrast:** Sharbh defaults raw prompts **OFF**, opposing trace-everything LLM SDK defaults.
* **Untrusted eval input:** External trace viewer data must stay tainted before any agent reads it back.
* **Subdirectory license caveat:** Full `ee/` audit at HEAD remains unverified and merits periodic checks.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `2.5.7` as of `2026-12-20`; unredacted span egress and `7+`-service patching dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Broad `Apache-2.0` stack (`23,676` stars, `2.5.7`); `OTLP` `gen_ai.*` compatibility; `ClickHouse` scale; full nested traces and LLM-judge evals. |
| **Weaknesses** | Heavy `7+`-service topology (`Java`, `Python`, `ClickHouse`, `MySQL`, `Redis`, `MinIO`, `Nginx`); high RAM cost; unverified `ee/` subdir status. |
| **Opportunities** | Opt-in team `OTLP` sink fed by redacted `srx-telemetry` spans (`FF-OBS-001`). |
| **Threats** | Secret/prompt leakage into external trace stores and multi-container CVE patching fatigue. |

### Strategic Takeaways

* **SO:** Export redacted `gen_ai.*` `OTLP` spans from `srx-telemetry` to self-hosted Opik for team observability (`FF-OBS-001`).
* **WO:** Keep solo laptops on zero-daemon `JSONL`/`SQLite`/`Parquet` + in-process `duckdb` (`ADR-0001`, `ADR-0002`).
* **ST:** Default raw prompts **OFF** and run host-side secret scrubbing before any `OTLP` emit (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never bundle `ClickHouse`, `MySQL`, `Redis`, `MinIO`, `Java`, or `Python` containers inside Sharbh.

---

## Competitive Positioning and TCO

| Dimension | `Opik` (`Apache-2.0` `Interop`) | `Braintrust` (Closed Store) | `Sharbh srx-telemetry` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (infra cost) | Proprietary SaaS / *Brainstore* | `MIT` core (`$0`) | Zero vendor lock |
| **Idle Footprint** | `7+` containers (GBs RAM) | Cloud-hosted SaaS | Zero daemon (`duckdb` in-proc) | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Heavy local Compose stack | Blocked (cloud SaaS) | Full `AirgapLocal` default | Local-first |
| **Raw Prompt Default** | Trace-everything SDK norm | Cloud ingestion norm | Raw prompts **OFF** | Privacy-first |
| **Sharbh Status** | Optional `OTLP` `Interop` | Separate dossier | Built-in local store | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **AI Platform Eng** | Run open self-hosted LLM evals. | Closed trace stores lock data. | Low; standard `OTLP` `gen_ai.*`. | Redacted `srx-telemetry` sink. |
| **Solo Developer** | Inspect agent token costs fast. | `7+` Docker services kill RAM. | Zero; query local `duckdb`. | Zero-daemon local traces. |
| **Security Engineer** | Stop secrets entering trace DBs. | SDKs log raw prompts by default. | Low; enable scrubber gate. | Raw prompts **OFF** default. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue collector spoofs `OTLP` sink. | TLS endpoint config. | Pin endpoint URL in `srx-telemetry`. |
| **Tampering** | Poisoned trace skews eval dataset. | Server RBAC / auth. | Tag read-back traces low `TrustRank`. |
| **Repudiation** | Disputed eval score or regression. | Versioned prompt/dataset IDs. | Link `ChangeId` to trace export. |
| **Information Disclosure** | Secret key logged in raw span. | Opt-in export settings. | Scrub secrets + keep raw prompts **OFF**. |
| **Denial of Service** | Unbounded span burst fills disk. | `Redis Streams` buffering. | Sample/cap emit rate locally. |
| **Elevation of Privilege** | Unpatched `JVM`/`ClickHouse` CVE. | Upstream release updates. | Keep Opik external to `srxd`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unredacted secret exported to Opik** | Critical | Medium | Credential exposure in DB | Host scrubber test | Rotate key; enforce redaction rule. |
| **Compose stack OOM on laptop** | High | High | Frozen dev workstation | Memory alert | Use local `duckdb` + `JSONL` default. |
| **Unverified `ee/` license path** | Medium | Medium | Compliance audit flag | Periodic repo scan | Audit subdir before enterprise rollout. |
| **Opik outage drops spans** | Low | Medium | Missing team dashboard | `OTLP` export warn | Spool locally without blocking agent. |
| **Trace data poisons agent prompt** | High | Low | Prompt-injection risk | `TrustRank` gate | Keep trace text untrusted on read. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI platform teams and ML evaluation engineers who want self-hostable `Apache-2.0` LLM tracing, prompt versioning, and LLM-as-a-judge CI evals. |
| **Positioning & Messaging** | Positions as the open `Apache-2.0` alternative to closed trace stores such as Braintrust *Brainstore*, with native `OTLP` `gen_ai.*` ingestion. |
| **Distribution & Acquisition Channels** | Distributes `2.5.9` (`23,686` stars) via `comet-ml/opik`, Comet Docs, Docker Compose local stacks, PyPI Python SDKs, and npm TypeScript packages. |
| **Pricing, Packaging & Monetization** | Open-core model: full `Apache-2.0` self-hosted backend (`Java`, `ClickHouse`, `MySQL`, `Redis Streams`, `MinIO`); `ee/` and Comet cloud pricing stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption: instrument Python/TS agents or point `OTLP` exporters at Opik, run CI judge evals, and escalate to enterprise teams. |
| **Ecosystem, Partnerships & Moats** | Comet enterprise distribution, `ClickHouse` `ReplacingMergeTree` scale, `OTLP` `gen_ai.*` compatibility, and nested React/TS trace UI build team stickiness. |
| **Retention, Expansion & Risks** | Versioned prompt-to-eval datasets retain teams, while `7+`-container RAM cost (`Unmeasured` minimal RSS), unverified `ee/` paths, and trace-everything SDKs add friction. |

### Sharbh Counter-GTM Playbook

* Position Opik strictly as an optional external `OTLP` `Interop` sink fed by redacted `srx-telemetry` `gen_ai.*` spans (`FF-OBS-001`, `ADR-0006`) for teams with cluster infra.
* Keep solo laptops and small teams lock-in-free on zero-daemon local `JSONL`/`SQLite`/`Parquet` logs queried in-process by `duckdb` (`ADR-0001`, `ADR-0002`, `ADR-0003`, `ADR-0005`).
* Enforce privacy-first boundaries: keep raw prompts **OFF** by default, scrub secrets before `OTLP` emit (`ADR-0004`, `ADR-0007`, `ADR-0008`), and tag read-back traces low `TrustRank`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `Apache-2.0` open-source alternative to proprietary Braintrust with `OTLP` ingest and nested trace/eval UX.
* Active release velocity (`2.5.7`, `23,676` stars).

### How Sharbh Outperforms or Uses It

* **Optional `OTLP` `Interop` sink:** Team and cluster operators export redacted `gen_ai.*` `OTLP` spans from `srx-telemetry` directly to a self-hosted Opik server (`ADR-0001`, `ADR-0006`, `FF-OBS-001`).
* **Zero-daemon local default:** Solo laptops write redacted `AdeSpanEvent` `JSONL`/`SQLite`/`Parquet` locally queried in-process by `duckdb` with zero `ClickHouse`, `MySQL`, `Redis`, or `JVM` (`ADR-0002`, `ADR-0003`, `ADR-0005`).
* **Privacy-first defaults:** Raw prompts remain **OFF** by default with strict host-side secret scrubbing before any `OTLP` export (`ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require `ClickHouse`, `MySQL`, `Redis`, `MinIO`, `Java`, and `Python` containers to inspect local agent traces.
* Never log unredacted raw prompts or bearer secrets by default.
* Never lock evaluation datasets behind closed proprietary trace stores.

---

## Primary Sources

* [comet-ml/opik Repository (`Apache-2.0`)](https://github.com/comet-ml/opik)
* [Opik Official Documentation](https://www.comet.com/docs/opik/)
* [Braintrust Dossier](../braintrust/README.md)

---

## Cross-References

* [Braintrust Dossier](../braintrust/README.md)
* [OpenRouter Dossier](../openrouter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

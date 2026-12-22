# Langfuse

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [langfuse/langfuse](https://github.com/langfuse/langfuse)
* **Access & License:** Open-core **MIT** core + commercial `/ee/` modules *(acquired by ClickHouse in January 2026; GitHub API returns `NOASSERTION`)*
* **Language / Stack:** TypeScript monorepo (`Turborepo`): `web` (`Next.js` App Router, `React`, `tRPC`), `worker` (`Node.js`/`Express`, `BullMQ`), `PostgreSQL` (`Prisma`), `ClickHouse`, `Redis`/`Valkey`, `S3` object storage
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Langfuse**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `langfuse/langfuse` | SPDX `NOASSERTION` | release `v4.101.0` | stars `38,879` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Langfuse (`v4.101.0`) is a widely adopted open-core LLM observability, prompt-management, and evaluation platform built around dual `PostgreSQL` + `ClickHouse` storage. Following its January 2026 acquisition by `ClickHouse`, maintainers kept core self-hosting under `MIT`.

* **Dual OLTP/OLAP storage:** Pairs `ClickHouse` (high-cardinality trace/span/score analytics at billion-event scale) with `PostgreSQL` (`Prisma` transactional metadata, prompt versions, datasets).
* **Async worker tier:** Processes LLM-as-a-judge evaluations, ingestion queues, and dataset experiments inside `Node.js`/`Express` workers backed by `Redis`/`Valkey` (`BullMQ`).
* **`S3`-compatible blob storage:** Offloads raw multimodal attachments, large payloads, and export batches to S3-compatible object storage.
* **`OTLP` ingestion endpoint (`/api/public/otel`):** Accepts standard `OpenTelemetry` (`OTLP`) traces and `gen_ai.*` spans without forcing proprietary client SDKs.
* **Nested agent trace waterfalls:** Tracks multi-step agent loops, RAG retrievals, tool calls, latency breakdowns, and granular token costs.
* **Centralized prompt management:** Versions, tests, and rolls out prompt templates outside hardcoded application source code.
* **Datasets and experiments:** Converts failing production traces into regression datasets for side-by-side model/prompt comparisons.
* **AI gateway and cost dashboards:** Tracks usage volume, spend budgets, latency quantiles, and alerts across providers.
* **Open-core `/ee/` boundary:** Core observability ships `MIT` with zero usage caps; enterprise governance lives under `/ee/`, `/web/src/ee/`, `/worker/src/ee/`, and `/packages/shared/src/server/ee/` gated by license keys.
* **Large community adoption:** Commands `38,844` GitHub stars and rapid daily releases (`v4.101.0`, pushed `2026-12-20`).

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Self-hosted deployment via `Docker Compose` / Helm charts; client SDKs run inside app processes. |
| TUI | None | Logs only; visual tracing runs in the `Next.js` web dashboard. |
| Desktop GUI | None | No native desktop app. |
| IDE | None | Integrates indirectly through `OTLP` or prompt APIs. |
| Web | Full | `Next.js` + `React` + `tRPC` observability, prompt, eval, and dashboard UI. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **`OTLP` exporter endpoint:** Point standard `OTEL_EXPORTER_OTLP_ENDPOINT` at `<host>/api/public/otel` with Basic auth headers carrying public/secret keys.
* **Multi-service env wiring:** Self-hosting requires coordinating `DATABASE_URL` (`PostgreSQL`), `CLICKHOUSE_URL`, `REDIS_HOST` (`Redis`/`Valkey`), and `S3` bucket credentials.
* **Rust client gap:** No official first-party Rust SDK exists; Rust services export via `tracing-opentelemetry` / `opentelemetry-otlp` or community OpenAPI crates (`langfuse-client-base`).
* **SPDX `NOASSERTION` reason:** GitHub API returns `NOASSERTION` because `MIT` core code coexists with commercial `/ee/` directories in one monorepo.

---

## Architecture

```mermaid
flowchart LR
  App["Agents / Sharbh srx-telemetry (Redacted OTLP)"] --> OTel["/api/public/otel Endpoint"]
  OTel --> Web["Langfuse Web (Next.js / tRPC, MIT + /ee/)"]
  Web --> Queue["Redis / Valkey (BullMQ)"]
  Queue --> Worker["Node.js Worker (LLM Evals / Ingestion)"]
  Worker --> CH["ClickHouse (Traces / Spans / Scores)"]
  Web --> PG["PostgreSQL (Prisma Metadata / Prompts)"]
  Worker --> S3["S3 Object Storage (Large Payloads)"]
```

* Separating five backing services works well for shared team cloud observability, yet far exceeds single-user laptop budgets.

---

## Release Notes and Feature Evolution

* **`v4.101.0` (`pushed 2026-12-20`, `38,844` stars, `MIT` core plus commercial `ee/`):** Follows the January 2026 ClickHouse acquisition with ClickHouse 25.12+ dual OLTP/OLAP analytics, `/api/public/otel` v4 ingestion (`x-langfuse-ingestion-version=4`), and Next.js/BullMQ async evaluators.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Env Var / Header / Path | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Project keys** | `LANGFUSE_PUBLIC_KEY`, `LANGFUSE_SECRET_KEY` | `pk-lf-...` and `sk-lf-...` credentials | Host-sealed egress proxy secrets |
| **Deployment URL** | `LANGFUSE_BASE_URL` | Cloud region or self-hosted URL | Denied under `AirgapLocal` |
| **OTLP endpoint** | `OTEL_EXPORTER_OTLP_ENDPOINT` | `${LANGFUSE_BASE_URL}/api/public/otel` | `srx-telemetry` opt-in exporter |
| **OTLP headers** | `OTEL_EXPORTER_OTLP_HEADERS` | `Authorization=Bearer`, `langfuse-project-id`, `x-langfuse-ingestion-version=4` | Metadata-only scrubbed spans |
| **Enterprise modules** | `/ee/` license key | Paid governance features outside `MIT` | Built-in `MIT` `srx-policy` |

---

## Developer Workflow Analysis

1. **Configure endpoint:** Operator sets `LANGFUSE_BASE_URL` and `OTEL_EXPORTER_OTLP_ENDPOINT` pointing to self-hosted `/api/public/otel`.
2. **Set v4 headers:** Operator configures `OTEL_EXPORTER_OTLP_HEADERS` with bearer secret, project ID, and `x-langfuse-ingestion-version=4`.
3. **Export scrubbed spans:** `srx-telemetry` sends redacted metadata-only `gen_ai.*` spans through the `Cedar`-gated egress proxy.
4. **Analyze and eval:** Teams inspect traces and run async LLM-as-a-judge comparisons in the Next.js web UI.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `38,844` GitHub stars, release `v4.101.0`, pushed `2026-12-20`, GitHub API SPDX `NOASSERTION` (`MIT` core + commercial `/ee/`).
* **Infrastructure weight:** Requires running `Next.js`, `Node.js` worker, `PostgreSQL`, `ClickHouse`, `Redis`/`Valkey`, and `S3` storage—five+ services far heavier than local `SQLite`/`DuckDB`.
* **Benchmark note:** Sharbh contains no measured ingestion-throughput comparison between Langfuse `v4.101.0` and `srx-telemetry` + `duckdb`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Heavy five-service stack:** Unfeasible to bundle or require inside a single-binary, local-first desktop/CLI ADE.
* **No official Rust SDK:** Forces Rust hosts onto generic `OTLP` exporters or community OpenAPI wrappers.
* **Commercial `/ee/` and acquisition watch:** Enterprise governance code sits outside `MIT`; post-acquisition alignment with `ClickHouse` Cloud shapes future hosted roadmap priorities.
* **Prompt-capture egress risk:** Forwarding raw source code or prompt bodies to hosted Langfuse leaks sensitive IP unless redacted and explicitly opted in.
* **Operational upgrade burden:** Coordinating schema migrations across both `PostgreSQL` and `ClickHouse` raises self-hosting complexity.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-core `MIT` tracing/evals (`v4.101.0`, `38,844` stars), `ClickHouse` 25.12+ OLAP speed + `PostgreSQL`, standard `/api/public/otel` (`OTLP`), prompt versioning, and datasets. |
| **Weaknesses** | Heavy 5+ service stack (`Next.js`, `Node.js`/`BullMQ`, `PostgreSQL`, `ClickHouse`, `Redis`/`Valkey`, `S3`), no official Rust SDK, commercial `/ee/` split (`NOASSERTION`), and ClickHouse acquisition watch. |
| **Opportunities** | Offer opt-in `OTLP` export (`srx-telemetry`) to self-hosted Langfuse through Sharbh's egress proxy while keeping solo tracing offline in `JSONL`/`SQLite` + `duckdb`. |
| **Threats** | Forwarding unredacted prompts leaks IP; coordinating `PostgreSQL` and `ClickHouse` schema migrations raises team self-hosting overhead. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Langfuse` (`v4.101.0`)** | `MIT` core + commercial `/ee/` (hosted pricing `Undisclosed` in dossier) | Shared team LLM observability at billion-event `ClickHouse` scale. | Five+ backing services; no official first-party Rust SDK. |
| **`Sharbh srx-telemetry` + `duckdb`** | `MIT` (`$0` core software) | Zero-daemon local traces, cost breakers, and SQL analytics offline. | Single-user local scale rather than multi-tenant cloud cluster. |
| **`Promptfoo` (`0.128.0`)** | `MIT` (`$0` CLI) | Pre-merge YAML eval matrices and 50+ red-team probes. | Batch eval focus; not a live `OTLP` trace collector. |

* **Operational TCO:** Core self-hosting is free (`MIT`); team cost goes to operating 5+ services and storage. Ingestion throughput vs. `srx-telemetry` + `duckdb` remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML Platform Engineer Persona:** Exports `gen_ai.*` `OTLP` spans to `/api/public/otel` (`x-langfuse-ingestion-version=4`) for multi-user dashboards and evals.
* **Product Quality Lead:** Converts failing production traces into regression datasets and runs async `BullMQ` LLM-as-a-judge experiments.
* **Solo Offline Developer:** Inspects traces, spend limits, and SQL analytics locally in `SQLite`/`duckdb` with zero external servers.
* **Switching costs:** Low for emitters using standard `OTLP` (`OTEL_EXPORTER_OTLP_ENDPOINT`); high for teams migrating `PostgreSQL` + `ClickHouse` histories and `/ee/` governance configs.

---

## STRIDE Threat Model

| Threat | Mechanism in `Langfuse` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Stolen `LANGFUSE_SECRET_KEY` (`sk-lf-...`) injects bogus spans into projects. | Seal `LANGFUSE_PUBLIC_KEY` and `LANGFUSE_SECRET_KEY` strictly in the host egress proxy. |
| **Tampering** | Poisoned trace payload alters eval scores or downstream dataset benchmarks. | Scrub and validate telemetry spans before outbound export and keep local audit logs intact. |
| **Repudiation** | Missing project/version headers obscure which run produced a trace. | Include `langfuse-project-id` and `x-langfuse-ingestion-version=4` headers with local receipts. |
| **Information Disclosure** | Forwarding raw prompt bodies leaks private source code or secrets externally. | Emit metadata-only redacted spans by default; deny under `AirgapLocal`. |
| **Denial of Service** | High-volume local traces overwhelm queues or exhaust laptop RAM if self-hosted. | Keep local tracing in `JSONL`/`SQLite` + `duckdb` with zero laptop daemons. |
| **Elevation of Privilege** | Commercial `/ee/` dependency or compromised worker accesses `S3`/`DB` creds. | Never depend on `/ee/` modules; keep Sharbh `srx-policy` fully `MIT`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Raw source/secret leak in exported spans** | High | Medium | Redaction test failure | Default to metadata-only scrubbed `OTLP` spans; block under `AirgapLocal`. |
| **Self-hosted 5-service stack stalls laptop** | High | High | OS RAM exhaustion | Use zero-daemon `JSONL`/`SQLite` + `duckdb` locally. |
| **Schema migration breaks `PG` + `ClickHouse`** | Medium | Medium | Deploy / migration failure | Keep Sharbh independent of external Langfuse DB schemas. |
| **No official Rust SDK slows integration** | Low | High | Crate maintenance gap | Export via standard `tracing-opentelemetry` / `OTLP` wire protocol. |
| **Post-acquisition `/ee/` roadmap drift** | Low | Medium | License / release review | Retain pure-Rust `MIT` local telemetry and `srx-policy` core. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML platform engineers and AI product teams who operate multi-user LLM apps that need trace analytics, prompt versions, and dataset evals. |
| **Positioning & Messaging** | Positions Langfuse (`v4.101.0`) as an open-core LLM engineering platform that pairs `PostgreSQL` metadata with `ClickHouse` 25.12+ OLAP trace speed and `OTLP` ingestion. |
| **Distribution & Acquisition Channels** | GitHub (`langfuse/langfuse`, `38,879` stars, `v4.101.0`), Docker Compose and Helm self-hosting guides, `ClickHouse` ecosystem co-distribution (acquired Jan 2026), and `/api/public/otel`. |
| **Pricing, Packaging & Monetization** | Open-core model: `$0` `MIT` self-hosting with zero usage caps, paired with paid commercial `/ee/` governance modules and managed cloud hosting (`Undisclosed` pricing in dossier). |
| **Sales Motion & Adoption Loop** | Land via self-hosted Docker Compose or `OTEL_EXPORTER_OTLP_ENDPOINT` integration (`x-langfuse-ingestion-version=4`), build prompt/eval datasets, and expand into `/ee/` enterprise governance. |
| **Ecosystem, Partnerships & Moats** | Standard `/api/public/otel` endpoint avoids SDK lock-in, `ClickHouse` backing strengthens OLAP scale, and `BullMQ` workers automate async LLM-as-a-judge evaluations. |
| **Retention, Expansion & Risks** | Dual `PostgreSQL` + `ClickHouse` histories create high migration inertia; five+ backing services overload laptops, no official Rust SDK exists, and `/ee/` split (`NOASSERTION`) adds roadmap watch. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Support Langfuse strictly as an optional out-of-process `Interop` sink where `srx-telemetry` exports metadata-only redacted `gen_ai.*` `OTLP` spans to `/api/public/otel` through `Cedar` egress policies (`ADR-0007`).
* **Zero-lock-in path to native Sharbh workflows:** Let solo developers inspect traces, cost breakers, and SQL analytics offline via `JSONL`/`SQLite` plus in-process `duckdb` inside `srx-index`. Seal `pk-lf-*`/`sk-lf-*` keys in the host proxy and block export under `AirgapLocal`.
* **Optional boundary for Langfuse:** Never bundle `Next.js`, `Node.js`, `PostgreSQL`, `ClickHouse`, `Redis`/`Valkey`, `S3`, or commercial `/ee/` modules inside Sharbh. Core `srx-policy` and diagnostics stay 100% `MIT` and offline-capable.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature web UI and `ClickHouse`-backed OLAP speed for multi-user teams storing billions of traces, prompts, and evaluations.
* Standard `/api/public/otel` endpoint enables clean wire decoupling via `OpenTelemetry`.
* `MIT` core self-hosting includes tracing, prompts, evals, and datasets without artificial usage caps.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Teams with self-hosted Langfuse configure `srx-telemetry` to export redacted `gen_ai.*` `OTLP` spans to `/api/public/otel` through Sharbh's host egress proxy and `Cedar` policy gate.
* **Zero-daemon local telemetry:** Solo developers inspect traces, token spend, and SQL analytics locally using `JSONL`/`SQLite` + in-process `duckdb` inside `srx-index`—zero external daemons.
* **Metadata-only default privacy:** Emits metadata-only spans unless content capture is enabled explicitly, scrubbing secrets before any bytes leave the host.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `PostgreSQL`, `ClickHouse`, `Redis`/`Valkey`, `S3`, or `Node.js` servers bundled inside Sharbh's core ADE.
* No dependency on proprietary `/ee/` modules or vendor-specific Rust SDKs.
* Local diagnostics, cost breakers, and trace queries stay 100% offline when Langfuse is absent.

---

## Primary Sources

* [langfuse/langfuse GitHub repository](https://github.com/langfuse/langfuse)
* [Langfuse OpenTelemetry documentation](https://langfuse.com/docs/opentelemetry/get-started)
* [ClickHouse and Langfuse architecture overview](https://clickhouse.com/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

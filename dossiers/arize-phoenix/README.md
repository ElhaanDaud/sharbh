# Arize Phoenix

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Arize-ai/phoenix](https://github.com/Arize-ai/phoenix)
* **Access & License:** Source-available server **Elastic License 2.0 (`ELv2`)** *(not OSI open-source; GitHub API returns `NOASSERTION`)*; client SDKs (`arize-phoenix-otel`, `arize-phoenix-client`) and `OpenInference` specs **Apache-2.0**
* **Language / Stack:** Python backend (`FastAPI`, `Starlette`, `Strawberry GraphQL`, `SQLAlchemy`), `React` + `Relay` static UI (port `6006`), `SQLite` (`~/.phoenix/`) or `PostgreSQL`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Arize Phoenix**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Arize-ai/phoenix` | SPDX `NOASSERTION` | release `arize-phoenix-v23.2.0` | stars `12,737` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Arize Phoenix (`arize-phoenix-v23.2.0`) is a self-hostable LLM observability, tracing, and evaluation server built on `OpenTelemetry` (`OTel`) and `OpenInference` semantic conventions. It packages trace waterfalls, embedding drift inspection, datasets, experiments, and an `MCP` query endpoint into one process.

* **`ELv2` server license:** Permits free self-hosting, internal use, and modification without feature gating or volume caps, while forbidding offering Phoenix to third parties as a commercial managed service.
* **Single-process local mode:** Defaults to local `SQLite` under `~/.phoenix/` for zero-egress developer tracing, scaling to `PostgreSQL` for team deployments.
* **`OTLP` ingestion endpoints:** Accepts `OTLP/HTTP` (`/v1/traces`, port `6006`) and `OTLP/gRPC` (port `4317`) spans from any compatible exporter.
* **REST, GraphQL, and `MCP` APIs:** Serves REST (`/v1`), GraphQL UI APIs, and a built-in `/mcp` server so coding agents inspect failing traces directly.
* **`OpenInference` conventions (`Apache-2.0`):** Standardizes span attributes for prompts, system instructions, tool calls, retrievers, and LLM generations across `LangChain`, `LlamaIndex`, `DSPy`, `OpenAI`, and `Anthropic`.
* **Agent trace waterfalls:** Visualizes multi-step agent execution graphs, token counts, latencies, and nested tool invocations.
* **Embedding drift analysis:** Projects high-dimensional embeddings (`UMAP`/`t-SNE`) to detect clusters, anomalies, and distribution drift across corpora.
* **Built-in LLM evaluations:** Includes RAG and safety graders for context relevance, faithfulness, hallucination detection, and toxicity.
* **Datasets and experiments:** Exports failing production spans directly into versioned datasets for side-by-side prompt/model evaluation runs.
* **Commercial SaaS counterpart:** Managed enterprise compliance (`SOC 2`), support, and scale live separately in proprietary `Arize AX`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `phoenix serve` starts the local `FastAPI`/UI server, backed by Python client/eval packages. |
| TUI | None | Console logs only; visual inspection runs inside the browser UI. |
| Desktop GUI | None | No standalone native desktop app. |
| IDE | Partial | Built-in `/mcp` endpoint lets coding agents (`Claude Code`, `Cursor`) query traces inside IDEs. |
| Web | Full | `React` + `Relay` dashboard on `http://localhost:6006` covering traces, embeddings, datasets, and evals. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Storage env vars:** `PHOENIX_SQL_DATABASE_URL` switches from local `SQLite` (`~/.phoenix/`) to `PostgreSQL`; `PHOENIX_WORKING_DIR` relocates local data.
* **Network binding:** `PHOENIX_HOST`, `PHOENIX_PORT` (`6006`), `PHOENIX_GRPC_PORT` (`4317`), and `PHOENIX_ROOT_URL` configure listeners and reverse proxies.
* **License split audit:** Always distinguish `ELv2` server packages (`arize-phoenix`) from permissive `Apache-2.0` client/spec packages (`arize-phoenix-otel`, `openinference-*`).
* **Deployment options:** Runs via `pip`/`uv`, Docker containers, Helm charts, or notebook-embedded sessions.

---

## Architecture

```mermaid
flowchart LR
  App["Agents / Sharbh srx-telemetry"] --> OTLP["OTLP/HTTP (:6006) or OTLP/gRPC (:4317)"]
  OTLP --> API["Phoenix Server (Python FastAPI / GraphQL, ELv2)"]
  API --> DB["SQLite (~/.phoenix/) or PostgreSQL"]
  API --> UI["React + Relay Web UI (:6006)"]
  API --> MCP["Built-in /mcp Trace Query Endpoint"]
  MCP --> Agent["Coding Agent Triage"]
```

* Isolating Phoenix strictly behind `OTLP` and `MCP` wire boundaries keeps `ELv2` server code completely outside Sharbh's `MIT` Cargo graph.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `12,737` GitHub stars, release `arize-phoenix-v23.2.0`, pushed `2026-12-20`, GitHub API SPDX `NOASSERTION` (`ELv2` server; `Apache-2.0` client/OpenInference specs).
* **Operational weight:** Lighter than ClickHouse-based trace platforms for local debugging, yet Python `FastAPI` + `GraphQL` + `React` still consumes far more RAM than native Rust `SQLite`/`DuckDB` telemetry.
* **Benchmark note:** Sharbh contains no measured ingestion-throughput benchmark comparing Phoenix `v23.2.0` against `srx-telemetry` + `duckdb`.

---

## Architectural Trade-offs, Security & User Pain Points

* **`ELv2` server license restriction:** Prohibits redistributing or hosting Phoenix as a commercial managed service, blocking vendoring, forking, or bundling inside Sharbh's `MIT` core.
* **Python runtime dependency:** Requires Python or Docker containers to serve traces and static `React` assets.
* **Schema namespace divergence:** `OpenInference` attributes differ from OpenTelemetry's emerging `gen_ai.*` conventions, requiring explicit adapter mapping.
* **`SQLite` write contention at scale:** Local single-file `SQLite` excels for solo devs but requires upgrading to `PostgreSQL` under heavy concurrent multi-agent tracing.
* **PII and prompt retention:** Capturing full prompts, retrieved files, and tool outputs inside local trace DBs risks persisting secrets unless scrubbed before export.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Single-process `SQLite` mode gives local interactive trace waterfalls, embedding drift plots, and a built-in `/mcp` endpoint without ClickHouse ops.
* Permissive `Apache-2.0` `OpenInference` specs and `OTEL` client libraries enable clean wire-level interoperability.
* No feature gating on self-hosted internal deployments under `ELv2`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Never bundles, vendors, or forks `ELv2` Phoenix server code. Users running a local Phoenix instance opt in to exporting `OTLP` or `OpenInference`-mapped spans from `srx-telemetry` to `localhost:6006`/`4317`, or querying `/mcp` behind `AgentPolicyGate`.
* **Native Rust trace storage:** Default local trace capture and offline SQL analysis run directly in Rust (`srx-telemetry` + `duckdb` inside `srx-index`) with zero Python/`FastAPI`/`GraphQL` sidecar.
* **Canonical internal schema:** Keeps `AdeSpanEvent` as Sharbh's single internal schema while treating `OpenInference` strictly as an optional exporter adapter.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `ELv2` source-available server code inside Sharbh release artifacts or Cargo dependencies.
* No mandatory Python/`FastAPI`/`React` sidecar required for local trace inspection.
* No vendor-specific attribute drift leaking into core telemetry schemas.

---

## Primary Sources

* [Arize-ai/phoenix GitHub repository](https://github.com/Arize-ai/phoenix)
* [Arize Phoenix official documentation](https://docs.arize.com/phoenix)
* [OpenInference semantic conventions (Apache-2.0)](https://github.com/Arize-ai/openinference)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

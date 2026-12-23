# Jaeger

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [jaegertracing/jaeger](https://github.com/jaegertracing/jaeger) *(`jaegertracing.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`, `NOTICE`)
* **Language / Stack:** **Go** (`go 1.27.0`) CNCF-graduated distributed tracing platform built on OTel Collector (`cmd/`, `components/`, `pkg/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Jaeger** (`jaegertracing/jaeger`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jaegertracing/jaeger` | SPDX `Apache-2.0` | release `v2.23.0` | stars `23,582` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Jaeger `v2` Go binary (`cmd/`) running collector/query/storage components plus `docker-compose/` stacks. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Served via embedded browser UI and gRPC/HTTP `api_v3`. |
| **IDE** | Partial | Root repo ships `AGENTS.md`, `CLAUDE.md`, `AI_POLICY.md`, and `REVIEW.md`. |
| **Web** | Full | Trace waterfall, dependency graph, and comparison UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | Partial | Responsive browser access to trace UI. |
| **TV** | None | No wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Built-in MCP SQL trace search (`#9925`):** `v2.23.0` adds SQL statement support inside the MCP `search_traces` tool compiled to RFC 0005 filters (`#9922`).
* **AI sidecar cleanup (`#9841`):** Removed the bundled Gemini reference sidecar in `v2.23.0` while `go.mod` still tracks `coder/acp-go-sdk` (`v0.13.5`).
* **ClickHouse schema change (`#9813`):** Requires an explicit table engine when creating ClickHouse trace schemas; unused ClickHouse feature gates removed (`#9988`).
* **Strong governance metadata:** Ships `THREAT-MODEL.md`, `SECURITY-INSIGHTS.yml`, `.fossa.yml`, `GOVERNANCE.md`, and `DCO`.

---

## Core Concepts and Technical Mechanisms

* **Jaeger `v2` on OTel Collector:** Uses OpenTelemetry Collector components natively (`components/`) so ingest, sampling, and storage share one OTLP pipeline.
* **Pluggable storage backends:** Supports Badger (`v4.9.6`), Elasticsearch (`v9.5.3`), Cassandra (`gocql-driver/v2`), ClickHouse (`clickhouse-go/v2`), and in-memory modes.
* **Structured `api_v3` search surface:** `v2.23.0` exposes storage search capabilities over both HTTP (`#9804`) and gRPC (`#9803`) plus SQL-to-RFC-0005 compilation (`#9922`).
* **Deterministic auth resolution (`#9772`):** Storage auth extension references resolve deterministically instead of racing map iteration order.
* **Built-in MCP inspection tool:** Lets external coding agents query trace spans using SQL through a typed MCP endpoint (`search_traces`).
* **Why Sharbh uses it as Interop:** Sharbh stores local agent traces in pure-Rust `srx-audit.db` and treats external Jaeger (`Apache-2.0`) strictly as an optional OTLP trace viewer/backend.

```mermaid
flowchart LR
    Daemon["srxd OTLP Spans (MIT)"] -.->|"Opt-In Loopback / TLS"| Jaeger["Jaeger v2.23.0 (Apache-2.0)"]
    Jaeger --> Store["Badger / ClickHouse / ES"]
    Agent["Review Session"] -.->|"Read-Only MCP Gate"| Jaeger
```

---

## Release Notes and Feature Evolution

* **`v2.23.0` (`2026-11-05`, pushed `2026-12-22`, `23,582` stars, `Apache-2.0`):** Added SQL statements in MCP `search_traces` (`#9925`), SQL-to-RFC-0005 query compilation (`#9922`), `api_v3` HTTP/gRPC capability endpoints (`#9803`/`#9804`), deterministic auth resolution (`#9772`), explicit ClickHouse table engine requirement (`#9813`), and removed the Gemini reference sidecar (`#9841`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/jaegertracing/jaeger`, `go 1.27.0`, `LICENSE` (`Apache-2.0`), `NOTICE`.
* **Repo layout:** `cmd/`, `components/`, `docker-compose/`, `docs/`, `THREAT-MODEL.md`, `SECURITY-INSIGHTS.yml`.
* **Agent governance docs:** `AGENTS.md`, `CLAUDE.md`, `AI_POLICY.md`, `REVIEW.md`.

---

## Developer Workflow Analysis

1. **Opt-in external trace sink:** Export OTLP spans from `srxd` to user-owned Jaeger only when configured explicitly with loopback or TLS.
2. **Gate MCP `search_traces`:** Treat Jaeger's MCP SQL interface as read-only external data behind `Cedar` policy and query timeouts.
3. **Verify ClickHouse engine config:** Set an explicit table engine on new `v2.23.0+` ClickHouse schemas before automated provisioning.
4. **Scrub span attributes locally:** Redact prompts, tokens, and file contents inside `srxd` before traces leave the workstation.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `23,582` stars and `3,398` forks on `jaegertracing/jaeger` (`Apache-2.0`), release `v2.23.0`.
* **Span ingest and UI latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Broad storage driver surface (`go.mod`):** Pulls ClickHouse, Elasticsearch v9, Cassandra, Thrift (`v0.25.0`), and Badger v4 clients into one Go module.
* **SQL query DoS via MCP (`#9925`):** Exposing SQL trace search to agents requires strict read-only permissions, row limits, and execution timeouts.
* **Non-deterministic auth bug class (`#9772`):** Prior auth extension resolution bugs highlight why deterministic RBAC binding matters; `v2.23.0` resolves this.
* **User pain points:** Operating production trace storage backends (ES/ClickHouse/Cassandra) is heavy; migrating configs from Jaeger `v1` to OTel-based `v2`.

---

## SWOT Analysis

* **Strengths:** CNCF-graduated tracing standard (`23,582` stars, `Apache-2.0`), OTel-native `v2` architecture, `THREAT-MODEL.md`, and native MCP `search_traces` SQL support.
* **Weaknesses:** Heavy storage backend operational overhead; large Go dependency tree spanning multiple databases and `acp-go-sdk`.
* **Opportunities:** Clean `Apache-2.0` `Interop` target giving Sharbh users deep distributed trace waterfalls alongside local `srx-audit.db` traces.
* **Threats:** Unified observability platforms (ClickHouse SQL stacks, Grafana Tempo) overlap with standalone tracing backends.

---

## Competitive Positioning and TCO

| Dimension | Jaeger (`v2.23.0`) | Sharbh Local Traces (`srx-audit.db`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.27.0`) + browser UI | Pure Rust (`Edition 2024`) + SQLite |
| Storage | Badger / ClickHouse / ES / Cass | Embedded local SQLite WAL |
| MCP surface | Built-in `search_traces` SQL | Policy-gated local query tool |
| Wire protocol | Native OTLP / `api_v3` | Emits open OTLP spans |
| Role in Sharbh | Optional external `Interop` | First-party local trace store |

* **Operational TCO:** Avoids running ClickHouse or Elasticsearch locally while staying compatible with enterprise Jaeger `v2` clusters over OTLP.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend / distributed-systems engineer:** Wants waterfall span timelines and critical-path analysis across microservice calls.
* **Platform / SRE operator:** Wants an `Apache-2.0` CNCF tracing backend wired to OpenTelemetry with `THREAT-MODEL.md` transparency.
* **AI agent developer:** Wants safe read-only SQL span search over MCP to diagnose latency regressions.
* **Switching costs:** Low for trace producers using OTLP; medium for operators migrating `v1` configs and storage schemas to `v2`.

---

## STRIDE Threat Model

| Category | Risk in Jaeger (`v2.23.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Ambiguous auth extension order (`#9772`) | Pin `v2.23.0+` and loopback/TLS |
| **Tampering** | Mutating query or storage config | Read-only MCP tool policy in `Cedar` |
| **Repudiation** | Missing trace context across hops | Keep signed receipts in `srx-audit.db` |
| **Information Disclosure** | Secrets stored inside span tags | Redact credentials before OTLP emit |
| **Denial of Service** | Heavy SQL trace query via MCP | Enforce row cap and timeout |
| **Elevation of Privilege** | Broad backend DB creds in config | Keep Jaeger external and user-owned |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| ClickHouse schema lacks table engine | Setup failure | Medium | `v2.23.0` error | Specify explicit engine in DDL |
| Unbounded MCP `search_traces` SQL | Backend CPU spike | High | Query timeout | Enforce row limits and time budget |
| Auth extension misresolved `< v2.23.0` | Wrong auth binding | High | Version check | Require `v2.23.0+` patch floor |
| Sensitive prompt leaked in OTLP span | Data exposure | Critical | Span scrubber | Redact before outbound transmission |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native engineering teams, SREs, and enterprises running distributed microservice traces on Kubernetes. |
| **Positioning & Messaging** | Markets the CNCF-graduated open-source distributed tracing platform (`jaegertracing.io`, `v2.23.0`) aligned natively with OpenTelemetry. |
| **Distribution & Acquisition Channels** | Distributed via `jaegertracing/jaeger` (`23,582` stars), container images, Helm charts, and Kubernetes Operator. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` software (`$0`); no commercial SaaS tier. Maintainer sponsorship funding is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-source CNCF adoption: engineers run Jaeger all-in-one locally and scale out to ClickHouse/ES in production. |
| **Ecosystem, Partnerships & Moats** | CNCF graduated brand, OTel Collector `v2` base, `THREAT-MODEL.md`, `SECURITY-INSIGHTS.yml`, and new MCP SQL trace search. |
| **Retention, Expansion & Risks** | High trust in OSS tracing; multi-signal backends (Tempo, ClickHouse platforms) compete for unified operations. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Connect `srx-telemetry` to external Jaeger `v2` over standard OTLP while keeping Go storage drivers outside Sharbh core.
* **Zero-lock-in land-and-expand path:** Record local worker spans immediately in `srx-audit.db` and forward opt-in traces to Jaeger for cross-service waterfalls.
* **Boundary messaging:** Enforce `v2.23.0+` auth determinism, scrub secrets from spans, and gate MCP `search_traces` SQL calls as read-only (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Jaeger Effective Today

* Sets the open-source CNCF tracing standard (`23,582` stars, `Apache-2.0`, `v2.23.0`), unifying OTel Collector pipelines, strong security docs, and SQL-backed MCP trace search.

### How Sharbh Outperforms or Uses It

* **Zero local DB burden:** Stores local agent spans in `srx-audit.db` without booting Badger, ClickHouse, or Elasticsearch.
* **Open OTLP bridge:** Exports scrubbed spans cleanly to external Jaeger `v2` instances when opted in.
* **Policy-gated MCP queries:** Constrains external `search_traces` SQL calls with `Cedar` read-only rules and timeouts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling multi-database Go drivers inside Sharbh's core workspace.
* Sending raw unredacted prompts or tokens inside trace span attributes.
* Exposing unrestricted SQL trace search endpoints to untrusted agent loops.

---

## Primary Sources

* [jaegertracing/jaeger Repository (Apache-2.0)](https://github.com/jaegertracing/jaeger)
* [Jaeger Official Website](https://www.jaegertracing.io/)
* [Jaeger `v2.23.0` Release Notes](https://github.com/jaegertracing/jaeger/releases/tag/v2.23.0)
* [Jaeger `THREAT-MODEL.md`](https://github.com/jaegertracing/jaeger/blob/main/THREAT-MODEL.md)

---

## Cross-References

* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

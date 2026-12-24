# Grafana Loki

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [grafana/loki](https://github.com/grafana/loki) *(`grafana.com/oss/loki`)*
* **Access & License:** Strong network copyleft, **`AGPL-3.0`** *(excluded from source, template, schema, and runtime linkage; `LICENSE`)*
* **Language / Stack:** **Go** (`go 1.27.5`) label-indexed log aggregation system (`cmd/`, `clients/`, `pkg/`, Jsonnet configs)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Grafana Loki** (`grafana/loki`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `grafana/loki` | SPDX `AGPL-3.0` | release `v3.7.11` | stars `29,670` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Loki server binary (`cmd/`) plus `logcli` query client and shipping agents (`clients/`). |
| **TUI** | None | No built-in terminal UI; queries run via `logcli` or HTTP APIs. |
| **Desktop GUI** | None | Self-hosted server or Grafana Cloud Logs backend. |
| **IDE** | Partial | Root repo ships `.claude/`, `.cursor/`, `.vscode/`, and `AGENTS.md`. |
| **Web** | Partial | HTTP push/query API; visual exploration normally requires external Grafana UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `AGPL-3.0` exclusion:** Zero Loki source, LogQL grammar code, schemas, or client crates may enter Sharbh's `Apache-2.0` core (`AGENTS.md` Section 1).
* **Multi-cloud storage SDK footprint (`go.mod`):** Pulls Google Cloud Storage (`v1.71.1`), Azure Blob (`v1.8.2`), IBM COS (`v1.15.2`), and `sprig/v3` (`v3.3.0`) under `go 1.27.5`.
* **Timestamp bounds fix (`v3.7.11`):** `loghttp` rejects log timestamps before 1970 or above the `int64` nanosecond limit (`#26760`).
* **Open wire format boundary:** External user-owned Loki instances accept standard OTLP logs over HTTP/gRPC without Sharbh linking Loki code.

---

## Core Concepts and Technical Mechanisms

* **Why Sharbh disqualifies Loki:** Strong network copyleft **`AGPL-3.0`** prohibits copying source code, schemas, templates, or runtime linkage inside Sharbh's `Apache-2.0` core (`AGENTS.md`).
* **Label-indexed log chunks:** Indexes only stream metadata labels rather than full log text, keeping object-store costs low at cluster scale (`go 1.27.5`).
* **Object-store persistence:** Stores compressed log chunks in `S3`, `GCS`, `Azure Blob`, or `IBM COS` instead of heavy inverted-index clusters.
* **Single-binary and microservices modes:** Runs as one process for small clusters or separates `ingester`, `distributor`, `querier`, `scheduler`, and `compactor` roles.
* **Query frontend and scheduler:** Splits `LogQL` range queries across parallel workers; `v3.7.11` fixed encoder failures from closing `scheduler` streams (`#26770`).
* **Clean-room `MIT` alternative in Sharbh:** Store local agent/daemon logs inside Sharbh's pure-Rust `SQLite` `FTS5` (`srx-audit.db`) and export optional open `OTLP` logs over `HTTP/gRPC` for external stacks.

```mermaid
flowchart LR
    Daemon["srxd Local Logs (MIT)"] --> SQLite["srx-audit.db FTS5 (Clean-Room)"]
    Daemon -.->|"Open OTLP Wire Format Only"| Ext["External Log Backend (User-Owned)"]
```

---

## Release Notes and Feature Evolution

* **`v3.7.11` (`2026-11-27`, pushed `2026-12-23`, `29,670` stars, `AGPL-3.0`):** Fixed compactor FD leak on partial compaction failure (`#26494`), prevented query frontend encoding errors from closing scheduler streams (`#26770`), and rejected out-of-range `loghttp` timestamps (`#26760`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/grafana/loki/v3`, `go 1.27.5`, `LICENSE` (`AGPL-3.0`), `LICENSING.md`.
* **Repo layout:** `cmd/`, `clients/`, `debug/`, `docs/`, `examples/`, `integration/`, `flake.nix`.
* **Governance docs:** `AGENTS.md`, `ADOPTERS.md`, `CODING_STANDARDS.md`, `MAINTAINERS.md`, `.golangci.yml`.

---

## Developer Workflow Analysis

1. **Enforce clean-room exclusion:** Block all `AGPL-3.0` Loki source, LogQL parsers, and schemas from entering Sharbh core repositories.
2. **Keep local logs pure Rust:** Write structured, secret-redacted ADE events to `srx-audit.db` with SQLite FTS5 search.
3. **Export open OTLP only:** Emit standard OTLP log records over loopback or explicit TLS endpoints so operators pick any external sink.
4. **Patch-floor awareness:** Note `v3.7.11+` when documenting external integrations with user-owned Loki deployments.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `29,670` stars and `4,264` forks on `grafana/loki` (`AGPL-3.0`), release `v3.7.11`.
* **Ingest and query benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **`AGPL-3.0` network copyleft:** Linking, modifying, or bundling Loki code inside a permissive `MIT` ADE/SaaS triggers copyleft disclosure obligations.
* **High-cardinality label explosion:** Unbounded user IDs, commit SHAs, or trace IDs in stream labels overwhelm index memory and cause OOM failures.
* **Resource exhaustion risks:** Compactor FD leaks (`#26494`) and malformed timestamps (`#26760`) show the operational fragility of distributed log servers.
* **User pain points:** Complex multi-component configuration; tuning chunk caches and retention policies; pairing with Grafana for visual queries.

---

## SWOT Analysis

* **Strengths:** Cost-efficient label-indexed object-store architecture (`29,670` stars), Prometheus-like operational model, and tight Grafana/LGTM integration.
* **Weaknesses:** **`AGPL-3.0` copyleft** blocks code and schema reuse in `MIT` core; high-cardinality label traps; heavy Go cloud-SDK footprint.
* **Opportunities:** Sharbh provides zero-config local FTS5 log search while exporting standard OTLP logs to user-owned backends.
* **Threats:** Columnar SQL log engines (`clickhouse`) and open OTLP-native pipelines erode Loki's differentiation for mixed structured events.

---

## Competitive Positioning and TCO

| Dimension | Grafana Loki (`v3.7.11`) | Sharbh Log Store (`srx-audit.db`) |
| --- | --- | --- |
| Primary license | **`AGPL-3.0` (Disqualified)** | Clean-room `MIT` core |
| Runtime | Go (`1.27.5`) server cluster | Pure Rust (`Edition 2024`) + SQLite |
| Indexing model | Stream labels + object chunks | Structured tables + FTS5 |
| Code reuse in Sharbh | Zero (excluded) | First-party `MIT` code |
| Wire protocol | Loki HTTP / OTLP ingest | Emits open OTLP logs |
| Workstation footprint | Multi-service daemon | Embedded local SQLite file |

* **Operational TCO:** Avoids `AGPL-3.0` legal exposure, object-store provisioning, and compactor/querier tuning for local ADE workflows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / platform operator:** Wants low-cost centralized log aggregation stored in S3/GCS with label filtering across Kubernetes clusters.
* **Legal / compliance team:** Wants hard zero-linkage exclusion of `AGPL-3.0` code, LogQL parsers, and schemas from Sharbh's `MIT` codebase.
* **Software engineer:** Wants instant local agent log search inside the ADE without running a distributed log cluster.
* **Switching costs:** Medium to high for teams with extensive LogQL alert rules and dashboards; zero for Sharbh core via open OTLP export.

---

## STRIDE Threat Model

| Category | Risk in Grafana Loki (`v3.7.11`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Multi-tenant `X-Scope-OrgID` header spoof | Zero embedded multi-tenant HTTP server |
| **Tampering** | `AGPL-3.0` code enters `MIT` repository | Enforce CI license allowlist checks |
| **Repudiation** | Dropped or unindexed log chunks | Append-only local `srx-audit.db` WAL |
| **Information Disclosure** | Secrets written verbatim in raw log lines | Redact credentials before local write |
| **Denial of Service** | Compactor FD leak or label cardinality | Bounded local ring buffer and rotation |
| **Elevation of Privilege** | Broad cloud bucket IAM creds in server | Zero ambient cloud creds inside `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `AGPL-3.0` file copied into Sharbh | License violation | Critical | CI license scan | Hard-block Loki source and schemas |
| Unbounded label cardinality in export | Backend OOM / drop | High | Label enum check | Export fixed low-cardinality OTLP attrs |
| Compactor FD leak on `< v3.7.11` | Server outage | High | Advisory note | Document `v3.7.11+` floor externally |
| Secret string leaks into ADE logs | Credential exposure | Critical | Secret redactor | Scrub tokens before FTS5 persistence |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE teams, Kubernetes operators, and enterprises running Prometheus stacks that want low-cost log aggregation. |
| **Positioning & Messaging** | Markets horizontally scalable, multi-tenant log aggregation inspired by Prometheus (`grafana.com/oss/loki`, `v3.7.11`). |
| **Distribution & Acquisition Channels** | Distributed via `grafana/loki` (`29,670` stars), Helm charts, Docker images, OS packages, and Grafana Cloud Logs. |
| **Pricing, Packaging & Monetization** | `AGPL-3.0` OSS server (`$0`) paired with commercial Grafana Cloud Logs and Enterprise tiers. Exact ARR and pricing are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-core PLG inside the LGTM stack: teams self-host OSS Loki alongside Grafana and upgrade to Cloud for scale and SLAs. |
| **Ecosystem, Partnerships & Moats** | Deep Grafana Explore/Alerting integration, low object-storage cost model, and `29,670`-star brand recognition. |
| **Retention, Expansion & Risks** | Strong LogQL dashboard stickiness; `AGPL-3.0` copyleft blocks permissive embedding and fuels competition from SQL log stores. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Ship zero-config pure-Rust `MIT` log search inside `srx-audit.db` with secret redaction and zero `AGPL-3.0` code or server ops.
* **Migration path to pure-Rust MIT Sharbh:** Emit open OTLP log records so teams keep full freedom to route logs to any external backend.
* **Auditability & governance counter-messaging:** Guarantee zero `AGPL-3.0` contamination inside Sharbh core and prevent label-explosion outages via fixed attribute schemas (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Grafana Loki Effective Today

* Proves that label-indexed object storage slashes log-aggregation bills (`29,670` stars, `v3.7.11`) for Prometheus-centric Kubernetes teams.

### How Sharbh Outperforms or Uses It

* **Zero `AGPL-3.0` linkage:** Keeps Sharbh's codebase clean-room `MIT` while emitting standard OTLP logs over open wire protocols.
* **Zero-daemon local search:** Persists structured, redacted ADE logs in `srx-audit.db` FTS5 with instant startup.
* **Bounded metadata design:** Uses strict low-cardinality OTLP attributes to avoid backend index exhaustion.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` copyleft licensing inside a permissive `MIT` ADE core.
* Heavy Go cloud-SDK and distributed compactor/scheduler complexity for local development.
* High-cardinality label traps that crash ingest pipelines.

---

## Primary Sources

* [grafana/loki Repository (AGPL-3.0)](https://github.com/grafana/loki)
* [Grafana Loki Official Page](https://grafana.com/oss/loki)
* [Grafana Loki `v3.7.11` Release Notes](https://github.com/grafana/loki/releases/tag/v3.7.11)

---

## Cross-References

* [Grafana Dossier](../grafana/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [Vector Dossier](../vector/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

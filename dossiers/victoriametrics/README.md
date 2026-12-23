# VictoriaMetrics

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [VictoriaMetrics/VictoriaMetrics](https://github.com/VictoriaMetrics/VictoriaMetrics) *(`victoriametrics.com`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) + **TypeScript** (`870 KB` vmui) high-performance PromQL/MetricsQL time-series database (`app/`, `lib/`, `dashboards/`, `deployment/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **VictoriaMetrics** (`VictoriaMetrics/VictoriaMetrics`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `VictoriaMetrics/VictoriaMetrics` | SPDX `Apache-2.0` | release `v1.159.0` | stars `18,406` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Single-node `victoria-metrics` and cluster binaries (`vmstorage`, `vminsert`, `vmselect`, `vmagent`, `vmalert`). |
| **TUI** | None | Headless TSDB daemon and CLI flags only. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | None | No native IDE integration. |
| **Web** | Full | Bundled `vmui` TypeScript interface for MetricsQL exploration and cardinality checks. |
| **Mobile** | None | No mobile app. |
| **Tablet** | Partial | Responsive browser access to `vmui`. |
| **TV** | None | No wallboard display mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Security builder bump (`v1.159.0`):** Upgraded Go builder from `Go 1.27.4` to `Go 1.27.5` addressing Go stdlib security issues.
* **`mmap` limit telemetry (`v1.159.0`):** Exposes `vm_max_map_count` on Linux (`/proc/sys/vm/max_map_count`) to compare against `vm_mmapped_files` (`VictoriaLogs#1991`).
* **Bundled Go libraries (`go.mod`):** Pulls `VictoriaMetrics/metricsql` (`v0.87.6`), `fastcache` (`v1.13.3`), `easyproto` (`v1.2.0`), `metrics` (`v1.45.1`), and cloud object-storage SDKs (`GCS`, `Azure Blob`).
* **Open protocol ingest:** Accepts `Prometheus` remote write, `OTLP`, `InfluxDB`, `Graphite`, and `OpenTSDB` wire protocols out of the box.

---

## Core Concepts and Technical Mechanisms

* **Drop-in `Prometheus` backend:** Stores high-volume `PromQL` time series using custom merge-tree compression with lower disk and RAM usage than vanilla `Prometheus` TSDB.
* **`MetricsQL` query language:** Extends `PromQL` (`metricsql v0.87.6`) with backward compatibility while keeping query execution fast over long retention windows.
* **Single-node or clustered topology:** Ships either one self-contained binary or split `vminsert`, `vmselect`, and `vmstorage` roles for horizontal scale.
* **Built-in `vmui` explorer:** Includes a lightweight `TypeScript` web console (`870 KB`) for ad-hoc queries, trace inspection, and cardinality troubleshooting.
* **Linux `mmap` observability:** Compares `vm_max_map_count` against `vm_mmapped_files` (`v1.159.0`) to prevent sudden Linux memory-map exhaustion outages.
* **Why Sharbh uses it as Interop:** Sharbh stores local agent metrics in `srx-index`/`srx-audit.db` and exposes optional loopback `/metrics` and `OTLP` streams compatible with external `VictoriaMetrics` (`Apache-2.0`) clusters.

```mermaid
flowchart LR
    Daemon["srxd Metrics / OTLP (MIT)"] -.->|"Opt-In Loopback / TLS"| VM["VictoriaMetrics v1.159.0 (Apache-2.0)"]
    VM --> Query["MetricsQL / PromQL / vmui"]
```

---

## Release Notes and Feature Evolution

* **`v1.159.0` (`2026-12-21`, pushed `2026-12-23`, `18,406` stars, `Apache-2.0`):** Upgraded Go builder to `Go 1.27.5` for security fixes, added Linux `vm_max_map_count` metric (`VictoriaLogs#1991`), and published updated Docker images.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/VictoriaMetrics/VictoriaMetrics`, `go 1.27.5`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `app/`, `lib/`, `dashboards/`, `deployment/`, `benchmarks/`, `docs/`, `SECURITY.md`.
* **Core checks:** `.golangci.yml`, `.wwhrd.yml` (license check), `codespell/`.

---

## Developer Workflow Analysis

1. **Opt-in remote write / `OTLP`:** Keep external metrics export disabled by default in `srxd` until operators configure an explicit loopback or TLS endpoint.
2. **Bound label cardinality:** Emit only fixed low-cardinality enum labels from Sharbh workers to protect TSDB memory and index size.
3. **Require `v1.159.0+` security floor:** Track `Go 1.27.5+` builds for external production deployments.
4. **Watch Linux `vm_max_map_count`:** Alert before `vm_mmapped_files` approaches `/proc/sys/vm/max_map_count`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `18,406` stars and `1,854` forks on `VictoriaMetrics/VictoriaMetrics` (`Apache-2.0`), release `v1.159.0`.
* **Compression and query latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Go stdlib security cadence (`v1.159.0`):** Frequent `Go 1.27.x` builder upgrades reinforce tracking upstream security releases for internet-facing ingest endpoints.
* **Unauthenticated default HTTP port:** Binding `:8428` outside loopback without `vmauth` or TLS exposes metric ingest and query APIs directly.
* **High-cardinality churn:** Dynamic request IDs, branch names, or worker UUIDs inside labels degrade index cache hit rates (`fastcache`).
* **User pain points:** Operating HA cluster roles (`vminsert`/`vmselect`/`vmstorage`) requires capacity planning; licensing clarity on Enterprise add-ons vs `Apache-2.0` OSS core.

---

## SWOT Analysis

* **Strengths:** Fast `Apache-2.0` TSDB (`18,406` stars), single-binary simplicity, `PromQL`/`MetricsQL` compatibility, built-in `vmui`, and timely `Go 1.27.5` security builds.
* **Weaknesses:** Server-side Go TSDB exceeds local ADE footprint; unauthenticated default endpoints need `vmauth`/TLS wrapping; enterprise features sit outside OSS core.
* **Opportunities:** Clean `Apache-2.0` `Interop` target for teams storing Sharbh `OTLP`/Prometheus metrics long-term without `AGPL-3.0` licensing friction.
* **Threats:** Competes with `prometheus`, `clickhouse`, and cloud-managed metrics backends.

---

## Competitive Positioning and TCO

| Dimension | VictoriaMetrics (`v1.159.0`) | Sharbh Local Metrics (`srxd`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` (OSS core) | Clean-room `MIT` core |
| Runtime | Go (`go 1.27.5`) + `vmui` | Pure Rust (`Edition 2024`) |
| Storage | Custom merge-tree TSDB | Local SQLite (`srx-audit.db`) |
| Query language | `PromQL` / `MetricsQL` | Structured local diagnostics |
| Wire protocol | Remote write / `OTLP` | Emits open `OTLP` / `/metrics` |
| Role in Sharbh | Optional external `Interop` | First-party local telemetry |

* **Operational TCO:** Lets SRE teams cut external TSDB cost while keeping Sharbh's workstation footprint lightweight and zero-daemon.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / metrics operator:** Wants drop-in `PromQL` storage with lower RAM/disk cost and simpler single-node or cluster operations.
* **Platform engineer:** Wants long-term retention for `OTLP` and `Prometheus` metrics across many Kubernetes clusters.
* **Software engineer:** Wants local Sharbh diagnostics immediately without provisioning a separate TSDB server.
* **Switching costs:** Low for scrapers and dashboards using `PromQL`/`OTLP`; medium for teams using custom `MetricsQL`-only functions.

---

## STRIDE Threat Model

| Category | Risk in VictoriaMetrics (`v1.159.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated `:8428` ingest port | Require loopback or TLS + auth |
| **Tampering** | Poisoned remote-write series | Keep metrics read-only/local default |
| **Repudiation** | Missing audit of config changes | Store Sharbh configs in signed Git |
| **Information Disclosure** | Secret values leaked in metric labels | Emit strict fixed enum labels only |
| **Denial of Service** | `mmap` exhaustion or label explosion | Monitor `vm_max_map_count` + cap labels |
| **Elevation of Privilege** | Cloud storage creds in TSDB host | Zero ambient cloud creds in `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `vm_mmapped_files` hits OS limit | Server write failure | High | `vm_max_map_count` | Alert early and raise sysctl limit |
| Unbounded label emitted by exporter | TSDB RAM spike | High | Schema check | Restrict `srxd` to bounded enums |
| Unpatched `< v1.159.0` Go runtime | Known stdlib CVEs | High | Version probe | Pin `v1.159.0+` (`Go 1.27.5`) floor |
| Plaintext `:8428` exposed off-host | Metric leak/spoof | Critical | URL validator | Require TLS on non-loopback egress |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE teams, Kubernetes operators, and enterprises outgrowing vanilla Prometheus RAM/disk costs. |
| **Positioning & Messaging** | Markets a fast, cost-effective monitoring TSDB (`victoriametrics.com`, `v1.159.0`) with `PromQL` compatibility under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `VictoriaMetrics/VictoriaMetrics` (`18,406` stars), Docker images, Helm charts, binaries, and VictoriaMetrics Cloud. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` OSS core (`$0`) paired with commercial Enterprise and Cloud tiers. Exact revenue and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-core drop-in replacement PLG: teams point Prometheus remote-write at single-node OSS and scale into Enterprise/Cloud. |
| **Ecosystem, Partnerships & Moats** | High storage efficiency, `MetricsQL`, `vmui`, `VictoriaLogs` sister project, and clean `Apache-2.0` core licensing. |
| **Retention, Expansion & Risks** | Strong cost-savings retention; competes with Grafana Mimir, Thanos, and `clickhouse`-backed observability stacks. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Emit standard `OTLP` and `/metrics` for external `VictoriaMetrics` servers without embedding Go TSDB code in Sharbh.
* **Zero-lock-in land-and-expand path:** Record local ADE diagnostics in `srx-audit.db` immediately and forward opt-in metrics externally on demand.
* **Boundary messaging:** Enforce fixed low-cardinality labels, require TLS off-loopback, and track `v1.159.0+` (`Go 1.27.5`) floors (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes VictoriaMetrics Effective Today

* Excels at cost-efficient `PromQL`/`MetricsQL` retention (`18,406` stars, `Apache-2.0`, `v1.159.0`) with single-binary simplicity, `vmui`, and Linux `vm_max_map_count` visibility.

### How Sharbh Outperforms or Uses It

* **Zero local TSDB footprint:** Serves developer diagnostics from embedded SQLite without launching a Go server.
* **Open wire bridge:** Emits opt-in `OTLP` and `/metrics` endpoints that plug cleanly into external `VictoriaMetrics` clusters.
* **Cardinality guardrails:** Restricts exported worker labels to fixed enum sets so Sharbh cannot destabilize remote TSDB indexes.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unauthenticated default HTTP ingest ports exposed beyond loopback.
* Bundling Go cloud-storage SDKs and TSDB engines inside Sharbh's pure-Rust workspace.
* Allowing arbitrary dynamic identifiers inside time-series labels.

---

## Primary Sources

* [VictoriaMetrics/VictoriaMetrics Repository (Apache-2.0)](https://github.com/VictoriaMetrics/VictoriaMetrics)
* [VictoriaMetrics Official Website](https://victoriametrics.com/)
* [VictoriaMetrics `v1.159.0` Release Notes](https://github.com/VictoriaMetrics/VictoriaMetrics/releases/tag/v1.159.0)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Fluent Bit Dossier](../fluent-bit/README.md)
* [Grafana Loki Dossier](../loki/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

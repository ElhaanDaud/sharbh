# Prometheus

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [prometheus/prometheus](https://github.com/prometheus/prometheus) *(`prometheus.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`, `NOTICE`)
* **Language / Stack:** **Go** (`go 1.26.10`) CNCF-graduated metrics monitoring system, PromQL engine, and time-series database
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prometheus** (`prometheus/prometheus`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/prometheus` | SPDX `Apache-2.0` | release `v3.17.0` | stars `68,539` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `prometheus` server and `promtool` validation/testing CLI (`cmd/`). |
| **TUI** | None | CLI logs and HTTP API only. |
| **Desktop GUI** | None | Headless TSDB server. |
| **IDE** | Partial | Root repo ships `.agents`, `AGENTS.md`, `CLAUDE.md`, and `SECURITY-INSIGHTS.yml`. |
| **Web** | Full | Built-in web UI for PromQL exploration, targets, rules, alerts, and runtime status. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | Responsive web UI only. |
| **TV** | Partial | Often paired with Grafana wallboards over Prometheus data sources. |

### Hidden Flags, Environment Variables, and Wrappers

* **Security insights & agent configs:** Ships `SECURITY-INSIGHTS.yml`, `Dockerfile.distroless`, `.agents`, `AGENTS.md`, and `CLAUDE.md` in root repo.
* **Synchronized `v3.x` maintenance (`2026-12`):** Ships `v3.17.0` (`2026-12-11`, Go security bump) alongside `v3.13.7` (`2026-12-09`, multi-arch `--platform` container build fix `#19437`).
* **Config/rule checker (`promtool`):** Validates `prometheus.yml`, alerting rules, and unit tests offline without launching the TSDB daemon.
* **Memory auto-tuning:** Includes `github.com/KimMachineGun/automemlimit` (`v1.0.2`) for container-aware Go GC limits.

---

## Core Concepts and Technical Mechanisms

* **Pull-based scrape and OTLP ingestion:** Scrapes HTTP `/metrics` endpoints and accepts OpenTelemetry and remote-write payloads for Kubernetes and cloud telemetry.
* **PromQL query and alerting engine:** Evaluates vectorized time-series expressions, recording rules, and alert rules routed to Alertmanager over the `:9090` HTTP API.
* **Local block TSDB:** Compacts float and native-histogram samples into immutable time-partitioned blocks on disk with head-block memory buffering.
* **Offline config validator (`promtool`):** Runs `promtool check config` and `promtool test rules` from `cmd/` against `prometheus.yml` without starting the TSDB daemon.
* **Multi-cloud service discovery:** Bundles discovery adapters (`azure-sdk-for-go`, Kubernetes, EC2, Consul, DNS, and static configs) inside a large `go.mod` dependency tree (`go 1.26.10`).
* **Container memory auto-tuning:** Integrates `github.com/KimMachineGun/automemlimit` (`v1.0.2`) to align Go garbage-collection limits with container cgroups.
* **Multi-arch container builds:** Fixes `--platform` Docker image publishing (`#19437` in `v3.13.7`) so non-`amd64` architectures ship cleanly.
* **Distroless and security metadata:** Publishes `Dockerfile.distroless`, `SECURITY-INSIGHTS.yml`, `Makefile.common`, `LICENSE` (`Apache-2.0`), and `NOTICE`.
* **Built-in web UI and agent guidance:** Serves a browser console for targets, rules, and alerts while tracking repository guidance under `.agents`, `AGENTS.md`, and `CLAUDE.md`.
* **Why Sharbh uses it as Interop:** Sharbh collects local worker and daemon metrics natively in pure Rust (`srx diag top` and OTLP emitters) and exposes optional Prometheus-compatible `/metrics` `Interop` (`Apache-2.0`) rather than bundling a Go TSDB server.

```mermaid
flowchart LR
    Daemon["srxd / Workers (OTLP + /metrics)"] -.->|"Optional Scrape Interop"| Prom["Prometheus v3.17.0 (Apache-2.0)"]
    Prom --> Query["PromQL + Alert Rules"]
    Query --> Ops["External Grafana / Alertmanager"]
```

---

## Release Notes and Feature Evolution

* **`v3.17.0` (`2026-12-11`, pushed `2026-12-23`, `68,537` stars, `Apache-2.0`):** Latest `v3` feature/security release including Go toolchain security updates.
* **`v3.13.7` (`2026-12-09`):** Fixes per-arch Docker `--platform` builds so non-`amd64` container images publish cleanly (`#19437`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/prometheus/prometheus`, `go 1.26.10`, `LICENSE` (`Apache-2.0`), `NOTICE`.
* **Core tooling:** `prometheus`, `promtool`, `Dockerfile.distroless`, `SECURITY-INSIGHTS.yml`, `Makefile.common`.
* **Config schema:** YAML scrape/rule/alert files checked offline via `promtool check config`.

---

## Developer Workflow Analysis

1. **Expose standard metrics cleanly:** Emit bounded-cardinality OTLP and optional loopback `/metrics` endpoints from Sharbh daemons.
2. **Validate rules offline:** Run `promtool check config` / `promtool test rules` inside `srx-sandbox` on repos shipping monitoring manifests.
3. **Avoid cardinality explosions:** Never attach raw file paths, prompt text, or arbitrary user IDs as metric labels.
4. **Keep TSDB external:** Never embed a Go Prometheus server inside local developer workstations.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `68,537` stars and `11,183` forks on `prometheus/prometheus` (`Apache-2.0`), release `v3.17.0`.
* **Scrape/TSDB benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **High-cardinality DoS:** Unbounded metric label values rapidly exhaust TSDB memory and disk, triggering OOM crashes.
* **Unauthenticated scrape/query endpoints:** Prometheus defaults historically rely on external reverse proxies or TLS/basic-auth config for access control; exposing `:9090` publicly leaks infrastructure topology.
* **Large cloud-SDK dependency tree:** `go.mod` pulls Azure/AWS/K8s SDKs, requiring routine Go security bumps (`v3.17.0`).
* **User pain points:** Scaling long-term retention requires external Cortex/Mimir/Thanos stacks; complex PromQL learning curve for newcomers.

---

## SWOT Analysis

* **Strengths:** CNCF-graduated monitoring standard (`68,537` stars, `Apache-2.0`), `promtool` validation, `Dockerfile.distroless`, `SECURITY-INSIGHTS.yml`, `v3.17.0` momentum, and `AGENTS.md`/`CLAUDE.md`.
* **Weaknesses:** Heavy Go cloud-SDK footprint; high-cardinality OOM sensitivity; no built-in long-term distributed storage.
* **Opportunities:** Seamless `Apache-2.0` `Interop` for SRE teams ingesting Sharbh daemon metrics into existing Prometheus/Grafana stacks.
* **Threats:** Competes with ClickHouse/OTel-native backends and managed SaaS metrics platforms.

---

## Competitive Positioning and TCO

| Dimension | Prometheus (`v3.17.0`) | Sharbh Diagnostics (`srx diag top` / OTLP) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.26.10`) TSDB | Pure Rust (`Edition 2024`) |
| Ingestion | Pull `/metrics` + OTLP/remote-write | Local broker snapshot + OTLP |
| Alerting | PromQL + Alertmanager | Budget thresholds + local alerts |
| Cardinality safety | Operator responsibility | Fixed enum label schema |
| Role in Sharbh | Optional cluster `Interop` | Zero-daemon workstation default |

* **Operational TCO:** Lets SRE teams monitor Sharbh inside existing Prometheus stacks without imposing a Go TSDB on every laptop.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE operator:** Wants reliable metrics scraping, PromQL alerting, and offline `promtool` validation across Kubernetes clusters.
* **Platform engineer:** Wants standardized OTLP and `/metrics` exposition with bounded label cardinality.
* **Security team:** Wants distroless images, non-public `:9090` bindings, and timely Go security patches (`v3.17.0`).
* **Switching costs:** High for large PromQL alert/dashboard estates; zero for Sharbh core because Prometheus stays optional `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Prometheus (`v3.17.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged `/metrics` scrape target | Bind local scrape to loopback + mTLS remote |
| **Tampering** | Unsafe `--web.enable-admin-api` delete | Block admin API flags in config lint |
| **Repudiation** | Missing rule-change provenance | Review rules in Git + run `promtool` in CI |
| **Information Disclosure** | Public `:9090` leaks internal topology | Require loopback/auth proxy on `:9090` |
| **Denial of Service** | High-cardinality labels OOM TSDB | Enforce fixed label enums in `srxd` |
| **Elevation of Privilege** | Vulnerable Go SDK/toolchain | Track `v3.17.0+` security bumps |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Unbounded label added to metric | TSDB OOM outage | High | Cardinality lint | Allow fixed bounded label enums only |
| `:9090` exposed without auth/TLS | Topology disclosure | High | Bind audit | Default loopback + require auth proxy |
| Broken alert rule ships silently | Missed incident | Medium | `promtool` CI | Gate merges with `promtool test rules` |
| Non-`amd64` container image missing (`< v3.13.7`) | ARM cluster failure | Low | Version probe | Pin `v3.13.7+` / `v3.17.0+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE operators, Kubernetes platform teams, and cloud-native enterprises needing open-source metrics collection and alerting. |
| **Positioning & Messaging** | Markets the CNCF-graduated monitoring system and time-series database (`prometheus.io`, `v3.17.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/prometheus` (`68,537` stars), GitHub releases, distroless OCI images, Helm (`kube-prometheus-stack`), and CNCF bundles. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` server and `promtool` (`$0`); cloud vendors sell managed Prometheus services. Vendor ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Universal infrastructure standard pull: installed automatically alongside Kubernetes and Grafana observability stacks. |
| **Ecosystem, Partnerships & Moats** | De facto metrics wire format, PromQL standard, huge discovery ecosystem, `SECURITY-INSIGHTS.yml`, and CNCF graduated status. |
| **Retention, Expansion & Risks** | Extremely high retention via PromQL alert/dashboard estates; OTel-native columnar stores (`clickhouse`) compete on high-cardinality analytics. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Expose optional loopback `/metrics` and OTLP streams consumable by Prometheus (`Apache-2.0`) while keeping Sharbh diagnostics embedded and zero-daemon.
* **Zero-lock-in land-and-expand path:** Let SRE teams validate alert rules offline via `promtool` inside `srx-sandbox` and plug Sharbh metrics into existing Grafana dashboards.
* **Boundary messaging:** Enforce fixed bounded metric labels, block `--web.enable-admin-api` on shared endpoints, and keep `:9090` authenticated behind TLS (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Prometheus Effective Today

* Sets the CNCF standard for metrics and alerting (`68,537` stars, `Apache-2.0`, `v3.17.0`) with PromQL, `promtool`, `Dockerfile.distroless`, `SECURITY-INSIGHTS.yml`, and `AGENTS.md`/`CLAUDE.md`.

### How Sharbh Outperforms or Uses It

* **Optional metrics `Interop`:** Exposes bounded-cardinality OTLP and loopback `/metrics` feeds cleanly for enterprise SRE stacks.
* **Zero-daemon local diagnostics:** Gives every developer instant worker/RSS/VRAM visibility in `srx diag top` with zero Go TSDB running locally.
* **Offline config checks:** Runs `promtool` validation inside `srx-sandbox` on repos carrying alerting rules.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a Go TSDB daemon and cloud SDKs for single-workstation diagnostics.
* Allowing unbounded dynamic label values (prompts, paths) inside metrics.
* Exposing unauthenticated `:9090` or admin-delete APIs to shared networks.

---

## Primary Sources

* [prometheus/prometheus Repository (Apache-2.0)](https://github.com/prometheus/prometheus)
* [Prometheus Official Website](https://prometheus.io)
* [Prometheus `go.mod`](https://github.com/prometheus/prometheus/blob/main/go.mod)
* [Prometheus `v3.17.0` Release Notes](https://github.com/prometheus/prometheus/releases/tag/v3.17.0)

---

## Cross-References

* [bottom Dossier](../bottom/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [etcd Dossier](../etcd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

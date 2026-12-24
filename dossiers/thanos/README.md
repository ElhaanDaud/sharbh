# Thanos

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [thanos-io/thanos](https://github.com/thanos-io/thanos) *(`thanos.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.10`) highly available Prometheus setup with long-term object storage (`.bingo/`, `.circleci/`, `.devcontainer/`, `.github/`, `cmd/`, `compliance/`, `docs/`, `examples/`, `hooks/`, `internal/`, `mixin/`, `pkg/`, `scripts/`, `test/`, `tutorials/`, `website/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Thanos** (`thanos-io/thanos`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `thanos-io/thanos` | SPDX `Apache-2.0` | release `v0.42.5` | stars `14,317` | pushed `2026-12-22` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Multi-component `thanos` Go binary (`cmd/`) with `sidecar`, `query`, `query-frontend`, `store`, `compact`, `receive`, and `rule` subcommands. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless distributed TSDB components. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Embedded Query, Store, Compact, and Rule status web UIs inspired by Prometheus. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | Dashboards are served externally (Grafana or PromQL clients). |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `improbable-eng/thanos` redirects to `thanos-io/thanos` on GitHub.
* **eMudhra CA fix (`v0.42.5`):** `v0.42.5` ships the eMudhra CA distrust fix over `v0.42.4` (`2026-07-30`, base-image SHA repair over `v0.42.3`).
* **Runtime memory tuning:** Pulls `github.com/KimMachineGun/automemlimit` (`v1.0.2`) to respect container cgroup memory bounds automatically.
* **Pinned build tooling (`.bingo/`):** Tracks Go tool dependencies explicitly inside `.bingo/` alongside Prometheus mixins (`mixin/`).

---

## Core Concepts and Technical Mechanisms

* **Global query federation (`query`, `query-frontend`):** Merges live Prometheus `sidecar` streams with historical object-store blocks behind one PromQL API.
* **Object-store long-term retention (`store`, `compact`):** Ships immutable TSDB blocks to S3-compatible buckets with downsampling and retention enforcement.
* **Remote-write ingestion (`receive`):** Accepts multi-tenant Prometheus remote-write streams with hash-ring replication when sidecars are impractical.
* **Alert and recording evaluation (`rule`):** Evaluates PromQL rules globally against federated queries and forwards alerts to Alertmanager.
* **StoreAPI RPC and Cap'n Proto (`go.mod`):** Uses gRPC StoreAPI contracts and pulls `capnproto.org/go/capnp/v3` (`v3.1.0-alpha.1`) for efficient serialization paths.
* **Hedged HTTP requests (`hedgedhttp`):** Pulls `github.com/cristalhq/hedgedhttp` (`v0.9.1`) to cut tail latency on fanned-out object-store reads.
* **Cgroup-aware GC (`automemlimit`):** Uses `KimMachineGun/automemlimit` (`v1.0.2`) so `GOMEMLIMIT` tracks container memory limits cleanly.
* **PromQL fuzz and property tooling (`promqlsmith`):** Includes `github.com/cortexproject/promqlsmith` for synthetic PromQL query generation in tests.
* **Tracing and OpenTelemetry (`go.mod`):** Integrates `cloud.google.com/go/trace` and OpenTelemetry exporters for distributed query span visibility.
* **Monitoring mixins (`mixin/`):** Ships reusable alert rules, recording rules, and dashboard definitions for operating Thanos itself.
* **Why Sharbh uses it as Interop:** Sharbh keeps local metrics lightweight and emits loopback `/metrics` or `OTLP` telemetry (`srx-telemetry`, `srx-verify`, `srxd`, `ADR-0008`), treating external Thanos clusters strictly as optional `Apache-2.0` `Interop` backends.

```mermaid
flowchart LR
    Prom["Prometheus + Thanos Sidecar"] --> Query["Thanos Query v0.42.5 (Apache-2.0)"]
    Obj["S3 Object Storage"] --> Store["Thanos Store and Compact"]
    Store --> Query
    Srx["Sharbh srx-telemetry (Loopback /metrics)"] --> Prom
```

---

## Release Notes and Feature Evolution

* **`v0.42.5` (`2026-10-27`, pushed `2026-12-22`, `14,317` stars, `2,446` forks, `Apache-2.0`):** Applied the eMudhra CA distrust fix on top of `v0.42.4`.
* **`v0.42.4` (`2026-07-30`):** Re-released `v0.42.3` to fix broken base image SHAs with no code changes.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/thanos-io/thanos`, `go 1.26.10`, `capnp/v3`, `automemlimit v1.0.2`, `hedgedhttp v0.9.1`, `promqlsmith`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.bingo/`, `.circleci/`, `.devcontainer/`, `.github/`, `cmd/`, `compliance/`, `docs/`, `examples/`, `hooks/`, `internal/`, `mixin/`, `pkg/`, `scripts/`, `test/`, `tutorials/`, `website/`.
* **Configuration surface:** Component CLI flags, object-store YAML configs (`--objstore.config-file`), store-API TLS/mTLS flags, and tenant header rules.
* **Keybindings:** None (daemon and HTTP/gRPC API workflow).

---

## Developer Workflow Analysis

1. **Pin `v0.42.5+` images:** Require the eMudhra CA fix and verified base image SHAs from `v0.42.4`/`v0.42.5`.
2. **Keep metrics local-first in Sharbh:** Emit bounded-label loopback `/metrics` from `srx-telemetry` without requiring remote TSDB connectivity (`ADR-0008`).
3. **Restrict object-store IAM:** Grant `sidecar` write-only prefix access and keep `compact` single-writer per bucket.
4. **Cap query concurrency and timeouts:** Protect `query-frontend` and `store` gateways against high-cardinality PromQL bursts.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,317` stars and `2,446` forks on `thanos-io/thanos` (`Apache-2.0`), release `v0.42.5`.
* **Query p99 latency, ingestion rate, and component RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub advisories:** Zero published GHSAs on `thanos-io/thanos` as of `2026-12-24`.
* **Supply-chain and trust maintenance:** `v0.42.5` fixes compromised eMudhra CA roots; `v0.42.4` repairs broken base image SHAs.
* **High-cardinality and tenant-isolation risks:** Unbounded label sets or missing StoreAPI mTLS expose metrics across namespaces or exhaust memory.
* **User pain points:** Many moving microservices (`sidecar`, `query`, `store`, `compact`, `receive`, `rule`), object-store cost spikes, and compactor lock sensitivity.

---

## Architectural Trade-offs and Limitations

* **Modular Prometheus federation vs. operational sprawl:** Thanos keeps Prometheus core unmodified and scales cheaply on object storage, yet demands coordinating multiple stateful and stateless Go services.
* **External metrics backend:** Sharbh never embeds a Go TSDB or distributed compactor inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-incubating `Apache-2.0` long-term Prometheus extension (`14,317` stars, `2,446` forks) with zero vendor lock-in. | Multi-component deployment footprint (`sidecar`, `query`, `store`, `compact`, `receive`, `rule`). |
| Mature object-store downsampling, hedged reads (`hedgedhttp`), and cgroup-aware `automemlimit` tuning. | Zero published GHSAs do not eliminate high-cardinality OOM or StoreAPI exposure risks. |

| Opportunities | Threats |
| :--- | :--- |
| Natural long-term archive for teams already scraping Sharbh loopback `/metrics` via [Prometheus](../prometheus/README.md). | [VictoriaMetrics](../victoriametrics/README.md) (`Apache-2.0`) offers simpler single-binary scaling with lower operational complexity. |
| Timely `v0.42.5` CA distrust keeps container trust bundles current. | Managed cloud Prometheus services absorb object-store compaction and HA operations. |

* **Strategic takeaway:** Treat Thanos strictly as an optional external `Apache-2.0` `Interop` metrics backend fed by bounded Prometheus/OTLP emitters.

---

## Competitive Positioning and TCO

| Dimension | Thanos (`v0.42.5`) | VictoriaMetrics (`v1.159.0`) | Sharbh Telemetry (`srx-telemetry`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Federated HA Prometheus + S3 | High-efficiency PromQL TSDB | Local bounded `/metrics` + OTLP |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with local S3 | Supported | Fail-closed local-first default |
| Extensibility | StoreAPI gRPC + mixins | PromQL + MetricsQL + `vmui` | Rust traits + `OTLP` |

* **Operational TCO:** `$0` OSS license cost; object-store request fees, cross-AZ traffic, and SRE component tuning dominate total cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Observability SRE:** Wants unified PromQL querying across dozens of Prometheus clusters with cheap S3 retention.
* **Platform engineer:** Wants downsampled multi-year capacity trends without abandoning existing Prometheus scrape pipelines.
* **Sharbh operator:** Wants optional team metrics export while keeping local developer machines free of TSDB daemons.
* **Switching costs:** Moderate to high once historical TSDB blocks, recording mixins, and remote-write endpoints accumulate.

---

## STRIDE Threat Model

| Category | Risk in Thanos (`v0.42.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Compromised eMudhra CA certs on TLS links | Require `v0.42.5+` and pin trusted CA bundles |
| **Tampering** | Unauthenticated StoreAPI gRPC injection | Enforce mTLS between Thanos services |
| **Repudiation** | Missing attribution on remote-write bursts | Bound tenant headers and audit exporter configs |
| **Information Disclosure** | Cross-tenant label leaks in Query UI | Emit only fixed-enum non-PII labels from `srx` |
| **Denial of Service** | High-cardinality queries trigger OOM | Enforce cardinality caps and `automemlimit` |
| **Elevation of Privilege** | Broad S3 bucket IAM on sidecar/store | Scope `sidecar` write-only and isolate `compact` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Compromised CA bundle (`< v0.42.5`) | High | Low | TLS interception risk | Image version audit | Upgrade to `v0.42.5+` |
| Broken base image SHA (`< v0.42.4`) | Medium | Low | Failed image pulls/builds | CI digest check | Pin verified `v0.42.5+` digests |
| Compactor overlap corruption | High | Low | Damaged S3 TSDB blocks | Compactor halt metric | Enforce single-replica `compact` |
| High-cardinality PromQL OOM | Medium | High | Query/Store pod restarts | Heap and OOM alerts | Apply relabeling and query limits |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform and SRE teams already running Prometheus at multi-cluster scale that need HA and long-term S3 storage. |
| **Positioning & Messaging** | Markets "Highly available Prometheus setup with long term storage capabilities" (`thanos.io`, `v0.42.5`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `thanos-io/thanos` (`14,317` stars), CNCF community, container images, and Prometheus mixins. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream observability vendors report `Undisclosed` revenue/ARR. |
| **Sales Motion & Adoption Loop** | Sidecar-first bottom-up pull: teams attach one Thanos sidecar to an existing Prometheus server and expand into global querying. |
| **Ecosystem, Partnerships & Moats** | CNCF-incubating governance, `14,317`-star community, and seamless Prometheus block format reuse. |
| **Retention, Expansion & Risks** | Multi-year S3 block archives anchor retention; competes closely with VictoriaMetrics and hosted Mimir/Prom SaaS. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Feed Thanos indirectly through standard bounded Prometheus `/metrics` and `OTLP` endpoints.
* **Zero-lock-in land-and-expand path:** Ship Sharbh with zero TSDB dependencies locally, letting enterprises scrape into existing Thanos fleets.
* **Boundary messaging:** Require `v0.42.5+` (`eMudhra` CA fix), keep `srx-telemetry` fixed-label, and isolate Go TSDB daemons outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Thanos Effective Today

* Scales existing Prometheus estates globally under `Apache-2.0` (`14,317` stars, `v0.42.5`) with immutable S3 blocks, downsampling, and `hedgedhttp`.

### 2. How Sharbh Outperforms or Uses It

* **Zero-daemon local telemetry:** `srx-telemetry` emits loopback `/metrics` and `OTLP` without embedding Go TSDB or compactor workers (`srx-verify`, `srxd`, `ADR-0008`).
* **Bounded label discipline:** Restricts exported Sharbh metric labels to fixed enums, preventing cardinality OOMs upstream.
* **Supply-chain currency:** Flags unpatched TLS trust roots (`< v0.42.5`) during deployment verification.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring six cooperating daemons to inspect local runtime metrics.
* Unbounded dynamic metric labels that crash query engines.
* Shipping stale container CA roots vulnerable to compromised intermediates.

---

## Primary Sources

* [thanos-io/thanos Repository (Apache-2.0)](https://github.com/thanos-io/thanos)
* [Thanos Official Website](https://thanos.io)
* [Thanos `v0.42.5` Release Notes](https://github.com/thanos-io/thanos/releases/tag/v0.42.5)
* [Thanos `v0.42.4` Release Notes](https://github.com/thanos-io/thanos/releases/tag/v0.42.4)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [VictoriaMetrics Dossier](../victoriametrics/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# OpenTelemetry Collector

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [open-telemetry/opentelemetry-collector](https://github.com/open-telemetry/opentelemetry-collector) *(`opentelemetry.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.0`) vendor-neutral CNCF telemetry receiver, processor, and exporter pipeline (`cmd/`, `component/`, `exporter/`, `processor/`, `receiver/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenTelemetry Collector** (`open-telemetry/opentelemetry-collector`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-telemetry/opentelemetry-collector` | SPDX `Apache-2.0` | release `v0.167.0` | stars `7,920` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `otelcol` Go binary (`cmd/`) plus `cmd/mdatagen` and collector builder manifests (`distributions.yaml`). |
| **TUI** | None | Headless daemon and YAML configuration only. |
| **Desktop GUI** | None | No desktop client. |
| **IDE** | Partial | Root repo ships `AGENTS.md`, `CLAUDE.md`, and YAML schema tooling (`.schemagen.yaml`). |
| **Web** | None | Exposes HTTP/gRPC OTLP endpoints and optional debug extensions, not a UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Dual release versioning (`v1.73.0/v0.167.0`):** Stable core API modules track `v1.73.0` while unstable collector/component modules track `v0.167.0`.
* **Server TLS hardening (`#16445`):** `pkg/configtls` rejects server TLS configs setting `ca_file`/`ca_pem` without `client_ca_file` behind beta gate `pkg.configtls.ValidateServerCAFile`.
* **Batch processor deprecation (`#12022`):** `processor/batch` is deprecated for traces, metrics, and logs in favor of exporter-level batching and `queue_batch`.
* **Legacy queue migration removed (`#15640`):** `pkg/exporterhelper` drops pre-`v0.130.0` `ri`/`wi`/`di` persistent queue metadata migration.

---

## Core Concepts and Technical Mechanisms

* **Vendor-neutral OTLP pipeline:** Connects typed `receiver -> processor -> exporter` pipelines plus `connector` and `extension` components via `pdata`.
* **Single wire contract:** Accepts OTLP over gRPC and HTTP/protobuf so Sharbh emits one open format to any downstream backend.
* **Decoupled builder distributions:** Core repo (`go.opentelemetry.io/collector`) builds no official binary directly; `opentelemetry-collector-releases` compiles distributions from manifests.
* **Published security baseline:** Maintains `THREAT_MODEL.md`, `VERSIONING.md`, `.checkapi.yaml`, and `CHANGELOG-API.md` inside the repository.
* **Strict TLS validation shift:** `v0.167.0` catches misconfigured server TLS blocks early via `pkg.configtls.ValidateServerCAFile`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its local telemetry emitter (`srx-telemetry`) pure Rust and treats `otelcol` strictly as an optional external `Apache-2.0` collector sink.

```mermaid
flowchart LR
    Daemon["srxd OTLP Emitter (MIT)"] -.->|"Opt-In Loopback / TLS"| OTel["otelcol v0.167.0 (Apache-2.0)"]
    OTel --> Sink["User Backend (Jaeger / Prom / Cloud)"]
```

---

## Release Notes and Feature Evolution

* **`v0.167.0` / `v1.73.0` (`2026-12-09`, pushed `2026-12-23`, `7,920` stars, `Apache-2.0`):** Enforced status markers in `cmd/mdatagen` (`#12344`), tightened server TLS `ca_file` checks (`#16445`), dropped legacy `ri`/`wi`/`di` queue migrations (`#15640`), and deprecated `processor/batch` (`#12022`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module go.opentelemetry.io/collector`, `go 1.26.0`, `LICENSE` (`Apache-2.0`).
* **Pipeline sections:** `receivers`, `processors`, `exporters`, `connectors`, `extensions`, `service`.
* **Governance docs:** `THREAT_MODEL.md`, `AGENTS.md`, `CLAUDE.md`, `VERSIONING.md`, `distributions.yaml`.

---

## Developer Workflow Analysis

1. **Opt-in OTLP export default:** Leave external OTLP egress disabled by default in Sharbh (`fail-closed`) until the operator sets an explicit endpoint.
2. **Validate config before deploy:** Lint YAML collector configs for deprecated `processor/batch` blocks and `configtls` `client_ca_file` rules.
3. **Require loopback or mTLS:** Reject plaintext non-loopback OTLP URLs when exporting traces or logs from `srxd`.
4. **Scrub PII and secrets locally:** Strip prompt bodies, tokens, and environment secrets before bytes leave `srxd`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,920` stars and `2,433` forks on `open-telemetry/opentelemetry-collector` (`Apache-2.0`), release `v0.167.0`.
* **Throughput and RSS:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Server TLS misconfiguration class (`#16445`):** Setting `ca_file` without `client_ca_file` previously confused operators configuring mTLS servers; `v0.167.0` enforces explicit separation.
* **Unauthenticated OTLP listeners:** Default `0.0.0.0:4317` / `0.0.0.0:4318` binds expose telemetry ingest if placed outside loopback without TLS/auth extensions.
* **Third-party contrib sprawl:** Official distributions pull dozens of community receivers/exporters that expand dependency and CVE surface beyond core.
* **User pain points:** Rapid `0.x` breaking changes across minor releases; migrating off deprecated `processor/batch`; debugging opaque YAML `confmap` expansion errors.

---

## SWOT Analysis

* **Strengths:** CNCF vendor-neutral standard (`Apache-2.0`), stable `v1.73.0` core APIs, published `THREAT_MODEL.md`, `AGENTS.md`, and universal backend compatibility.
* **Weaknesses:** Frequent `0.x` breaking updates (`#12344`, `#15640`); complex YAML pipelines; broad attack surface in contrib distributions.
* **Opportunities:** Gives Sharbh one clean `Apache-2.0` `Interop` target to feed Jaeger, Prometheus, ClickHouse, or enterprise APM stacks.
* **Threats:** Lightweight Rust collectors and native backend OTLP ingest reduce the need for a separate Go collector hop on developer machines.

---

## Competitive Positioning and TCO

| Dimension | OTel Collector (`v0.167.0`) | Sharbh Telemetry (`srx-telemetry`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime | Go (`go 1.26.0`) daemon | Pure Rust (`Edition 2024`) |
| Primary role | Multi-backend router/pipeline | Local redacting OTLP emitter |
| Local default | Config-driven agent | Disabled until opt-in |
| Batching model | Exporter / `queue_batch` | Bounded in-memory ring |
| Role in Sharbh | Optional external `Interop` | First-party `MIT` emitter |

* **Operational TCO:** Eliminates vendor-specific SDK lock-in in Sharbh while avoiding bundling a Go collector daemon inside every developer workstation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / SRE operator:** Wants one neutral OTLP gateway to filter, batch, and route metrics, logs, and traces across cloud vendors.
* **Security engineer:** Wants verified mTLS config (`client_ca_file`), secret scrubbing, and bounded egress before telemetry leaves developer hosts.
* **Software engineer:** Wants standard OTLP traces from `srxd` to plug into existing team collectors with zero custom glue.
* **Switching costs:** Low for backends behind OTLP; medium for operators migrating `processor/batch` and custom `contrib` configs across `0.x` bumps.

---

## STRIDE Threat Model

| Category | Risk in OTel Collector (`v0.167.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Misconfigured mTLS server (`#16445`) | Require loopback or verified TLS/mTLS |
| **Tampering** | YAML `confmap` pulls remote config | Never load untrusted repo collector YAML |
| **Repudiation** | Dropped queue data on upgrade (`#15640`) | Keep primary audit trail in `srx-audit.db` |
| **Information Disclosure** | Secrets inside exported span attrs | Scrub tokens and prompts before send |
| **Denial of Service** | Unbounded ingest or batch memory | Cap local export queue and drop safely |
| **Elevation of Privilege** | Broad host/k8s receiver RBAC | Keep collector external and user-owned |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Server sets `ca_file` without `client_ca_file` | Weak/broken mTLS | High | `v0.167.0` gate | Enable `ValidateServerCAFile` check |
| Plaintext OTLP sent off-host | Data exposure | Critical | URL validator | Block non-loopback `http://` egress |
| Legacy `processor/batch` config used | Future break | Medium | Startup log | Migrate to `queue_batch` / exporter batch |
| Queue metadata predates `v0.130.0` | Silent data loss | Medium | Version check | Flush queues before collector upgrades |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE teams, observability architects, and enterprises standardizing telemetry pipelines across multi-vendor backends. |
| **Positioning & Messaging** | Markets the vendor-neutral CNCF gateway for receiving, processing, and exporting OTLP telemetry (`opentelemetry.io`, `v0.167.0`). |
| **Distribution & Acquisition Channels** | Distributed via `opentelemetry-collector-releases`, Helm charts, Docker images, OS packages, and vendor distros. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` software (`$0`); zero SaaS tier from upstream CNCF. Vendor commercial distro revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Ecosystem standard pull: nearly every cloud APM vendor adopts OTLP and recommends `otelcol` for agent collection. |
| **Ecosystem, Partnerships & Moats** | Neutral CNCF governance, `THREAT_MODEL.md`, broad `contrib` ecosystem, and universal vendor interoperability. |
| **Retention, Expansion & Risks** | High infrastructure adoption; `0.x` breaking changes and `contrib` bloat push teams toward leaner targeted binaries. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `otelcol` as a clean `Apache-2.0` `Interop` sink so teams keep existing pipelines without bundling Go daemons in Sharbh.
* **Zero-lock-in land-and-expand path:** Emit strict standard OTLP from `srx-telemetry` while keeping local diagnostics fast and self-contained in `srx-audit.db`.
* **Boundary messaging:** Default external OTLP export off, scrub secrets before transmission, and require loopback or verified TLS (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes OpenTelemetry Collector Effective Today

* Establishes the CNCF vendor-neutral telemetry router (`7,920` stars, `Apache-2.0`, `v1.73.0/v0.167.0`) with published `THREAT_MODEL.md`, modular `pdata` pipelines, and server TLS hardening.

### How Sharbh Outperforms or Uses It

* **Zero-overhead default:** Keeps external collectors out of Sharbh's workstation footprint until an operator opts in.
* **One clean wire contract:** Emits standard OTLP from pure-Rust `srx-telemetry` with secret redaction before egress.
* **Fail-closed transport:** Rejects plaintext remote OTLP endpoints and never executes untrusted repo collector configs.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a Go collector sidecar for local developer diagnostics.
* Broad dependency sprawl from monolithic `contrib` collector builds.
* Unbounded `0.0.0.0:4317` listeners without explicit authentication and TLS.

---

## Primary Sources

* [open-telemetry/opentelemetry-collector Repository (Apache-2.0)](https://github.com/open-telemetry/opentelemetry-collector)
* [OpenTelemetry Official Website](https://opentelemetry.io)
* [OTel Collector `v0.167.0` Release Notes](https://github.com/open-telemetry/opentelemetry-collector/releases/tag/v0.167.0)
* [OTel Collector `THREAT_MODEL.md`](https://github.com/open-telemetry/opentelemetry-collector/blob/main/THREAT_MODEL.md)

---

## Cross-References

* [Jaeger Dossier](../jaeger/README.md)
* [Vector Dossier](../vector/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [Grafana Loki Dossier](../loki/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

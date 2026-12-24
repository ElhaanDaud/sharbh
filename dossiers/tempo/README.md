# Grafana Tempo

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [grafana/tempo](https://github.com/grafana/tempo) *(`grafana.com/oss/tempo`)*
* **Access & License:** Strong network copyleft, **`AGPL-3.0`** *(excluded from source, template, schema, and runtime linkage; `LICENSE`, `LICENSING.md`)*
* **Language / Stack:** **Go** (`go 1.27.4`) + **Jsonnet** (`281 KB`) distributed tracing backend backed by object storage (`cmd/`, `modules/`, `opentelemetry-proto`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Grafana Tempo** (`grafana/tempo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `grafana/tempo` | SPDX `AGPL-3.0` | release `v3.1.2` | stars `5,633` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Tempo server binary (`cmd/`) and `tempo-cli` utilities for block inspection and diagnostics. |
| **TUI** | Partial | `go.mod` imports `bubbletea/v2` (`v2.4.1`) and `lipgloss/v2` (`v2.1.1`) for CLI interactive helpers. |
| **Desktop GUI** | None | Self-hosted server or Grafana Cloud Traces backend. |
| **IDE** | Partial | Root repo ships `.agents/`, `.claude/`, `.cursor/`, and `AGENTS.md`. |
| **Web** | Partial | HTTP trace/metrics API; visual waterfalls normally require external Grafana Explore UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict `AGPL-3.0` exclusion:** Zero Tempo source, `TraceQL` parser code, schemas, or client modules may enter Sharbh's `Apache-2.0` core (`AGENTS.md` Section 1).
* **Heavy December `2026` CVE batch (`v3.1.2`):** Patched `CVE-2026-111497` (`brotli v1.2.7`), `CVE-2026-116585` / `CVE-2026-116586` / `CVE-2026-116587` (`go-jose/v4 v4.1.6`), `CVE-2026-116591` (`klauspost/compress v1.20.2`), and bumped to `Go 1.27.4`.
* **Cloud SDK footprint (`go.mod`):** Pulls `GCS` (`v1.72.0`), `Azure Blob` (`v1.8.3`), `automemlimit` (`v1.0.2`), and `kong` (`v1.17.0`).
* **Open wire-format boundary:** External user-owned Tempo servers consume standard `OTLP` spans over HTTP/gRPC without Sharbh linking Tempo code.

---

## Core Concepts and Technical Mechanisms

* **Why Sharbh disqualifies Tempo:** Strong network copyleft **`AGPL-3.0`** forbids copying source, schemas, templates, or runtime linkage inside Sharbh's `Apache-2.0` core (`AGENTS.md`).
* **Object-store trace persistence:** Writes compressed trace blocks (`Parquet`/`OTLP` formats) to `S3`, `GCS`, or `Azure Blob` instead of heavy search clusters.
* **No full-index requirement:** Looks up traces by `traceID` directly and evaluates `TraceQL` scans across object-store blocks via `querier` and `compactor` workers.
* **Metrics-generator pipeline:** Derives `RED` span metrics and service graphs asynchronously for external `Prometheus` backends.
* **Recurring dependency CVE surface (`v3.1.2`):** Compression and JWT parsers (`brotli`, `klauspost/compress`, `go-jose/v4`) triggered five `CVE` fixes in one patch release.
* **Clean-room `MIT` alternative in Sharbh:** Record local worker spans in pure-Rust `SQLite` (`srx-audit.db`, `srxd`) and emit optional open `OTLP` spans over `HTTP`/`gRPC` for external trace backends.

```mermaid
flowchart LR
    Daemon["srxd Local Spans (MIT)"] --> SQLite["srx-audit.db (Clean-Room)"]
    Daemon -.->|"Open OTLP Wire Format Only"| Ext["External Trace Backend (User-Owned)"]
```

---

## Release Notes and Feature Evolution

* **`v3.1.2` (`2026-12-10`, pushed `2026-12-23`, `5,633` stars, `AGPL-3.0`):** Security patch updating `brotli` to `v1.2.7` (`CVE-2026-111497`), `go-jose/v4` to `v4.1.6` (`CVE-2026-116585`, `CVE-2026-116586`, `CVE-2026-116587`), `klauspost/compress` to `v1.20.2` (`CVE-2026-116591`), and Go builder to `1.27.4`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `module github.com/grafana/tempo/v3`, `go 1.27.4`, `LICENSE` (`AGPL-3.0`), `LICENSING.md`.
* **Repo layout:** `cmd/`, `modules/`, `buf/`, `build/`, `integration/`, `opentelemetry-proto`.
* **Governance docs:** `.agents/`, `AGENTS.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `RELEASES.MD`, `WORKFLOW.md`.

---

## Developer Workflow Analysis

1. **Enforce clean-room exclusion:** Block all `AGPL-3.0` Tempo source, `TraceQL` parsers, and schemas from entering Sharbh core repositories.
2. **Store local spans in pure Rust:** Write redacted worker/tool spans inside `srx-audit.db` with instant local querying.
3. **Export open `OTLP` only:** Leave external trace export disabled until an operator configures an explicit loopback or TLS endpoint.
4. **Patch-floor awareness:** Note `v3.1.2+` if documenting external user-owned Tempo deployments (`5` CVEs patched).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,633` stars and `809` forks on `grafana/tempo` (`AGPL-3.0`), release `v3.1.2`.
* **Ingest and `TraceQL` latency:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Five simultaneous CVEs in `v3.1.2`:** Crafted `brotli` streams caused excessive memory allocation (`CVE-2026-111497`); crafted two-block `zstd`/`compress` frames caused panics (`CVE-2026-116591`); `go-jose/v4` had three CVEs.
* **`AGPL-3.0` network copyleft:** Linking or bundling Tempo inside a permissive `MIT` ADE/SaaS triggers copyleft disclosure obligations.
* **Object-store credential sprawl:** Distributed Tempo nodes hold broad cloud bucket credentials (`S3`/`GCS`/`Azure Blob`).
* **User pain points:** Pairing with Grafana for visual waterfalls; tuning `TraceQL` object-store scan concurrency; tracking frequent `LGTM` CVE patch waves.

---

## SWOT Analysis

* **Strengths:** Cost-efficient object-store tracing architecture (`5,633` stars), `TraceQL` expressiveness, and tight Grafana/LGTM synergy.
* **Weaknesses:** **`AGPL-3.0` copyleft** disqualifies reuse in `MIT` core; heavy `v3.1.2` CVE patch wave (`5` CVEs); Go cloud-SDK bloat.
* **Opportunities:** Sharbh provides zero-daemon local span storage while emitting vendor-neutral `OTLP` spans to any backend (`jaeger`, `otel-collector`).
* **Threats:** Permissive `Apache-2.0` alternatives (`jaeger v2`, `clickhouse`) win teams avoiding `AGPL-3.0` obligations.

---

## Competitive Positioning and TCO

| Dimension | Grafana Tempo (`v3.1.2`) | Sharbh Local Traces (`srx-audit.db`) |
| --- | --- | --- |
| Primary license | **`AGPL-3.0` (Disqualified)** | Clean-room `MIT` core |
| Runtime | Go (`1.27.4`) microservices | Pure Rust (`Edition 2024`) + SQLite |
| Code reuse in Sharbh | Zero (excluded) | First-party `MIT` code |
| Storage model | Object-store blocks | Embedded local SQLite WAL |
| Recent CVE load | `5` CVEs in `v3.1.2` | Minimal zero-plugin core |
| Wire protocol | `OTLP` / Jaeger / Zipkin | Emits open `OTLP` spans |

* **Operational TCO:** Avoids `AGPL-3.0` legal exposure, distributed bucket operations, and multi-CVE compression/JWT patching inside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / observability operator:** Wants low-cost production trace retention on object storage tied into Grafana Explore dashboards.
* **Legal / compliance team:** Wants strict zero-linkage exclusion of `AGPL-3.0` code, `TraceQL` parsers, and schemas from Sharbh's `MIT` codebase.
* **Software engineer:** Wants immediate local agent trace inspection inside the ADE without booting distributed storage services.
* **Switching costs:** Low for trace producers behind `OTLP`; medium for teams carrying custom `TraceQL` alerts and dashboards.

---

## STRIDE Threat Model

| Category | Risk in Grafana Tempo (`v3.1.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | `go-jose/v4` JWT CVE class | Zero embedded JWT trace server |
| **Tampering** | `AGPL-3.0` code enters `MIT` repo | CI license allowlist exclusion |
| **Repudiation** | Missing trace context on drops | Append-only `srx-audit.db` WAL |
| **Information Disclosure** | Secrets inside raw span payloads | Redact tokens before `OTLP` emit |
| **Denial of Service** | `brotli` OOM / compress panic CVEs | Bounded local buffers in Rust |
| **Elevation of Privilege** | Broad cloud object-store IAM | Zero ambient cloud creds in `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `AGPL-3.0` file copied into Sharbh | License breach | Critical | CI license scan | Hard-block Tempo source and schemas |
| Unpatched `< v3.1.2` server exposed | `5` known CVEs | Critical | Advisory note | Document `v3.1.2+` floor externally |
| Sensitive prompt leaked in span | Credential exposure | Critical | Span scrubber | Redact before outbound `OTLP` emit |
| Heavy object-store cluster added | High local RSS | Medium | Budget check | Keep pure-Rust local SQLite store |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE teams and enterprises running Grafana/LGTM stacks seeking lower-cost high-volume distributed tracing. |
| **Positioning & Messaging** | Markets high-scale, minimal-dependency distributed tracing on object storage (`grafana.com/oss/tempo`, `v3.1.2`). |
| **Distribution & Acquisition Channels** | Distributed via `grafana/tempo` (`5,633` stars), Helm charts, Docker images, and Grafana Cloud Traces. |
| **Pricing, Packaging & Monetization** | `AGPL-3.0` OSS server (`$0`) paired with commercial Grafana Cloud Traces and Enterprise tiers. Exact ARR and pricing are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | LGTM bundle PLG: teams deploying Grafana and Loki add Tempo to consolidate traces onto the same object store. |
| **Ecosystem, Partnerships & Moats** | Grafana Explore integration, `TraceQL`, object-store cost model, and shared Grafana brand distribution. |
| **Retention, Expansion & Risks** | Strong LGTM suite stickiness; `AGPL-3.0` copyleft blocks permissive embedding while `jaeger v2` offers `Apache-2.0` parity. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Ship zero-daemon pure-Rust `MIT` span tracing inside `srx-audit.db` with zero `AGPL-3.0` code or object-store ops.
* **Migration path to pure-Rust MIT Sharbh:** Emit vendor-neutral `OTLP` spans so teams keep full backend freedom (`jaeger v2`, `otel-collector`).
* **Auditability & governance counter-messaging:** Guarantee zero `AGPL-3.0` exposure inside Sharbh core and avoid recurring compression/JWT CVE batches (`v3.1.2`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Grafana Tempo Effective Today

* Proves that object-store trace persistence (`5,633` stars, `v3.1.2`) cuts distributed tracing storage costs for Grafana/LGTM teams.

### How Sharbh Outperforms or Uses It

* **Zero `AGPL-3.0` linkage:** Keeps Sharbh's codebase clean-room `MIT` while emitting standard `OTLP` wire formats.
* **Zero-daemon local spans:** Records redacted worker traces immediately inside `srx-audit.db` with zero server setup.
* **Minimal attack surface:** Avoids embedding Go cloud SDKs and vulnerable compression/JWT server stacks.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` copyleft licensing inside a permissive `MIT` ADE core.
* Multi-CVE dependency batches across `brotli`, `klauspost/compress`, and `go-jose/v4` (`v3.1.2`).
* Requiring distributed object-store infrastructure for local developer trace debugging.

---

## Primary Sources

* [grafana/tempo Repository (AGPL-3.0)](https://github.com/grafana/tempo)
* [Grafana Tempo Official Page](https://grafana.com/oss/tempo/)
* [Grafana Tempo `v3.1.2` Release Notes](https://github.com/grafana/tempo/releases/tag/v3.1.2)

---

## Cross-References

* [Grafana Loki Dossier](../loki/README.md)
* [Grafana Dossier](../grafana/README.md)
* [Jaeger Dossier](../jaeger/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

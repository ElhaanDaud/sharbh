# Vector

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [vectordotdev/vector](https://github.com/vectordotdev/vector) *(`vector.dev`)*
* **Access & License:** Open-source copyleft, **`MPL-2.0`** *(external CLI/agent only; `Cargo.toml`, `LICENSE`, zero source or crate linkage in Sharbh core)*
* **Language / Stack:** **Rust** (`edition = "2024"`, MSRV `1.95`) high-performance observability data pipeline for logs, metrics, and traces (`vector_api`, VRL transforms, sinks)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Vector** (`vectordotdev/vector`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vectordotdev/vector` | SPDX `MPL-2.0` | release `v0.64.0` | stars `23,192` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `vector` Rust binary supporting `validate`, `test`, `tap`, `top`, and `vrl` interactive debugging. |
| **TUI** | Partial | Built-in `vector top` live component throughput and error dashboard. |
| **Desktop GUI** | None | Headless observability daemon/agent. |
| **IDE** | Partial | Root repo ships `AGENTS.md`, `AI_POLICY.md`, and `.markdownlint.jsonc`. |
| **Web** | None | GraphQL API (`vector_api`) only; no full web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repo history:** `timberio/vector` redirects cleanly to `vectordotdev/vector` on GitHub.
* **Strict `MPL-2.0` external boundary:** Sharbh never vendors, embeds, or links Vector source or crates; interaction stays strictly out-of-process over `vector` CLI or OTLP/HTTP endpoints (same policy as `opentofu`, `openbao`, and `sops`).
* **Datadog COSE stewardship:** Maintained by Datadog's Community Open Source Engineering (COSE) team; `v0.64.0` (`2026-12-14`) shipped `36` changes across `23` contributors.
* **Third-party provenance:** Root repo tracks `LICENSE-3rdparty.csv`, `NOTICE`, `PRIVACY.md`, `AGENTS.md`, and `AI_POLICY.md`.

---

## Core Concepts and Technical Mechanisms

* **Sources -> Transforms -> Sinks DAG:** Routes logs, metrics, and traces through typed async Rust pipelines with disk/memory backpressure buffers and end-to-end acknowledgements.
* **Vector Remap Language (VRL):** Provides a fast, memory-safe DSL for parsing, redacting, enriching, and routing telemetry events safely.
* **Operational CLI tooling:** Ships `vector validate`, `vector test`, `vector tap`, and `vector top` to test transforms offline and inspect live pipelines.
* **Rust Edition `2024` / MSRV `1.95`:** High-velocity workspace (`version = "0.65.0-dev"` on main post-`v0.64.0`) with dedicated `integration`, `e2e`, and `secret-backend-example` crates.
* **File-level `MPL-2.0` boundary:** Even though Vector is written in Rust, `MPL-2.0` excludes direct crate/source linkage inside Sharbh's `MIT` Cargo allowlist (`AGENTS.md` Section 1).
* **Why Sharbh uses it as Interop:** Sharbh keeps local telemetry and redaction pure-Rust `MIT` inside `srx-telemetry`/`srx diag top` and sends OTLP streams optionally to external Vector (`MPL-2.0`) pipelines as out-of-process `Interop`.

```mermaid
flowchart LR
    Daemon["srxd OTLP / Redacted Logs (MIT)"] -.->|"Out-of-Process MPL-2.0 Interop"| Vec["Vector v0.64.0 Agent"]
    Vec --> VRL["VRL Transform + Secret Scrub"]
    VRL --> Sink["Prometheus / ClickHouse / SIEM"]
```

---

## Release Notes and Feature Evolution

* **`v0.64.0` (`2026-12-14`, pushed `2026-12-22`, `23,192` stars, `MPL-2.0`):** Datadog COSE release with `36` changes (`5` breaking) from `23` contributors.
* **`v0.63.0` (`2026-11-30`):** Prior bi-weekly release with `32` changes (`1` breaking) from `21` contributors.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package manifest (`Cargo.toml`):** `name = "vector"`, `edition = "2024"`, `license = "MPL-2.0"`, `rust-version = "1.95"`.
* **License & policy files:** `LICENSE` (`MPL-2.0`), `LICENSE-3rdparty.csv`, `NOTICE`, `PRIVACY.md`, `AI_POLICY.md`, `AGENTS.md`.
* **Config schema:** TOML/YAML/JSON pipeline configs checked offline with `vector validate` and `vector test`.

---

## Developer Workflow Analysis

1. **Out-of-process `Interop` only:** Connect Sharbh's OTLP emitter to external Vector agents over loopback/TLS; zero `MPL-2.0` crate linkage in `Cargo.toml`.
2. **Validate configs offline:** Run `vector validate` and `vector test` inside `srx-sandbox` on repos carrying telemetry pipelines.
3. **Expect bi-weekly breaking changes:** Track breaking notes across `v0.63.0` (`1`) and `v0.64.0` (`5`) before bumping production agents.
4. **Scrub secrets at source:** Keep Sharbh's own `MIT` secret redaction active before events ever leave the daemon.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `23,192` stars and `2,494` forks on `vectordotdev/vector` (`MPL-2.0`), release `v0.64.0`.
* **Pipeline throughput benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **`MPL-2.0` license exclusion:** Directly adding `vector` or VRL crates into Sharbh's `Cargo.toml` violates `AGENTS.md`'s Cargo license allowlist.
* **Frequent breaking changes:** Bi-weekly releases carry breaking changes (`5` in `v0.64.0`), demanding disciplined config tests (`vector test`).
* **External secret backend execution:** `secret-backend-example` style exec hooks run external commands to resolve sink credentials; untrusted configs can abuse those hooks.
* **User pain points:** Steep config syntax/breaking churn for small setups; heavy compile times if built from source; `vector_api` GraphQL endpoint must stay loopback-locked.

---

## SWOT Analysis

* **Strengths:** Fast Rust telemetry pipeline (`23,192` stars), VRL safety DSL, `vector top`/`tap`/`validate`/`test` DX, Edition `2024`, and `LICENSE-3rdparty.csv`.
* **Weaknesses:** **`MPL-2.0`** blocks crate reuse inside `MIT` core; frequent breaking releases (`5` in `v0.64.0`); exec secret-backend surface; MSRV `1.95`.
* **Opportunities:** Clean out-of-process `Interop` target routing Sharbh OTLP streams to `clickhouse`, `prometheus`, or enterprise SIEMs.
* **Threats:** Competes with OpenTelemetry Collector (`Apache-2.0`) and Fluent Bit (`Apache-2.0`).

---

## Competitive Positioning and TCO

| Dimension | Vector (`v0.64.0`) | Sharbh Telemetry (`MIT` Core) |
| --- | --- | --- |
| Primary license | `MPL-2.0` (external agent only) | Clean-room `MIT` core |
| Rust edition / MSRV | `2024` / `1.95` | `2024` / `1.92.0+` |
| Purpose | Distributed log/metric/trace router | Local secret-scrubbed OTLP emitter |
| Code linkage | Strictly zero linkage | First-party Sharbh code |
| Transform DSL | VRL | Fixed typed Rust scrubbers |
| Role in Sharbh | Optional pipeline `Interop` | Zero-daemon workstation default |

* **Operational TCO:** Keeps Sharbh's `MIT` license clean and binaries tiny while integrating cleanly into enterprise Vector pipelines over OTLP.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / observability engineer:** Wants a fast, single-binary Rust telemetry router with VRL transforms, disk buffering, and live `vector top` inspection.
* **Platform team:** Wants offline config validation (`vector validate`/`test`) before rolling pipeline changes to production.
* **Compliance team:** Wants zero `MPL-2.0` crate linkage inside Sharbh's `Apache-2.0` core and complete `LICENSE-3rdparty.csv` hygiene.
* **Switching costs:** Medium for large VRL estates; zero for Sharbh core because Vector stays optional out-of-process `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Vector (`v0.64.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthenticated OTLP/HTTP source | Require TLS/mTLS on remote sinks |
| **Tampering** | Breaking transform drops audit events | Gate config edits with `vector test` |
| **Repudiation** | Silent buffer drop on sink outage | Monitor dropped counters in `srx diag top` |
| **Information Disclosure** | Unscrubbed secret leaves host | Scrub secrets inside `srxd` before emit |
| **Denial of Service** | Disk buffer fills host filesystem | Enforce bounded buffer caps |
| **Elevation of Privilege** | Exec secret backend runs untrusted bin | Allowlist trusted secret-backend paths |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `MPL-2.0` crate added to `Cargo.toml` | License gate failure | High | CI license check | Keep strictly out-of-process `Interop` |
| Breaking change in `v0.64.0` alters sink | Dropped telemetry | Medium | `vector validate` | Pin versions + run `vector test` in CI |
| Secret escapes before VRL transform | Credential leak | Critical | Source scrubber | Scrub inside `srxd` prior to export |
| GraphQL `vector_api` bound publicly | Pipeline exposure | High | Bind lint | Keep API strictly loopback-only |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE operators, observability engineers, and enterprises routing high-volume logs, metrics, and traces across cloud backends. |
| **Positioning & Messaging** | Markets "a lightweight, ultra-fast tool for building observability pipelines that puts you in control of your data" (`vector.dev`, `v0.64.0`) under `MPL-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `vectordotdev/vector` (`23,192` stars), official binaries, Docker, Helm, OS packages, and Datadog Observability Pipelines. |
| **Pricing, Packaging & Monetization** | Free `MPL-2.0` agent (`$0`); Datadog monetizes commercial Observability Pipelines. Commercial ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up Rust/SRE adoption replacing heavy JVM log shippers, paired with enterprise Datadog pipeline upgrades. |
| **Ecosystem, Partnerships & Moats** | High-performance Rust engine, expressive VRL DSL, strong `validate`/`test`/`top` DX, and Datadog COSE backing. |
| **Retention, Expansion & Risks** | VRL transform estates create stickiness; `MPL-2.0` and frequent breaking releases (`5` in `v0.64.0`) favor OpenTelemetry Collector in strict `Apache-2.0` shops. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Export standard OTLP streams to external Vector (`MPL-2.0`) pipelines out-of-process while keeping Sharbh's `Apache-2.0` core free of `MPL-2.0` crates.
* **Zero-lock-in land-and-expand path:** Let SRE teams validate configs with `vector validate`/`test` inside `srx-sandbox` while Sharbh scrubs secrets natively before export.
* **Boundary messaging:** Prefer open OTLP wire contracts, loopback `vector_api` defaults, and strict source-side secret redaction (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Vector Effective Today

* Combines fast Rust pipelines (`23,192` stars, `v0.64.0`), VRL safety DSL, `vector top`/`tap`/`validate`/`test` tooling, Edition `2024`, and Datadog COSE stewardship.

### How Sharbh Outperforms or Uses It

* **Strict out-of-process `Interop`:** Feeds standard OTLP telemetry to external Vector deployments with zero `MPL-2.0` linkage in `Cargo.toml`.
* **Source-side secret hygiene:** Scrubs credentials inside `srxd` before events ever cross a network boundary.
* **Offline validation:** Runs `vector validate`/`test` inside `srx-sandbox` on pipeline repos.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking `MPL-2.0` crates into a permissive `MIT` Cargo workspace.
* Breaking production telemetry silently across bi-weekly minor upgrades.
* Deferring secret scrubbing until downstream external pipeline transforms.

---

## Primary Sources

* [vectordotdev/vector Repository (MPL-2.0)](https://github.com/vectordotdev/vector)
* [Vector Official Website](https://vector.dev)
* [Vector `Cargo.toml`](https://github.com/vectordotdev/vector/blob/master/Cargo.toml)
* [Vector `v0.64.0` Release Notes](https://github.com/vectordotdev/vector/releases/tag/v0.64.0)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [Grafana Dossier](../grafana/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Fluent Bit

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [fluent/fluent-bit](https://github.com/fluent/fluent-bit) *(`fluentbit.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **C** (`80.5 MB`) + **C++** (`9.2 MB`) + **CMake** CNCF-graduated logs, metrics, and traces processor (`plugins/`, `src/`, `conf/`, `cmake/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Fluent Bit** (`fluent/fluent-bit`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fluent/fluent-bit` | SPDX `Apache-2.0` | release `v5.2.2` | stars `8,259` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `fluent-bit` C binary configured via CLI flags or INI/YAML pipeline files (`conf/`). |
| **TUI** | None | Headless daemon and stdout/metric emitters only. |
| **Desktop GUI** | None | No desktop client. |
| **IDE** | Partial | Root repo ships `AGENTS.md`, `.devcontainer/`, and `.pinact.yaml`. |
| **Web** | Partial | Embedded HTTP monitoring endpoint only; no admin dashboard UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Experimental browser WASM profile (`CMakeLists.txt`):** Exposes `-DFLB_WASM_BROWSER=ON` for Emscripten builds (`cmake/wasm-browser.cmake`).
* **Maintenance backports (`v5.2.2`):** Backported `OTLP`, Go output reload, and presigned S3 fixes (`#12905`) plus `out_file` parent directory creation (`#12913`).
* **Elasticsearch/OpenSearch validation:** `v5.2.2` validates formatted index names in `out_es` and `out_opensearch` plugins.
* **Strong CNCF governance:** Ships `AGENTS.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `SECURITY.md`, `CHUNKS.md`, and `COMMIT_LINT.md`.

---

## Core Concepts and Technical Mechanisms

* **Lightweight C event pipeline:** Processes `logs`, `metrics`, and `traces` through `input`, `parser`, `filter`, `buffer`, and `output` stages with minimal memory overhead.
* **Open wire-format support:** Accepts and emits `OTLP`, `Prometheus`, `JSON`, and `Fluent` forward protocols without locking teams into one vendor backend.
* **Backpressure and chunk storage:** Buffers records in memory or filesystem `chunks` (`CHUNKS.md`) for resilient delivery to `S3`, `OpenSearch`, or `ClickHouse`.
* **Extensibility via `Lua` and `WASM`:** Runs optional inline `Lua` scripts (`616 KB` repo surface), `Go` output plugins (`GOLANG_OUTPUT_PLUGIN.md`), and `CMake`-gated `WASM` filters.
* **Strict memory-safety boundary:** Large `80.5 MB` `C` + `9.2 MB` `C++` codebase carries parser/buffer memory-safety surface unsuitable for linking inside Sharbh's `MIT` pure-Rust core.
* **Why Sharbh uses it as Interop:** Sharbh keeps local telemetry emission pure Rust (`srxd`, `srx-sandbox`) and invokes external `fluent-bit` (`Apache-2.0`) strictly as an optional out-of-process `OTLP` forwarder.

```mermaid
flowchart LR
    Daemon["srxd OTLP Stream (MIT)"] -.->|"Opt-In Loopback / TLS"| FB["Fluent Bit v5.2.2 (Apache-2.0)"]
    FB --> Sinks["S3 / OpenSearch / ClickHouse / Prom"]
```

---

## Release Notes and Feature Evolution

* **`v5.2.2` (`2026-12-15`, pushed `2026-12-23`, `8,259` stars, `Apache-2.0`):** Backported `OTLP`, Go output reload, and presigned S3 fixes (`#12905`), added `out_file` parent directory loop creation (`#12913`), and validated formatted index names in `out_es`/`out_opensearch`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build manifest (`CMakeLists.txt`):** `project(fluent-bit C)`, `FLB_WASM_BROWSER` option, `cmake_minimum_required(VERSION 3.12)`, `LICENSE` (`Apache-2.0`).
* **Repo layout:** `conf/`, `cmake/`, `cpack/`, `benchmarks/`, `GOLANG_OUTPUT_PLUGIN.md`, `CHUNKS.md`.
* **Governance docs:** `AGENTS.md`, `GOVERNANCE.md`, `SECURITY.md`, `DEVELOPER_GUIDE.md`, `.pinact.yaml`.

---

## Developer Workflow Analysis

1. **Opt-in external forwarder only:** Leave external telemetry forwarding disabled by default inside `srxd` until operators specify a loopback or TLS endpoint.
2. **Validate config before launch:** Check YAML/INI pipelines for valid `out_es`/`out_opensearch` index names and restricted `out_file` paths.
3. **Avoid untrusted `Lua` filters:** Reject repository-supplied `Lua` or Go output plugins on unreviewed repos.
4. **Stay on `v5.2.2+`:** Track maintenance releases for `OTLP`, presigned S3, and formatted index-name validation fixes.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,259` stars and `2,092` forks on `fluent/fluent-bit` (`Apache-2.0`), release `v5.2.2`.
* **Codebase composition:** `80.5 MB` C, `9.2 MB` C++, `3.4 MB` Python, `2.8 MB` Shell, `1.5 MB` CMake.
* **Ingest throughput and RSS:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **C/C++ memory-safety exposure:** Parsing untrusted JSON, HTTP, syslog, and TLS streams in C carries classic buffer and parsing CVE risks relative to memory-safe Rust (`vector`, `srxd`).
* **Index-name injection guard (`v5.2.2`):** Validating formatted index names in `out_es`/`out_opensearch` mitigates malformed destination routing.
* **Plugin execution risk:** Embedded `Lua` scripts and dynamic Go shared-library plugins run inside the agent process with full destination credentials.
* **User pain points:** Debugging CMake/plugin build flags; migrating legacy INI configs to YAML; tracking frequent `5.x` maintenance patches.

---

## SWOT Analysis

* **Strengths:** CNCF-graduated edge forwarder (`8,259` stars, `Apache-2.0`), tiny runtime footprint, broad cloud sink catalog, and native `OTLP`/`Prometheus` support.
* **Weaknesses:** Large `80.5 MB` C codebase creates memory-safety maintenance risk; complex `CMake` build matrix; `Lua`/Go plugin trust surface.
* **Opportunities:** Gives Kubernetes and edge operators one clean `Apache-2.0` `Interop` sink behind Sharbh's opt-in `OTLP` stream.
* **Threats:** Memory-safe Rust collectors (`vector`) and native `otel-collector` pipelines compete aggressively for cloud-native log shipping.

---

## Competitive Positioning and TCO

| Dimension | Fluent Bit (`v5.2.2`) | Sharbh Telemetry (`srxd`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime language | C (`80.5 MB`) + C++ | Pure Rust (`Edition 2024`) |
| Memory safety | Manual C parsing | Safe Rust + bounded queues |
| Local default | Config-driven agent | Disabled until opt-in |
| Extension model | `Lua` / Go `.so` / `WASM` | Typed Rust / `WASI 0.3` |
| Role in Sharbh | Optional external `Interop` | First-party `MIT` emitter |

* **Operational TCO:** Avoids linking C parsers or shipping a log daemon inside Sharbh while staying 100% compatible with existing Fluent Bit fleets via `OTLP`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Edge / Kubernetes operator:** Wants a tiny fast daemon forwarding container logs, metrics, and traces to S3, OpenSearch, or Prometheus.
* **Security engineer:** Wants memory-safe isolation, `v5.2.2+` index-name validation, and secret scrubbing before telemetry exits developer hosts.
* **Software engineer:** Wants local `srxd` diagnostics to plug cleanly into team observability pipelines with zero vendor SDK lock-in.
* **Switching costs:** Low for backends behind `OTLP`; medium for fleets carrying custom `Lua` filters and INI parser rules.

---

## STRIDE Threat Model

| Category | Risk in Fluent Bit (`v5.2.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Plaintext forward/OTLP listener | Require loopback or verified TLS |
| **Tampering** | Malformed `out_es` index name | Pin `v5.2.2+` + strict config lint |
| **Repudiation** | Dropped chunks under pressure | Keep audit trail in `srx-audit.db` |
| **Information Disclosure** | Unredacted secrets sent to S3 | Scrub tokens inside `srxd` pre-egress |
| **Denial of Service** | Unbounded chunk buffer disk use | Bound local queue + drop policy |
| **Elevation of Privilege** | Untrusted `Lua` or Go `.so` plugin | Never load repo-defined agent plugins |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| C parser vulnerability exploited | Process crash or RCE | Critical | Advisory scan | Keep out-of-process and patch `v5.2.2+` |
| Unvalidated `out_es` index name | Misrouted log writes | High | `v5.2.2` check | Enforce `v5.2.2+` release floor |
| Presigned S3 URL failure `< v5.2.2` | Silent upload loss | Medium | Backport check | Track `v5.2.2+` maintenance line |
| Token leaked in raw forwarded log | Credential exposure | Critical | Secret redactor | Redact before outbound `OTLP` emit |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes SREs, edge/IoT operators, and enterprise platform teams shipping high-volume logs, metrics, and traces. |
| **Positioning & Messaging** | Markets the fast, lightweight CNCF-graduated telemetry processor (`fluentbit.io`, `v5.2.2`) for Linux, BSD, macOS, and Windows. |
| **Distribution & Acquisition Channels** | Distributed via `fluent/fluent-bit` (`8,259` stars), container images, Helm charts, OS packages, and vendor cloud agents. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` binary (`$0`); commercial enterprise support revenue and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Infrastructure standard pull: low RAM footprint drives default DaemonSet adoption across Kubernetes clusters. |
| **Ecosystem, Partnerships & Moats** | CNCF graduated stewardship, broad input/output plugin catalog, `OTLP` alignment, and strong C performance reputation. |
| **Retention, Expansion & Risks** | Deep DaemonSet footprint; C memory-safety scrutiny drives competition from Rust-based log forwarders (`vector`). |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `fluent-bit` strictly as an optional external `Apache-2.0` `OTLP` forwarder without linking C/C++ code into Sharbh.
* **Zero-lock-in land-and-expand path:** Keep local telemetry self-contained in pure-Rust `srx-audit.db` and emit standard `OTLP` when teams opt in.
* **Boundary messaging:** Require `v5.2.2+` patch floors, scrub secrets before egress, and block untrusted `Lua`/Go plugins (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Fluent Bit Effective Today

* Excels at low-footprint multi-signal forwarding (`8,259` stars, `Apache-2.0`, `v5.2.2`) across Kubernetes, edge nodes, and cloud object stores.

### How Sharbh Outperforms or Uses It

* **Memory-safe core:** Emits telemetry from pure-Rust `srxd` with zero C/C++ parser linkage inside Sharbh's workspace.
* **Fail-closed egress:** Leaves external `OTLP` export disabled until explicitly configured over loopback or TLS.
* **Secret hygiene:** Redacts credentials and prompt bodies inside `srxd` before any record reaches external forwarders.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking `80.5 MB` of C parser/plugin code into a permissive memory-safe ADE core.
* Loading arbitrary `Lua` scripts or dynamic Go output plugins from untrusted repositories.
* Running unauthenticated plaintext telemetry listeners outside loopback.

---

## Primary Sources

* [fluent/fluent-bit Repository (Apache-2.0)](https://github.com/fluent/fluent-bit)
* [Fluent Bit Official Website](https://fluentbit.io)
* [Fluent Bit `v5.2.2` Release Notes](https://github.com/fluent/fluent-bit/releases/tag/v5.2.2)

---

## Cross-References

* [Vector Dossier](../vector/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

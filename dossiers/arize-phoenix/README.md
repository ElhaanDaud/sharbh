# Arize Phoenix

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Arize-ai/phoenix](https://github.com/Arize-ai/phoenix)
* **Access & License:** Source-available server **Elastic License 2.0 (`ELv2`)** *(not OSI open-source; GitHub API returns `NOASSERTION`)*; client SDKs (`arize-phoenix-otel`, `arize-phoenix-client`) and `OpenInference` specs **Apache-2.0**
* **Language / Stack:** Python backend (`FastAPI`, `Starlette`, `Strawberry GraphQL`, `SQLAlchemy`), `React` + `Relay` static UI (port `6006`), `SQLite` (`~/.phoenix/`) or `PostgreSQL`
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Arize Phoenix**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Arize-ai/phoenix` | SPDX `NOASSERTION` | release `arize-phoenix-v23.2.0` | stars `12,746` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `phoenix serve` starts the local `FastAPI`/UI server backed by `Python` client packages. |
| **TUI** | None | Console logs only; visual views live inside the browser UI. |
| **Desktop GUI** | None | No standalone native desktop app. |
| **IDE** | Partial | Built-in `/mcp` endpoint lets `Claude Code` and `Cursor` inspect traces. |
| **Web** | Full | `React` + `Relay` dashboard on `http://localhost:6006` (traces, embeddings, evals). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Storage env vars:** `PHOENIX_SQL_DATABASE_URL` flips `SQLite` (`~/.phoenix/`) to `PostgreSQL`; `PHOENIX_WORKING_DIR` relocates data.
* **Network binding:** `PHOENIX_HOST`, `PHOENIX_PORT` (`6006`), `PHOENIX_GRPC_PORT` (`4317`), and `PHOENIX_ROOT_URL` set listeners.
* **License split audit:** Separate `ELv2` server (`arize-phoenix`) from permissive `Apache-2.0` SDK/specs (`arize-phoenix-otel`, `openinference-*`).
* **Deploy modes:** Runs via `pip`/`uv`, `Docker`, `Helm`, or embedded notebooks.

---

## Core Concepts and Technical Mechanisms

`Arize Phoenix` (`arize-phoenix-v23.2.0`, `ELv2` server / `Apache-2.0` SDKs & `OpenInference`) is a single-process `OTel` LLM trace, embedding drift, and eval server with built-in `/mcp` query access.

* **`ELv2` server license:** Allows free self-hosting and internal edits, yet bans offering `Phoenix` as a managed commercial service.
* **Single-process `SQLite` mode:** Defaults to `~/.phoenix/` `SQLite` locally and scales up to `PostgreSQL` for teams.
* **`OTLP` ingest endpoints:** Accepts `OTLP/HTTP` (`/v1/traces`, port `6006`) and `OTLP/gRPC` (port `4317`).
* **REST, `GraphQL`, and `/mcp`:** Serves `/v1`, `GraphQL` UI APIs, and `/mcp` so agents inspect failing traces direct.
* **`OpenInference` (`Apache-2.0`):** Standardizes span attributes for prompts, tools, retrievers, and generations across frameworks.
* **Agent trace waterfalls:** Displays multi-step agent graphs, tokens, latencies, and nested tool spans.
* **Embedding drift views:** Projects embeddings (`UMAP`/`t-SNE`) to spot clusters, outliers, and distribution drift.
* **Built-in LLM evals:** Scores relevance, faithfulness, hallucinations, and toxicity on `RAG` and agent traces.
* **Datasets & experiments:** Promotes failing spans into versioned eval datasets for side-by-side comparisons.
* **Commercial `Arize AX` tier:** Reserves managed `SOC 2` SaaS scale outside self-hosted `ELv2`.

```mermaid
flowchart LR
  App["Agents / Sharbh srx-telemetry"] --> OTLP["OTLP/HTTP (:6006) or OTLP/gRPC (:4317)"]
  OTLP --> API["Phoenix Server (Python FastAPI / GraphQL, ELv2)"]
  API --> DB["SQLite (~/.phoenix/) or PostgreSQL"]
  API --> UI["React + Relay Web UI (:6006)"]
  API --> MCP["Built-in /mcp Trace Query Endpoint"]
  MCP --> Agent["Coding Agent Triage"]
```

---

## Release Notes and Feature Evolution

* **Self-hosted `ELv2` + `/mcp` endpoint:** Added built-in `/mcp` trace queries atop `SQLite`/`PostgreSQL` single-process serving.
* **`arize-phoenix-v23.2.0` (`12,737` stars, pushed `2026-12-20`):** Active release (`SPDX NOASSERTION`; `ELv2` server, `Apache-2.0` `OpenInference` specs).
* **Sharbh intake status (verified `2026-12-20`):** Optional wire-only `OTLP`/`MCP` **`Interop`**; zero `ELv2` server code in `MIT` core.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `PHOENIX_PORT` / `GRPC_PORT` | Env var | `6006` HTTP / `4317` gRPC | Opt-in `srx-telemetry` sink |
| `PHOENIX_SQL_DATABASE_URL` | Env var | Switches `SQLite` -> `PostgreSQL` | External team server only |
| `OpenInference` mapper | Exporter | Maps spans to `OTLP` | Adapter off `AdeSpanEvent` |
| `/mcp` query route | Endpoint | Exposes trace search over `MCP` | Gated by `AgentPolicyGate` |
| `ELv2` server license | Legal | Non-OSI source-available | Never bundled in `srxd` |

---

## Developer Workflow Analysis

1. **Trace locally in Rust:** Default runs write `AdeSpanEvent` locally analyzed via `srx-telemetry` + `duckdb`.
2. **Scrub secrets pre-export:** Keep raw prompts **OFF** by default and scrub tokens before `OTLP` leaves host.
3. **Export opt-in `OTLP`:** Send `OpenInference`-mapped spans to `localhost:6006`/`4317` only when enabled.
4. **Query `/mcp` safely:** Gate trace reads behind `AgentPolicyGate` and tag returned text untrusted.
5. **Preserve `ELv2` wall:** Keep `arize-phoenix` server code outside Cargo graphs and release packs.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `12,737` GitHub stars, release `arize-phoenix-v23.2.0`, pushed `2026-12-20`, SPDX `NOASSERTION` (`ELv2` server; `Apache-2.0` SDKs).
* **Operational weight:** Lighter than `ClickHouse` stacks yet heavier than native Rust `SQLite`/`DuckDB` telemetry.
* **Benchmark note:** Sharbh holds no ingestion-throughput comparison of `Phoenix v23.2.0` vs. `srx-telemetry` + `duckdb` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`ELv2` restriction:** Bans commercial managed hosting and blocks vendoring, forking, or bundling inside Sharbh's `Apache-2.0` core.
* **`Python` runtime weight:** Needs `Python`/`Docker` to run `FastAPI`, `GraphQL`, and `React`.
* **Schema drift:** `OpenInference` differs from `OTel` `gen_ai.*`, needing explicit adapter mapping.
* **`SQLite` contention:** Heavy multi-agent trace bursts require `PostgreSQL` over local `SQLite`.
* **Prompt/PII retention:** Full trace capture risks storing secrets unless scrubbed before export.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v23.2.0` as of `2026-12-20`; `ELv2` boundary and unredacted trace capture dominate risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Single-process `SQLite` mode (`12,737` stars, `v23.2.0`); built-in `/mcp`; `Apache-2.0` `OpenInference` specs; zero ClickHouse ops. |
| **Weaknesses** | Non-OSI `ELv2` server license; `Python`/`FastAPI`/`React` stack; `gen_ai.*` drift; `SQLite` write contention at scale. |
| **Opportunities** | Export optional `OpenInference`-mapped `OTLP` spans from `srx-telemetry` with zero `ELv2` code in core (`FF-OBS-002`). |
| **Threats** | Accidental `ELv2` server bundling violating `MIT` distribution and secret leaks inside unredacted local trace DBs. |

### Strategic Takeaways

* **SO:** Support opt-in `OTLP` export to `localhost:6006`/`4317` and gated `/mcp` reads via `AgentPolicyGate` (`FF-OBS-002`).
* **WO:** Keep default tracing pure-Rust (`srx-telemetry` + `duckdb` inside `srx-index`) with zero `Python` sidecar (`ADR-0001`, `ADR-0002`).
* **ST:** Keep `AdeSpanEvent` canonical internally, map `OpenInference` only in exporters, and scrub secrets pre-egress (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never bundle, vendor, or fork `ELv2` `Phoenix` server code inside Sharbh (`ADR-0003`, `ADR-0006`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | `Arize Phoenix` (`ELv2` `Interop`) | `Opik` (`Apache-2.0` `Interop`) | `Sharbh srx-telemetry` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `ELv2` server / `Apache-2.0` SDK | `Apache-2.0` (`7+` services) | `MIT` core (`$0`) | Pure `MIT` core |
| **Idle Footprint** | Single `Python` + `React` process | Multi-GB Compose stack | Zero daemon (`duckdb`) | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Local `SQLite` works offline | Heavy local Compose | Full `AirgapLocal` default | Local-first |
| **Internal Schema** | `OpenInference` attributes | `OTLP` `gen_ai.*` | Canonical `AdeSpanEvent` | Clean adapter |
| **Sharbh Status** | Optional wire-only `Interop` | Optional `OTLP` `Interop` | Built-in local store | Zero `ELv2` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **ML Observability Eng** | Inspect trace waterfalls locally. | `ClickHouse` feels too heavy. | Zero; point `OTLP` to `:6006`. | Optional adapter export. |
| **Legal / Compliance** | Keep Sharbh OSI-permissive. | `ELv2` blocks commercial SaaS. | Zero; wire-only boundary. | Zero `ELv2` bundled. |
| **Solo Developer** | Query agent spans in SQL fast. | `Python`/`FastAPI` wastes RAM. | Zero; built-in `duckdb`. | Zero-sidecar local DB. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue listener sits on `:6006`. | Loopback binding default. | Pin exporter URL in `srx-telemetry`. |
| **Tampering** | Poisoned trace steers `/mcp` triage. | `AgentPolicyGate` scoping. | Tag trace reads `UntrustedExternal`. |
| **Repudiation** | Disputed span or eval score. | Versioned datasets. | Link `ChangeId` to exported spans. |
| **Information Disclosure** | Secrets saved inside `~/.phoenix/`. | Pre-egress scrubber. | Keep raw prompts **OFF** by default. |
| **Denial of Service** | Burst writes lock `SQLite` file. | Local buffering / drop count. | Move team loads to `PostgreSQL`. |
| **Elevation of Privilege** | `ELv2` pkg pulled into Cargo/release. | Wire-only `Interop` wall. | Enforce license CI allowlist. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`ELv2` code enters `MIT` release** | Critical | Low | License breach | CI license scanner | Remove dep; keep `OTLP` wire-only. |
| **Secrets persisted in trace DB** | Critical | Medium | Credential exposure | Host scrubber test | Scrub pre-emit; keep prompts OFF. |
| **`SQLite` lock on concurrent runs** | Medium | High | Dropped trace writes | Span drop counter | Switch team host to `PostgreSQL`. |
| **`OpenInference` vs. `gen_ai.*` drift** | Low | High | Missing span fields | Adapter unit test | Isolate mapping in exporter only. |
| **Local `:6006` server stopped** | Low | High | Export errors | Health check warn | Spool locally without blocking. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML observability engineers and AI application teams who want local `SQLite` trace waterfalls, embedding drift views, and LLM evals without `ClickHouse` ops. |
| **Positioning & Messaging** | Markets lightweight single-process `OTel` traces, `OpenInference` instrumentation, RAG evals, and built-in `/mcp` agent triage as a zero-ops alternative to heavy stacks. |
| **Distribution & Acquisition Channels** | Acquires developers via `pip`/`uv`, Docker, `Helm`, `docs.arize.com/phoenix`, `Apache-2.0` `OpenInference` adapters, and GitHub (`Arize-ai/phoenix`, `12,746` stars, `arize-phoenix-v23.2.0`). |
| **Pricing, Packaging & Monetization** | Split model: free self-hosted server under source-available `ELv2` (bans commercial managed hosting), `Apache-2.0` client SDKs, and paid `Arize AX` `SOC 2` SaaS (`Undisclosed` prices). |
| **Sales Motion & Adoption Loop** | Open-core PLG funnel: run `phoenix serve` on `~/.phoenix/` `SQLite`, send `OTLP` spans to `:6006`/`:4317`, upgrade teams to `PostgreSQL` or `Arize AX` SaaS. |
| **Ecosystem, Partnerships & Moats** | Broad framework reach through `Apache-2.0` `OpenInference` specs, `React`/`Relay` waterfalls, `UMAP`/`t-SNE` drift plots, and `/mcp` integration with `Claude Code` and `Cursor`. |
| **Retention, Expansion & Risks** | Non-OSI `ELv2` server blocks bundling inside `MIT` distributions, Python/React runtime consumes extra RAM, `OpenInference` drifts from `OTel` `gen_ai.*`, and `SQLite` locks under burst writes. |

### Sharbh Counter-GTM Playbook

* Support `Arize Phoenix` strictly as an optional wire-only `OTLP`/`OpenInference` and `/mcp` `Interop` endpoint (`localhost:6006`/`4317`) gated by `AgentPolicyGate` (`FF-OBS-002`, `ADR-0006`).
* Provide zero-lock-in local observability inside `srx-telemetry` (`AdeSpanEvent`), `srx-index`, and `duckdb` with pre-egress secret redaction, and keep raw prompts OFF by default (`ADR-0001`–`ADR-0008`).
* Enforce a strict legal boundary that keeps all `ELv2` Python server code outside Sharbh's `MIT` Cargo dependency graph and release artifacts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Single-process `SQLite` mode gives local trace waterfalls, embedding drift plots, and built-in `/mcp` with zero `ClickHouse` ops.
* Permissive `Apache-2.0` `OpenInference` specs and `OTel` clients allow clean wire-level interoperability.
* No feature gating on internal self-hosted installs under `ELv2`.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop` only:** Never bundles, vendors, or forks `ELv2` server code; users opt in to `OTLP`/`OpenInference` export from `srx-telemetry` to `localhost:6006`/`4317` or gated `/mcp` reads behind `AgentPolicyGate` (`ADR-0001`, `ADR-0006`, `FF-OBS-002`).
* **Native Rust trace storage:** Default local capture and SQL analysis run in Rust (`srx-telemetry` + `duckdb` inside `srx-index`) with zero `Python`/`FastAPI`/`GraphQL` sidecar (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Canonical internal schema:** Keeps `AdeSpanEvent` single internally while isolating `OpenInference` inside an optional exporter adapter (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `ELv2` source-available server code inside Sharbh release artifacts or Cargo dependencies.
* No mandatory `Python`/`FastAPI`/`React` sidecar for local trace inspection.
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

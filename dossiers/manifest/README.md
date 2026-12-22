# Manifest

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [mnfst/llm-gateway](https://github.com/mnfst/llm-gateway) *(renamed from `mnfst/manifest`, self-hosted gateway and dashboard)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript** (**NestJS 11** backend, **SQLite** via TypeORM, web dashboard, Docker Compose)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Manifest** (`mnfst/llm-gateway`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mnfst/llm-gateway` | SPDX `MIT` | release `manifest@6.34.1` | stars `7,716` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Local startup and configuration commands for the self-hosted gateway server. |
| **TUI** | None | No terminal live-cost monitor or log viewer ships upstream. |
| **Desktop GUI** | None | No native desktop application ships upstream. |
| **IDE** | None | No inline cost badges or editor integration ships upstream. |
| **Web** | Native | Browser dashboard displays spend, token usage, latency, error rates, and full call payloads. |
| **Mobile** | None | No native iOS or Android app. |
| **Tablet** | None | No dedicated tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Complexity-based auto-routing:** Scores incoming requests across token length, prompt structure, code/math blocks, tool-use intent, and streaming into tiers (`simple`, `standard`, `complex`, `reasoning`, `coding`).
* **`Autofix` self-healing retries:** Repairs malformed tool-call/request payloads and fails over automatically on provider outages (e.g., Anthropic HTTP `529` overload).
* **OpenAI & Anthropic-compatible proxy:** Lets apps swap only the base URL while keeping BYOK keys, active subscriptions, and local endpoints (`llama.cpp`, `LM Studio`) behind the gateway.
* **Key/project budget tags:** Tags keys by `project`, `user`, or `client` to trigger spend alerts and hard blocks.

---

## Core Concepts & Technical Mechanisms

Manifest (`mnfst/llm-gateway`, renamed from `mnfst/manifest`) is an `MIT`, self-hosted reverse proxy, complexity router, and cost-observability dashboard for AI agent traffic.

* **Local-first SQLite ownership:** Stores token counts, model latency, error rates, routing rules, and call costs in local SQLite (`TypeORM`) keeping telemetry off vendor SaaS.
* **OpenAI & Anthropic-compatible proxy:** Abstracts vendor keys behind one HTTP base URL covering cloud providers and local endpoints (`llama.cpp`, `LM Studio`).
* **Complexity-tier routing:** Scores prompts (length, code/math blocks, tool intent) into `simple`, `standard`, `complex`, `reasoning`, or `coding` tiers to cut flagship token waste.
* **Automatic failover & `Autofix`:** Fails over automatically on `429` / `529` overload errors and retries malformed requests so long agent runs stay alive.
* **`OTLP` trace ingestion:** Accepts OpenTelemetry Protocol (`OTLP`) traces and GenAI semantic attributes (`gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`).
* **Real-time cost attribution:** Computes per-call spend inside response metadata/usage blocks tagged by `project`, `user`, or `client`.
* **Budget alerts & hard limits:** Notifies operators or blocks requests before runaway agent loops drain monthly API quotas.
* **Per-call payload audit:** Stores full request and response bodies for both success and error states to debug tool-call failures.
* **NestJS 11 + TypeORM weight:** Carries Node.js/NestJS/TypeORM RAM footprint and SQLite write-lock contention under concurrent multi-agent telemetry bursts.
* **Unredacted body storage hazard:** Full-body request/response logging risks writing raw API keys and private source code onto disk unless filtered first.

```mermaid
flowchart LR
    Agent["Coding Agent / IDE (Base URL)"] --> Proxy["Manifest Gateway (NestJS 11 + Autofix)"]
    Proxy --> Tier["Complexity Router (simple / standard / complex / coding)"]
    Tier --> Vendors["Cloud APIs + Local llama.cpp / LM Studio"]
    Proxy --> DB["Local SQLite (TypeORM, Cost + Full Bodies)"]
    Sharbh["Sharbh srx-llm + srx-telemetry (Rust OTLP + Redacted WAL)"] -.supersedes.-> Proxy
```

---

## Release Notes and Feature Evolution

* **`manifest@6.34.1` (verified `2026-12-20`, `7,715` stars):** Renamed repo from `mnfst/manifest` to `mnfst/llm-gateway` while keeping `MIT` licensing and Docker Compose self-hosting.
* **Complexity routing & `Autofix`:** Expanded beyond passive observability into active tier routing, provider failover, and malformed-request repair.
* **GenAI `OTLP` alignment:** Tracks `gen_ai.usage.input_tokens` and `gen_ai.usage.output_tokens` semantic conventions for drop-in agent dashboards.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Base URL override | Client env | Points OpenAI/Anthropic SDK at gateway | `srx-llm` `.no_auth()` -> host egress proxy |
| Complexity tiers | Router config | Routes `simple`/`standard`/`complex`/`coding` | `srx-llm` intent router + offline catalog |
| Fallback chain | Router config | Fails over on HTTP `429` / `529` overload | `srx-llm` circuit breakers + fallback list |
| Budget cap tags | Workspace | Limits spend per `project`/`user`/`client` | `srx-kernel.db` 5-breaker cost ledger |
| `OTLP` endpoint | Collector | Ingests `gen_ai.usage.*` spans | Native low-RSS Rust `srxd` OTLP collector |
| Full-body logging | Storage | Persists full request/response bodies | Redacted encrypted local log (secrets stripped) |

---

## Developer Workflow Analysis

1. **Proxy setup:** Developer launches Manifest via Docker Compose/CLI and points coding agents at the gateway's OpenAI/Anthropic-compatible base URL.
2. **Complexity routing & failover:** Gateway scores each request, picks the cheapest tier matching complexity, and fails over automatically on `429` / `529` errors.
3. **Cost audit:** Web dashboard renders real-time token spend, latency, and full-body call traces per tag.
4. **Sharbh upgrade:** Replaces Node/NestJS/TypeORM with in-process pure-Rust `srx-llm` + `srx-telemetry` (`OTLP` collector, secret redaction before disk writes, and live cost HUD across all 6 surfaces).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `7,715` GitHub stars on `mnfst/llm-gateway`, release `manifest@6.34.1`, pushed `2026-12-19`, SPDX `MIT`.
* **Routing tiers:** `5` complexity tiers (`simple`, `standard`, `complex`, `reasoning`, `coding`).
* **RAM & write-lock throughput:** Exact NestJS 11 + TypeORM idle RSS and concurrent SQLite write-lock latency versus Sharbh `<50 MB` `srxd` WAL collector remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Unredacted payload risk (pain point):** Logging full request and response bodies stores API secrets, proprietary source snippets, and PII on disk in plaintext unless redacted first.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `mnfst/llm-gateway` `manifest@6.34.1` as of `2026-12-20`; track Node.js/NestJS/TypeORM transitive CVEs and gateway auth exposure.
* **Heavy runtime footprint (pain point):** NestJS 11 + TypeORM + Node.js burns far more RAM than a local pure-Rust daemon collector.
* **SQLite lock contention (pain point):** Concurrent multi-agent bursts contend on write locks inside TypeORM's SQLite layer.
* **Web-only UI (pain point):** Developers must alt-tab to a browser window instead of seeing live cost HUD gauges inside TUI, Desktop, or Mobile.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` self-hosted gateway (`7,715` stars); OpenAI + Anthropic compat; 5-tier complexity routing; `Autofix` failover; `OTLP` GenAI ingestion; real-time per-tag cost attribution. |
| **Weaknesses** | Heavy Node.js/NestJS 11/TypeORM RAM footprint; SQLite write-lock contention under bursts; unredacted full-body logging risk; no native local inference runtime; web-only dashboard. |
| **Opportunities** | Pure-Rust `srx-llm` + `srxd` OTLP collector reproduces complexity routing, failover, and cost caps with secret redaction and 6-surface HUDs inside `<50 MB`. |
| **Threats** | Native routers inside coding ADEs making standalone Docker gateways redundant for individual developers. |

### Strategic Takeaways

* **SO:** Ship complexity routing, provider failover, and real-time budget caps natively inside pure-Rust `srx-llm` + `srxd` (`ADR-0006`).
* **WO:** Strip detected secrets via Sharbh's linear-time matcher before writing any trace/payload to disk and encrypt local logs at rest.
* **ST:** Replace TypeORM SQLite contention with single-writer WAL `srx-kernel.db` + batched Rust `OTLP` ingestion.
* **WT:** Expose live spend, latency, and quota gauges across CLI, TUI, Desktop, Web, Mobile, and TV—never trapping telemetry in one browser tab.

---

## Competitive Positioning and TCO

| Dimension | `Manifest` (`manifest@6.34.1`) | `LiteLLM` / SaaS Gateways | `srx-llm` + `srxd` (Native) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) self-host | OSS / Enterprise tiers | `MIT` (`$0`) | `MIT` core, `$0` proxy overhead |
| **Idle Footprint** | Node + NestJS 11 + TypeORM | Python proxy + DB | `<50 MB` `srxd` total | Zero Node/Docker needed |
| **Offline / Air-Gap** | Needs local `llama.cpp` / LM Studio | Self-host config | Native `mistral.rs` / local | `AirgapLocal` default |
| **Extensibility** | HTTP proxy + `OTLP` + tags | Wide adapters | `LlmTransport` + `OTLP` | 6-surface live cost HUD |
| **Data Hygiene** | Unredacted body logs | Configurable callbacks | Pre-write secret redaction | Encrypted local store |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Budget-Conscious Dev** | Stop paying flagship prices for trivial agent loops. | Manual model switching interrupts flow. | Low; `MIT` gateway + standard base URL. | Built-in `srx-llm` complexity routing + 5 breakers. |
| **Security Engineer** | Keep debug traces free of leaked keys and prompts. | Full-body logging dumps raw secrets on disk. | Low; enable pre-write redaction layer. | Linear-time matcher redacts secrets before disk write. |
| **Multi-Agent Operator** | Watch live token burn across parallel worktrees. | Web-only dashboard forces constant alt-tabbing. | Low; native daemon `OTLP` stream. | Embedded cost HUD across TUI, Desktop, Mobile, TV. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Local rogue app hijacks unauthenticated proxy port. | API key / workspace tagging on gateway. | Bind UDS with `SO_PEERCRED` inside `srxd`. |
| **Tampering** | Malicious agent alters routing rules to bypass budget caps. | Separate gateway server config. | Enforce `UserGlobal` caps inside `srx-kernel.db`. |
| **Repudiation** | Disputed spend spike lacks immutable call receipt. | SQLite request/cost records. | Store signed spend entries in append-only `srx-audit.db`. |
| **Information Disclosure** | Full-body logs leak API keys and proprietary source code. | Self-hosted local SQLite storage. | Needs mandatory pre-write secret redaction + encryption. |
| **Denial of Service** | High-concurrency agent bursts lock TypeORM SQLite. | Containerized backend restart. | Single-writer Rust WAL collector absorbs bursts. |
| **Elevation of Privilege** | Gateway holds all BYOK vendor keys in one Node process. | Abstracts keys from client apps. | Host credential-injecting egress proxy isolates keys. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Secret written to unredacted body log** | Critical | High | Leaked API keys/code on disk | Pre-write secret matcher | Redact before write; encrypt traces at rest. |
| **TypeORM SQLite write-lock stall** | Medium | High | Dropped spans or slow proxy calls | Latency / lock errors | Use batched single-writer Rust WAL collector. |
| **Wrong complexity tier breaks coding task** | Medium | Medium | Weak model fails subtle refactor | `srx-oracle` test failure | Escalate tier automatically on failed verification. |
| **Provider `529` / `429` overload** | Low | High | Interrupted agent turn | HTTP status check | Automatic failover chain + jittered backoff. |
| **Gateway crash stops all local agents** | High | Low | Total LLM traffic outage | Healthcheck | Native in-daemon `srx-llm` eliminates extra hop. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Budget-conscious AI developers and self-hosted engineering teams seeking drop-in OpenAI/Anthropic base-URL routing, cost tags, and local SQLite telemetry off vendor SaaS. |
| **Positioning & Messaging** | Manifest (`mnfst/llm-gateway`, `manifest@6.34.1`, renamed from `mnfst/manifest`) positions a local-first `MIT` reverse proxy with 5-tier complexity routing, `Autofix` failover, and `OTLP` GenAI cost tracking. |
| **Distribution & Acquisition Channels** | Acquires users via `mnfst/llm-gateway` (`7,716` stars), `manifest.build` docs, Docker Compose self-hosting, and one-line base-URL swaps for existing coding agents. |
| **Pricing, Packaging & Monetization** | Ships at `$0` open-source (`MIT`) self-hosted; paid cloud or enterprise add-on pricing and revenue figures remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer runs Docker Compose, points OpenAI/Anthropic SDKs at the gateway base URL, configures `simple`/`standard`/`complex`/`reasoning`/`coding` routing and budget tags, and audits spend in browser. |
| **Ecosystem, Partnerships & Moats** | Drop-in `OTLP` (`gen_ai.usage.*`) alignment, `429`/`529` `Autofix` failover, and local `llama.cpp`/LM Studio bridging lower initial proxy adoption friction. |
| **Retention, Expansion & Risks** | NestJS 11 + TypeORM RAM footprint, SQLite write-lock stalls under multi-agent bursts, unredacted full-body disk logs leaking keys/source, and browser-only dashboards erode ADE retention (`Undisclosed`). |

### Sharbh Counter-GTM Playbook

* Displace Manifest when NestJS 11 + TypeORM memory spikes, SQLite write-lock contention drops spans during swarm bursts, or unredacted full-body disk logs fail security reviews.
* Replace Docker Compose base-URL proxies with in-daemon `srx-llm` + `srx-telemetry` (`ADR-0006`) and `srx-kernel.db` 5-breaker caps. Add pre-write secret redaction, encrypted local WAL logs, and `ByoProxyInjected` key isolation.
* Deliver complexity routing, `429`/`529` failover, and live spend/quota HUDs natively across CLI, TUI, Desktop, Web, Mobile, and TV inside `<50 MB` `srxd` RSS with zero Node.js or browser tab-switching.

---

## How Sharbh Surpasses or Uses This

### What Makes Manifest Effective Today

* Combines `MIT` local-first SQLite cost ownership, OpenAI/Anthropic compatibility, 5-tier complexity routing, `Autofix` failover, and `OTLP` GenAI ingestion (`7,715` stars).

### How Sharbh Outperforms or Uses It

* **Low-RSS pure-Rust `OTLP` collector (`srxd`):** Ingests `OTLP` gRPC/HTTP spans natively in Rust with minimal RSS and zero TypeORM write-lock contention.
* **Unified `srx-llm` router & 5-breaker budget gate:** Enforces hard per-task token caps, complexity routing, circuit breakers, and fallback chains before dispatch (`ADR-0006`).
* **Redacted encrypted store:** Strips detected secrets via Sharbh's linear-time matcher before disk writes and keeps traces encrypted at rest.
* **Six-surface live cost HUD:** Renders spend, latency, and quota gauges natively across CLI, TUI, Desktop GUI, Web, Mobile, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Node.js, NestJS 11, and TypeORM runtime overhead for local telemetry collection.
* Unredacted full-body prompt retention without secret detection filters.
* Browser-only dashboards isolated from terminals, worktrees, and diff reviews.

---

## Primary Sources

* [mnfst/llm-gateway GitHub repository](https://github.com/mnfst/llm-gateway)
* [Manifest Official Documentation](https://manifest.build/)
* [Manifest Releases (`manifest@6.34.1`)](https://github.com/mnfst/llm-gateway/releases)

---

## Cross-References

* [OpenTelemetry GenAI Dossier](../opentelemetry-genai/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

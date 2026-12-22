# Helicone

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Helicone/helicone](https://github.com/Helicone/helicone) (`helicone.ai`, YC W23)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** + **ClickHouse** + **Bifrost** AI gateway (`bifrost/`, `clickhouse/`, `helicone-cron/`, `cc-agent/`, `docker/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Helicone** (`Helicone/helicone`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Helicone/helicone` | SPDX `Apache-2.0` | stars `6,324` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Hosted proxy/gateway and web dashboard; SDK/one-line header integration. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | Browser-based observability console. |
| **IDE** | None | Integrates through API gateway URL swaps and SDKs. |
| **Web** | Full | Hosted SOC 2 / GDPR web console and self-hosted ClickHouse/Docker dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Internal repo components:** Houses `bifrost/`, `clickhouse/`, `helicone-cron/`, `cc-agent/`, `docker/`, `e2e/`, and `examples/`.
* **One-line gateway integrations:** Connects OpenAI, Anthropic, LangChain, Gemini, and Vercel AI SDK across `100+` models via a single API key.
* **Automation helpers:** Ships `genDockerIgnore.sh`, `genSupabaseTypes.sh`, `FULL_AGENT_LOOP.md`, and `INTEGRATE_PROVIDER_TO_GATEWAY.md`.

---

## Core Concepts and Technical Mechanisms

* **Unified AI Gateway:** Routes requests to `100+` AI models behind one OpenAI-compatible API key with automatic fallbacks and provider switching.
* **Session and agent tracing:** Captures multi-step agent traces, cost, latency, and quality metrics with one-line PostHog export.
* **Prompt versioning and playground:** Versions prompts against production trace data and deploys prompt updates through the gateway with zero code edits.
* **Optional external `Interop` sink:** Sharbh keeps telemetry local-first in SQLite and `OTLP` (`srx-telemetry`), and treats `helicone.ai` as optional for centralized org gateways.
* **Gateway and agent directories:** Organizes source inside `bifrost/`, `cc-agent/`, `helicone-cron/`, and `clickhouse/` in `Helicone/helicone`.
* **Container and env stack:** Ships `Dockerfile`, `docker/`, `.env.example`, `genDockerIgnore.sh`, and `genSupabaseTypes.sh` for release `v2025.08.21-1`.
* **Test and sample suites:** Includes `e2e/` and `examples/` to validate provider routing and gateway integration flows.
* **Contributor documentation:** Maintains `DEVELOPER_README.md`, `CONTRIBUTING_GUIDELINES.md`, `DIAGRAMS.md`, `FULL_AGENT_LOOP.md`, and `INTEGRATE_PROVIDER_TO_GATEWAY.md`.
* **Sharbh local-first routing:** Replaces mandatory ClickHouse hosting with `srx-router`, `srx-telemetry`, and `srxd` under `.srx/`.
* **Permissive license and policy:** Ships under `Apache-2.0` (`Interop` under `ADR-0007`) while recording local audit events in `srx-audit.db`.

```mermaid
flowchart LR
    Agent["Agent / SDK (1-Line Gateway URL)"] --> Gw["Helicone AI Gateway (100+ Models)"]
    Gw --> Fall["Automatic Fallbacks + Prompt Versioning"]
    Gw --> Obs["ClickHouse Traces / Cost / Latency"]
    Obs --> Exp["Dashboard / PostHog / Fine-Tune Export"]
```

---

## Release Notes and Feature Evolution

* **`v2025.08.21-1` (`2025-08-21`, pushed `2026-12-20`, `6,324` stars, `726` forks, `Apache-2.0`):** Active YC W23 platform continuing daily main commits (`bifrost/`, `cc-agent/`), combining a `100+`-model AI Gateway, ClickHouse tracing, PostHog export, prompt management, and SOC 2 / GDPR cloud tier (`10k` requests/month free tier).

---

## Application Settings, Keybindings, and Configuration Schema

* **Self-host infrastructure:** Bundles `clickhouse/`, `docker/`, `Dockerfile`, `.env.example`, and `helicone-cron/`.
* **Developer docs:** Maintains `DEVELOPER_README.md`, `DIAGRAMS.md`, `CONTRIBUTING_GUIDELINES.md`, and `INTEGRATE_PROVIDER_TO_GATEWAY.md`.

---

## Developer Workflow Analysis

1. **Swap base URL or key:** Engineer points an OpenAI/Anthropic/Gemini/LangChain client at Helicone's gateway endpoint.
2. **Route with fallbacks:** Operator configures routing across `100+` models with automatic failover.
3. **Inspect traces and costs:** Team reviews sessions, latency, and dollar spend inside the web console or exports to PostHog.
4. **Integrate optionally with Sharbh:** Sharbh exports `OTLP` spans or points `srx-router` at Helicone strictly when an enterprise mandates a central gateway.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (TypeScript + ClickHouse + Docker gateway stack).
* **GitHub traction:** `6,324` stars, `726` forks, and `216` open issues on `Helicone/helicone` (`Apache-2.0`), release `v2025.08.21-1`.

---

## Security Posture, CVEs, and User Pain Points

* **Centralized prompt and code proxy:** Routing all LLM traffic through an external gateway centralizes proprietary source code and secrets in one cloud proxy.
* **Heavy self-hosted storage stack:** Self-hosting requires ClickHouse, cron workers, TypeScript services, and Docker orchestration.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `216` open issues; older release tag (`2025-08-21`) despite ongoing main commits; ClickHouse overhead for single-developer laptops.

---

## Architectural Trade-offs and Limitations

* **Org-level ClickHouse gateway vs local-first ADE:** Built for centralized SaaS/enterprise observability rather than zero-network single-developer workstations.
* **Proxy hop latency and trust:** Adding a remote proxy sits in the critical path of every completion request.
* **Clean `Interop` boundary:** Leaving Helicone optional keeps Sharbh fast, offline-ready, and zero-external-dependency by default.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license (`6,324` stars, YC W23), SOC 2 / GDPR readiness, `100+`-model gateway with fallbacks, prompt versioning, and PostHog export.
* **Weaknesses:** Heavy ClickHouse + Docker self-host stack, older release tag (`2025-08-21`), `216` open issues, and extra proxy trust hop.
* **Opportunities:** Gives enterprise Sharbh adopters a standard external `Interop` gateway/observability sink without bloating `srxd`.
* **Threats:** Native `OTLP` GenAI collectors and local-first SQLite telemetry reduce the need for bespoke ClickHouse LLM proxies.

---

## Competitive Positioning and TCO

| Dimension | Helicone (`v2025.08.21-1`) | Sharbh `srx-telemetry` Role |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | TypeScript + ClickHouse + Docker | Embedded SQLite + `OTLP` in Rust |
| Default posture | Centralized cloud/self-host proxy | Local-first zero-network default |
| Routing / fallbacks | `100+`-model AI Gateway | Native `srx-router` + circuit breakers |
| Credential custody | Gateway API key + upstream keys | OS keyring + `ByoProxyInjected` |
| Audit trail | ClickHouse traces | Signed local `srx-audit.db` receipts |

* **Operational TCO:** Keeping Helicone optional lets solo developers run zero-ClickHouse local telemetry while giving enterprises clean central-gateway interop.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants one gateway key across `100+` models with automatic provider fallbacks and latency/cost dashboards.
* **Enterprise operator:** Wants SOC 2 / GDPR centralized tracing, PostHog export, and gateway-side prompt versioning.
* **Individual developer team:** Wants zero-infrastructure local cost tracking inside `srx-telemetry` without deploying ClickHouse.
* **Switching costs:** Low; Helicone speaks OpenAI-compatible HTTP and exports standard trace payloads.

---

## STRIDE Threat Model

| Category | Risk in Helicone (`v2025.08.21-1`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Stolen gateway key accesses all routed models | Keep optional gateway key in OS keyring |
| **Tampering** | Gateway prompt update alters agent behavior silently | Pin prompt specs locally in Git / `.srx/` |
| **Repudiation** | Remote trace retention drops local context | Mirror receipts locally inside `srx-audit.db` |
| **Information Disclosure** | Full source prompts stored in cloud ClickHouse | Scrub secrets locally before optional export |
| **Denial of Service** | Central gateway outage blocks all model calls | Bypass directly to `srx-router` on local fallback |
| **Elevation of Privilege** | Gateway key grants excessive org spend | Hard local budget circuit breakers in `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Secret inside prompt logged to ClickHouse | Credential leak in trace store | High | Pre-egress scrubber | Redact secrets inside `ByoProxyInjected` |
| Gateway outage halts developer coding | Productivity stop | Medium | Route health check | Keep direct local `srx-router` fallback |
| ClickHouse disk fills in self-hosted mode | Lost trace ingestion | Medium | Storage watermark | Local-first SQLite cap + retention policy |
| Gateway-side prompt change breaks tool calls | Silent regression | Medium | Schema validation | Version critical prompts inside repo Git |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and enterprise AI teams who seek centralized SOC 2 / GDPR observability, cost data, and failover routes across `100+` models. |
| **Positioning & Messaging** | Markets `Helicone` (`helicone.ai`, YC W23) as a one-line AI gateway and observability platform with automatic provider fallbacks and prompt versions. |
| **Distribution & Acquisition Channels** | Open-source GitHub repo (`Helicone/helicone`, `6,324` stars), OpenAI/Anthropic/Gemini/LangChain/Vercel AI SDK URL swaps, and self-hosted Docker/ClickHouse bundles. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` self-hosted gateway (`$0` license plus ClickHouse/Docker ops) and a hosted SaaS tier that starts at `10k` requests/month free; paid tiers are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Product-led developer signup swaps one base URL on the `10k` requests/month tier, then expands into org-wide gateway governance and SOC 2 / GDPR compliance. |
| **Ecosystem, Partnerships & Moats** | `Bifrost` gateway (`100+` models), one-line `PostHog` export, and YC W23 enterprise compliance credentials anchor centralized gateway workflows. |
| **Retention, Expansion & Risks** | Stored ClickHouse traces and gateway prompt versions lock in orgs. Proxy-hop latency, older release tags (`v2025.08.21-1`), and remote prompt storage risk churn. |

### Sharbh Counter-GTM Playbook

* **Optional enterprise gateway bridge:** Position `Helicone` strictly as an optional `Interop` sink when an organization mandates central gateway bills or `ClickHouse` audit dashboards.
* **Zero-lock-in local-first expansion:** Run solo and air-gapped teams on `MIT` `srx-telemetry` (`OTLP` plus embedded `SQLite`), `srx-router`, `srx-audit.db`, and `ByoProxyInjected` secret redaction (`ADR-0007`).
* **Boundary counter-messaging:** Never put a mandatory remote TypeScript and ClickHouse stack in the critical coding path when local `srxd` circuit breakers work offline at zero latency cost.

---

## How Sharbh Surpasses or Uses This

### What Makes Helicone Effective Today

* Delivers a pragmatic `Apache-2.0` AI Gateway and ClickHouse observability platform (`6,324` stars, YC W23) covering `100+` models, automatic fallbacks, session traces, prompt versioning, and SOC 2 / GDPR compliance.

### How Sharbh Outperforms or Uses It

* **Local-first zero-ClickHouse default:** Tracks tokens, costs, and `OTLP` GenAI spans locally inside embedded SQLite (`srx-telemetry`) with zero proxy hop.
* **Clean optional `Interop` sink:** Lets enterprises route `srx-router` traffic or scrubbed traces through Helicone only when central governance is required.
* **Secret-scrubbed egress:** Strips API keys and sensitive payloads via `ByoProxyInjected` before any prompt leaves the workstation (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory centralized proxy sitting in the critical path of local coding.
* Heavy ClickHouse, cron, and Docker infrastructure for basic cost tracking.
* Un-scrubbed prompt logging exposing repository secrets to remote trace stores.

---

## Primary Sources

* [Helicone/helicone Repository (Apache-2.0)](https://github.com/Helicone/helicone)
* [Helicone Documentation](https://docs.helicone.ai/)

---

## Cross-References

* [DeepEval Dossier](../deepeval/README.md)
* [OpenTelemetry GenAI Dossier](../opentelemetry-genai/README.md)
* [Manifest Dossier](../manifest/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

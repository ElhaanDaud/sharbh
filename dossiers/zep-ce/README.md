# `getzep/zep` Community Edition (CE)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [getzep/zep](https://github.com/getzep/zep)
* **Access & License:** Open-source **`Apache-2.0`** (**deprecated and unmaintained** upstream since April 2025; Zep Cloud, Konig, and BYOC/BYOK tiers are **Proprietary**)
* **Language / Stack:** **Go** legacy memory server (superseded by Python `getzep/graphiti` + proprietary cloud)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **`getzep/zep` CE** (`getzep/zep`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `getzep/zep` | SPDX `Apache-2.0` | release `zep-ingest-v0.4.1` | stars `5,052` | pushed `2026-12-04` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Deprecated | Legacy server binary and narrow ingest utilities (`zep-ingest`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | No editor plugin or `LSP` integration. |
| **Web** | Deprecated | Legacy CE admin UI unmaintained; active console lives in proprietary Zep Cloud. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Legacy CE env vars:** `ZEP_AUTH_SECRET`, `ZEP_STORE_POSTGRES_DSN`, and `ZEP_OPENAI_API_KEY` configured older `Docker` self-hosted stacks.
* **Cloud SDK migration:** Active Python/TS SDKs require `ZEP_API_KEY` pointing at managed Zep Cloud rather than local CE containers.
* **Graphiti MCP wrapper:** Community and official integrations now wrap `getzep/graphiti` as an `MCP` server instead of targeting `getzep/zep` CE.

---

## Core Concepts & Technical Mechanisms

Zep Community Edition (`CE`) shipped a self-hosted `Go` memory server for conversational threads, entity extraction, and vector summaries before Zep discontinued maintenance in April 2025 in favor of **`Graphiti`** and proprietary **Zep Cloud**.

* **Legacy `Go` `REST` server:** Stored chat histories, message windows, and derived summaries behind `HTTP` endpoints backed by `Postgres`/`pgvector`.
* **Asynchronous `NLP` extraction:** Generated summaries, named entities, and memory tokens in background workers after message ingestion.
* **Community Edition deprecation:** Zep ended active `CE` server maintenance in **April 2025**, citing tension between self-hosted simplicity and multi-tenant cloud architecture.
* **`Graphiti` open-source split:** Redirected open-source engineering to `getzep/graphiti` (`Apache-2.0`), a bi-temporal knowledge graph library tracking fact validity intervals.
* **Pluggable `Graphiti` backends:** Supports `Neo4j`, `FalkorDB`, and `Amazon Neptune` instead of `CE`'s legacy `Postgres` memory server schema.
* **Proprietary `Zep Cloud` layer:** Moves managed `Context Lake` ingestion, the `Konig` graph database service, observation layers, and governance controls behind closed `SaaS`.
* **Enterprise `BYOC` & `BYOK`:** Offers private `VPC` deployment (`BYOC`) and customer-managed encryption keys (`BYOK`) strictly under commercial enterprise contracts.
* **Bi-temporal fact invalidation:** Tracks both event occurrence time and ingestion time in `Graphiti` so updated facts supersede stale edges without destructive deletes.
* **Ingest utility remnants:** Recent repo activity centers on narrow companion packages such as `zep-ingest-v0.4.1` rather than revitalizing the deprecated `CE` daemon.
* **Session & user memory scopes:** Modeled per-user and per-session namespaces to retrieve short-term sliding windows beside long-term facts.

```mermaid
flowchart LR
    Agent["Legacy Agent Client"] --> CE["Deprecated getzep/zep Go CE (Frozen)"]
    CE --> PG["Postgres + pgvector"]
    Split["April 2025 Product Split"] --> Graphiti["Active Apache-2.0 getzep/graphiti"]
    Split --> Cloud["Proprietary Zep Cloud / BYOC / Konig"]
    Graphiti --> GraphDB["Neo4j / FalkorDB / Neptune"]
```

---

## Release Notes and Feature Evolution

* **April 2025 deprecation:** Zep ended active maintenance on the self-hosted `Go` `CE` server, splitting efforts into `getzep/graphiti` (`Apache-2.0`) and proprietary `Zep Cloud`.
* **`zep-ingest-v0.4.1` (pushed `2026-12-04`, `5,052` stars):** Narrow companion ingest package release; does not revive the deprecated `CE` server daemon.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified`; active `getzep/graphiti` connects only as optional out-of-process `MCP` `Interop`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Env Var | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `ZEP_AUTH_SECRET` | Legacy CE | Auth secret for deprecated `Go` server | Local OS keychain + `srx-kernel.db` |
| `ZEP_STORE_POSTGRES_DSN` | Legacy CE | External `Postgres`/`pgvector` DSN | Zero-daemon embedded `SQLite` |
| `ZEP_OPENAI_API_KEY` | Legacy CE | Extraction LLM key | `srx-llm` + local-first routing |
| `ZEP_API_KEY` | Cloud SDK | Managed `Zep Cloud` endpoint auth | Full `AirgapLocal` default |
| `getzep/graphiti` `MCP` | Successor | External temporal graph bridge | Optional out-of-process `Interop` |

---

## Developer Workflow Analysis

1. **Legacy CE setup:** Operator ran deprecated `getzep/zep` with `Postgres`/`pgvector` and `ZEP_STORE_POSTGRES_DSN`.
2. **April 2025 migration:** Teams forced off `CE` either pay for `Zep Cloud`/`BYOC` or deploy `getzep/graphiti` plus `Neo4j`/`FalkorDB`/`Neptune`.
3. **Extraction loop:** Background workers run LLM entity/fact extraction on each ingested episode.
4. **Sharbh approach:** Stores verified codebase facts, provenance links, and temporal validity intervals locally inside `srx-kernel.db` with `TrustRank` decay bounds and zero external graph DB.

---

## Empirical Metrics and Benchmarks

* **Measured runtime benchmarks:** No maintained runtime RSS or latency benchmarks exist for deprecated `getzep/zep` CE (`Unmeasured` current self-hosted performance).
* **Repository baseline:** `5,052` GitHub stars, latest release tag `zep-ingest-v0.4.1`, pushed `2026-12-04`.
* **Maintenance inflection:** Full CE server maintenance officially stopped in April 2025; new features ship exclusively in Graphiti or Zep Cloud.

---

## Security Posture, CVEs, and User Pain Points

* **Abandoned self-hosted server (pain point):** Running deprecated `CE` leaves operators exposed to unpatched `Go` dependencies, stale LLM model adapters, and broken SDK compatibility.
* **Bait-and-switch migration friction (pain point):** Teams choosing `CE` for self-hosted sovereignty faced forced migration to proprietary `Zep Cloud`, paid `BYOC` contracts, or assembling `Graphiti` plus a graph database.
* **Heavy external graph requirements:** `Graphiti` requires operating `Neo4j`, `FalkorDB`, or `Neptune` plus LLM extraction calls on every episode ingest.
* **High extraction token cost:** Background entity extraction and bi-temporal edge maintenance multiply token usage on fast-moving coding sessions.
* **Version/release confusion:** Utility releases (`zep-ingest-*`) inside the legacy repo mislead evaluators into thinking `CE` server stays supported.
* **CVEs and advisories:** Deprecated `CE` daemon receives zero security patches since April 2025.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Validated conversational memory APIs (`5,052` stars) and bi-temporal fact invalidation carried forward into `Apache-2.0` `getzep/graphiti`. |
| **Weaknesses** | `CE` server deprecated since April 2025; heavy `Postgres`/`Neo4j` infra requirements; high LLM extraction token cost; cloud pivot (`Zep Cloud` / `BYOC`). |
| **Opportunities** | Encoding bi-temporal validity intervals, provenance links, and `TrustRank` decay natively inside zero-daemon `SQLite` (`srx-kernel.db`). |
| **Threats** | Unpatched `Go` CVEs in lingering `CE` deployments and forced SaaS lock-in on `Zep Cloud` migrations. |

### Strategic Takeaways

* **SO:** Store verified facts, provenance links, and temporal validity intervals locally inside `srx-kernel.db` with `TrustRank` decay (`FF-MEM-001`).
* **WO:** Let teams needing external temporal graphs attach maintained `getzep/graphiti` (`Apache-2.0`) strictly out-of-process over `MCP` `Interop`.
* **ST:** Exclude deprecated `getzep/zep` `CE` completely from Sharbh's workspace and defaults (`ADR-0001`, `ADR-0006`).
* **WT:** Never require `Docker`, `Postgres`, or `Neo4j` servers for single-developer local coding memory.

---

## Competitive Positioning and TCO

| Dimension | `zep` CE (Deprecated) | `Zep Cloud` / `Graphiti` | `Sharbh` (`srx-kernel.db`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (EOL Apr 2025) | Proprietary SaaS / `Apache-2.0` lib | `MIT` core (`$0`) | Zero external DB |
| **Idle Footprint** | `Go` server + `Postgres` | Cloud SaaS / `Neo4j` cluster | Embedded in `<50 MB` `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | Manual `Docker` + unpatched | `0%` cloud / heavy graph DB | Full `AirgapLocal` default | Local-first |
| **Extraction Cost** | LLM call per ingest | LLM call per episode | Deterministic + optional LLM | Low token cost |
| **Sharbh Status** | **Disqualified** (EOL) | Optional `MCP` `Interop` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Self-Hosted Agent Dev** | Persist long-term memory offline. | `CE` EOL forces cloud or `Neo4j` setup. | Medium migrating Postgres memory. | Zero-daemon `srx-kernel.db`. |
| **Enterprise Architect** | Track fact validity across time. | `BYOC`/`BYOK` gated behind contracts. | High on proprietary `Zep Cloud`. | Bi-temporal rows + `TrustRank`. |
| **Graphiti User** | Query temporal entity graphs. | Extra DB ops for simple repos. | Low via `MCP` adapter. | Out-of-process `MCP` `Interop`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Poisoned episode asserts false repo fact. | Session namespace scoping. | Provenance + `TrustRank` decay in `srxd`. |
| **Tampering** | Stale summary overwrites newer code state. | Bi-temporal invalidation (`Graphiti`). | Tie facts to `HEAD`/`ChangeId` hash. |
| **Repudiation** | Disputed origin of retrieved memory fact. | Timestamped messages. | Signed provenance in `srx-audit.db`. |
| **Information Disclosure** | Secrets stored in chat memory DB. | `ZEP_AUTH_SECRET` auth only. | `srx-redact` before memory ingest. |
| **Denial of Service** | Background extraction drains API budget. | Manual queue limits. | SQLite circuit breakers + opt-in. |
| **Elevation of Privilege** | Unpatched CVE in EOL `Go` `CE` server. | None (EOL April 2025). | Exclude deprecated `CE` server. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unpatched CVE in deprecated `CE` daemon** | Critical | High | Compromised memory store | Dependency scan | Decommission `CE`; use `srx-kernel.db`. |
| **Abrupt `CE` -> `Cloud` migration cost** | High | Confirmed | Forced SaaS fees or rewrite | Deprecation notice | Local-first `MIT` `SQLite` memory. |
| **High LLM extraction spend on edits** | Medium | High | API budget drain | Token monitor | Deterministic indexing + bounded calls. |
| **External graph DB operational failure** | Medium | Medium | Memory outage locally | Connection error | Zero-daemon embedded `SQLite` WAL. |
| **Stale `zep-ingest` release misread as active** | Low | Medium | Wrong eval conclusion | Release review | Track EOL status explicitly in dossier. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Previously targeted self-hosted LLM teams on `Go` plus `Postgres`/`pgvector`; active successor targets enterprise `SaaS`/`BYOC` teams (`Zep Cloud`, `Konig`, `Graphiti`). |
| **Positioning & Messaging** | Originally pitched as an `Apache-2.0` self-hosted memory server (`getzep/zep`); shifted in April 2025 to deprecate `CE` and push `getzep/graphiti` plus proprietary `Zep Cloud`. |
| **Distribution & Acquisition Channels** | Legacy `getzep/zep` GitHub repo (`5,052` stars, companion `zep-ingest-v0.4.1` pushed `2026-12-04`), Python/TS SDKs (`ZEP_API_KEY`), `getzep/graphiti` (`MCP` wrappers), and `getzep.com`. |
| **Pricing, Packaging & Monetization** | Legacy `CE` server is `Apache-2.0` (EOL April 2025); `Zep Cloud`, `Konig`, and enterprise `BYOC`/`BYOK` contracts are proprietary (`Pricing Undisclosed`). |
| **Sales Motion & Adoption Loop** | Developers adopted open-source `CE` `Docker` stacks (`ZEP_STORE_POSTGRES_DSN`), then faced forced migration in April 2025 toward paid `Zep Cloud` or self-managed `Graphiti` + `Neo4j`/`FalkorDB`/`Neptune`. |
| **Ecosystem, Partnerships & Moats** | Bi-temporal fact invalidation (`Graphiti`), `Neo4j`/`FalkorDB`/`Amazon Neptune` connectors, and `MCP` wrappers anchor memory graph workloads. |
| **Retention, Expansion & Risks** | End-of-life status leaves `CE` with zero security patches since April 2025, high LLM extraction token burn, and trust loss from the `CE`-to-cloud product split. |

### Sharbh Counter-GTM Playbook

* **EOL and lock-in removal wedge:** Exclude deprecated `getzep/zep` `CE` permanently (`Disqualified`, `ADR-0001`, `ADR-0006`). Teams eliminate unpatched `Go` daemons, `Docker`/`Postgres` bloat, and `CE`-to-SaaS migration exposure.
* **Migration path to pure-Rust `MIT` memory:** Move memory onto zero-daemon embedded `SQLite` WAL inside `srx-kernel.db` (`FF-MEM-001`, `ADR-0002`, `ADR-0004`) with bi-temporal rows and `TrustRank` decay. Add `srx-redact` scrubbing, `srx-audit.db` provenance, and optional out-of-process `getzep/graphiti` `MCP` `Interop` (`ADR-0003`–`ADR-0008`).
* **Auditability and governance counter-messaging:** Coding memory belongs inside a local, `MIT`, deterministic `SQLite` kernel under `AirgapLocal` defaults. Reject unmaintained `Go` servers, mandatory graph clusters, and forced cloud subscriptions.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Historical pioneer in conversational memory APIs and the precursor to Graphiti's bi-temporal fact-invalidation model.
* Showed the value of separating short-term session windows from long-term structured entities.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh never bundles, embeds, or targets deprecated `getzep/zep` CE inside its `MIT` workspace (`ADR-0001`, `ADR-0006`).
* **Zero-daemon SQLite memory:** Sharbh stores verified codebase facts, provenance links, and temporal validity intervals locally inside `srx-kernel.db` with `TrustRank` decay bounds and zero external graph DB (`ADR-0002`, `ADR-0004`, `FF-MEM-001`).
* **Optional Graphiti MCP bridge:** Teams wanting an external temporal knowledge graph connect active `getzep/graphiti` (`Apache-2.0`) out-of-process over `MCP` (`Interop`) (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on deprecated Community Edition servers whose core roadmap moved behind proprietary cloud tiers.
* Requiring Dockerized Postgres or Neo4j clusters for single-developer local coding memory.

---

## Primary Sources

* [getzep/zep GitHub repository (legacy CE)](https://github.com/getzep/zep)
* [getzep/graphiti GitHub repository (active Apache-2.0 successor)](https://github.com/getzep/graphiti)
* [Zep official CE deprecation announcement](https://blog.getzep.com)
* [Zep enterprise Cloud and BYOC overview](https://www.getzep.com)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Mem0 Dossier](../mem0/README.md)
* [Design Directory Index](../README.md)

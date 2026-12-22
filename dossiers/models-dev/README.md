# models.dev

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [anomalyco/models.dev](https://github.com/anomalyco/models.dev)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** Structured **TOML** source database + static **JSON** API endpoints + TypeScript build/SDK (`sdk-v0.0.5`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`models.dev`** (`anomalyco/models.dev`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/models.dev` | SPDX `MIT` | release `sdk-v0.0.5` | stars `8,025` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`models.dev` (maintained by Anomaly Innovations, creators of OpenCode) is an open, community-curated database standardizing LLM provider IDs, model specifications, context limits, modalities, capabilities, and token pricing.

* **TOML source-of-truth layout:** Stores raw human-edited specifications as structured **TOML** files inside `anomalyco/models.dev` rather than hand-edited giant JSON blobs.
* **Lab vs. provider inheritance:** Separates canonical model facts under lab directories from host-specific overrides (custom pricing, context caps, endpoints) under provider directories.
* **Three public JSON endpoints:** Serves `https://models.dev/api.json` (provider-centric, filterable e.g. `?type=decision` or `?type=all`), `models.json` (provider-agnostic), and `catalog.json` (combined).
* **Rich capability flags:** Tracks `tool_call`, `reasoning`, temperature bounds, and input/output modalities (`text`, `image`, `audio`, `video`, `PDF`).
* **Normalized limits schema:** Records structured `limit.context` and `limit.output` token ceilings per provider/model pair.
* **Normalized pricing schema:** Publishes `cost.input`, `cost.output`, plus cache-read and cache-write token rates.
* **Brand asset endpoint (`/logos`):** Hosts vector provider and lab logo assets alongside catalog metadata.
* **Offline static bundleability:** Because compiled catalogs are pure `MIT` JSON data, Rust clients embed validated snapshots directly without runtime network calls.
* **OpenCode upstream backbone:** Powers OpenCode dynamically via `use_models_dev` references while allowing local user overrides for custom endpoints.
* **Companion SDK (`sdk-v0.0.5`):** Exposes typed TypeScript access helpers for JS/TS consumers outside Rust.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Indirect | Static database and build scripts consumed by CLI agents like OpenCode. |
| TUI | Not shipped | Data catalog only; UI selectors live in downstream tools. |
| Desktop GUI | Not shipped | No standalone desktop app. |
| IDE | Not shipped | No editor extension. |
| Web | Primary (API/site) | Public site and JSON endpoints (`api.json`, `models.json`, `catalog.json`, `/logos`). |
| Mobile | Not shipped | Consumed indirectly via clients. |
| Tablet | Not shipped | Consumed indirectly via clients. |
| TV | Not shipped | No TV target. |

### Hidden Flags, Environment Variables & Community Wrappers

* **API query filters:** `https://models.dev/api.json?type=decision` and `?type=all` slice exported provider records by capability category.
* **Client mapping key:** OpenCode supports `use_models_dev` on custom OpenAI-compatible provider entries to inherit limits and pricing automatically.
* **Offline snapshot path:** Downstream Rust builds vendor generated JSON directly and discard upstream TypeScript build scripts.

---

## Architecture

```mermaid
flowchart LR
    Labs["Lab TOML Files (Canonical Facts)"] --> Build["Catalog Build & Validation"]
    Provs["Provider TOML Overrides (Cost / Limits)"] --> Build
    Build --> API["api.json / models.json / catalog.json / logos"]
    API -. "Explicit Pinned Refresh" .-> Snapshot["Validated Local Snapshot in srx-llm"]
    Snapshot --> Budget["Context Budgets & Repo-Map Sizing"]
    Snapshot --> Breakers["5 SQLite Cost Circuit Breakers"]
```

---

## Release Notes and Feature Evolution

* **`sdk-v0.0.5` (verified `2026-12-20`, `8,005` stars):** Maintains daily-active `MIT` TOML model specs and static JSON endpoints across commercial and open providers.
* **Three-endpoint API split:** Separates provider-centric `api.json`, provider-agnostic `models.json`, and combined `catalog.json` alongside `/logos` vector assets.
* **Filtered API views:** Supports `?type=decision` and `?type=all` query slices on `https://models.dev/api.json` for lightweight client ingestion.
* **Modality and cache-rate expansion:** Tracks `5` modalities (`text`, `image`, `audio`, `video`, `PDF`) plus prompt cache-read and cache-write token rates.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `api.json?type=decision\|all` | HTTP API | Returns filtered provider-centric JSON records | Explicit offline refresh source for `srx-llm` |
| `models.json` / `catalog.json` | HTTP API | Provider-agnostic specs and combined catalog dump | Schema-validated pinned snapshot in workspace |
| `/logos` | Asset endpoint | Vector brand logos for labs and providers | Optional UI asset lookup (offline vendored) |
| `limit.context` / `limit.output` | Schema field | Token ceilings per provider and model pair | Drives repo-map sizing and compaction thresholds |
| `cost.input` / `cost.output` + cache | Schema field | Input, output, cache-read, and cache-write rates | Fixed-point integer inputs to `5` SQLite breakers |
| `use_models_dev` | Client config | OpenCode flag to inherit catalog limits on custom endpoints | `.srx/models.yaml` user override layer |

---

## Developer Workflow Analysis

1. **Zero-egress cold start:** `srx-llm` reads its vendored, schema-validated `models.dev` snapshot at startup with zero remote HTTP calls.
2. **Automatic budget sizing:** Context caps (`limit.context`, `limit.output`) size prompt windows, tool outputs, and repo maps per active model.
3. **Predictable cost breakers:** Fixed-point integer token rates feed five SQLite cost circuit breakers (call, task, worktree, daily, total run).
4. **Custom gateway override:** Teams pin private vLLM or `mistral.rs` endpoints in `.srx/models.yaml` while inheriting base lab specs.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `sdk-v0.0.5` holds `8,005` GitHub stars with daily-active commits pushed `2026-12-20`.
* **Catalog coverage:** Tracks normalized `limit.context`, `limit.output`, `cost.input`, `cost.output`, cache rates, and `5` modality categories (`text`, `image`, `audio`, `video`, `PDF`).
* **Measured runtime benchmarks:** Static embedded JSON parses in sub-millisecond Rust deserialization, though exact embedded binary byte size is pinned per release (`unmeasured` current snapshot delta).

---

## Architectural Trade-offs, Security & User Pain Points

* **Cloud pricing drift:** Rapid vendor model launches and silent price changes cause vendored offline snapshots to drift between explicit refreshes.
* **Community-PR accuracy risk:** Unvalidated crowdsourced edits to token pricing could miscalculate spend caps if ingested without schema and bounds validation.
* **Static metadata only:** Cannot enforce live budgets, track billed invoices, or detect provider-side model deprecation at runtime.
* **Upstream TS tooling:** Build/validation scripts rely on TypeScript/Node; Sharbh must consume only compiled JSON artifacts to stay Node-free.
* **No local-weight VRAM estimates:** Focuses primarily on hosted cloud APIs and model specs rather than local GPU quantization fit curves.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `MIT` static TOML/JSON catalog (`8,005` stars, `sdk-v0.0.5`) with daily-active maintenance. | Static metadata only — cannot enforce live budgets, inspect invoices, or detect silent provider deprecations. |
| Separates lab canonical facts from provider overrides (`limit.context`, `limit.output`, `cost.*`, cache rates). | Rapid cloud pricing changes cause vendored offline snapshots to drift between explicit refreshes. |
| Pure JSON endpoints (`api.json`, `models.json`, `catalog.json`, `/logos`) embed cleanly with zero Node/TS at runtime. | Crowdsourced PR edits risk inaccurate pricing if ingested without schema and bounds validation. |
| Covers `5` modalities (`text`, `image`, `audio`, `video`, `PDF`) and powers OpenCode's `use_models_dev`. | Focuses on hosted cloud APIs rather than local GPU quantization/VRAM fit curves. |

| Opportunities | Threats |
| :--- | :--- |
| Vendor a pinned, schema-validated `models.dev` snapshot inside `srx-llm` for zero-egress startup. | Implicit remote fetching at startup breaks `AirgapLocal` guarantees and leaks client telemetry. |
| Feed fixed-point integer prices directly into Sharbh's `5` SQLite cost circuit breakers. | Passing raw unvalidated floats into spend caps risks rounding drift or budget bypasses. |
| Add `.srx/models.yaml` user overrides for private vLLM, `mistral.rs`, and custom gateway pricing. | Pulling upstream TypeScript/Node build scripts into Sharbh violates pure-Rust packaging rules. |
| Extend local catalogs with local-weight VRAM estimates alongside cloud `limit.context`/`limit.output`. | Silent provider price hikes exceed stale snapshot estimates before next explicit refresh. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Embed a pinned, schema-validated `MIT` `models.dev` JSON snapshot directly inside `srx-llm` with zero startup HTTP calls.
* **WO (Weaknesses + Opportunities):** Convert token rates to fixed-point integers for the `5` SQLite breakers and pair with `.srx/models.yaml` overrides.
* **ST (Strengths + Threats):** Reject upstream Node/TS tooling completely; consume pure validated JSON snapshots updated only via explicit maintainer refreshes.
* **WT (Weaknesses + Threats):** Never fetch remote pricing JSON implicitly at runtime or trust unvalidated floating-point catalog entries inside spend limits.

## Competitive Positioning and TCO

| Dimension | `models.dev` (`sdk-v0.0.5`) | Direct Rivals (hand-coded tables / LiteLLM JSON) | Sharbh (`srx-llm` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` open-source TOML/JSON catalog; \$0 license, daily-active updates. | Hand-coded: high maintenance drift. LiteLLM: excluded (`Disqualified`). | `MIT` core embedding pinned `models.dev` snapshot offline. |
| **Idle Footprint** | Sub-ms Rust parse; exact snapshot byte size `unmeasured` per release. | Comparable static JSON tables; Python wrappers add heap. | Zero runtime network call; static validated JSON inside `srx-llm`. |
| **Offline / Air-Gap** | 100% offline once compiled JSON snapshot is vendored locally. | Hand-coded offline; SaaS catalogs require network. | 100% air-gapped startup with explicit refresh workflow only. |
| **Extensibility** | `api.json?type=`, `models.json`, `catalog.json`, `/logos`, `use_models_dev`. | LiteLLM mixes routing proxy and pricing data. | `.srx/models.yaml` user override layer over pinned snapshot. |
| **Governance / License** | `MIT` (`anomalyco/models.dev`, `8,005` stars). | Mixed/excluded licenses across rival catalogs. | `MIT` core repository with strict schema validation gate. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Harness Builder** | Keep context limits, modalities, and pricing accurate across dozens of models without hand edits. | Silent vendor price shifts and unvalidated crowdsourced PRs risk bad caps. | Low: open TOML/JSON catalog converts cleanly to any internal struct. | Schema-validated pinned `models.dev` snapshot inside `srx-llm`. |
| **Cost-Conscious Operator** | Prevent runaway cloud API spend across autonomous multi-agent loops. | Floating-point rounding drift and stale pricing underestimate bills. | Low: `.srx/models.yaml` overrides custom rates cleanly in plain YAML. | Fixed-point integer math feeding `5` SQLite cost circuit breakers. |
| **Enterprise Self-Hoster** | Configure private vLLM / `mistral.rs` gateways while reusing base lab context limits. | Hosted API catalogs omit local GPU quantization VRAM curves. | Low: zero runtime Node/TS or SaaS API dependency. | Zero-egress startup + local override layer + `ResourceLeaseBroker`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in `models.dev` | Current Mitigation (`sdk-v0.0.5`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue mirror or MITM returns forged `api.json` with fake `$0` prices. | HTTPS endpoints and GitHub repo review history. | Vendor pinned snapshot in Git; verify schema and SHA-256 on refresh only. |
| **Tampering** | Malicious community PR sets negative or zero `cost.input` bypassing spend caps. | GitHub PR review on TOML source files. | Strict non-negative fixed-point schema bounds reject invalid rates at build. |
| **Repudiation** | Changed token pricing shifts historical cost metrics retroactively. | Git commit history across catalog refreshes. | Persist exact snapshot version + applied rate alongside `srx-audit` spend rows. |
| **Information Disclosure** | Implicit startup HTTP GET to `models.dev` leaks user IP/client fingerprint. | Static JSON can be vendored fully offline. | Disable runtime HTTP catalog fetches completely (`AirgapLocal` default). |
| **Denial of Service** | Oversized or malformed `catalog.json` crashes parser or inflates binary size. | Split endpoints (`?type=decision`, `models.json`). | Enforce schema validation, byte-size cap, and snapshot pruning on refresh. |
| **Elevation of Privilege** | Pulling upstream TS build scripts or unescaped SVG `/logos` introduces XSS/code risk. | Static data repo separates TOML data from JS SDK. | Consume validated JSON only; ignore TS tooling and sanitize any vendored SVGs. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stale snapshot underestimates new cloud price** | Medium | High | Local cost breaker trips slightly later than real invoice. | Discrepancy vs. provider billing dashboard alert. | Override rate in `.srx/models.yaml` and run explicit snapshot refresh. |
| **Bad PR sets zero/negative token cost** | High | Low | Cost circuit breakers fail to stop runaway API burn. | Build-time non-negative fixed-point schema check failure. | Reject bad refresh atomically; keep previous signed snapshot intact. |
| **Runtime HTTP fetch breaks air-gapped start** | High | Low | Offline user loses startup or leaks egress telemetry. | Egress proxy deny alert on `models.dev` domain. | Keep catalog strictly embedded; refresh only via explicit maintainer CLI. |
| **Floating-point math drifts spend totals** | Low | Medium | Minor accounting mismatch across thousands of calls. | Reconciliation test failure in `srx-llm` breaker suite. | Use fixed-point integer arithmetic across all `5` SQLite breakers. |
| **Private/local model missing from catalog** | Low | High | Missing `limit.context` forces conservative default window. | Unknown model warning on first session start. | Declare custom limits and local rates inside `.srx/models.yaml`. |
| **Node/TS SDK accidentally pulled into build** | Low | Low | Violates pure-Rust workspace packaging standard. | `cargo xtask validate` / repo tooling check. | Vendor compiled validated JSON only; exclude upstream TS scripts. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Coding-agent harness builders, AI gateway maintainers, and cost-conscious operators who track context windows, modalities, and token prices across providers. |
| **Positioning & Messaging** | Open `MIT` community-curated LLM specs catalog (`anomalyco/models.dev`, `sdk-v0.0.5`) that separates canonical lab TOML facts from provider cost and limit overrides. |
| **Distribution & Acquisition Channels** | GitHub (`8,025` stars), public JSON endpoints (`api.json`, `models.json`, `catalog.json`, `/logos`), `models.dev` site, and OpenCode `use_models_dev`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source data catalog and TypeScript SDK (`$0`), maintained by Anomaly Innovations alongside OpenCode (`Undisclosed` commercial budget). |
| **Sales Motion & Adoption Loop** | Agent tools consume `api.json?type=decision` or embed static snapshots offline, while contributors submit TOML PRs for day-one model launches. |
| **Ecosystem, Partnerships & Moats** | Daily-active community curation across `5` modalities (`text`, `image`, `audio`, `video`, `PDF`), cache-read/write pricing fields, and OpenCode integration. |
| **Retention, Expansion & Risks** | Silent cloud price drift, unvalidated negative/zero PR pricing errors, TypeScript build scripts, and omitted local GPU VRAM curves create risk. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution:** Embed `models.dev` (`MIT`) as a pinned, schema-validated `Foundation` JSON snapshot inside `srx-llm` with clear attribution and zero startup HTTP calls (`AirgapLocal`).
* **Permissive fallback and governance:** Reject upstream Node/TS build scripts via `cargo xtask validate`. Enforce non-negative fixed-point integer rates for `5` SQLite cost breakers + `srx-audit`, and layer `.srx/models.yaml` overrides for private vLLM/`mistral.rs` weights.
* **Boundary messaging:** Consume compiled `MIT` JSON data cleanly behind `srx-llm` schemas instead of a catalog fork or unvalidated runtime pricing fetches.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Eliminates fragile hand-maintained context-limit and pricing tables across dozens of commercial and open models.
* Permissive `MIT` static JSON format embeds cleanly into pure-Rust binaries for zero-latency offline startup.

### How Sharbh Outperforms or Uses It

* **Pinned `Foundation` inside `srx-llm`:** Embeds a schema-validated `models.dev` snapshot directly inside `srx-llm` under `MIT`—zero runtime HTTP fetches on cold start or offline sessions.
* **Drives budgets & 5 cost circuit breakers:** Feeds prompt compaction, repo-map sizing, and fixed-point integer arithmetic inside Sharbh's `5` SQLite cost breakers (per-call, per-task, per-worktree, daily, total-run).
* **Explicit override layer:** User-global config overrides pricing, context caps, and custom endpoints for private gateways or local `mistral.rs` weights without modifying core snapshots.

### Structural Weaknesses Sharbh Refuses to Inherit

* Fetching remote pricing JSON implicitly on startup (breaking offline guarantees and creating silent egress).
* Passing raw floating-point or unvalidated external catalog prices into hard spend-limit breakers.
* Pulling upstream Node/TypeScript build tooling into Sharbh's runtime path.

---

## Primary Sources

* [anomalyco/models.dev GitHub repository](https://github.com/anomalyco/models.dev)
* [models.dev public catalog website and API](https://models.dev)
* [models.dev provider JSON endpoint](https://models.dev/api.json)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

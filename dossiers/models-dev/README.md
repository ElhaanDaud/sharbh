# models.dev

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [anomalyco/models.dev](https://github.com/anomalyco/models.dev)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** Structured **TOML** source database + static **JSON** API endpoints + TypeScript build/SDK (`sdk-v0.0.5`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`models.dev`** (`anomalyco/models.dev`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/models.dev` | SPDX `MIT` | release `sdk-v0.0.5` | stars `8,005` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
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

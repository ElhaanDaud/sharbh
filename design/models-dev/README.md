# models.dev

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [anomalyco/models.dev](https://github.com/anomalyco/models.dev)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** JSON / TypeScript open database (`anomalyco/models.dev`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`models.dev`** (`anomalyco/models.dev`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/models.dev` | SPDX `MIT` | release `sdk-v0.0.5` | stars `8,005` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`models.dev` maintains an open, machine-readable catalog of LLM providers, model identifiers, capabilities, context window limits, and token pricing.

* **Structured model metadata:** Captures per-provider model IDs, input/output token limits, pricing rates, and capability flags (tool calling, reasoning, multimodal inputs, structured output support) in JSON.
* **Offline bundleability:** Because the catalog is static data under `MIT`, clients such as `opencode-ai` (`packages/ai-rs/`) can vendor snapshots directly into Rust builds rather than fetching metadata on startup.
* **Uniform cross-provider lookup:** Normalizes disparate vendor naming schemes into one schema that routing, UI selectors, and cost calculators can share.

---

## Architectural Trade-offs & Limitations

* **Staleness between releases:** Cloud provider pricing, deprecations, and newly released models change frequently, so a vendored snapshot drifts unless paired with an explicit opt-in refresh mechanism.
* **No enforcement engine:** Static JSON metadata cannot track live spend, enforce concurrency limits, or reconcile billed totals against provider invoices.
* **TypeScript tooling upstream:** Any build/validation scripts in the upstream repo use TypeScript/Node; consuming only the JSON data artifact avoids runtime Node dependencies.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Eliminates hand-maintained per-provider context-limit and pricing tables across dozens of commercial and open-weight models.
* Permissive `MIT` JSON format can be validated, cached offline, and embedded directly inside Rust crates with zero Node.js runtime overhead.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Sharbh embeds a pinned, schema-validated `models.dev` snapshot inside `srx-llm` (never requiring runtime network fetches for cold start or offline sessions).
* **Feeds context budgets and cost circuit breakers:** Context window values drive prompt compaction budgets and repo-map sizing, while per-token pricing feeds Sharbh's 5 SQLite-backed cost circuit breakers (per-call, per-task, per-worktree, daily, and total-run limits).
* **Zero runtime JS dependency:** Only the validated JSON catalog enters the workspace; upstream TypeScript scripts are excluded from build and runtime paths.
* **Explicit override layer:** Local user-global configuration can override pricing or context windows for private endpoints, local weights served via `mistral.rs`, or newly launched models without patching the core snapshot.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never fetches remote pricing JSON implicitly at startup (preserving offline operation and avoiding silent egress).
* Never trusts upstream catalog entries without schema validation and integer/fixed-point arithmetic checks inside cost-breaker logic.
* Keeps catalog refreshes explicit, pinned, and auditable rather than mutating runtime limits mid-session.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

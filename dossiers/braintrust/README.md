# Braintrust

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Braintrust](https://www.braintrust.dev) | [braintrustdata/autoevals](https://github.com/braintrustdata/autoevals) | [braintrustdata/braintrust-proxy](https://github.com/braintrustdata/braintrust-proxy)
* **Access & License:** **Proprietary** commercial SaaS platform (closed web UI, auth, control plane, and Brainstore database; peripheral repos `autoevals` and `braintrust-proxy` are `MIT`; SDKs and Helm/Terraform modules are `Apache-2.0` with minor historical package metadata discrepancies)
* **Language / Stack:** Proprietary SaaS control plane + closed *Brainstore* trace engine over object storage (S3/GCS); Python and JS/TS SDKs
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Braintrust**
<!-- srx:research:start -->
* **Verified Snapshot:** source `braintrust.dev` (closed control plane + Brainstore; `autoevals` `MIT`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | SDK evaluation runners (`braintrust eval`) execute datasets locally and push results to SaaS. |
| **TUI** | None | No interactive terminal trace explorer ships. |
| **Desktop GUI** | None | Web-only console and playground. |
| **IDE** | Indirect | Traces emitted from Python/TS applications and tests edited in any IDE. |
| **Web** | Full | Primary hosted UI for prompt playgrounds, trace search, eval diffs, and scoring rules. |
| **Mobile** | None | Responsive web viewing only. |
| **Tablet** | None | Same web-only console. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Hybrid control/data-plane split:** Even under Enterprise BYOC deployments, the auth/UI control plane remains Braintrust-managed SaaS while trace blobs sit inside closed *Brainstore* over S3/GCS with API-only access (zero direct SQL).
* **Open peripheral repos:** `braintrustdata/autoevals` (`MIT`) ships reusable scorer functions; `braintrustdata/braintrust-proxy` (`MIT`) caches OpenAI-compatible HTTP calls separately from the closed backend.
* **Disqualification rationale:** Mandatory vendor SaaS control plane and closed *Brainstore* engine violate both Sharbh's `MIT` open-source boundary and offline zero-egress operation.

---

## Core Concepts and Technical Mechanisms

* **Eval-driven CI regressions:** Runs datasets through code scorers, LLM judges, and human review labels to catch prompt or model regressions before shipping.
* **Closed columnar trace engine (*Brainstore*):** Indexes nested agent spans and payloads over object storage behind proprietary APIs.
* **Separated scorer formulas (`autoevals`):** Decouples portable scoring metrics from ingestion storage infrastructure.

```mermaid
flowchart LR
    App["Agent / Eval Runner (Python / TS SDK)"] --> Ctrl["Braintrust SaaS Control Plane (Proprietary)"]
    App --> Store["Brainstore Closed Engine (S3 / GCS, No SQL)"]
    Ctrl --> Ui["Hosted Trace UI & Playground"]
    Store --> Ui
    Auto["autoevals (MIT Scorers)"] -. "Separate utility" .-> App
```

---

## Empirical Metrics and Benchmarks

* **Trace query latency:** Proprietary *Brainstore* benchmarks focus on large cloud span sets (`Unmeasured` independently inside Sharbh CI).
* **Offline usability:** `0%` self-contained offline UI; control plane requires external SaaS connectivity even under Enterprise BYOC.
* **Pricing scaling:** Tiered usage-based pricing scales by ingested traces, seats, and enterprise BYOC contracts (`braintrust.dev/pricing`).

---

## Security Posture, CVEs, and User Pain Points

* **Mandatory SaaS control plane:** Air-gapped and strict-sovereignty teams cannot operate Braintrust without vendor-controlled cloud access.
* **Closed trace database lock-in:** *Brainstore* blocks direct SQL queries, offline DuckDB inspection, and independent open-format archival.
* **Prompt and secret egress risk:** Shipping unredacted agent spans to SaaS trace collectors exposes code snippets and secrets unless scrubbed client-side.
* **SDK/metadata hygiene gaps:** Minor historical package metadata discrepancies noted across peripheral SDKs require manual license verification.

---

## Architectural Trade-offs and Limitations

* **No open server runtime:** Cannot self-host a pure open-source Braintrust server under `MIT`.
* **External Python/TS SDK bias:** Adds runtime overhead outside pure Rust.
* **Proprietary UI coupling:** Evaluation datasets and trace comparisons remain tied to vendor APIs instead of open OTLP/Parquet files.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Polished evaluation diffing and scoring workflows connecting datasets, LLM judges, and span traces.
* Clean separation between reusable scorer formulas (`autoevals`, `MIT`) and backend storage.

### How Sharbh Outperforms or Uses It

* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and recommended observability backends due to mandatory SaaS control plane and closed *Brainstore* (`ADR-0001`, `ADR-0006`).
* **Open local-first alternative (`srx-telemetry` + `srx-oracle`):** Emits `gen_ai.*` OTLP spans directly to local JSONL/SQLite/Parquet files queried offline via `duckdb`, keeping zero prompts enabled by default (`ADR-0002`, `ADR-0004`, `ADR-0007`, `FF-OBS-001`).
* **Optional open-source `Interop` sinks:** Users wanting remote dashboards may export OTLP explicitly to self-hosted Langfuse, Opik, or Arize Phoenix (`ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require a proprietary SaaS control plane for tracing, search, or evaluation workflows.
* Never lock developer agent traces inside a closed database that blocks direct SQL or offline export.
* Never transmit unredacted prompts to external observability clouds by default.

---

## Primary Sources

* [Braintrust Official Site](https://www.braintrust.dev)
* [braintrustdata/autoevals (`MIT`)](https://github.com/braintrustdata/autoevals)
* [braintrustdata/braintrust-proxy (`MIT`)](https://github.com/braintrustdata/braintrust-proxy)

---

## Cross-References

* [OpenRouter Dossier](../openrouter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

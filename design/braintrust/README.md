# Braintrust

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Braintrust](https://www.braintrust.dev)
* **Access & License:** **Proprietary** commercial SaaS platform *(closed web UI, auth, control plane, and Brainstore database; peripheral repos `autoevals` and `braintrust-proxy` are MIT, SDKs and Helm/Terraform modules are Apache-2.0 with minor historical package metadata discrepancies)*
* **Language / Stack:** Proprietary SaaS control plane + closed Brainstore trace engine over object storage (S3/GCS); Python and JS/TS SDKs
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Braintrust**

---

## Core Concepts & Technical Mechanisms

Braintrust is a commercial LLM observability and evaluation platform separating its SaaS control plane from its proprietary trace engine.

* **Hybrid control/data-plane split:** Even on Enterprise BYOC deployments, the control plane remains Braintrust-managed SaaS while trace storage runs inside the closed *Brainstore* engine over S3/GCS with API-only access (no direct SQL exposure).
* **Open peripheral utilities:** Publishes `braintrustdata/autoevals` (`MIT`) for reusable eval scorers and `braintrustdata/braintrust-proxy` (`MIT`) for HTTP caching, separate from the closed server platform.

---

## Architectural Trade-offs & Limitations

* **Mandatory SaaS control plane:** Cannot run air-gapped, offline, or self-hosted without connecting to vendor-controlled cloud infrastructure.
* **Closed storage engine:** Brainstore prevents direct SQL auditing, local embedding, and open-source compliance under `MIT OR Apache-2.0`.
* **Vendor lock-in:** Evaluation datasets, trace history, and UI workflows reside behind proprietary APIs rather than local files or open OTLP/Parquet stores.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Managed trace storage and scoring UX for cloud-first teams willing to depend on a commercial control plane.
* Clean separation between reusable scorer formulas (`autoevals`) and backend ingestion.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Sharbh excludes Braintrust from its Cargo graph, release archives, and recommended observability backends because its mandatory SaaS control plane and closed Brainstore database violate both `MIT OR Apache-2.0` licensing and offline zero-egress requirements.
* **Open local-first alternative:** Sharbh emits `gen_ai.*` OTLP spans via `srx-telemetry` to local JSONL/SQLite files queried in-process by `duckdb`, paired with native Rust `srx-oracle` verification and optional out-of-process `Interop` sinks (Langfuse, Opik, or user-started Arize Phoenix).

### Structural Weaknesses Sharbh Refuses to Inherit
* Never requires a proprietary vendor SaaS control plane for tracing, trace search, or evaluation workflows.
* Never stores developer agent traces inside a closed-source database that blocks direct SQL inspection or offline export.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

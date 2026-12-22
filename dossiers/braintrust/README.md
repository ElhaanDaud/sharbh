# Braintrust

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Braintrust](https://www.braintrust.dev) | [braintrustdata/autoevals](https://github.com/braintrustdata/autoevals) | [braintrustdata/braintrust-proxy](https://github.com/braintrustdata/braintrust-proxy)
* **Access & License:** **Proprietary** commercial SaaS platform (closed web UI, auth, control plane, and Brainstore database; peripheral repos `autoevals` and `braintrust-proxy` are `MIT`; SDKs and Helm/Terraform modules are `Apache-2.0` with minor historical package metadata discrepancies)
* **Language / Stack:** Proprietary SaaS control plane + closed *Brainstore* trace engine over object storage (S3/GCS); Python and JS/TS SDKs
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Braintrust**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `braintrustdata/autoevals` | SPDX `MIT` | release `py-0.6.2` | stars `1,102` | pushed `2026-12-14` | verified `2026-12-21` (`github-api`)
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

## Core Concepts & Technical Mechanisms

Braintrust (`braintrust.dev`) is a proprietary commercial observability and evaluation SaaS platform combining a closed web control plane and *Brainstore* columnar engine over S3/GCS, paired with separate `MIT` helper repos (`autoevals`, `braintrust-proxy`).

* **Eval-driven CI regressions:** Runs datasets through code scorers, LLM judges, and human review labels to catch prompt or model regressions.
* **Closed *Brainstore* engine:** Indexes nested agent spans and payloads over S3/GCS object storage behind proprietary APIs with zero direct SQL.
* **Mandatory SaaS control plane:** Even Enterprise BYOC keeps auth, UI, and coordination on Braintrust-managed SaaS infrastructure.
* **Separated `autoevals` (`MIT`):** Decouples reusable scoring metric functions from closed ingestion infrastructure.
* **`braintrust-proxy` (`MIT`):** Provides a standalone OpenAI-compatible HTTP caching proxy separate from the proprietary backend.
* **SDK eval runners (`braintrust eval`):** Runs Python and JS/TS dataset evaluations locally before uploading results to SaaS.
* **Prompt playgrounds & human labels:** Offers hosted web diffing across experiments, datasets, and trace spans.
* **Zero offline UI (`0%`):** Requires external SaaS reachability for search, eval comparison, and trace inspection.
* **Usage-based pricing lock-in:** Scales costs by ingested traces, seats, and Enterprise BYOC contracts without open self-hosting.
* **Open OTLP alternative:** Sharbh writes local `gen_ai.*` OTLP spans directly to JSONL/SQLite/Parquet queried offline via `duckdb` (`FF-OBS-001`).

```mermaid
flowchart LR
    App["Agent / Eval Runner (Python / TS SDK)"] --> Ctrl["Braintrust SaaS Control Plane (Proprietary)"]
    App --> Store["Brainstore Closed Engine (S3 / GCS, No SQL)"]
    Ctrl --> Ui["Hosted Trace UI & Playground"]
    Store --> Ui
    Auto["autoevals (MIT Scorers)"] -. "Separate utility" .-> App
```

---

## Release Notes and Feature Evolution

* **Platform snapshot (`2026-12-20`):** Closed SaaS control plane and *Brainstore* remain proprietary; peripheral `autoevals` and `braintrust-proxy` stay `MIT`.
* **Enterprise BYOC architecture:** Keeps data blobs in customer object storage while retaining vendor-managed auth and UI control plane.
* **Packaging hygiene:** Minor historical package metadata discrepancies noted on peripheral `Apache-2.0` SDKs require manual license verification.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `braintrust eval` | CLI / SDK | Runs datasets locally, pushes to SaaS | Local `srx-oracle` eval runner |
| *Brainstore* (S3/GCS) | Storage | Closed columnar engine (no SQL) | Local JSONL/SQLite/Parquet + `duckdb` |
| Auth / UI control plane | SaaS | Always vendor-managed (even BYOC) | Fully local `srxd` + `srx-ui` |
| `autoevals` | Library | `MIT` standalone scorers | Clean-room Rust scorers in `srx-oracle` |
| `braintrust-proxy` | HTTP proxy | `MIT` OpenAI-compatible cache | Native `srx-llm` router + cache |
| Remote OTLP export | Telemetry | Proprietary ingestion API | Explicit opt-in OSS sinks (`Langfuse`/`Opik`) |

---

## Developer Workflow Analysis

1. **Instrument SDK:** Engineer embeds Python or JS/TS Braintrust SDK hooks and runs `braintrust eval` on curated datasets.
2. **Upload to SaaS:** Eval runs and live agent traces ship outbound into the closed control plane and *Brainstore*.
3. **Inspect in web UI:** Team compares diffs, scores, and LLM-judge outputs inside the hosted browser playground.
4. **Sharbh approach:** Emits `gen_ai.*` OTLP spans locally to JSONL/SQLite/Parquet with zero prompt egress by default, queries offline via `duckdb`, and supports optional self-hosted OSS sinks (`Langfuse`, `Opik`, `Arize Phoenix`).

---

## Empirical Metrics and Benchmarks

* **Trace query latency:** Proprietary *Brainstore* benchmarks focus on large cloud span sets (`Unmeasured` independently inside Sharbh CI).
* **Offline usability:** `0%` self-contained offline UI; control plane requires external SaaS connectivity even under Enterprise BYOC.
* **Pricing scaling:** Tiered usage-based pricing scales by ingested traces, seats, and enterprise BYOC contracts (`braintrust.dev/pricing`).

---

## Security Posture, CVEs, and User Pain Points

* **Mandatory SaaS control plane (pain point):** Air-gapped and strict-sovereignty teams cannot operate Braintrust without vendor-controlled cloud access.
* **Closed trace database lock-in (pain point):** *Brainstore* blocks direct SQL queries, offline `duckdb` inspection, and independent open-format archival.
* **Prompt and secret egress risk (pain point):** Shipping unredacted agent spans to SaaS collectors exposes code snippets and secrets unless scrubbed client-side.
* **SDK/metadata hygiene gaps:** Minor historical package metadata discrepancies noted across peripheral SDKs require manual license checks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Polished eval diffing across datasets, LLM judges, and traces; clean `MIT` separation for `autoevals` and `braintrust-proxy`. |
| **Weaknesses** | Mandatory proprietary SaaS control plane even under BYOC; closed *Brainstore* with zero direct SQL; `0%` offline UI; usage-based lock-in; Python/TS SDK bias. |
| **Opportunities** | Delivering open local-first `gen_ai.*` OTLP -> Parquet/`duckdb` trace inspection and reproducible offline eval diffing inside `srx-telemetry` (`FF-OBS-001`). |
| **Threats** | Enterprises refusing external SaaS egress for sensitive source code traces and prompts. |

### Strategic Takeaways

* **SO:** Store `gen_ai.*` OTLP traces in open local JSONL/SQLite/Parquet queried offline via `duckdb` with zero prompt egress by default.
* **WO:** Provide explicit opt-in OTLP export to self-hosted OSS sinks (`Langfuse`, `Opik`, `Arize Phoenix`) for teams wanting shared dashboards.
* **ST:** Apply mandatory pre-write `srx-redact` scrubbing before any trace leaves the workstation.
* **WT:** Never lock developer eval history inside a closed API-only database blocking direct SQL or offline export.

---

## Competitive Positioning and TCO

| Dimension | `Braintrust` (SaaS) | `Langfuse` / `Opik` (Self-Host) | `Sharbh` (`srx-telemetry`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Proprietary` usage pricing | Open-source self-host | `MIT` core (`$0`) | Zero seat/trace tax |
| **Idle Footprint** | Closed cloud + BYOC SaaS | Container stack | Local Parquet/SQLite + `duckdb` | Minimal local RSS |
| **Offline / Air-Gap** | `0%` offline control plane | Self-hosted LAN | Full `AirgapLocal` default | Zero egress default |
| **Direct SQL Access** | Blocked (closed *Brainstore*) | Postgres/ClickHouse | Full SQL via `duckdb` | Open formats |
| **Sharbh Status** | **Disqualified** | Optional `Interop` sink | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Eval Engineer** | Diff prompt/model regressions reproducibly. | Closed *Brainstore* traps trace archives. | High; proprietary API export. | Open Parquet + `duckdb` + `srx-oracle`. |
| **Security / Privacy Lead** | Stop raw code traces from leaving laptops. | SaaS control plane required even in BYOC. | Zero; local-first default. | Zero-egress `AirgapLocal` + `srx-redact`. |
| **FinOps Reviewer** | Track token cost without per-trace SaaS bills. | Usage-based trace pricing spikes fast. | Low; standard OTLP `gen_ai.*`. | `$0` local `srx-telemetry`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Leaked API key uploads forged eval scores. | SaaS workspace tokens. | Local `DSSE`-signed `srx-oracle` receipts. |
| **Tampering** | Vendor API change alters historical eval view. | Managed SaaS storage. | Immutable local Parquet + `blake3` hashes. |
| **Repudiation** | Disputed eval dataset version before release. | Hosted experiment history. | Pin dataset digests to `ChangeId` commits. |
| **Information Disclosure** | Unredacted prompts/keys sent to SaaS cloud. | Client-side opt-in scrubbing. | Zero prompt egress default + `srx-redact`. |
| **Denial of Service** | SaaS outage or quota cap blocks CI evals. | Vendor SLA only. | Offline local `srx-telemetry` never stalls. |
| **Elevation of Privilege** | Over-broad BYOC IAM role over S3/GCS bucket. | Customer IAM tuning. | No cloud bucket required for local traces. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unredacted secret pushed to SaaS trace** | Critical | Medium | Third-party credential leak | Secret scanner | Local-only default + pre-write `srx-redact`. |
| **Vendor SaaS outage breaks eval CI** | Medium | Low | Blocked release pipeline | HTTP `5xx` | Offline local `srx-oracle` + Parquet store. |
| **Usage bill spikes on verbose agent loops** | Medium | High | Unexpected SaaS invoice | Billing alert | Zero per-trace fee inside local `srx-telemetry`. |
| **Closed *Brainstore* blocks custom SQL** | Low | High | Slow incident forensics | API limit | Direct `duckdb` queries over Parquet files. |
| **Historical SDK metadata mismatch** | Low | Low | Compliance review delay | SPDX scan | Audit only allowlisted `MIT`/`Apache-2.0` libs. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI product engineering leads, ML eval teams, and enterprise SaaS buyers running Python and JS/TS LLM workflows who want hosted playgrounds and regression tracking. |
| **Positioning & Messaging** | Enterprise AI evaluation and observability SaaS combining dataset CI diffs (`braintrust eval`), LLM judges, and closed *Brainstore* trace search over S3/GCS. |
| **Distribution & Acquisition Channels** | Commercial `braintrust.dev` SaaS funnel paired with `MIT` open-source peripheral repos (`braintrustdata/autoevals`, `py-0.6.2`, `1,102` stars; `braintrust-proxy`) and `Apache-2.0` SDKs/Helm charts. |
| **Pricing, Packaging & Monetization** | Proprietary usage-based SaaS tiers scaling by ingested traces, user seats, and Enterprise BYOC contracts (`Undisclosed` exact Enterprise contract tables; peripheral `autoevals` stays `MIT`). |
| **Sales Motion & Adoption Loop** | Engineers adopt `MIT` `autoevals` or free SDK eval runners locally, upload traces to hosted prompt playgrounds, and convert to usage-billed or BYOC contracts (`braintrust.dev/pricing`). |
| **Ecosystem, Partnerships & Moats** | Closed *Brainstore* columnar object-storage engine, vendor-managed auth/UI control plane retained even under Enterprise BYOC, and Python/TS experiment diff UX. |
| **Retention, Expansion & Risks** | Zero offline UI (`0%` `AirgapLocal`), blocked direct SQL access inside *Brainstore*, prompt/secret egress risk, rising per-trace bills on verbose loops, and SDK metadata discrepancies. |

### Sharbh Counter-GTM Playbook

* Disqualify Braintrust completely. Remove mandatory SaaS control-plane lock-in, closed *Brainstore* database traps, and third-party prompt egress from developer workflows (`ADR-0001`, `ADR-0006`).
* Replace proprietary trace ingestion with `MIT` pure-Rust `srx-telemetry` (`FF-OBS-001`), `srx-oracle`, and `srx-redact`. Write `gen_ai.*` OTLP spans locally to JSONL/SQLite/Parquet queried via `duckdb`, with optional `Langfuse`/`Opik`/`Arize Phoenix` `Interop` (`ADR-0002`, `ADR-0004`, `ADR-0007`).
* Counter with `$0` zero-seat telemetry governance. Pair immutable Parquet + `blake3` hashes with `DSSE`-signed `srx-oracle` receipts and pre-write redaction under `AirgapLocal` (`ADR-0003`, `ADR-0005`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Polished evaluation diffing and scoring workflows connecting datasets, LLM judges, and span traces.
* Clean separation between reusable scorer formulas (`autoevals`, `MIT`) and backend storage.

### How Sharbh Outperforms or Uses This

* **Status (`Disqualified`):** Excluded from Sharbh's Cargo graph, release archives, and recommended observability backends due to mandatory SaaS control plane and closed *Brainstore* (`ADR-0001`, `ADR-0006`).
* **Open local-first alternative (`srx-telemetry` + `srx-oracle`):** Emits `gen_ai.*` OTLP spans directly to local JSONL/SQLite/Parquet files queried offline via `duckdb`, keeping zero prompts enabled by default (`ADR-0002`, `ADR-0004`, `ADR-0007`, `FF-OBS-001`).
* **Optional open-source `Interop` sinks:** Users wanting remote dashboards may export OTLP explicitly to self-hosted Langfuse, Opik, or Arize Phoenix (`ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never require a proprietary SaaS control plane for tracing, search, or evaluation workflows.
* Never lock developer agent traces inside a closed database blocking direct SQL or offline export.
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

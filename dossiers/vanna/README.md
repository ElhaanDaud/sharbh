# Vanna

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [vanna-ai/vanna](https://github.com/vanna-ai/vanna)
* **Access & License:** **`MIT`** (`vanna-ai/vanna` **archived read-only on March 29, 2026**; active development shifted to proprietary **Vanna Cloud**)
* **Language / Stack:** **Python** (Vanna `2.0` agentic RAG framework, vector tool memory, row-level security hooks, `<vanna-chat>` SSE UI)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Vanna** (`vanna-ai/vanna`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vanna-ai/vanna` | SPDX `MIT` | release `v2.0.2` | stars `23,768` | pushed `2026-02-02` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python library imported into scripts, notebooks, or Flask/FastAPI servers. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | None | No VS Code or JetBrains extension. |
| **Web** | Partial | Embedded `<vanna-chat>` SSE component; commercial console shifted to Vanna Cloud. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Database & LLM creds:** Passed via Python constructors or standard provider env vars (`OPENAI_API_KEY`, `OLLAMA_HOST`, warehouse DSNs).
* **Archival date:** Read-only archive effective **March 29, 2026**; final public release tag `v2.0.2` (pushed `2026-02-02`).
* **Community successors:** Self-hosted users migrate toward `MCP` database servers (`DBHub`, `supabase-mcp`) or custom LangChain/LlamaIndex SQL agents.

---

## Core Concepts & Technical Mechanisms

Vanna (`vanna-ai/vanna`) built an agentic **RAG Text-to-SQL** framework indexing database DDL, documentation, and historical query pairs in a vector store before maintainers archived the open-source repo on **March 29, 2026** in favor of **Vanna Cloud**.

* **RAG training store:** Indexes table DDL, business documentation, and verified question-to-SQL exemplars inside pluggable vector databases.
* **Dynamic schema retrieval:** Retrieves only relevant tables and past SQL patterns per natural-language question instead of stuffing large schemas into prompts.
* **Vanna 2.0 user-aware execution:** Propagated user identity through prompts, tool calls, and row-level security (`RLS`) hooks to isolate tenant query results.
* **Database runner adapters:** Connected to `PostgreSQL`, `Snowflake`, `SQLite`, `BigQuery`, and additional SQL engines via Python drivers.
* **Local & cloud LLM adapters:** Supported OpenAI, Anthropic, and local `Ollama` endpoints behind interchangeable LLM mixins.
* **Prebuilt web UI component (`<vanna-chat>`):** Bundled SSE-streaming web components returning generated SQL, tables, and charts inline.
* **Unbundled mixin architecture:** Separated vector store, LLM client, and SQL runner classes so apps swapped individual backends.
* **March 29, 2026 archive freeze:** Froze `vanna-ai/vanna` read-only at `v2.0.2` (final push `2026-02-02`), redirecting commercial users to hosted Vanna Cloud.
* **Missing migration & branching engine:** Focused exclusively on read-oriented Text-to-SQL chat without schema diffing, migration synthesis, or DB-per-worktree branching.
* **Community fork fragmentation:** Archival pushed self-hosters toward fragmented forks, SQL agents, or `MCP`-based database toolboxes.

```mermaid
flowchart LR
    User["User Question + Identity"] --> Agent["Vanna 2.0 Python Agent (Archived)"]
    Agent --> Vec["Vector Store (DDL / Docs / SQL Pairs)"]
    Agent --> LLM["LLM Provider (Cloud / Ollama)"]
    LLM --> Guard["User-Aware RLS Hooks"]
    Guard --> DB["Postgres / Snowflake / SQLite / BigQuery"]
    DB --> UI["vanna-chat SSE Component"]
```

---

## Release Notes and Feature Evolution

* **Vanna `2.0` (`v2.0.2`, pushed `2026-02-02`):** Added agentic RAG tool memory, user-aware `RLS` execution hooks, and `<vanna-chat>` SSE streaming (`23,771` GitHub stars).
* **Read-only archive (`2026-03-29`):** Maintainers froze `vanna-ai/vanna` read-only with zero subsequent OSS security patches or driver updates.
* **Commercial pivot (verified `2026-12-20`):** Active product roadmap moved exclusively to closed hosted **Vanna Cloud**.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Setting | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `OPENAI_API_KEY` / `OLLAMA_HOST` | LLM | Provider credentials and local endpoint | `srx-llm` + OS keychain |
| Warehouse DSN | Database | Python driver connection string | Scoped `srx-sandbox` creds + `READ ONLY` |
| Vector store mixin | Retrieval | DDL, docs, verified SQL pairs | Embedded `duckdb` + local schema index |
| `RLS` identity hooks | Security | User-scoped query filtering | Engine-level `READ ONLY` + `Cedar` |
| `<vanna-chat>` SSE | Web | Inline SQL, table, chart UI | Native Sharbh surface panes |

---

## Developer Workflow Analysis

1. **Index DDL & exemplars:** Developer imports `vanna` in Python and trains a vector store with table DDL, docs, and sample SQL queries.
2. **Ask & run:** App sends a user question and identity to the agent, retrieves schema context, generates SQL, and runs it through `RLS` hooks.
3. **Post-archival risk:** With `vanna-ai/vanna` archived `2026-03-29`, Python DB drivers and `SQLAlchemy` dependencies receive zero upstream patches.
4. **Sharbh approach:** Uses embedded `duckdb` locally in `srx-index` with Rust AST validation and engine-enforced `READ ONLY` transaction guards, plus maintained `Interop` (`DBHub`, `Dolt`, `dbt`, `WrenAI`).

---

## Empirical Metrics and Benchmarks

* **Adoption & archival baseline:** Reached `23,771` GitHub stars before archiving (`v2.0.2`, last pushed `2026-02-02`, archived read-only `2026-03-29`).
* **Measured runtime benchmarks:** Upstream publishes no current Text-to-SQL latency, idle-RSS, or hallucinated-query rate benchmarks (`Unmeasured` post-archival accuracy).
* **Maintenance status:** `0` upstream security patches or dependency updates (`SQLAlchemy`, DB drivers, LLM SDKs) since March 2026.

---

## Security Posture, CVEs, and User Pain Points

* **Archived and unmaintained:** Read-only status leaves Python database drivers, `SQLAlchemy`, and LLM SDK dependencies decaying with no CVE fixes.
* **Commercial SaaS migration pivot (pain point):** Active roadmap moved into closed **Vanna Cloud**, stranding open-source adopters.
* **Vector-only grounding risk:** Retrieving similar SQL exemplars without deterministic Rust AST validation and engine-level `READ ONLY` transactions risks subtle wrong joins or accidental mutations.
* **Heavy Python + vector DB tax (pain point):** Requires running Python plus a separate vector store solely to answer schema queries.
* **Zero DB-branching or migration tooling:** Lacks CoW database branches, schema diffs, or migration verification gates.
* **CVEs and advisories:** No upstream security patches ship after `2026-03-29` archival; inherited driver CVE exposure grows over time.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Popularized DDL + exemplar RAG for Text-to-SQL (`23,771` stars); clean user-aware `RLS` hook concept; permissive `MIT` archive (`v2.0.2`). |
| **Weaknesses** | Archived read-only `2026-03-29` (`0` patches since March 2026); commercial pivot to closed Vanna Cloud; heavy Python + vector DB stack; zero migration/branching tools. |
| **Opportunities** | Combining local embedded `duckdb` with Rust AST SQL validation, engine-enforced `READ ONLY` guards, and maintained `MCP`/`Interop` database tools. |
| **Threats** | Unpatched Python DB driver / `SQLAlchemy` CVEs and silent wrong-join or destructive SQL execution without deterministic guards. |

### Strategic Takeaways

* **SO:** Keep local schema analytics in embedded `duckdb` inside `srx-index` with Rust AST checks and `READ ONLY` transaction guards.
* **WO:** Route external warehouse and semantic-layer workflows to maintained `Interop` tools (`DBHub`, `Dolt`/`DoltgreSQL`, `dbt`, `WrenAI`).
* **ST:** Exclude archived `vanna-ai/vanna` from Sharbh's workspace, Cargo graph, and default integrations.
* **WT:** Never rely on vector-exemplar retrieval alone as a safety boundary for generated SQL.

---

## Competitive Positioning and TCO

| Dimension | `Vanna` (Archived) | `Vanna Cloud` (SaaS) | `Sharbh` (`duckdb` + `Interop`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (archived `2026-03-29`) | Proprietary SaaS | `MIT` core (`$0`) | Active OSS only |
| **Idle Footprint** | Python + vector DB server | Managed cloud SaaS | Embedded `duckdb` in `srxd` | `<50 MB` daemon |
| **Offline / Air-Gap** | Local with manual Ollama | `0%` cloud SaaS | Full `AirgapLocal` default | Local-first |
| **SQL Safety Guard** | Vector RAG + Python `RLS` | Vendor-managed | Rust AST + `READ ONLY` txn | Fail-closed |
| **Sharbh Status** | **Disqualified** (archived) | Excluded SaaS | Built-in + maintained `Interop` | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Data Engineer** | Query schemas safely from natural language. | Archived repo lacks security updates. | Medium; migrate DDL/SQL pairs. | `DBHub` / `dbt` / `WrenAI` `Interop`. |
| **Security Lead** | Prevent destructive or cross-tenant SQL. | Vector RAG misses subtle write queries. | Low; enforce DB `READ ONLY` role. | Rust AST check + `READ ONLY` txn. |
| **Solo Developer** | Explore local data without extra servers. | Python + vector DB tax for small queries. | Zero; Sharbh embeds `duckdb`. | Local-first `srx-index` analytics. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged tenant identity bypasses `RLS` filter. | Python identity hook. | Engine-enforced DB roles + `Cedar`. |
| **Tampering** | Generated SQL injects `DROP`/`UPDATE`. | Prompt guidance / `RLS`. | Rust SQL AST allowlist + `READ ONLY`. |
| **Repudiation** | Disputed query result or data read. | App-level logging. | Signed query audit in `srx-audit.db`. |
| **Information Disclosure** | Prompt sends private rows to cloud LLM. | Optional local `Ollama`. | `AirgapLocal` + `srx-redact` masking. |
| **Denial of Service** | Unbounded cross-join exhausts warehouse. | Manual DB timeouts. | Statement timeout + row-limit caps. |
| **Elevation of Privilege** | Vulnerable archived DB driver causes RCE. | None (`2026-03-29` EOL). | Exclude archived Python stack. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unpatched DB driver / `SQLAlchemy` CVE** | Critical | High | Host or warehouse compromise | Dependency audit | Drop archived `vanna`; use active `Interop`. |
| **Hallucinated wrong join returns bad data** | High | High | Misleading analytics decision | Human SQL review | AST check + show SQL + verified tests. |
| **Accidental mutating SQL execution** | Critical | Medium | Corrupted or dropped tables | Engine rejection | Mandatory `READ ONLY` DB transaction. |
| **Closed Vanna Cloud lock-in** | Medium | High | Forced SaaS fees or rewrite | Archive notice | Embedded `duckdb` + open `MCP` servers. |
| **Heavy vector store drift** | Low | Medium | Stale schema answers | Query errors | Live schema introspection over DDL. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data engineers, analytics builders, and Python teams who add Text-to-SQL chat over `PostgreSQL`, `Snowflake`, `SQLite`, or `BigQuery`. |
| **Positioning & Messaging** | Agentic RAG Text-to-SQL Python framework (`v2.0.2`) that pairs DDL and verified SQL vector search with `RLS` hooks and `<vanna-chat>` SSE UI. |
| **Distribution & Acquisition Channels** | Archived GitHub repo (`vanna-ai/vanna`, `23,768` stars, `v2.0.2`), PyPI history, `vanna.ai/docs`, and redirect funnel to **Vanna Cloud**. |
| **Pricing, Packaging & Monetization** | Former `$0` `MIT` Python library archived read-only on `2026-03-29` (`0` patches since March 2026) to funnel users into closed **Vanna Cloud** (`Undisclosed` prices). |
| **Sales Motion & Adoption Loop** | Historical bottom-up Python notebook and FastAPI use stalled at archival, which pushed teams toward hosted SaaS or `MCP` DB servers. |
| **Ecosystem, Partnerships & Moats** | Early popularity of DDL + exemplar RAG mixins and `<vanna-chat>` UI, though it lacks CoW DB branches, schema diffs, or migration verification. |
| **Retention, Expansion & Risks** | Archive freeze since `2026-03-29` ends upstream retention. Unpatched `SQLAlchemy`/DB driver CVEs and vector-only SQL without `READ ONLY` guards add high risk. |

### Sharbh Counter-GTM Playbook

* **Clean-room replacement wedge:** Mark `vanna-ai/vanna` `Disqualified` to remove archived-dependency CVE decay (`2026-03-29` EOL). Also remove closed **Vanna Cloud** lock-in and unvalidated vector-RAG SQL mutations.
* **Migration path to `MIT` pure-Rust crates:** Move local analytics into embedded `duckdb` inside `srx-index` (`MIT`) with Rust SQL AST allowlists, `READ ONLY` transactions, `Cedar` roles, and `srx-audit.db` receipts. Connect external warehouses via `DBHub`, `Dolt`/`DoltgreSQL`, `dbt`, and `WrenAI`.
* **Auditability & governance counter-messaging:** Keep local schema analytics `100%` offline under `AirgapLocal` with `srx-redact` masking. Ship zero archived Python drivers and verifiable deterministic SQL safety bounds.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Historically validated retrieval grounding of DDL plus verified SQL exemplars paired with identity-scoped `RLS` execution hooks.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes archived `vanna-ai/vanna` from its `MIT` workspace, Cargo graph, and default integrations.
* **Active local-first analytics:** `srx-index` uses embedded `duckdb` locally paired with Rust AST validation and engine-enforced `READ ONLY` transaction guards.
* **Maintained optional `Interop`:** External warehouse and semantic-layer workflows use maintained `DBHub`, `Dolt`/`DoltgreSQL`, `dbt`, or license-audited `WrenAI`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Relying on archived Python repositories whose active successor moved to closed SaaS.
* Executing LLM-generated SQL grounded only by vector retrieval without AST checks and engine-level `READ ONLY` backstops.

---

## Primary Sources

* [vanna-ai/vanna GitHub repository (archived)](https://github.com/vanna-ai/vanna)
* [Vanna official documentation](https://vanna.ai/docs)
* [Vanna v2.0.2 release page](https://github.com/vanna-ai/vanna/releases/tag/v2.0.2)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

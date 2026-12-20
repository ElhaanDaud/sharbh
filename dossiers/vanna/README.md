# Vanna

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [vanna-ai/vanna](https://github.com/vanna-ai/vanna)
* **Access & License:** **`MIT`** (`vanna-ai/vanna` **archived read-only on March 29, 2026**; active development shifted to proprietary **Vanna Cloud**)
* **Language / Stack:** **Python** (Vanna `2.0` agentic RAG framework, vector tool memory, row-level security hooks, `<vanna-chat>` SSE UI)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Vanna** (`vanna-ai/vanna`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vanna-ai/vanna` | SPDX `MIT` | release `v2.0.2` | stars `23,771` | pushed `2026-02-02` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Vanna (`vanna-ai/vanna`) pioneered agentic **RAG Text-to-SQL** by indexing database DDL, documentation, and historical query pairs in a vector store before maintainers archived the open-source repo on **March 29, 2026** in favor of **Vanna Cloud**.

* **RAG training store:** Indexes table DDL, business documentation, and verified question-to-SQL exemplars inside pluggable vector databases.
* **Dynamic schema retrieval:** Retrieves only the most relevant tables and past SQL patterns per natural-language question to avoid stuffing giant schemas into prompts.
* **Vanna 2.0 user-aware execution:** Propagated user identity through prompts, tool calls, and row-level security (`RLS`) hooks to isolate tenant query results.
* **Database runner adapters:** Connected to `PostgreSQL`, `Snowflake`, `SQLite`, `BigQuery`, and additional SQL engines via Python drivers.
* **Local & cloud LLM adapters:** Supported OpenAI, Anthropic, and local `Ollama` endpoints behind interchangeable LLM mixins.
* **Prebuilt web UI component (`<vanna-chat>`):** Bundled SSE-streaming web components returning generated SQL, tables, and charts inline.
* **Unbundled mixin architecture:** Separated vector store, LLM client, and SQL runner classes so apps swapped individual backends.
* **March 29, 2026 archive freeze:** Froze `vanna-ai/vanna` read-only at `v2.0.2` (final push `2026-02-02`), redirecting commercial users to hosted Vanna Cloud.
* **Missing migration & branching engine:** Focused exclusively on read-oriented Text-to-SQL chat without schema diffing, migration synthesis, or DB-per-worktree branching.
* **Community fork fragmentation:** Archival pushed self-hosters toward fragmented forks, SQL agents, or MCP-based database toolboxes.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Indirect | Python library imported into scripts, notebooks, or Flask/FastAPI servers. |
| TUI | Not shipped | No native terminal UI. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Not shipped | No VS Code or JetBrains extension. |
| Web | Component (`<vanna-chat>`) | Embedded SSE chat component; commercial console shifted to Vanna Cloud. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Database & LLM creds:** Passed via Python constructors or standard provider env vars (`OPENAI_API_KEY`, `OLLAMA_HOST`, warehouse DSNs).
* **Archival date:** Read-only archive effective **March 29, 2026**; final public release tag `v2.0.2`.
* **Community successors:** Self-hosted users migrate toward MCP database servers (`DBHub`, `supabase-mcp`) or custom LangChain/LlamaIndex SQL agents.

---

## Architecture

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

## Empirical Metrics & Benchmarks

* **Adoption & archival baseline:** Reached `23,771` GitHub stars before archiving (`v2.0.2`, last pushed `2026-02-02`, archived read-only `2026-03-29`).
* **Measured runtime benchmarks:** Upstream publishes no current Text-to-SQL latency, idle-RSS, or hallucinated-query rate benchmarks (`unmeasured` post-archival accuracy).
* **Maintenance status:** `0` upstream security patches or dependency updates (`SQLAlchemy`, DB drivers, LLM SDKs) since March 2026.

---

## Architectural Trade-offs, Security & User Pain Points

* **Archived and unmaintained:** Read-only status leaves Python database drivers, `SQLAlchemy`, and LLM SDK dependencies decaying with no CVE fixes.
* **Commercial SaaS migration pivot:** Active roadmap moved into closed **Vanna Cloud**, leaving open-source adopters stranded.
* **Vector-only grounding risk:** Retrieving similar SQL exemplars without deterministic Rust AST validation and engine-level `READ ONLY` transactions risks subtle wrong joins or accidental mutations.
* **Heavy Python + vector DB tax:** Requires running Python plus a separate vector store solely to answer schema queries.
* **Zero DB-branching or migration tooling:** Lacks CoW database branches, schema diffs, or migration verification gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Historically validated retrieval grounding of DDL + verified SQL exemplars paired with identity-scoped `RLS` execution hooks.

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

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

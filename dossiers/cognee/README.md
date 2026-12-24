# Cognee (`topoteretes/cognee`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [topoteretes/cognee](https://github.com/topoteretes/cognee)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Python** modular **`ECL`** (`Extract -> Cognify -> Load`) hybrid graph + vector + relational memory SDK and **MCP server**
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cognee** (`topoteretes/cognee`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `topoteretes/cognee` | SPDX `Apache-2.0` | release `v1.6.17` | stars `34,115` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python SDK (`add`, `cognify`, `memify`, `search`) plus MCP server launcher. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Indirect | Connects to coding IDEs and agents through the built-in MCP server. |
| **Web** | Partial | Optional separate dashboard and cloud views outside core library. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Core pipeline API:** `cognee.add()`, `cognee.cognify()`, `cognee.memify()`, and `cognee.search()` backed by configurable vector, graph, and relational DSNs.
* **LLM and embedding config:** Reads `LLM_API_KEY`, `LLM_PROVIDER`, `LLM_MODEL`, and embedding-provider env vars for extraction runs.
* **MCP server (`v1.6.17`):** Exposes dataset discovery and semantic/graph search tools over stdio/HTTP MCP transports.
* **Dataset ownership flags:** `v1.6` controls isolate multi-dataset discovery, access sign-in, and ownership boundaries.

---

## Core Concepts and Technical Mechanisms

Cognee (`topoteretes/cognee`) is an `Apache-2.0` modular AI memory platform that turns unstructured docs, code, and agent traces into linked knowledge graphs and vector embeddings through its `ECL` (`Extract`, `Cognify`, `Load`) pipeline.

* **Modular `ECL` pipeline:** Splits ingestion into `Extract` (parse docs/code), `Cognify` (LLM entity and ontology extraction), and `Load` (hybrid persistence).
* **`cognify` operation:** Calls LLMs to extract structured entities, semantic edges, and ontology links from raw chunks.
* **`memify` consolidation:** Runs pruning, reinforcement, and sync passes so agents recall coherent active context over time.
* **Triple hybrid storage:** Combines knowledge graphs (traversal), vector embeddings (similarity), and relational stores for cross-referenced recall.
* **Pluggable database adapters:** Swaps graph, vector, and relational backends between local dev and enterprise clusters.
* **Built-in `MCP` server (`v1.6.x`):** Exposes dataset discovery, write, and query endpoints over `MCP` stdio/HTTP transports.
* **`v1.6` ownership controls:** Adds multi-dataset discovery, refined `MCP` sign-in flows, and per-dataset ownership limits.
* **Ontology grounding:** Constrains entity extraction against custom domain ontologies to curb hallucinated edge labels.
* **Python async SDK:** Provides `cognee.add`, `cognee.cognify`, `cognee.memify`, and `cognee.search` for custom pipelines.
* **Org-wide knowledge pool:** Targets teams that merge prose docs, tickets, architecture notes, and code inside one shared store.

```mermaid
flowchart LR
    Src["Docs / Tickets / Code / Traces"] --> Ext["Extract Stage"]
    Ext --> Cog["Cognify Stage (LLM Ontology Extraction)"]
    Cog --> Mem["Memify Stage (Consolidation / Pruning)"]
    Mem --> Store["Hybrid Store: Graph + Vector + Relational"]
    Store --> MCP["Cognee MCP Server (v1.6.17)"]
    MCP --> Agent["Sharbh srx-mcp (Low TrustRank Interop)"]
```

---

## Release Notes and Feature Evolution

* **Core `ECL` architecture:** Established `Extract -> Cognify -> Load` plus `memify` consolidation over pluggable graph, vector, and relational backends.
* **`v1.6.17` (`34,099` stars, pushed `2026-12-19`):** Refined `MCP` sign-in flows, multi-dataset discovery, and per-dataset ownership boundaries (`Apache-2.0`).
* **Sharbh intake status (verified `2026-12-20`):** Opt-in external `MCP` **`Interop`** target behind low-`TrustRank` bounds; local indexing uses `srx-index`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `LLM_API_KEY` / `PROVIDER` | Env var | Controls `cognify` LLM extraction | Host-isolated outside `srx` |
| `LLM_MODEL` | Env var | Selects entity-extraction model | Never required by `srx-index` |
| Graph/vector/SQL DSNs | Backend | Configures `3` logical store roles | External service only |
| `MCP` stdio / HTTP | Transport | Serves dataset discovery and search | Attached via `srx-mcp` |
| Dataset ownership | `v1.6` | Scopes multi-dataset reads/writes | Tagged low `TrustRank` |

---

## Developer Workflow Analysis

1. **Ingest org docs:** Team feeds tickets, specs, and notes into `cognee.add()` externally.
2. **Run `cognify` / `memify`:** Pipeline extracts ontology entities and prunes stale graph edges via LLM calls.
3. **Attach `MCP` externally:** Sharbh connects Cognee's `MCP` server through `srx-mcp` tagged low `TrustRank`.
4. **Index live code locally:** `srx-index` parses active branches with `tree-sitter`, `SCIP`/`LSP`, `SQLite FTS5`, and `sqlite-vec` at zero token cost.
5. **Prevent poisoned actions:** Low-`TrustRank` external snippets cannot trigger privileged tool calls without user approval.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Release `v1.6.17` holds `34,099` GitHub stars with active commits pushed `2026-12-19`.
* **Measured runtime benchmarks:** Upstream publishes no solo-laptop idle-RSS or per-commit incremental indexing latency versus `SQLite FTS5` (`Unmeasured` extraction token cost per repository MB).
* **Multi-store baseline:** Coordinates `3` logical storage roles (graph + vector + relational) plus LLM calls during `cognify`.

---

## Security Posture, CVEs, and User Pain Points

* **Heavy Python + multi-store footprint:** Python dependencies plus graph and vector backends exceed Sharbh's `<50 MB` idle single-binary target.
* **High `cognify` LLM token cost:** Extracting entities/edges on fast-changing source code burns far more tokens than deterministic `tree-sitter`/`SCIP` indexing.
* **Cold-start latency:** Booting Python memory SDKs and external DB connections adds noticeable startup delay.
* **Stale-code drift risk:** Derived entity graphs lag rapid branch switches or uncommitted CoW worktree edits unless invalidated tightly.
* **Indirect prompt-injection surface:** External tickets and docs inside shared graphs must stay low `TrustRank` so poisoned snippets cannot drive privileged tools.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v1.6.17` as of `2026-12-20`; shared-graph prompt injection and LLM token spend remain primary risks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Large adoption (`34,099` stars, `v1.6.17`, `Apache-2.0`); modular `ECL`/`memify` pipeline; ontology grounding; built-in `MCP` server; multi-dataset controls. |
| **Weaknesses** | Heavy Python + `3`-store stack; high `cognify` token cost on source code; cold-start delay; stale graph drift on branch switches. |
| **Opportunities** | External `MCP` recall over org prose docs and tickets while `srx-index` owns fast deterministic code search (`FF-MEM-002`). |
| **Threats** | Indirect prompt injection from shared tickets/docs into agent tool calls and runaway extraction bills on large repos. |

### Strategic Takeaways

* **SO:** Attach existing Cognee deployments through `srx-mcp` for org prose recall while `srx-index` indexes code deterministically (`FF-MEM-002`).
* **WO:** Keep solo laptops free of Python SDKs and external graph/vector services (`ADR-0001`, `ADR-0002`).
* **ST:** Tag every external Cognee response low `TrustRank` so poisoned docs cannot invoke privileged tools (`ADR-0005`, `ADR-0007`).
* **WT:** Never pay LLM extraction tokens to index code symbols that `tree-sitter` and `SCIP` compute accurately for free.

---

## Competitive Positioning and TCO

| Dimension | `Cognee` (`Apache-2.0` `Interop`) | `Graphiti` / `Mem0` | `Sharbh srx-index` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0` + LLM bills) | OSS + cloud tiers | `MIT` core (`$0`, zero tokens) | Zero token tax |
| **Idle Footprint** | Python + `3` logical stores | Python + graph/vector | Embedded `SQLite FTS5` + `vec` | `<50 MB` idle RSS |
| **Offline / Air-Gap** | Needs local LLM + DB stack | Needs DB stack | Full `AirgapLocal` default | Local-first |
| **Code Freshness** | Lags rapid CoW branches | Derived async graphs | Instant `tree-sitter`/`SCIP` | Real-time accuracy |
| **Sharbh Status** | Optional `MCP` `Interop` | Separate dossiers | Built-in local index | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Knowledge Platform Eng** | Pool org docs, tickets, and notes. | Siloed prose across team tools. | Zero; keep Cognee `MCP` external. | Low-`TrustRank` `srx-mcp` link. |
| **Solo Developer** | Search local code symbols fast. | `cognify` burns tokens and lags. | Zero; use `srx-index` built-in. | Instant `tree-sitter` + `FTS5`. |
| **Security Engineer** | Stop indirect prompt injection. | Untrusted tickets enter memory. | Low; enforce taint metadata. | `TrustRank` privilege barrier. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue MCP server feeds fake memory. | `v1.6` dataset sign-in flows. | Pin trusted MCP server in `srx-mcp`. |
| **Tampering** | Poisoned ticket alters entity graph. | Custom ontology validation. | Mark all external chunks low `TrustRank`. |
| **Repudiation** | Disputed memory-driven code edit. | Dataset ownership metadata. | Log retrieved chunk hash in receipt. |
| **Information Disclosure** | Cross-dataset read leaks private docs. | `v1.6` per-dataset ownership. | Verify dataset ACLs before query. |
| **Denial of Service** | `cognify` storm drains LLM quota. | Manual pipeline triggers. | Never auto-run `cognify` on code edits. |
| **Elevation of Privilege** | Retrieved doc triggers shell tool. | None inside pure memory SDK. | Enforce `Cedar` + low-`TrustRank` gate. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Indirect prompt injection via memory** | Critical | Medium | Privileged agent misuse | `TrustRank` + `Cedar` gate | Require user approval on tainted plan. |
| **Runaway `cognify` token spend** | High | High | Unexpected LLM bill | Cost/token alert | Exclude source code from `cognify`. |
| **Stale graph after branch switch** | High | High | Wrong symbol/API edits | Worktree mismatch | Prefer `srx-index` for code lookup. |
| **Cross-dataset ACL leak** | High | Low | Internal doc exposure | Ownership test suite | Audit `v1.6` dataset boundaries. |
| **Multi-store startup failure** | Medium | Medium | Unavailable prose memory | MCP health check | Degrade cleanly to local `srx-index`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI platform engineers and knowledge-management teams unifying unstructured org docs, tickets, and architecture notes inside a Python graph-plus-vector memory layer. |
| **Positioning & Messaging** | Markets modular `ECL` (`Extract -> Cognify -> Load`) and `memify` consolidation over hybrid graph, vector, and relational stores with ontology grounding. |
| **Distribution & Acquisition Channels** | Distributes open-source `Apache-2.0` packages on GitHub (`topoteretes/cognee`, `v1.6.17`, `34,115` stars), PyPI, and a built-in `MCP` stdio/HTTP server. |
| **Pricing, Packaging & Monetization** | Core Python SDK and `MCP` server are free (`Apache-2.0`, `$0` software plus user `LLM_API_KEY` extraction spend); hosted cloud dashboard/service pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up Python developers call `cognee.add()` and `cognee.cognify()`, expose datasets via `MCP`, and scale into multi-dataset `v1.6` org deployments. |
| **Ecosystem, Partnerships & Moats** | Builds ecosystem pull through pluggable graph/vector/SQL DSNs, custom domain ontologies, and `v1.6` per-dataset ownership controls. |
| **Retention, Expansion & Risks** | Retains org-prose teams, but suffers heavy Python/3-store footprints, high `cognify` LLM extraction bills, branch-switch code staleness, and prompt-injection risks. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Attach existing `Cognee` deployments through `srx-mcp` (`FF-MEM-002`) strictly for org prose and ticket recall, tagged low `TrustRank` (`ADR-0005`, `ADR-0007`).
* **Zero-lock-in land-and-expand:** Keep live workspace code indexing inside deterministic, zero-token `srx-index` (`tree-sitter`, `SCIP`/`LSP`, `SQLite FTS5`, `sqlite-vec`, `ADR-0002`, `ADR-0003`) so solo laptops run zero Python or graph DBs.
* **Boundary messaging:** Let `Cognee` stay an optional external `MCP` prose pool while `srx-index` delivers instant branch-accurate symbol search at zero LLM extraction cost.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Flexible `Apache-2.0` `ECL` (`cognify` / `memify`) framework with `MCP` integration for teams that unify prose docs, tickets, and code externally.

### How Sharbh Outperforms or Uses It

* **Opt-in external `MCP` `Interop`:** Teams on Cognee attach it via `srx-mcp` strictly behind low-`TrustRank` bounds—zero Python or graph DBs bundled inside Sharbh's `Apache-2.0` core (`ADR-0001`, `ADR-0005`, `FF-MEM-002`).
* **Deterministic zero-LLM local index:** `srx-index` indexes live workspaces with `tree-sitter`, `SCIP`/`LSP`, `SQLite FTS5`, and `sqlite-vec`—zero extraction token cost and instant branch freshness (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Single-daemon simplicity:** Keeps solo laptops completely free of external vector or graph services (`ADR-0004`, `ADR-0006`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Bundling Python `ECL` pipelines or multi-store graph databases into a local-first Rust ADE.
* Spending LLM extraction tokens to index code symbols that `tree-sitter` and `SCIP` extract deterministically.

---

## Primary Sources

* [topoteretes/cognee GitHub repository](https://github.com/topoteretes/cognee)
* [Cognee official documentation](https://docs.cognee.ai)
* [Cognee v1.6.17 releases](https://github.com/topoteretes/cognee/releases)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Graphiti Dossier](../graphiti/README.md)
* [Mem0 Dossier](../mem0/README.md)
* [Design Directory Index](../README.md)

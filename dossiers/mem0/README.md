# Mem0 (`mem0ai/mem0`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [mem0ai/mem0](https://github.com/mem0ai/mem0) | [Mem0 Docs](https://docs.mem0.ai)
* **Access & License:** Open-source core **`Apache-2.0`**; managed Mem0 Cloud platform **Proprietary** SaaS
* **Language / Stack:** **Python / TypeScript** SDKs + pluggable vector/graph stores (`Qdrant`, `Chroma`, `Neo4j`, SQLite/local) + LLM fact-extraction layer
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Mem0** (`mem0ai/mem0`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mem0ai/mem0` | SPDX `Apache-2.0` | release `ts-v3.3.1` | stars `70,779` | pushed `2026-12-16` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Library SDK plus optional MCP wrappers for CLI coding agents. |
| **TUI** | None | No terminal ADE ships. |
| **Desktop GUI** | None | Web platform console only. |
| **IDE** | Indirect | Connected to Cursor, Claude Code, and Windsurf via OpenMemory/MCP integrations. |
| **Web** | Full | Managed Mem0 Platform dashboard inspects extracted facts, timelines, and usage. |
| **Mobile** | Indirect | Backend API memory service only. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **2026 Temporal Reasoning:** Extracts timestamps, valid-from/valid-to transitions, and state timelines so queries distinguish *current* facts from superseded historical states (preventing stale memory hallucinations).
* **Add/Update/Delete reconciliation:** Uses an LLM extraction pass after every conversation turn to merge duplicate facts, update changed values, or delete contradicted entries.
* **Pluggable backend matrix:** Self-hosted OSS supports external vector DBs and optional graph memory layers (`Neo4j`), while hosted cloud handles indexing and retention.
* **High ecosystem adoption:** `70,742` GitHub stars (`mem0ai/mem0`, release `ts-v3.3.1`, pushed `2026-12-16`).

---

## Core Concepts and Technical Mechanisms

* **Extracted semantic memory layer:** Distills raw multi-turn chat transcripts into compact atomic facts, reducing prompt size versus replaying full histories.
* **Temporal state tracking:** Orders evolving user/project facts chronologically so agents retrieve up-to-date preferences instead of obsolete decisions.
* **Cross-session continuity:** Scopes memories by user, agent, or project ID across independent sessions and tools.
* **2026 Temporal Reasoning:** Tracks `valid-from`/`valid-to` timelines so queries prefer current facts over superseded historical states.
* **LLM turn reconciliation:** Executes `Add`, `Update`, and `Delete` passes per turn to merge duplicates and drop contradicted entries.
* **OSS initialization API:** Configures `Memory.from_config` with explicit `llm`, `embedder`, and `vector_store` dictionaries.
* **Pluggable store matrix:** Supports `Qdrant`, `Chroma`, `pgvector`, `milvus`, `pinecone`, and optional `Neo4j` graph memory.
* **Cloud SaaS client:** Connects `MemoryClient` via `MEM0_API_KEY` to proprietary `Mem0 Cloud` dashboards (opt-in `Interop` only).
* **Pure-Rust `srx-memory` alternative:** Uses single-writer `SQLite` (`FTS5` + `sqlite-vec` + RRF `k=60`), `min(source_ranks)`, and `ChangeId` provenance (`ADR-0002`–`ADR-0008`, `FF-MEM-002`).

```mermaid
flowchart LR
    Chat["Multi-Turn Session Transcript"] --> Ext["LLM Fact + Temporal Extractor"]
    Ext --> Recon["Reconcile (Add / Update / Delete)"]
    Recon --> Store["Vector + Graph Store (Qdrant / Neo4j / Cloud)"]
    Query["New Agent Turn"] --> Store
    Store --> Ctx["Current + Temporally Filtered Facts"]
    Ctx --> Agent["Agent Prompt Context"]
```

---

## Release Notes and Feature Evolution

* **`ts-v3.3.1` (`pushed 2026-12-16`, `70,742` stars, `Apache-2.0` core plus proprietary Cloud):** Adds 2026 Temporal Reasoning (`valid-from`/`valid-to` timelines), per-turn LLM `Add`/`Update`/`Delete` reconciliation, and pluggable vector/graph backends (`Qdrant`, `Chroma`, `pgvector`, `Neo4j`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | API / Config Block | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **OSS initialization** | `Memory.from_config(config)` | Explicit `llm`, `embedder`, `vector_store` dicts | Local SQLite `srx-memory` (no DB daemon) |
| **LLM block** | `config["llm"]` | `provider`, `model`, `temperature`, `max_tokens`, `api_key` | `srx-llm` local-first router |
| **Embedder block** | `config["embedder"]` | `provider`, `model`, `embedding_dims`, `api_key` | Built-in `sqlite-vec` embeddings |
| **Vector store block** | `config["vector_store"]` | `qdrant`, `chroma`, `pgvector`, `milvus`, `pinecone` | Embedded `FTS5` + `sqlite-vec` + RRF `k=60` |
| **Cloud client** | `MemoryClient(api_key=...)` / `MEM0_API_KEY` | Connects to proprietary Mem0 Cloud SaaS | Opt-in external `Interop` only |
| **Memory scope & calls** | `memory.add(..., user_id=...)`, `memory.search(..., user_id=...)` | Scopes facts by user, agent, or project ID | `ChangeId`-bound + `min(source_ranks)` |

---

## Developer Workflow Analysis

1. **Initialize store:** Developer configures OSS `Memory.from_config` with local stores or creates a Cloud `MemoryClient` using `MEM0_API_KEY`.
2. **Extract facts per turn:** Harness calls `memory.add` after turns so the LLM merges duplicates and updates changed entries.
3. **Query temporally:** Agent calls `memory.search` with temporal filters to fetch current decisions instead of stale history.
4. **Guard provenance:** Teams scrub secrets before storage and tag untrusted inputs so poisoned prompts do not persist across sessions.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `70,742` GitHub stars (`mem0ai/mem0`, release `ts-v3.3.1`, pushed `2026-12-16`).
* **Extraction token cost:** Running an LLM reconciliation call on every turn adds extra token spend and latency compared to local deterministic session indexing (`Unmeasured` exact overhead inside Sharbh CI).
* **Temporal reasoning accuracy:** Vendor benchmarks highlight accuracy gains on multi-session timeline benchmarks (`Unmeasured` independently in Sharbh harnesses).

---

## Security Posture, CVEs, and User Pain Points

* **Memory-poisoning / prompt-injection persistence:** If untrusted web/repo content enters Mem0 extraction without `TrustRank` tagging, poisoned instructions persist permanently across future sessions!
* **Secret/PII extraction leak:** Automated fact extractors can memorize pasted API keys, tokens, or personal data unless scrubbed before storage.
* **External DB & Python/TS stack:** Self-hosting adds Python/Node.js plus vector/graph DB daemons outside Sharbh's `<50 MB` pure-Rust daemon.
* **No `ChangeId` provenance:** Extracted prose facts drift silently from actual Git/Jujutsu commit states when branches revert or rebase.

---

## Architectural Trade-offs and Limitations

* **Non-Rust SDK footprint:** Unsuitable for embedding natively inside Sharbh's `MIT` pure-Rust `srxd`.
* **Cloud upsell split:** Managed UI, scale, and audit features sit behind proprietary Mem0 Cloud SaaS.
* **Probabilistic extraction drift:** Fact summarization can lose exact compiler flags, file paths, or error strings.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Popular `Apache-2.0` core (`ts-v3.3.1`, `70,742` stars), 2026 Temporal Reasoning (`valid-from`/`valid-to`), `Add`/`Update`/`Delete` reconciliation, and pluggable vector/graph backends. |
| **Weaknesses** | Memory-poisoning risk without `TrustRank` tagging, secret/PII memorization risk, Python/TS + vector/graph DB stack, probabilistic drift, and no `ChangeId` provenance. |
| **Opportunities** | Attach optionally over MCP behind `AgentPolicyGate` and `UntrustedExternal` (`FF-MEM-002`) while building pure-Rust `srx-memory` (`SQLite FTS5` + `sqlite-vec` + RRF `k=60`). |
| **Threats** | Poisoned web/repo facts persist permanently across future sessions if `min(source_ranks)` non-amplification is omitted; external cloud upsells split OSS features. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Mem0` (`ts-v3.3.1`)** | `Apache-2.0` core + proprietary `Mem0 Cloud` (`Undisclosed` pricing in dossier) | Extracted semantic + temporal memory layer across `Python`/`TS` agents. | Per-turn LLM extraction cost; external DB daemons. |
| **`Sharbh srx-memory`** | `MIT` (`$0` core software) | Single-writer `SQLite` (`FTS5` + `sqlite-vec` + RRF `k=60`) + `ChangeId` + `min(source_ranks)`. | Zero external DB daemons or cloud lock-in. |
| **Raw transcript replay** | `$0` built-in | Exact lossless compiler flags, paths, and errors. | Higher prompt token cost on long sessions. |

* **Operational TCO:** Core SDK is free (`Apache-2.0`); per-turn LLM extraction token spend, cloud pricing, and temporal accuracy remain `Unmeasured` or `Undisclosed`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-Session Agent Engineer Persona:** Uses `memory.add` and `memory.search` scoped by `user_id` to retain evolving preferences without replaying full histories.
* **IDE MCP User:** Connects `OpenMemory`/MCP wrappers into `Cursor`, `Claude Code`, and `Windsurf`.
* **Security / Local-First Team:** Replaces external vector/graph daemons with `MIT` `srx-memory` (`ChangeId`-bound, secret-redacted, `min(source_ranks)`).
* **Switching costs:** Low for JSON fact exports and MCP hooks; moderate when migrating `Neo4j`/`Qdrant` schemas and `MEM0_API_KEY` cloud histories.

---

## STRIDE Threat Model

| Threat | Mechanism in `Mem0` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Forged `user_id` scope reads or writes another user's project memory. | Enforce local workspace scoping inside `AgentPolicyGate` (`ADR-0001`, `ADR-0006`). |
| **Tampering** | Untrusted web/repo content poisons permanent `Add`/`Update` memory stores. | Enforce deterministic `min(source_ranks)` non-amplification (`ADR-0002`, `ADR-0007`). |
| **Repudiation** | Reverted Git branches leave stale prose facts with no commit link. | Bind every stored fact to `ChangeId` provenance (`ADR-0003`, `ADR-0005`, `ADR-0008`). |
| **Information Disclosure** | Automated extractors memorize pasted API keys, tokens, or PII. | Scrub secrets with Sharbh's shared redactor before any memory write (`ADR-0004`). |
| **Denial of Service** | Per-turn LLM reconciliation calls multiply token cost and latency. | Use deterministic local `SQLite FTS5` + `sqlite-vec` indexing. |
| **Elevation of Privilege** | Poisoned memory entries persist and steer future high-privilege sessions. | Tag external memory `TrustRank::UntrustedExternal` and block privilege lift. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Persistent memory poisoning across sessions** | High | High | `TrustRank` audit check | Enforce `min(source_ranks)` non-amplification on every stored fact. |
| **Secret or PII memorized permanently** | High | Medium | Redaction scanner hit | Scrub API keys and tokens before `memory.add` persistence. |
| **Ghost facts survive reverted Git branch** | Medium | Medium | `ChangeId` mismatch | Link facts to `ChangeId` inside `srx-memory`. |
| **Lost exact compiler flags in prose summary** | Low | High | Retry / patch error | Keep raw spans recoverable via local `CAS` / transcript search. |
| **Extra `Qdrant`/`Neo4j` daemon RAM overhead** | Medium | Medium | OS RSS check | Default to embedded single-writer `SQLite` (`srx-memory`). |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-session agent developers and IDE `MCP` users (`Cursor`, `Claude Code`, `Windsurf`) who need persistent cross-turn user and project memory. |
| **Positioning & Messaging** | Semantic and temporal memory layer (`valid-from`/`valid-to` timelines plus per-turn `Add`/`Update`/`Delete` reconciliation) that cuts full-history prompt replay. |
| **Distribution & Acquisition Channels** | High-visibility GitHub (`mem0ai/mem0`, `70,779` stars, `ts-v3.3.1`), `docs.mem0.ai`, PyPI/npm SDKs, and `OpenMemory`/`MCP` IDE wrappers. |
| **Pricing, Packaging & Monetization** | Dual OSS and SaaS model: `Apache-2.0` self-hosted SDK (`Memory.from_config`) alongside proprietary `Mem0 Cloud` (`MEM0_API_KEY`; tier pricing `Undisclosed`). |
| **Sales Motion & Adoption Loop** | Teams land via the free `Apache-2.0` SDK or `OpenMemory` `MCP` hook, then upsell to `Mem0 Cloud` hosted retention and Web dashboards. |
| **Ecosystem, Partnerships & Moats** | Pluggable `Qdrant`, `Chroma`, `pgvector`, `milvus`, `pinecone`, and `Neo4j` integrations plus broad `Python`/`TypeScript` developer mindshare. |
| **Retention, Expansion & Risks** | Risks stem from memory poisoning without `TrustRank`, secret/PII memorization, per-turn LLM token spend (`Unmeasured`), and missing `ChangeId` branch provenance. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Support `Mem0` strictly as an optional external `MCP` `Interop` bridge guarded by `AgentPolicyGate` and `TrustRank::UntrustedExternal` (`ADR-0001`, `ADR-0006`, `FF-MEM-002`).
* **Zero-lock-in land-and-expand:** Connect existing `Qdrant`/`Neo4j` or `Mem0 Cloud` stores on day one. Migrate gradually to `MIT` `srx-memory` (`SQLite FTS5` + `sqlite-vec` + RRF `k=60`), `min(source_ranks)`, secret redaction, and `ChangeId` provenance (`ADR-0002`–`ADR-0008`).
* **Boundary messaging:** Keep `Mem0` optional outside `<50 MB` `srxd` so Sharbh users never depend on Python, Node.js, external vector DB daemons, or proprietary cloud SaaS.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean **Temporal Reasoning** insight distinguishing current facts from superseded states across long-running sessions.
* Permissive `Apache-2.0` core SDK with broad ecosystem reach (`70,742` stars).

### How Sharbh Outperforms or Uses It

* **Optional external `Interop` only:** Users already running Mem0 may attach it externally over MCP behind `AgentPolicyGate` and `TrustRank::UntrustedExternal` (`ADR-0001`, `ADR-0006`, `FF-MEM-002`).
* **First-party pure-Rust `srx-memory`:** Stores project memory locally in single-writer SQLite (`FTS5` + `sqlite-vec` + RRF `k=60`) with temporal validity stamps, **deterministic `min(source_ranks)` non-amplification**, and secret redaction — zero external vector DB daemons (`ADR-0002`, `ADR-0004`, `ADR-0007`).
* **Git-anchored provenance:** Links facts directly to `ChangeId` so reverted branches never leave stale ghost facts behind (`ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never persist extracted memory facts from untrusted sources without `min(source_ranks)` taint enforcement.
* Never require Python, Node.js, Qdrant, or Neo4j daemons for local session memory.
* Never memorize unredacted secrets or API keys inside long-term memory stores.

---

## Primary Sources

* [mem0ai/mem0 Repository (`Apache-2.0`)](https://github.com/mem0ai/mem0)
* [Mem0 Official Documentation](https://docs.mem0.ai)
* [Local Hybrid BM25 + Vector + RRF Dossier](../local-hybrid-bm25-vector-rrf/README.md)

---

## Cross-References

* [Local Hybrid BM25 + Vector + RRF Dossier](../local-hybrid-bm25-vector-rrf/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

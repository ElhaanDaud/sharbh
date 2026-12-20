# Mem0 (`mem0ai/mem0`)

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** [mem0ai/mem0](https://github.com/mem0ai/mem0) | [Mem0 Docs](https://docs.mem0.ai)
* **Access & License:** Open-source core **`Apache-2.0`**; managed Mem0 Cloud platform **Proprietary** SaaS
* **Language / Stack:** **Python / TypeScript** SDKs + pluggable vector/graph stores (`Qdrant`, `Chroma`, `Neo4j`, SQLite/local) + LLM fact-extraction layer
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Mem0** (`mem0ai/mem0`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mem0ai/mem0` | SPDX `Apache-2.0` | release `ts-v3.3.1` | stars `70,742` | pushed `2026-12-16` | verified `2026-12-20` (`github-api`)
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

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `70,742` GitHub stars (`mem0ai/mem0`, release `ts-v3.3.1`, pushed `2026-12-16`).
* **Extraction token cost:** Running an LLM reconciliation call on every turn adds extra token spend and latency compared to local deterministic session indexing (`Unmeasured` exact overhead inside Sharbh CI).
* **Temporal reasoning accuracy:** Vendor benchmarks highlight accuracy gains on multi-session timeline benchmarks (`Unmeasured` independently in Sharbh harnesses).

---

## Security Posture, CVEs, and User Pain Points

* **Memory-poisoning / prompt-injection persistence:** If untrusted web/repo content enters Mem0 extraction without `TrustRank` tagging, poisoned instructions persist permanently across future sessions!
* **Secret/PII extraction leak:** Automated fact extractors can memorize pasted API keys, tokens, or personal data unless scrubbed prior to storage.
* **External DB & Python/TS stack:** Self-hosting adds Python/Node.js plus vector/graph DB daemons outside Sharbh's `<50 MB` pure-Rust daemon.
* **No `ChangeId` provenance:** Extracted prose facts drift silently from actual Git/Jujutsu commit states when branches revert or rebase.

---

## Architectural Trade-offs and Limitations

* **Non-Rust SDK footprint:** Unsuitable for embedding natively inside Sharbh's `MIT` pure-Rust `srxd`.
* **Cloud upsell split:** Managed UI, scale, and audit features sit behind proprietary Mem0 Cloud SaaS.
* **Probabilistic extraction drift:** Fact summarization can lose exact compiler flags, file paths, or error strings.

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
* [ADE Landscape Matrix](../landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

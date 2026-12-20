# Local Hybrid BM25 + Vector + RRF

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [SQLite FTS5](https://www.sqlite.org/fts5.html) | [quickwit-oss/tantivy](https://github.com/quickwit-oss/tantivy) | [asg017/sqlite-vec](https://github.com/asg017/sqlite-vec)
* **Access & License:** **MIT / Apache-2.0** (SQLite FTS5 Public Domain; `tantivy` `MIT`; `sqlite-vec` `MIT OR Apache-2.0`; `fastembed-rs` `Apache-2.0`)
* **Language / Stack:** **Rust** (`SQLite FTS5` or `tantivy` `0.27.x` lexical BM25 + `sqlite-vec` / `fastembed-rs` dense embeddings + Reciprocal Rank Fusion `k=60`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Local Hybrid BM25 + Vector + RRF (`k=60`)**
<!-- srx:research:start -->
* **Verified Snapshot:** composite `SQLite FTS5 / tantivy 0.27.x + sqlite-vec / fastembed-rs + RRF (k=60)` | SPDX `MIT / Apache-2.0 / Public Domain` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Library | Powers offline search commands (`srx search`, `srx index`) inside terminal workflows. |
| **TUI** | Library | Drives low-latency interactive fuzzy/semantic pickers inside Ratatui TUI. |
| **Desktop GUI** | Library | Embedded directly inside `srxd` powering instant `srx-ui` jump-to-symbol and doc search. |
| **IDE** | Library | Supplies compact AST-chunked context slices to `srx-agent` without external MCP servers. |
| **Web** | Partial | SQLite FTS5 and Tantivy segments can target `wasm32` selectively; embeddings remain native-first. |
| **Mobile** | Library | Zero-daemon SQLite FTS5 fits tight mobile RAM limits gracefully. |
| **Tablet** | Library | Same embedded SQLite FTS5 path. |
| **TV** | None | Headless indexing pipeline only. |

### Hidden Flags, Environment Variables, and Wrappers

* **RRF smoothing constant (`k=60`):** Fuses lexical rank $r_{bm25}(d)$ and vector rank $r_{vec}(d)$ via $1 / (60 + r_{bm25}) + 1 / (60 + r_{vec})$ without fragile score normalization or calibration datasets.
* **AST-aware chunking (`tree-sitter`, `MIT`):** Splits code strictly along function, struct, trait, and impl boundaries with file path, symbol name, and byte spans instead of blind fixed-line windows.
* **Zero-daemon single-file storage:** SQLite FTS5 + `sqlite-vec` keeps lexical and dense indexes inside one local WAL database with zero Qdrant, Chroma, or Postgres sidecar processes.
* **High-scale Tantivy tier:** Switches optional large monorepo indexes to pure-Rust `tantivy` (`0.27.x`) for inverted-index throughput and segment compression.

---

## Core Concepts and Technical Mechanisms

* **Lexical exact-match recall (BM25):** Catches exact identifiers, hex codes, error strings, crate names, and CLI flags that dense embeddings frequently blur.
* **Dense semantic recall (vectors):** Retrieves conceptually related functions, ADRs, and comments even when query wording diverges from symbol names.
* **Rank-invariant fusion (`RRF k=60`):** Combines disparate score scales robustly so top hits agreeing across both rankers float cleanly to the top.
* **Incremental branch-aware invalidation:** Re-chunks and re-embeds only changed `tree-sitter` spans keyed by content hash to avoid full-repo rebuilds.

```mermaid
flowchart LR
    Src["Source Files + Docs"] --> Chunk["tree-sitter AST Chunker"]
    Chunk --> Bm25["BM25 Index (SQLite FTS5 / Tantivy)"]
    Chunk --> Vec["Local Embeddings (fastembed-rs -> sqlite-vec)"]
    Query["Agent / User Query"] --> Bm25
    Query --> Vec
    Bm25 --> Rrf["Reciprocal Rank Fusion (k = 60)"]
    Vec --> Rrf
    Rrf --> Slice["Top-K Ranked Spans + Byte Offsets"]
```

---

## Empirical Metrics and Benchmarks

* **Sidecar savings:** Eliminates external vector database daemons (`Qdrant`, `Weaviate`, `Milvus`, `Chroma`), keeping idle index memory minimal inside `srxd`.
* **Hybrid recall vs. single-mode:** Standard IR literature (`Cormack et al.`) shows RRF `k=60` consistently beats standalone BM25 or standalone dense vector search on mixed code-plus-prose queries (`Unmeasured` exact Recall@10 inside Sharbh CI).
* **Embedding throughput:** Local `fastembed-rs` CPU/Metal throughput per 1,000 AST chunks remains `Unmeasured` until Checkpoint `0C` benchmarks.

---

## Security Posture, CVEs, and User Pain Points

* **Zero cloud embedding egress:** Computes vectors strictly on-device, keeping private codebases completely offline (`Airgap-Local` safe).
* **SQLite FTS5 query injection:** Raw user/agent query strings must be tokenized/escaped before passing to `MATCH` syntax to avoid parser errors or unexpected wildcard amplification.
* **Stale index hallucination:** Returning deleted or superseded symbols from lagging indexes wastes agent turns unless keyed to worktree tree OIDs or file hashes.
* **Memory spikes on bulk embedding:** Unbounded batch sizes during initial indexing compete with compilers unless throttled by the Resource Lease Broker.

---

## Architectural Trade-offs and Limitations

* **Brute-force vector ceiling:** Flat `sqlite-vec` scans slow down past hundreds of thousands of high-dimensional chunks unless partitioned by repo/branch or upgraded to approximate indexes.
* **Initial cold-index CPU cost:** Embedding a large monorepo on CPU takes noticeably longer than building BM25 alone; progressive lazy indexing mitigates UX lag.
* **English-weighted embedding models:** Default small local models require careful evaluation on non-English comments or domain abbreviations.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Combines exact-identifier precision (BM25) with conceptual recall (dense vectors) using simple, calibration-free `RRF k=60`.
* Runs 100% locally in a single SQLite file with zero external vector database daemons.

### How Sharbh Outperforms or Uses It

* **First-party `Foundation` facade (`srx-index` + `srx-memory`):** Wraps `SQLite FTS5` / `tantivy` and `sqlite-vec` / `fastembed-rs` behind a clean Rust `HybridSearch` trait with content-hash incremental updates (`ADR-0001`, `ADR-0002`, `ADR-0003`, `FF-IDX-001`).
* **AST + `SCIP` fusion:** Enriches RRF rankings with 1–2 hop `scip_edges` caller/impact graph context so agents receive both matching code spans and structural neighbors (`ADR-0005`, `ADR-0006`).
* **Resource-governed + airgapped:** Throttles local embedding batches under the Resource Lease Broker (`Batch` priority) with zero cloud API egress (`ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never ship a mandatory cloud embedding API or heavyweight external vector DB daemon for solo repos.
* Never chunk source files on blind fixed-line windows when `tree-sitter` AST spans preserve semantics cleanly.
* Never return stale unverified index chunks without checking worktree hash alignment.

---

## Primary Sources

* [SQLite FTS5 Documentation](https://www.sqlite.org/fts5.html)
* [quickwit-oss/tantivy Repository (`MIT`)](https://github.com/quickwit-oss/tantivy)
* [asg017/sqlite-vec Repository (`MIT OR Apache-2.0`)](https://github.com/asg017/sqlite-vec)
* [fastembed-rs Dossier](../fastembed-rs/README.md)

---

## Cross-References

* [fastembed-rs Dossier](../fastembed-rs/README.md)
* [Tree-sitter Dossier](../tree-sitter/README.md)
* [SCIP Dossier](../scip/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

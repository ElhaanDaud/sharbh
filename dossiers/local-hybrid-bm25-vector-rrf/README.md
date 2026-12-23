# Local Hybrid BM25 + Vector + RRF

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [SQLite FTS5](https://www.sqlite.org/fts5.html) | [quickwit-oss/tantivy](https://github.com/quickwit-oss/tantivy) | [asg017/sqlite-vec](https://github.com/asg017/sqlite-vec)
* **Access & License:** **MIT / Apache-2.0** (SQLite FTS5 Public Domain; `tantivy` `MIT`; `sqlite-vec` `MIT OR Apache-2.0`; `fastembed-rs` `Apache-2.0`)
* **Language / Stack:** **Rust** (`SQLite FTS5` or `tantivy` `0.27.x` lexical BM25 + `sqlite-vec` / `fastembed-rs` dense embeddings + Reciprocal Rank Fusion `k=60`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Local Hybrid BM25 + Vector + RRF (`k=60`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `quickwit-oss/tantivy` | SPDX `MIT` | release `0.26.1` | stars `16,615` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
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

* **Lexical BM25 via `SQLite FTS5`:** Indexes exact identifiers, hex codes, error strings, crate names, and CLI flags that dense vectors often blur.
* **Dense vectors via `fastembed-rs`:** Computes local ONNX embeddings for conceptually related functions, comments, and ADRs with zero cloud egress.
* **Embedded `sqlite-vec` storage:** Stores dense float vectors inside the same local SQLite `WAL` database as `FTS5` tables with zero external daemons.
* **Optional `tantivy` segment engine:** Switches `.srx/index.yaml` `lexical_backend` to pure-Rust `tantivy` (`0.27.x`) for high-throughput inverted indexes on large monorepos.
* **Calibration-free `RRF k=60` fusion:** Combines lexical rank and vector rank via `1/(60+r_bm25) + 1/(60+r_vec)` without fragile score normalization.
* **AST segmentation with `tree-sitter`:** Splits source code along function, `struct`, `trait`, and `impl` boundaries with file path, symbol name, and byte offsets.
* **Structural `scip_edges` expansion:** Enriches top-K `RRF` spans inside `srx-index` with 1-hop to 2-hop `SCIP` caller and impact neighbors.
* **Content-hash incremental invalidation:** Keys AST chunks to file content hashes and worktree tree `OID` values so edits invalidate only changed spans.
* **Safe `FTS5` `MATCH` sanitization:** Tokenizes and escapes raw user or agent terms before `MATCH` queries to block wildcard amplification and syntax errors.
* **Unified `HybridSearch` trait:** Abstracts `SQLite FTS5`, `tantivy`, `sqlite-vec`, and `fastembed-rs` behind one Rust interface in `srx-index` and `srx-memory`.
* **Governed `ResourceLeaseBroker` batches:** Runs bulk background vector generation under `Batch` priority inside `srxd` so compilers keep foreground CPU and RAM headroom.
* **Offline `srx search` workflow:** Serves `srx search` and `srx index` queries locally in `AirgapLocal` mode with progressive `FTS5` results during cold scans.

```mermaid
flowchart LR
    Src["Source Files + Docs"] --> Chunk["tree-sitter AST Chunker"]
    Chunk --> Bm25["BM25 Index (SQLite FTS5 / Tantivy)"]
    Chunk --> Vec["Local Embeddings (fastembed-rs to sqlite-vec)"]
    Query["Agent / User Query"] --> Bm25
    Query --> Vec
    Bm25 --> Rrf["Reciprocal Rank Fusion (k = 60)"]
    Vec --> Rrf
    Rrf --> Slice["Top-K Ranked Spans + Byte Offsets"]
```

---

## Release Notes and Feature Evolution

* **Composite stack (`SQLite FTS5` / `tantivy 0.27.x` + `sqlite-vec` / `fastembed-rs` + `RRF k=60`, verified `2026-12-20`):** Combines permissive `MIT`, `Apache-2.0`, and Public Domain Rust/C components with zero external DB daemons.
* **AST-aware chunking (`tree-sitter`):** Splits code along function, struct, trait, and impl spans with file path, symbol name, and byte offsets.
* **Single-file WAL durability:** Keeps lexical `FTS5` and dense `sqlite-vec` tables inside one local SQLite file instead of running Qdrant, Chroma, or Weaviate.
* **Optional Tantivy tier:** Scales large monorepos onto pure-Rust `tantivy 0.27.x` segments when flat `sqlite-vec` scans hit latency limits.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| RRF smoothing constant (`k=60`) | Ranker | Computes `1/(60+r_bm25) + 1/(60+r_vec)` | Fixed default in `HybridSearch` (`srx-index`) |
| Chunker boundary (`tree-sitter`) | Indexer | Chunks by AST symbol with byte offsets | Replaces fixed-line sliding windows |
| `FTS5` query escaping | Query parser | Tokenizes raw user/agent terms before `MATCH` | Blocks `FTS5` syntax/wildcard injection |
| `Batch` lease priority | Resource policy | Throttles bulk embedding jobs under load | Controlled by `ResourceLeaseBroker` |
| Backend switch (`FTS5` vs. `tantivy`) | Scale config | SQLite `FTS5` default; `tantivy` optional | `.srx/index.yaml` `lexical_backend` |

---

## Developer Workflow Analysis

1. **Zero-daemon onboarding:** Opening a repo builds incremental `FTS5` + AST chunks inside one local SQLite WAL file with zero Docker containers.
2. **Exact + semantic fusion:** Queries combine exact identifier matches (BM25) with conceptual matches (vectors) via calibration-free `RRF k=60`.
3. **Structural graph boost:** `srx-index` enriches top-K RRF spans with 1–2 hop `scip_edges` caller/impact neighbors for `srx-agent`.
4. **Freshness-checked hits:** Worktree content hashes invalidate stale chunks automatically so deleted symbols never haunt agent context.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero external vector DB daemon; `MIT`/`Apache-2.0`/Public Domain stack; AST-aware `tree-sitter` chunking; calibration-free `RRF k=60`; `100%` offline `AirgapLocal` privacy. |
| **Weaknesses** | Flat `sqlite-vec` slows at hundreds of thousands of high-dim chunks; CPU cold embedding slower than BM25 alone; small English-weighted models need tuning for jargon. |
| **Opportunities** | Fuses lexical, dense, and `SCIP` 1–2 hop caller context inside `srx-index` and `srx-memory` with minimal idle RAM. |
| **Threats** | `FTS5` `MATCH` syntax/wildcard injection on raw queries; stale chunk hallucinations when indexes lag edits; bulk embed RAM spikes competing with compilers. |

### Strategic Takeaways

* **SO:** Wrap `SQLite FTS5`/`tantivy` + `sqlite-vec`/`fastembed-rs` behind `HybridSearch` (`ADR-0001`, `ADR-0002`, `ADR-0003`, `FF-IDX-001`).
* **WO:** Serve `FTS5` immediately during progressive background embedding so cold repos stay usable instantly.
* **ST:** Sanitize all `FTS5` `MATCH` inputs, key chunks to content hashes, and throttle bulk batches under `ResourceLeaseBroker` (`ADR-0004`, `ADR-0007`).
* **WT:** Never require Qdrant, Chroma, Milvus, or cloud embedding APIs for solo repositories.

---

## Competitive Positioning and TCO

| Dimension | Local Hybrid (`FTS5`+`vec`+`RRF`) | Alternatives (`Qdrant`/`Weaviate`, Cloud Embeddings, `grep`-only) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`MIT`/`Apache-2.0`/PD) | Cloud embeddings bill per token; DBs add ops cost | Zero fee; single SQLite file |
| **Idle Footprint** | Minimal SQLite WAL inside `srxd` | Vector DB sidecars burn hundreds of MiB+ | Zero external daemons |
| **Offline / Air-Gap** | `100%` offline local inference | Cloud APIs fail offline | `AirgapLocal` default |
| **Extensibility** | AST chunks + `RRF k=60` + `SCIP` edges | `grep` misses semantics; vec-only blurs IDs | `FTS5` + vectors + `SCIP` |
| **Governance / License** | `MIT` / `Apache-2.0` / Public Domain | Cloud SaaS data retention | `MIT` core + hash-keyed index |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Solo Developer** | Search symbols and concepts with zero setup | Running Qdrant/Docker just for code search | Zero; single SQLite file | Progressive local hybrid index |
| **Agent Context Builder** | Fetch exact identifiers plus conceptual docs | Dense-only blurs hex codes/flags | Low behind `HybridSearch` trait | `RRF k=60` + `scip_edges` |
| **Air-Gapped Team** | Keep proprietary source off cloud embedders | SaaS RAG uploads repo slices | Zero; rebuilds via content hash | On-device `fastembed-rs` + `FTS5` |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Stale deleted symbols returned as active code | Worktree content-hash / tree OID checks | Brief lag during active bulk write |
| **Tampering** | Raw agent query injects `FTS5` `MATCH` syntax | Tokenize and escape every query term | Subtle edge case in custom tokenizer |
| **Repudiation** | Unrecorded index model changes alter rankings | Record chunker/model hash in DB header | Manual DB edits outside `srx-index` |
| **Information Disclosure** | Source chunks uploaded to cloud embeddings | Strictly local compute; zero egress | Local SQLite file permissions |
| **Denial of Service** | Bulk embedding starves CPU/RAM during builds | `Batch` lease priority + chunk caps | Slow first embed on huge repos |
| **Elevation of Privilege** | Indexer reads untrusted symlinks outside repo | Canonicalized path check inside repo root | Kernel symlink race if unsandboxed |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`FTS5` syntax error on raw query** | Low | High | One search query fails | Escaper unit/fuzz tests | Strip operators; retry literal match |
| **Flat `sqlite-vec` slows on huge repo** | Medium | Medium | High search tail latency | Latency threshold alert | Partition by repo or switch to `tantivy` |
| **Stale chunks mislead agent edit** | Medium | Medium | Wasted agent turn | Content-hash verification | Re-chunk changed file immediately |
| **Bulk embed competes with `cargo`** | Medium | Medium | Slow compile times | `ResourceLeaseBroker` load check | Yield `Batch` worker until idle |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo developers, agent context architects, and air-gapped engineering teams needing exact identifier plus semantic code search without Docker vector DBs. |
| **Positioning & Messaging** | Combines Public Domain `SQLite FTS5`, `MIT` `tantivy`, `MIT OR Apache-2.0` `sqlite-vec`, and `Apache-2.0` `fastembed-rs` via calibration-free `RRF k=60` into zero-daemon local search. |
| **Distribution & Acquisition Channels** | Adopts through `crates.io` and GitHub (`quickwit-oss/tantivy` `16,615` stars at `0.26.1`, `asg017/sqlite-vec`, SQLite `FTS5`), plus IR literature (`Cormack et al.`) proving `RRF k=60`. |
| **Pricing, Packaging & Monetization** | All constituent crates and SQLite `FTS5` ship at `$0` under permissive `MIT`, `Apache-2.0`, or Public Domain licenses, eliminating cloud embedding bills and SaaS vector DB fees. |
| **Sales Motion & Adoption Loop** | Workspace opens with immediate `SQLite FTS5` lexical recall while background `fastembed-rs` + `tree-sitter` AST chunking populates `sqlite-vec` inside one single-file WAL DB. |
| **Ecosystem, Partnerships & Moats** | Zero external daemon requirements (`Qdrant`, `Chroma`, `Milvus`, `Postgres`), `AirgapLocal` privacy, and optional `tantivy` `0.27.x` monorepo scaling create strong architectural durability. |
| **Retention, Expansion & Risks** | Flat `sqlite-vec` scans slow at huge scale, bulk CPU embeddings compete with `cargo`, and raw `MATCH` strings risk `FTS5` syntax errors unless escaped (`Undisclosed` retention). |

### Sharbh Counter-GTM Playbook

* Wrap `SQLite FTS5`, `tantivy`, `sqlite-vec`, and `fastembed-rs` behind Sharbh's first-party `HybridSearch` trait inside `srx-index` and `srx-memory` (`ADR-0003`, `FF-IDX-001`), honoring permissive attribution.
* Hedge scale risks by defaulting to hash-keyed SQLite WAL storage and switching large monorepos to `tantivy` via `.srx/index.yaml`. Escape `FTS5` `MATCH` inputs, and throttle cold embeds under `ResourceLeaseBroker` `Batch` leases (`ADR-0004`).
* Explain the clean wrapper boundary: Sharbh avoids forking commoditized BM25 or vector stores and differentiates on `tree-sitter` AST chunking, `scip_edges` 1-2 hop graph fusion, and zero-egress `AirgapLocal` indexing.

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

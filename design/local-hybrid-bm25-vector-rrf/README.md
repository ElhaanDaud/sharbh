# Local Hybrid BM25 + Vector + RRF

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [SQLite FTS5](https://www.sqlite.org/fts5.html)
* **Access & License:** **MIT / Apache-2.0**
* **Language / Stack:** SQLite FTS5 (or `tantivy 0.27.x`) + `sqlite-vec` / `fastembed-rs`
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Local Hybrid BM25 + Vector + RRF (`k=60`)**

---

## Core Concepts & Technical Mechanisms

This retrieval pipeline combines lexical exact-match search and dense semantic search locally without external vector databases or cloud embedding APIs:

1. **AST-aware chunking (`tree-sitter`, `MIT`):** Splits source files along syntactic boundaries (functions, structs, traits, classes) carrying file path, symbol name, and byte/line metadata instead of blind fixed-line windows.
2. **Lexical BM25 index:** Matches exact identifiers, error codes, hex constants, and API names using **SQLite FTS5** (public domain, bundled via `rusqlite`) by default, or optionally **`tantivy 0.27.x`** (`MIT`) if ADR benchmarks justify a separate inverted-index engine.
3. **Dense vector KNN (`sqlite-vec` + `fastembed-rs`):** Generates embeddings locally via `fastembed-rs` (`v4.x`, `Apache-2.0`; `v3.x` `MIT`) backed by shared `ort` (`2.0.0-rc.12+`) without Python, and stores vectors in `sqlite-vec` (`MIT OR Apache-2.0`, `vec0` virtual tables; `v0.1.9` stable / `v0.1.10-alpha.x`). Brute-force SIMD scan handles typical local repo scales (`<100k` chunks) fast; IVF/DiskANN indexing remains evolving in alpha.
4. **Reciprocal Rank Fusion (`RRF`, `k=60`):** Merges ranked lists using `score = sum(1 / (k + rank))`, eliminating fragile score-scale calibration between BM25 term weights and cosine similarity distances.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Runs inside the lazy `srx-index` owning `srx-index.db` (single-writer SQLite partition, keeping `srxd` `<50 MB` idle RSS).
* **Licensing & supply-chain posture:** Permissive components (`MIT`, `Apache-2.0`, public-domain FTS5). Track `sqlite-vec` C source and `onnxruntime` / downloaded embedding weights under Section 17.2 non-Cargo SBOM gates.
* **`tantivy` `SIGBUS` hazard:** `tantivy` relies on `unsafe mmap` segments; deleting or truncating active index files from another process triggers `SIGBUS` crashes. Using SQLite FTS5 by default avoids `mmap` crash exposure and extra disk segment overhead.
* **`sqlite-vec` alpha churn:** `0.1.10-alpha` warns of breaking storage-layout changes, so vector tables must remain rebuildable derived caches rather than authoritative storage.
* **Local embedding latency:** Model downloads and CPU/GPU inference add initial indexing overhead on laptops, arbitrated via the Resource Lease Broker.
* **Verdict rationale:** Default FTS5 inside `srx-index` (ADR vs `tantivy` `mmap` `SIGBUS` isolation); re-evaluate `sqlite-vec` past `0.1.10-alpha`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure semantic search misses exact symbol names, stack-trace strings, and flags; pure BM25 misses conceptual queries. Combining both with `k=60` RRF improves recall across both failure modes without tuning cross-metric weights.
* Runs 100% locally and offline inside `srx-index.db` with zero Python sidecars or hosted vector SaaS subscriptions.

### How Sharbh Outperforms or Uses It
* **Default SQLite FTS5 + rebuildable `sqlite-vec`:** Isolates indexing inside `srx-index` (`<30 MB` idle RSS) using `srx-index.db` separately from `srx-kernel.db`, `srx-audit.db`, and `srx-oracle.db`. Keeps `tantivy` behind an ADR gate until benchmarks outweigh `unsafe mmap` `SIGBUS` isolation costs.
* **Shared ONNX adapter (`ort`):** Reuses a single pinned `srx-onnx` version across `fastembed-rs` and voice models so workers do not duplicate conflicting `onnxruntime` binaries.
* **Code-aware tokenization & provenance:** Splits camelCase/snake_case/punctuation identifiers for BM25 precision, tags every indexed chunk with worktree/commit/hash metadata, and enforces `TrustRank × ActionRisk` non-amplification when retrieved snippets enter agent context.
* **Clean-room persistent memory fusion:** Complements code chunks with structured session/knowledge-graph records (inspired by `vkb`/Beads) that carry file/commit invalidation rules so stale memories drop automatically as code evolves.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No Python/FAISS/Chroma daemon sprawl:** Everything executes in native Rust + embedded SQLite/C inside a single lazy worker.
* **No non-rebuildable alpha vector lock-in:** Treats `sqlite-vec` tables strictly as disposable derived indexes; schema upgrades trigger safe re-indexing rather than corrupting user data.
* **No unauthenticated memory poisoning:** Untrusted repo files or external snippets retrieved via hybrid search never elevate agent permissions.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A, Section 17.1, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

# ADR-0003: Local Search Backend

* **Status:** Accepted
* **Date:** 2026-12-19
* **Scope:** `ade-index-worker` storage and crash contract (`ade-index.db`)

## Context

Sharbh needs hybrid local search combining exact identifier BM25 lookup, vector similarity, and `SCIP` symbol graphs. It must run inside disposable `ade-index-worker` (`<30 MB` idle RSS) with safe crash recovery.

Two local backends qualify: bundled SQLite FTS5 and `tantivy 0.27.x`.

## Decision

Sharbh adopts **bundled SQLite FTS5** inside rebuildable `ade-index.db` behind an internal `SearchIndex` trait.

`ade-index-worker` fuses FTS5 BM25 results with `sqlite-vec` / `fastembed-rs` embeddings via Reciprocal Rank Fusion (`k=60`). It stamps `index_schema_version` and `sqlite-vec` version metadata so upgrades drop and rebuild `ade-index.db` cleanly.

## Consequences

### Positive

* Zero `unsafe mmap` code eliminates `SIGBUS` crashes when external tools delete or truncate index files.
* One SQLite file (`ade-index.db`) simplifies backup, WAL recovery, and single-writer ownership.
* Keeps `ade-index-worker` under `<30 MB` idle RSS with zero extra file-descriptor pools.
* Deterministic `adebench` tests validate recall, updates, temporal ordering, and abstention directly against SQLite.

### Trade-offs and Mitigations

* SQLite FTS5 trails `tantivy` on multi-million-file regex or faceted queries. Large enterprise mirrors may invoke optional external `Zoekt` (`Interop`).
* `sqlite-vec 0.1.10-alpha` can change storage layouts between versions. The rebuildable stamp rule isolates breaking changes from durable data.
* Full re-indexing after large branch switches uses extra CPU. Incremental Merkle hashing limits re-parses to changed files.

## First-Party Library and Fork Path

If FTS5 or `sqlite-vec` fails latency or format-stability requirements, Sharbh will build a safe pure-Rust `ade-search-index` crate. That crate combines trigram lexical search and quantized vectors with zero `unsafe mmap` `SIGBUS` risk, inspired clean-room by `Apache-2.0` `Zoekt` and SQLite FTS5. Sharbh may also isolate `tantivy` inside a dedicated crash-disposable child process.

## Future Enhancements

* Add Merkle SHA-256 incremental file hashing to skip unchanged directory subtrees.
* Tune adaptive RRF (`k=60`) rank weights fused with `SCIP` PageRank call graphs.
* Adopt quantized on-disk HNSW or IVF vectors once `sqlite-vec` reaches stable layouts.
* Route multi-repo enterprise mirror queries transparently to optional external `Zoekt` daemons.

## Alternatives Rejected

* **`tantivy 0.27.x` (`MIT`):** Uses `unsafe mmap`, which exposes processes to `SIGBUS` faults on truncated or deleted files and adds a second storage engine.

## Exit Trigger

Re-open this decision for `ade-search-index` or an isolated `tantivy` worker if FTS5 p95 query latency exceeds `50 ms` on a verified 1-million-file monorepo benchmark.

## Cross-References

* [ADR Index](./README.md)
* [`adebench` Memory Dossier](../adebench-memory/README.md)
* [Memory and Indexing Brief](../../research/05-agent-memory-and-code-indexing.md)
* [ADE Landscape Matrix](../ade_landscape_matrix.md)

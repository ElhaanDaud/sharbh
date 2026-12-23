# Tantivy

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [quickwit-oss/tantivy](https://github.com/quickwit-oss/tantivy) *(transferred from `tantivy-search/tantivy`)*
* **Access & License:** Open-source, **MIT** (`Cargo.toml`, `LICENSE`)
* **Language / Stack:** **Rust** (`edition = "2021"`, MSRV `1.91`) full-text search engine library inspired by Apache Lucene (`Cargo.toml`, `tantivy-fst`, `bitpacking`, `memmap2`, `frostem`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Tantivy** (`quickwit-oss/tantivy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `quickwit-oss/tantivy` | SPDX `MIT` | release `0.26.1` | stars `16,620` | pushed `2026-12-22` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Embedded Rust library crate; companion CLI tooling ships separately (for example `tantivy-cli`). |
| **TUI** | None | Library crate consumed by indexers, ADEs, and search servers. |
| **Desktop GUI** | None | Embedded Rust library. |
| **IDE** | Partial | Embeddable directly inside pure-Rust IDEs and code search engines. |
| **Web** | Partial | Usable behind HTTP search servers such as Quickwit or embedded apps. |
| **Mobile** | Partial | Compiles as a pure-Rust library across mobile targets where `mmap` or directory adapters apply. |
| **Tablet** | Partial | Same embedded Rust library support. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transfer lineage:** Formerly hosted at `tantivy-search/tantivy` (live GitHub transfer redirects to `quickwit-oss/tantivy`).
* **Optional feature gates (`Cargo.toml`):** Separates `memmap2`, `lz4_flex`, `zstd`, `tempfile`, `fs4`, and `frostem` stemming as optional dependencies so embedders trim binary size.
* **Multilingual stemming (`frostem`):** Bundles `17` language stemmers behind `frostem` (`arabic`, `danish`, `dutch`, `english`, `finnish`, `french`, `german`, `greek`, `hungarian`, `italian`, `norwegian`, `portuguese`, `romanian`, `russian`, `spanish`, `swedish`, `tamil`, `turkish`).
* **Dev vs release version:** Latest tagged release is `0.26.1` (`2026-05-10`), while `main` tracks `0.28.0-dev` with `rust-version = "1.91"`.

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust Lucene-style inverted index:** Delivers fast tokenized full-text search, phrase queries, and columnar fast fields without JVM overhead (`Cargo.toml`).
* **Compact FST and SIMD bitpacking:** Combines `tantivy-fst` (`0.5`), `bitpacking` (`bitpacker4x`), and `levenshtein_automata` (`0.2.1`) for fuzzy matching and compressed postings.
* **Fast regex and literal acceleration:** Integrates `aho-corasick` (`1.0`) and `regex` (`1.5.5`, `default-features = false`, `std`, `unicode`).
* **Memory-mapped and compressed segments:** Optional `memmap2` (`0.9.0`), `lz4_flex` (`0.14`), and `zstd` (`0.14`) backends balance cold-start RSS against query latency.
* **File-lock safety and concurrency:** Uses optional `fs4` (`0.13.1`), `crossbeam-channel` (`0.5.4`), and `oneshot` (`0.1.13`) for multi-threaded index writers.
* **Why Sharbh uses it as Foundation:** Sharbh wraps `tantivy` (`MIT`, zero copyleft, zero JVM) behind a first-party `srx-index` trait so local code, doc, and audit search stays fast, offline, and clean-room `MIT` compatible (`AGENTS.md` Section 2).

```mermaid
flowchart LR
    Repo["Target Worktree (Code + Docs)"] --> Trait["srx-index Trait (First-Party MIT)"]
    Trait --> Tantivy["tantivy 0.26.1 (Foundation Crate)"]
    Tantivy --> Seg["FST + bitpacker4x + memmap2 Segments"]
    Seg --> Hits["Ranked Local Search Results"]
```

---

## Release Notes and Feature Evolution

* **`0.26.1` (`2026-05-10`, pushed `2026-12-22`, `16,620` stars, `MIT`):** Latest stable crates.io release; `main` branch advances toward `0.28.0-dev` with MSRV `1.91`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Crate manifest (`Cargo.toml`):** `name = "tantivy"`, `version = "0.28.0-dev"`, `license = "MIT"`, `edition = "2021"`, `rust-version = "1.91"`.
* **Core dependencies:** `aho-corasick`, `base64`, `bitpacking`, `byteorder`, `census`, `crc32fast`, `crossbeam-channel`, `downcast-rs`, `frostem`, `fs4`, `levenshtein_automata`, `lz4_flex`, `memmap2`, `once_cell`, `oneshot`, `regex`, `rustc-hash`, `serde`, `serde_json`, `tantivy-fst`, `tempfile`, `uuid`, and `zstd`.
* **Feature minimization:** Disable unused `frostem` locales inside `srx-index` to keep ADE binaries lean.

---

## Developer Workflow Analysis

1. **Wrap behind `srx-index` trait:** Isolate `tantivy` types behind a first-party Sharbh trait per `AGENTS.md` Section 2.
2. **Select lean features:** Enable only required compression (`lz4_flex` or `zstd`) and tokenizer backends; keep unused stemmers off.
3. **Index per CoW worktree:** Store segment directories inside isolated `.srx/` cache paths protected by `fs4` locks.
4. **Query offline safely:** Serve fuzzy and full-text agent lookups locally with zero external network or telemetry.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `16,620` stars on `quickwit-oss/tantivy` (`MIT`), release `0.26.1` (`main` at `0.28.0-dev`).
* **Query latency benchmarks:** Repo excludes `benches/*.json` from crates.io packages; `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **`memmap2` file-truncation risk:** Mapping mutable index segments with `memmap2` causes undefined behavior if an external process truncates the file; keep indexes under owned `.srx/` locks (`fs4`).
* **Index disk growth:** Uncompacted segments consume extra disk until merge policies reclaim deleted docs.
* **Pre-`1.0` format changes:** Upgrading across minor versions (`0.26` -> `0.28`) can require re-indexing local segment directories.
* **User pain points:** Steep schema/tokenizer API learning curve relative to turnkey HTTP search servers; no built-in vector/HNSW engine in core.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license (`16,620` stars), pure-Rust Lucene-grade inverted index, SIMD `bitpacking`, `tantivy-fst`, optional `memmap2`/`zstd`/`lz4_flex`, and zero JVM overhead.
* **Weaknesses:** Pre-`1.0` (`0.26.1` / `0.28.0-dev`) segment-format upgrades require rebuilds; `memmap2` needs careful ownership; keyword/BM25 focused rather than native HNSW vectors.
* **Opportunities:** Gives `srx-index` an embedded, zero-daemon `MIT` full-text engine replacing heavy external search servers (`meilisearch`, `weaviate`).
* **Threats:** On-disk index size and format churn require wrapping behind a clean trait so upgrades stay localized.

---

## Competitive Positioning and TCO

| Dimension | Tantivy (`0.26.1`) | Sharbh `srx-index` (`Foundation` Wrapper) |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime | Embedded Rust library | Pure-Rust ADE daemon/CLI |
| External daemon | None required | Zero daemon required |
| Compression | `lz4_flex` / `zstd` / `bitpacker4x` | Trait-selectable segment store |
| `mmap` isolation | Caller-managed (`fs4`) | Worktree-owned `.srx/` cache |
| Vector pairing | Keyword/BM25 core | Paired with Sharbh retrieval layer |

* **Operational TCO:** Embedding `tantivy` removes HTTP daemon orchestration, Docker stacks, and `BSL-1.1` legal audits (`meilisearch`, `surrealdb`) in one `MIT` crate.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ADE engineer:** Wants fast, embedded `MIT` full-text and fuzzy code/doc search inside a pure-Rust binary.
* **Platform operator:** Wants predictable disk usage and safe `fs4`-locked segments with zero JVM or external server ops.
* **Search team:** Wants Lucene-grade BM25 ranking and `frostem` tokenization without copyleft or source-available licenses.
* **Switching costs:** Low inside Sharbh because `srx-index` wraps `tantivy` behind a first-party trait and rebuildable local caches.

---

## STRIDE Threat Model

| Category | Risk in Tantivy (`0.26.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Untrusted repo supplies tampered index dir | Never open prebuilt index dirs from repo root |
| **Tampering** | External process truncates `memmap2` file | Lock `.srx/` cache with `fs4`; rebuild on hash mismatch |
| **Repudiation** | Stale index omits recent edits | Track index generation + git SHA in `srx-audit.db` |
| **Information Disclosure** | Shared index leaks across worktrees | Isolate index segments strictly per worktree |
| **Denial of Service** | Pathological regex or huge file stalls writer | Cap indexed file size, memory, and regex limits |
| **Elevation of Privilege** | Unsafe `mmap` UB from corrupt segment | Validate segment checksums (`crc32fast`) before open |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Segment format changes on `0.26`->`0.28` | Index open error | Low | Version header check | Rebuild disposable `.srx/` cache automatically |
| External truncation of `memmap2` segment | Process crash / UB | High | `fs4` lock + owner perms | Restrict write perms and use owned temp dir |
| Unbounded file ingested during indexing | Disk/RAM spike | Medium | Size threshold check | Skip binary/oversized files per ignore rules |
| Unused `frostem` locales inflate binary | Larger artifact | Low | Binary size gate | Disable unneeded stemmer features by default |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust systems engineers, database builders, and distributed search teams embedding fast Lucene-style full-text indexing without a JVM. |
| **Positioning & Messaging** | Markets a pure-Rust full-text search engine library (`quickwit-oss/tantivy`, `0.26.1`) delivering inverted indexes, `tantivy-fst`, and SIMD `bitpacking` under `MIT`. |
| **Distribution & Acquisition Channels** | Distributed via crates.io (`tantivy`), `docs.rs/tantivy`, and `quickwit-oss/tantivy` (`16,620` stars, `MIT`). |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source crate (`$0`). Commercial revenue tied to Quickwit / downstream cloud adopters is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer-led crate adoption via `cargo add tantivy` progressing into production search engines and embedded desktop/CLI tools. |
| **Ecosystem, Partnerships & Moats** | Deep Rust ecosystem adoption, `tantivy-fst` reuse, modular compression (`lz4_flex`/`zstd`), and zero-JVM embedding simplicity. |
| **Retention, Expansion & Risks** | Pre-`1.0` index format upgrades (`0.26` -> `0.28`), `memmap2` operational care, and lack of built-in vector HNSW require companion layers. |

### Sharbh Counter-GTM Playbook

* **Foundation reuse positioning:** Adopt `tantivy` directly as a `Foundation` crate (`MIT`) behind Sharbh's first-party `srx-index` trait instead of rewriting inverted indexes from scratch.
* **Zero-lock-in land-and-expand path:** Ship rebuildable per-worktree `.srx/` segment caches with zero JVM, zero Docker, and zero external search daemon required.
* **Boundary messaging:** Wrap `tantivy` cleanly, restrict `memmap2` ownership strictly to Sharbh-owned directories, and disable unused `frostem` features to keep binaries lean (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Tantivy Effective Today

* Provides the reference `MIT` pure-Rust full-text search library (`16,620` stars, `0.26.1`) combining `tantivy-fst`, `bitpacker4x`, `aho-corasick`, `levenshtein_automata`, and optional `memmap2`/`zstd`/`lz4_flex` compression with zero JVM.

### How Sharbh Outperforms or Uses It

* **First-party `Foundation` crate:** Wraps `tantivy` behind Sharbh's `srx-index` trait for local BM25/fuzzy search across code, docs, and audit logs.
* **Hardened `memmap2` hygiene:** Keeps index segments strictly inside owned, `fs4`-locked `.srx/` directories and never opens untrusted prebuilt repo indexes.
* **Lean feature profile:** Enables only required codecs and stemmers so ADE binaries stay compact.

### Structural Weaknesses Sharbh Refuses to Inherit

* Allowing external processes to mutate or truncate memory-mapped index files.
* Forcing users to run a separate HTTP search daemon (`meilisearch`, `weaviate`) for local workspace indexing.
* Coupling upper ADE layers directly to pre-`1.0` `tantivy` concrete types.

---

## Primary Sources

* [quickwit-oss/tantivy Repository (MIT)](https://github.com/quickwit-oss/tantivy)
* [Tantivy Crate Docs](https://docs.rs/tantivy/)
* [Tantivy `Cargo.toml`](https://github.com/quickwit-oss/tantivy/blob/main/Cargo.toml)

---

## Cross-References

* [ripgrep Dossier](../ripgrep/README.md)
* [Meilisearch Dossier](../meilisearch/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

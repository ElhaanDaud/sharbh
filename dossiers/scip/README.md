# SCIP (`scip-code/scip`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [scip-code/scip](https://github.com/scip-code/scip) *(moved from `sourcegraph/scip`)* | [scip-code.org](https://scip-code.org)
* **Access & License:** Open-source, **Apache-2.0** (governed by Core Steering Committee incl. Sourcegraph, Meta, Uber)
* **Language / Stack:** **Protocol Buffers (`scip.proto`)** schema + **Go** `scip` CLI + multi-language indexers (`rust-analyzer`, `scip-typescript`, `scip-python`, `scip-java`, `scip-clang`)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `scip-code/scip` | SPDX `Apache-2.0` | release `v0.10.0` | stars `939` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `scip` CLI lints indexes, converts legacy LSIF -> SCIP, and runs CI snapshot tests. |
| **TUI** | None | Data format and CI indexing protocol. |
| **Desktop GUI** | None | Consumed by IDEs, code search hosts, and Sharbh `srx-index`. |
| **IDE** | Full (Indirect) | Powers precise jump-to-definition, find-references, and find-implementations without running live compilers. |
| **Web** | Full (Indirect) | Feeds Sourcegraph, Glean, and browser code-review navigation UIs. |
| **Mobile** | None | Protocol schema only. |
| **Tablet** | None | Protocol schema only. |
| **TV** | None | Protocol schema only. |

### Hidden Flags, Environment Variables, and Wrappers

* **SEP governance:** Schema evolutions flow through public **SCIP Enhancement Proposals (SEPs)** overseen by a multi-company Core Steering Committee.
* **LSIF converter:** `scip convert` translates legacy verbose LSIF JSON dumps into compact binary `index.scip` protobuf artifacts.
* **Rust emission:** `rust-analyzer scip .` generates native SCIP indexes directly from typed HIR/chalk compiler analysis.

---

## Core Concepts and Technical Mechanisms

* **Document/Symbol-centric Protobuf schema (`scip.proto`):** Replaces LSIF's sprawling vertex/edge JSON graph with strongly typed binary records grouped cleanly by document, occurrences, definitions, references, and symbol relationships.
* **Human-readable canonical symbol IDs:** Encodes manager, package, version, and descriptor path deterministically (for example `rust-analyzer cargo srx-proto 0.0.1 ...`), enabling cross-repo references with zero central ID server.
* **Language-agnostic compiler fidelity:** External indexers (`rust-analyzer`, `scip-typescript`, `scip-python`, `scip-java`, `scip-clang`) emit identical `index.scip` files, separating indexing compute from query serving.
* **Incremental compatibility:** File-scoped documents map cleanly onto content-hashed Merkle trees so unchanged subtrees skip re-ingestion.
* **Snapshot test harness:** `scip snapshot` annotates source files inline with symbol definitions/references to verify indexer accuracy in CI.

```mermaid
flowchart LR
    Ra["rust-analyzer / scip-ts / scip-py / scip-clang"] --> Proto["index.scip (scip.proto Binary)"]
    Lsif["Legacy LSIF JSON"] --> Conv["scip convert"]
    Conv --> Proto
    Proto --> Db["srx-index.db (SQLite Symbol Graph + FTS5)"]
    Db --> Nav["Go-to-Def / References / Agent Context"]
```

---

## Empirical Metrics and Benchmarks

* **Payload size vs. LSIF:** Sourcegraph benchmarks report SCIP indexes are **`~8x` smaller** on average than equivalent LSIF JSON graph dumps.
* **Ingestion speed vs. LSIF:** **`~3x` faster** to parse, load, and index into backend stores (for example Glean or SQLite).
* **Adoption:** `939` GitHub stars (`scip-code/scip`, `v0.10.0`, pushed `2026-12-20`); cross-company governance (Sourcegraph, Meta, Uber).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Static binary schema format; zero runtime code execution inside `.scip` files. *Risk:* Running language indexers (for example `cargo`/`npm`/`tsc` build scripts) inside untrusted repos executes build code — run indexers inside `srx-sandbox`.
* **CVEs and advisories:** No critical NVD CVE disclosed for `scip-code/scip` as of `2026-12-20`. Enforce bounded protobuf decode sizes when ingesting external `.scip` artifacts.
* **CI indexer latency (pain point):** Generating full-precision SCIP indexes requires invoking full language compilers (`rust-analyzer`, `tsc`, `javac`), making CI runs heavier than syntax-only `tree-sitter` scans.
* **Version skew (pain point):** Fast-moving `scip-code/scip` minor releases require schema-compatibility guards across heterogeneous language indexers.

---

## Architectural Trade-offs and Limitations

* **Batch/static vs. live typing:** Excels at cross-repo/background symbol precision; live unsaved buffer diagnostics still require `LSP 3.18` + `tree-sitter`.
* **Compiler-heavy indexing:** External indexers demand language toolchains installed and sandboxed inside the workspace environment.
* **No code-body search:** Complements rather than replaces trigram/FTS5/BM25/vector search (`srx-index.db` / `Zoekt`).
* **External protobuf dependency:** Decode using minimal pure-Rust protobuf parsing (`prost` / manual wire checks) inside `srx-index` to keep dependencies tight.

---

## How Sharbh Surpasses or Uses This

### What Makes SCIP Effective Today

* `~8x` smaller and `~3x` faster than legacy LSIF, backed by open multi-company `Apache-2.0` governance (`scip-code/scip`) and broad compiler indexer coverage (`rust-analyzer`, `scip-typescript`, `scip-python`, `scip-clang`).
* Canonical deterministic symbol strings eliminate central symbol registries across repos.

### How Sharbh Outperforms or Uses It

* **`Foundation` index format (`srx-index`):** Ingests `index.scip` artifacts into SQLite (`srx-index.db`) alongside `tree-sitter` Personalized PageRank repo-maps, FTS5/BM25, vectors, and SHA-256 Merkle subtree invalidation (`ADR-0002`, `FF-014`).
* **Sandboxed indexer runs:** Executes external language indexers (`rust-analyzer scip`, etc.) strictly inside `srx-sandbox` with `ResourceLeaseBroker` CPU/RAM limits.
* **Zero SaaS code-host required:** Delivers precise cross-file navigation and symbol context locally to both human editors and `srx-agent`. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Verbose legacy JSON `LSIF` graph formats (`8x` bloat).
* Running untrusted repo compiler indexers outside `srx-sandbox`.
* Unbounded protobuf deserialization on untrusted CI-downloaded `.scip` files.

---

## Primary Sources

* [SCIP GitHub Repository (`scip-code/scip`)](https://github.com/scip-code/scip)
* [SCIP Official Site](https://scip-code.org)
* [Sourcegraph — SCIP vs. LSIF Benchmarks](https://sourcegraph.com/blog/announcing-scip)
* [SCIP Releases (`v0.10.0`)](https://github.com/scip-code/scip/releases)

---

## Cross-References

* [LSIF / Stack Graphs Dossier](../lsif-stack-graphs/README.md)
* [LSP / DAP Dossier](../lsp-dap/README.md)
* [Tree-sitter Dossier](../tree-sitter/README.md)
* [Zoekt Dossier](../zoekt/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

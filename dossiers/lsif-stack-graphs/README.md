# LSIF / stack-graphs

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [github/stack-graphs](https://github.com/github/stack-graphs)
* **Access & License:** **Archived upstream** — `stack-graphs` (`Apache-2.0 OR MIT`, **archived September 9, 2025**); `LSIF` legacy Microsoft spec (code `MIT`, docs `CC-BY`; archived reference indexers)
* **Language / Stack:** Legacy formats — Rust/Tree-sitter rule engine (`tree-sitter-stack-graphs`) and JSON vertex/edge stream (`LSIF`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **LSIF / `stack-graphs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/stack-graphs` | SPDX `Apache-2.0` | release `tree-sitter-stack-graphs-v0.10.0` | stars `876` | pushed `2025-09-09` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

This dossier tracks two **archived, superseded** code-intelligence indexing formats replaced industry-wide by **`SCIP`** (Protobuf) paired with `tree-sitter` and live `LSP`:

* **LSIF (Language Server Index Format):** Legacy Microsoft specification encoding precomputed compiler symbol graphs as verbose line-delimited JSON vertices and edges.
* **LSIF archive status:** Microsoft reference indexers (`lsif-node`, `lsif-java`) and `LSIF.dev` are archived; Sourcegraph dropped LSIF in favor of `SCIP`.
* **`stack-graphs` (`github/stack-graphs`):** GitHub's incremental, file-local name-binding graph engine built atop `tree-sitter` queries (`tree-sitter-stack-graphs`) for compiler-free cross-file navigation.
* **September 9, 2025 archival:** GitHub archived `github/stack-graphs` read-only on `2025-09-09`, confirming it is no longer maintained or updated.
* **Declarative `.tsg` rule authoring:** Mapped language scoping and symbol references via custom graph-construction DSL scripts per grammar.
* **Compiler-free trade-off:** Approximated "go to definition" and "find references" without CI builds—struggling with macros, generics, and type inference.
* **~8x JSON size bloat (LSIF):** Verbose newline-delimited JSON vertex/edge streams balloon disk size and ingestion time compared to compact `SCIP` Protobuf.
* **Modern `SCIP` replacement:** Uses compiler-native indexers (`rust-analyzer`, `gopls`, `scip-typescript`) emitting compact binary Protobuf symbol graphs.
* **Incremental `tree-sitter` still active:** While `stack-graphs` is archived, upstream `tree-sitter` itself remains vibrant for fast local AST parsing and chunking.
* **Historical study value:** Documents why hand-written cross-file name-resolution rules fail to scale cleanly across evolving language editions.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Archived | `tree-sitter-stack-graphs` CLI (`v0.10.0`) frozen read-only. |
| TUI | Not shipped | Indexer library/CLI only. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | Superseded | Replaced inside modern editors by `LSP` and `SCIP` indexes. |
| Web | Archived docs | Legacy `LSIF.dev` retired; GitHub code nav shifted internally. |
| Mobile | Not shipped | No mobile client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Release artifact:** Final tag `tree-sitter-stack-graphs-v0.10.0` (archived `2025-09-09`).
* **Migration target:** Active code-intelligence pipelines use `SCIP` Protobuf emitters (`rust-analyzer scip`, `scip-typescript`, `scip-python`).
* **Core caveat:** Archived `.tsg` grammar rules break silently on newer Rust/TypeScript/Python syntax revisions.

---

## Architecture

```mermaid
flowchart LR
    Old1["Legacy LSIF (NDJSON Vertices / Edges)"] -. "8x Bloat / Archived" .-> Dead["Superseded Formats"]
    Old2["stack-graphs (Tree-sitter .tsg Rules)"] -. "Archived 2025-09-09" .-> Dead
    New["Sharbh srx-index (3-Layer Active Stack)"] --> L1["Layer 1: tree-sitter (Local AST / Chunks)"]
    New --> L2["Layer 2: SCIP Protobuf (Cross-File Graph)"]
    New --> L3["Layer 3: Live LSP (Unsaved Buffers / Diagnostics)"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption & archival baseline:** `github/stack-graphs` reached `876` GitHub stars at `tree-sitter-stack-graphs-v0.10.0`, archived read-only **`2025-09-09`**.
* **Format size ratio:** Legacy `LSIF` JSON streams are roughly **`8x` larger** and slower to ingest than equivalent `SCIP` Protobuf indexes.
* **Measured runtime benchmarks:** No maintained post-2025 accuracy benchmarks exist for archived `.tsg` rule sets (`unmeasured` on Rust Edition 2024 macros/generics).

---

## Architectural Trade-offs, Security & User Pain Points

* **Read-only archived upstream:** Zero security fixes, grammar updates, or Rust Edition 2024 support for `stack-graphs` or `LSIF` reference tools.
* **Brittle `.tsg` rule maintenance:** Authoring and debugging language-specific stack-graph rules scales poorly as language syntax evolves.
* **Incomplete semantic accuracy:** Misses proc-macros, trait dispatch, generics, and type-directed resolution compared to compiler-backed `SCIP`/`LSP`.
* **`~8x` storage & ingestion waste (LSIF):** Bloats local caches and slows cold indexing on monorepos.
* **No unified live/offline story:** Static `LSIF` cannot reflect unsaved buffer edits seamlessly alongside compiler diagnostics.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Historically proved offline precomputed symbol indexes (`LSIF`) and incremental syntax-graph binding (`stack-graphs`) can accelerate cross-file navigation.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Excluded completely from Sharbh's `MIT` Cargo graph, runtime binaries, and release archives.
* **Active 3-layer `srx-index`:** Unites **`tree-sitter`** (incremental AST chunking), **`SCIP`** (compact Protobuf cross-file graph), and live **`LSP`** (compiler-accurate diagnostics and unsaved buffers).
* **Zero grammar-rule rot:** Relies on official compiler/LSP emitters for cross-file precision instead of maintaining custom `.tsg` DSL rules.

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on archived, read-only code-intelligence repositories (`2025-09-09`).
* Carrying `~8x` JSON vertex/edge bloat inside local index databases.
* Approximating macro-heavy languages with fragile hand-written name-binding rules.

---

## Primary Sources

* [github/stack-graphs GitHub repository (archived)](https://github.com/github/stack-graphs)
* [SCIP Code Intelligence Protocol specification](https://github.com/sourcegraph/scip)
* [LSIF historical overview and SCIP migration](https://sourcegraph.com/blog/announcing-scip)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

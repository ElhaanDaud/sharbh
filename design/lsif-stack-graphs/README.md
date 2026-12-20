# LSIF / stack-graphs

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [github/stack-graphs](https://github.com/github/stack-graphs)
* **Access & License:** Archived upstream
* **Language / Stack:** Legacy formats
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **LSIF / `stack-graphs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/stack-graphs` | SPDX `Apache-2.0` | release `tree-sitter-stack-graphs-v0.10.0` | stars `876` | pushed `2025-09-09` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

This entry tracks two superseded code-intelligence indexing approaches:

* **LSIF (Language Server Index Format):** Legacy Microsoft specification (code MIT, docs CC-BY) representing precomputed compiler symbol graphs as verbose line-delimited JSON vertices and edges. Microsoft reference indexers (e.g., `lsif-node`, `lsif-java`) and `LSIF.dev` are archived, and Sourcegraph removed LSIF support in favor of SCIP.
* **`stack-graphs` (`github/stack-graphs`, `Apache-2.0 OR MIT`):** Incremental, file-local name-binding graph engine built atop Tree-sitter queries (`tree-sitter-stack-graphs`) intended to approximate cross-file go-to-definition without a compiler/LSP. **Archived by GitHub on September 9, 2025** (read-only; upstream README confirms it is no longer supported or updated).

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Legacy JSON-graph format (LSIF) and unmaintained Rust/Tree-sitter rule engine (`stack-graphs`).
* **Licensing & supply-chain posture:** Archived upstream; zero active security patches, grammar updates, or maintainer triage.
* **High format & authoring cost:** LSIF files are roughly 8x larger and slower to ingest than SCIP Protobuf indexes. `stack-graphs` rule sets are difficult to author per language and still miss macro expansion, generics, and compiler-accurate cross-file resolution.
* **Verdict rationale:** Archived upstream and superseded by `SCIP`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Historically pioneered compiler-offline symbol indexes (LSIF) and syntax-driven approximate cross-file binding without running full language servers (`stack-graphs`).

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Excluded entirely from Sharbh's Cargo graph, runtime binaries, and release archives.
* **Modern 3-layer replacement inside `srx-index`:** Combines **Tree-sitter** (incremental local syntax & AST chunking), **SCIP** (compact Protobuf cross-file symbol graph under independent governance), and **LSP** (live compiler-accurate diagnostics and unsaved-buffer semantics).

### Structural Weaknesses Sharbh Refuses to Inherit
* **No dependency on archived, read-only code-intelligence repos:** Prevents inheriting unpatched bugs and broken grammar definitions for newer language editions.
* **No ~8x JSON bloat in index caches:** Uses SCIP Protobuf rather than LSIF vertex/edge JSON streams.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

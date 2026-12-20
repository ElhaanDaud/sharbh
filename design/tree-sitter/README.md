# Tree-sitter

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [tree-sitter/tree-sitter](https://github.com/tree-sitter/tree-sitter)
* **Access & License:** **MIT** (`0.25–0.27.x`; audit each C grammar license)
* **Language / Stack:** C core (`build.rs`) + **Rust** bindings
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Tree-sitter**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tree-sitter/tree-sitter` | SPDX `MIT` | release `v0.27.3` | stars `27,809` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Tree-sitter is an incremental, error-tolerant concrete syntax tree (CST) parser written in C with Rust bindings (`0.25.x–0.27.x`).

* **Incremental sub-millisecond re-parses:** Rebuilds only the changed subtree after an edit, keeping syntax highlighting, code folding, bracket matching, and symbol outlines responsive inside sub-16 ms frame budgets even while source files contain syntax errors mid-keystroke.
* **S-expression query engine:** Runs declarative structural queries over CSTs for highlighting captures, local symbol extraction, structural folding, and AST-aware chunking boundaries (functions, structs, traits, classes) used in hybrid RAG indexing.
* **Byte-indexed coordinate model:** Operates strictly on UTF-8 byte offsets — distinct from `ropey 1.6.x` `char` offsets and LSP UTF-16 code-unit offsets.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Compiles a C core via `build.rs` plus Rust bindings. Used inside `srx-editor` (in-process per UI client) and `srx-index` (lazy indexing worker).
* **Licensing & supply-chain posture:** Core `tree-sitter` is **MIT**. However, **every individual `tree-sitter-*` grammar repository carries its own license** and ships generated C parser code — requiring explicit auditing under Section 17.2 non-Cargo SBOM gates before bundling.
* **Syntactic only:** Provides zero cross-file type resolution, macro expansion, or compiler-accurate semantics; must be paired with LSP (live edits) and SCIP (cross-file symbol graphs).
* **Build-time & binary weight:** Statically compiling dozens of C grammars inflates build times and binary size unless curated or loaded dynamically (e.g., WASM grammars).
* **Verdict rationale:** Core syntactic parsing inside `srx-editor` and `srx-index`.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Error-tolerant incremental parsing handles half-typed code during active editing without crashing or blocking the UI thread.
* Single parser/query ecosystem serves highlighting, outlines, folding, structural diff hashing (`ast_hash` verification caches), and AST-aware retrieval chunking.

### How Sharbh Outperforms or Uses It
* **Typed offset safety (`ByteOffset` / `CharOffset` / `Utf16UnitOffset`):** Wraps `tree-sitter` byte spans in strongly typed newtypes alongside `ropey` and LSP conversions so multi-byte UTF-8 and emoji characters never trigger silent panics or shifted highlights.
* **AST-aware retrieval & caching:** Inside `srx-index`, splits code at semantic CST boundaries rather than arbitrary line windows before feeding SQLite FTS5 / `sqlite-vec` hybrid search. Computes `ast_hash` keys for 3-tier verification caches (`Tier 0/1/2`) so whitespace-only edits avoid re-running slow checks.
* **Grammar license & C-SBOM discipline:** Audits each `tree-sitter-*` C grammar individually in Section 17.2 non-Cargo SBOM checks and favors dynamic/curated grammar loading to keep cold installs compact.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No assumption that all grammars share core's MIT license:** Unaudited or copyleft grammars are excluded from default builds.
* **No misuse as a substitute for compiler semantics:** Routes cross-file definitions, diagnostics, and type checking to SCIP and LSP rather than fragile syntax-only heuristics (unlike archived `stack-graphs`).

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16A, Section 17.1, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

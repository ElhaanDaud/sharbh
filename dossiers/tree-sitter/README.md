# Tree-sitter (`tree-sitter/tree-sitter`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [tree-sitter/tree-sitter](https://github.com/tree-sitter/tree-sitter) | [tree-sitter.github.io](https://tree-sitter.github.io/tree-sitter/)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Dependency-free **C11** runtime + **Rust** CLI/bindings + Lisp-like query DSL + optional `wasmtime-c-api` dynamic grammar loader
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tree-sitter/tree-sitter` | SPDX `MIT` | release `v0.27.3` | stars `27,809` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `tree-sitter` CLI generates C parsers, runs corpus tests, evaluates queries, and parses files. |
| **TUI** | None | Embeddable parser library and CLI tooling. |
| **Desktop GUI** | Library | Embedded inside Zed, RSCode, Helix, Neovim, Emacs, and Sharbh `srx-editor`. |
| **IDE** | Library | Core syntax/folding/indent/tag extraction layer across modern editors. |
| **Web** | Full (`WASM`) | Compiles grammars to WASM modules for browser playgrounds and web IDEs. |
| **Mobile** | Library | Pure C11 core embeds cleanly on iOS and Android. |
| **Tablet** | Library | Same C11/Rust library path. |
| **TV** | Library | Optional lightweight code-preview highlighting only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Query dialects (`v0.26+`–`v0.27+`):** Lets minor language variants share base query files cleanly without duplicating highlight/tag definitions.
* **Range-bounded cursors:** `QueryCursor` restricts matches to visible viewport byte ranges to keep large-file highlighting bounded per frame.
* **CLI refactor (`v0.26`–`v0.27`):** Removed legacy flags such as `--build` and `--emit=lib` in favor of streamlined build pipelines.
* **Rust binding crate:** Official `tree-sitter` Rust crate wraps the C11 runtime with `Input` callbacks reading directly from `ropey` chunks without copying whole files.

---

## Core Concepts and Technical Mechanisms

* **Incremental subtree reuse:** Accepts edit descriptors (`start_byte`, `old_end_byte`, `new_end_byte`, row/column points), shifts unaffected spans, and reparses only modified local subtrees — keeping keystroke parsing sub-millisecond even in large source files.
* **GLR-inspired LR parsing:** Uses ahead-of-time deterministic LR tables augmented with GLR-style dynamic branching and precedence rules to handle ambiguous real-world grammars (for example C++ templates and nested `>>`).
* **Context-aware lexing:** Shares current parser state with the lexer/external scanner so token ambiguity resolves syntactically rather than via brittle regex rules.
* **Error-tolerant recovery:** Produces usable partial concrete syntax trees (`ERROR` and `MISSING` nodes) mid-keystroke while code is incomplete.
* **Lisp-like query DSL:** Matches structural patterns with `@capture` bindings and predicates (`#eq?`, `#match?`, `#any-of?`) for highlighting, code folding, AST navigation, and repo-map tag extraction.
* **Dependency-free C11 runtime:** Zero runtime external dependencies; heavily fuzzed via **OSS-Fuzz**.

```mermaid
flowchart LR
    Edit["ropey Buffer Edit (byte / point delta)"] --> Core["Tree-sitter C11 Runtime (GLR/LR)"]
    Gram["Compiled Native Grammar"] --> Core
    Core --> Tree["Incremental CST (Reused Subtrees)"]
    Tree --> Query["QueryCursor (Viewport Range / Tags)"]
    Query --> Ed["srx-editor Highlights & Folds"]
    Query --> Idx["srx-index Repo-Map Symbols"]
```

---

## Release Notes and Feature Evolution

* **`v0.27.3` (`pushed 2026-12-20`, `27,809` stars, `MIT`):** Delivers query dialects (`v0.26+`–`v0.27+`), streamlined CLI build pipelines (removing legacy `--build` and `--emit=lib`), and reverse cursor traversal plus terminal error-node bounds hardening.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | CLI / API / Config | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **CLI subcommands** | `tree-sitter generate`, `test`, `query`, `parse` | Builds grammars and runs corpus tests | Pure-Rust build-time integration |
| **Query dialects** | Language query inheritance (`v0.26+`–`v0.27+`) | Shares base highlight/tag definitions | Reduced grammar duplication |
| **Viewport cursor** | `QueryCursor` byte/point range bounds | Restricts matches to visible lines | Sub-16 ms `srx-editor` frames |
| **Zero-copy input** | Rust `Input` chunk callback | Streams `ropey` slices without full copy | Direct `srx-editor` buffer binding |
| **Grammar linkage** | Static native C11 grammars | Dynamic `wasmtime-c-api` banned in editor | Sandboxed static compilation |

---

## Developer Workflow Analysis

1. **Stream buffer edits:** `srx-editor` feeds `ropey` edit deltas (`start_byte`, `old_end_byte`, `new_end_byte`, points) into the C11 parser.
2. **Reuse subtrees:** Tree-sitter shifts unchanged spans and reparses only local edited subtrees in sub-millisecond time.
3. **Highlight viewport:** Range-bounded `QueryCursor` evaluates highlights and folds strictly across visible rows.
4. **Extract symbols:** Tag queries populate repo-map definitions and references inside `srx-index`.

---

## Empirical Metrics and Benchmarks

* **Adoption and cadence:** `27,809` GitHub stars (`tree-sitter/tree-sitter`, `v0.27.3`, pushed `2026-12-20`).
* **Incremental latency:** Designed for sub-millisecond incremental reparses on single keystrokes; exact `srx-editor` frame-budget timings with `ropey` + `TokenStore` remain `Unmeasured` until Checkpoint `0B`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure in-memory parser over caller-supplied bytes. *Note:* Optional dynamic WASM grammars pull `wasmtime-c-api` into host memory — Sharbh compiles native grammars statically and bans `wasmtime` inside `srx-editor` / `srxd`.
* **CVEs and advisories:** Continuously fuzzed via OSS-Fuzz; no major critical RCE CVEs dominating NVD listings as of `2026-12-20`. `v0.27.x` patched reverse cursor traversal bounds, terminal error-node handling, and malformed symbol validation.
* **External C scanner bugs (pain point):** Community language grammars include custom handwritten C external scanners (`scanner.c`) that require individual supply-chain review and fuzzing.
* **No semantic type resolution (pain point):** Syntax-only CSTs cannot resolve cross-file types, overloaded methods, or generics without pairing with `LSP` or `SCIP`.
* **Grammar ABI churn (pain point):** Upgrading core ABI versions forces synchronized bumps across dozens of language grammar crates.

---

## Architectural Trade-offs and Limitations

* **Syntax-only scope:** Requires `LSP` / `SCIP` for semantic go-to-definition, type inference, and cross-file rename precision.
* **C11 build toolchain:** Compiling grammar crates pulls a C compiler (`cc`) into builds and puts handwritten `scanner.c` code outside `cargo-deny` memory-safety guarantees.
* **Optional `wasmtime-c-api` tax:** Enabling dynamic WASM grammar loading adds heavy runtime dependencies unsuitable for core `srx-editor`.
* **Memory overhead on huge generated files:** Full CSTs over multi-tens-of-MB minified files require explicit size guards and graceful fallback.

---

## How Sharbh Surpasses or Uses This

### What Makes Tree-sitter Effective Today

* Universal `MIT`-licensed incremental parser across `100+` languages with sub-millisecond keystroke updates, error recovery, and OSS-Fuzz backing.
* Clean `QueryCursor` range APIs and zero-copy `Input` callbacks integrate smoothly over `ropey` text buffers.

### How Sharbh Outperforms or Uses It

* **`Foundation` parser (`srx-editor` + `srx-index`):** Embeds native compiled `tree-sitter` grammars (zero `wasmtime`!) behind Sharbh's `SyntaxEngine` trait (`ADR-0002`, `FF-014`), paired with RSCode's `Apache-2.0` `TokenStore` 2-3 tree design.
* **Fuses syntax + semantics:** Pairs Tree-sitter structural tags (Personalized PageRank repo-maps, AST-aware edits via `ast-grep-core`) with `SCIP` and native `LSP 3.18` type intelligence inside `srx-index`.
* **Non-Cargo C scanner gate:** Audits every bundled grammar `scanner.c` through Sharbh's non-Cargo SBOM gate. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Linking `wasmtime-c-api` into `srx-editor` for dynamic grammar loading.
* Treating syntax-only CST tags as a substitute for `SCIP`/LSP semantic resolution.
* Shipping un-audited community `scanner.c` files without size cutoffs or fuzz coverage.

---

## Primary Sources

* [Tree-sitter GitHub Repository](https://github.com/tree-sitter/tree-sitter)
* [Tree-sitter Official Documentation](https://tree-sitter.github.io/tree-sitter/)
* [Tree-sitter Releases (`v0.27.3`)](https://github.com/tree-sitter/tree-sitter/releases)
* [Tree-sitter Query Language Docs](https://tree-sitter.github.io/tree-sitter/using-parsers)

---

## Cross-References

* [ast-grep-core Dossier](../ast-grep-core/README.md)
* [SCIP Dossier](../scip/README.md)
* [LSP / DAP Dossier](../lsp-dap/README.md)
* [Aider Dossier](../aider/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Tree-sitter (`tree-sitter/tree-sitter`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [tree-sitter/tree-sitter](https://github.com/tree-sitter/tree-sitter) | [tree-sitter.github.io](https://tree-sitter.github.io/tree-sitter/)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Dependency-free **C11** runtime + **Rust** CLI/bindings + Lisp-like query DSL + optional `wasmtime-c-api` dynamic grammar loader
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tree-sitter/tree-sitter` | SPDX `MIT` | release `v0.27.3` | stars `27,823` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **CLI refactor (`v0.26`–`v0.27`):** Removed legacy flags such as `--build` and `--emit=lib` in favor of simplified build pipelines.
* **Rust binding crate:** Official `tree-sitter` Rust crate wraps the C11 runtime with `Input` callbacks reading directly from `ropey` chunks without copying whole files.

---

## Core Concepts and Technical Mechanisms

* **Incremental subtree reuse:** Accepts edit descriptors (`start_byte`, `old_end_byte`, `new_end_byte`, row/column points), shifts unaffected spans, and reparses only modified local subtrees — keeping keystroke parsing sub-millisecond even in large source files.
* **GLR-inspired LR parsing:** Uses ahead-of-time deterministic LR tables augmented with GLR-style dynamic branching and precedence rules to handle ambiguous real-world grammars (for example C++ templates and nested `>>`).
* **Context-aware lexing:** Shares current parser state with the lexer/external scanner so token ambiguity resolves syntactically rather than via brittle regex rules.
* **Error-tolerant recovery:** Produces usable partial concrete syntax trees (`ERROR` and `MISSING` nodes) mid-keystroke while code is incomplete.
* **Lisp-like query DSL:** Matches structural patterns with `@capture` bindings and predicates (`#eq?`, `#match?`, `#any-of?`) for highlighting, code folding, AST navigation, and repo-map tag extraction.
* **Dependency-free C11 runtime:** Zero runtime external dependencies; heavily fuzzed via **OSS-Fuzz**.
* **Query dialects (`v0.26+`–`v0.27+`):** Lets minor language variants share base query files cleanly without duplicating highlight or tag definitions.
* **Range-bounded `QueryCursor`:** Restricts pattern matches to visible viewport byte and point ranges so large files stay inside frame budgets.
* **Zero-copy `Input` callbacks:** Streams `ropey` text buffer slices directly into the C11 parser without allocating full-file copies.
* **Handwritten external scanners:** Relies on per-grammar `scanner.c` code for context-sensitive syntax, requiring separate SBOM and fuzzing review outside Cargo.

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

* **`v0.27.3` (`pushed 2026-12-20`, `27,809` stars, `MIT`):** Delivers query dialects (`v0.26+`–`v0.27+`), simplified CLI build pipelines (removing legacy `--build` and `--emit=lib`), and reverse cursor traversal plus terminal error-node bounds hardening.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Universal `MIT` incremental parser (`27,809` stars, `v0.27.3`) covering `100+` languages with sub-millisecond edits. | Syntax-only CSTs omit cross-file types, overloaded methods, and generics without `LSP` or `SCIP`. |
| Error-tolerant partial trees (`ERROR` / `MISSING` nodes), Lisp-like query DSL, and OSS-Fuzz hardening. | C11 build toolchain (`cc`) and handwritten per-grammar `scanner.c` sit outside `cargo-deny` memory safety. |
| Zero-copy `Input` callbacks and range-bounded `QueryCursor` pair cleanly with `ropey` buffers. | Optional dynamic WASM grammars pull heavy `wasmtime-c-api` into editor memory. |
| Query dialects (`v0.26+`–`v0.27+`) cut duplication across related grammar highlight and tag files. | Core ABI bumps force synchronized upgrades across dozens of language grammar crates. |

| Opportunities | Threats |
| :--- | :--- |
| Embed native static grammars inside `srx-editor` (`SyntaxEngine` trait) alongside RSCode's `TokenStore`. | Un-audited community `scanner.c` bugs introduce C memory-safety risks unless fuzzed and gated. |
| Fuse Tree-sitter tags with `ast-grep-core`, `SCIP`, and `LSP 3.18` inside `srx-index` repo maps. | Multi-tens-of-MB minified files spike CST RAM unless hard file-size cutoffs apply. |
| Audit every bundled grammar `scanner.c` via Sharbh's non-Cargo SBOM verification pipeline. | Linking `wasmtime-c-api` for dynamic grammars breaks lean editor startup and RSS targets. |
| Share query dialects across native desktop, TUI, and WASM web preview highlighting pipelines. | Grammar ABI churn slows adoption of newly released upstream parser versions. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Wrap static native `tree-sitter` grammars behind `SyntaxEngine` in `srx-editor` and fuse tag queries with `SCIP`/`LSP 3.18`.
* **WO (Weaknesses + Opportunities):** Ban `wasmtime-c-api` inside `srx-editor`, add hard file-size fallbacks, and gate every `scanner.c` through non-Cargo SBOM checks.
* **ST (Strengths + Threats):** Keep OSS-Fuzz-hardened `v0.27.3+` pinned with reverse-cursor bounds fixes while pairing syntax with semantic indexing.
* **WT (Weaknesses + Threats):** Never treat CST tags as a substitute for `LSP`/type checking or load untrusted dynamic grammar binaries at runtime.

## Competitive Positioning and TCO

| Dimension | Tree-sitter (`v0.27.3`) | Direct Rivals (regex / `LSP`-only) | Sharbh (`srx-editor` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` open-source C11 + Rust crate; \$0 license with minimal runtime upkeep. | Regex: fragile grammars. `LSP`-only: heavy per-language servers. | `MIT` pure-Rust core wrapping static `tree-sitter` + `TokenStore`. |
| **Idle Footprint** | Sub-millisecond keystroke target; `srx-editor` frame timings `Unmeasured` until Checkpoint `0B`. | `LSP` servers: tens to hundreds of MB per language. | Lean incremental CSTs inside `srx-editor` with zero `wasmtime` overhead. |
| **Offline / Air-Gap** | 100% offline local parsing and corpus tests. | Full offline regex; `LSP` varies by server. | 100% offline static grammars across desktop, TUI, and web. |
| **Extensibility** | Lisp-like `@capture` queries, predicates, query dialects, and `100+` grammars. | Limited regex macros; full semantic graphs in `LSP`/`SCIP`. | Combines `tree-sitter`, `ast-grep-core`, `SCIP`, and `LSP 3.18`. |
| **Governance / License** | `MIT` (`tree-sitter/tree-sitter`, `27,809` stars, OSS-Fuzz). | Mixed ecosystem licenses per grammar/server. | `MIT` core with non-Cargo SBOM audit on `scanner.c` files. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Editor Engine Builder** | Highlight, fold, and navigate `100+` languages at 60+ FPS with zero GC pauses. | Dynamic WASM grammars pull `wasmtime-c-api` and ABI bumps churn crates. | Low: standard `.scm` queries and `Input` traits embed cleanly. | Static `SyntaxEngine` wrapping `tree-sitter` + `ropey` + `TokenStore`. |
| **Agent Context Architect** | Build accurate repo-map symbol indexes and AST-aware edits without starting every `LSP`. | Syntax-only CSTs miss cross-file type resolution and generic overloads. | Low: tag queries port cleanly to `srx-index` and `ast-grep-core`. | Hybrid PageRank repo-maps fusing `tree-sitter` with `SCIP` and `LSP 3.18`. |
| **Supply-Chain Reviewer** | Confirm third-party language parsers do not ship memory-unsafe C bugs into IDEs. | Handwritten `scanner.c` files sit outside Cargo Rust safety checks. | Low: static grammar inventory lists every C scanner cleanly. | Automated non-Cargo SBOM audit + file-size cutoffs inside `srx`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Tree-sitter | Current Mitigation (`v0.27.3`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious grammar repo impersonates an official language parser crate. | Community grammar repos and Cargo crate pins. | Pin exact grammar revisions and verify digests inside Sharbh SBOM gate. |
| **Tampering** | Crafted source file triggers OOB read/write inside handwritten C `scanner.c`. | Continuous OSS-Fuzz coverage and `v0.27.x` bounds hardening. | Fuzz bundled grammars, ban dynamic WASM loads, and cap parsed file sizes. |
| **Repudiation** | Unaudited grammar updates slip unreviewed C code into releases. | GitHub releases and Cargo lockfiles. | Record non-Cargo `scanner.c` hashes inside reproducible CI SBOM manifests. |
| **Information Disclosure** | Hostile dynamic grammar WASM reads host memory if host exports leak data. | Pure in-memory parser when compiled statically without WASM loader. | Ban `wasmtime-c-api` inside `srx-editor`; compile approved grammars statically. |
| **Denial of Service** | Multi-tens-of-MB minified file causes deep AST nesting or memory spike. | Range-bounded `QueryCursor` limits highlight work to visible rows. | Enforce hard file-size and timeout cutoffs with plain-text fallback. |
| **Elevation of Privilege** | Vulnerable C parser runs in-process inside editor with host user privileges. | Minimal dependency-free C11 runtime with no shell/network I/O. | Keep zero network/FS I/O in parser path and confine untrusted scans inside sandbox. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Huge minified file exhausts editor memory** | Medium | High | UI stall or OOM crash opening generated bundle/source file. | Pre-parse byte-size threshold check on buffer open. | Skip CST build above cutoff and render plain text cleanly. |
| **Handwritten `scanner.c` crashes on edge input** | High | Low | Editor crash or memory corruption on untrusted repo file. | OSS-Fuzz / CI fuzz harness or panic catch boundary. | Update grammar pin, disable faulty scanner, and fall back to text mode. |
| **Grammar ABI bump breaks workspace compilation** | Medium | High | Blocked dependency updates across `100+` grammar crates. | Cargo build error on ABI mismatch during bump. | Pin compatible grammar matrix behind `SyntaxEngine` trait wall. |
| **Dynamic `wasmtime-c-api` bloats `srx-editor`** | Medium | Medium | Heavy compile times and elevated idle memory budget. | Feature-flag CI check inspecting linked crate graph. | Keep `wasmtime-c-api` banned; compile approved grammars statically. |
| **Syntax-only tag misses overloaded symbol** | Low | High | Wrong jump target or incomplete agent repo-map context. | Ambiguous symbol hit count inside `srx-index`. | Fall back transparently to `SCIP` or active `LSP 3.18` resolution. |
| **Incomplete edit breaks query highlights** | Low | Low | Momentary wrong syntax coloring while typing mid-line. | Partial `ERROR`/`MISSING` tree recovery check. | Re-run range-bounded `QueryCursor` on next keystroke delta. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Editor builders, IDE platform teams, static-analysis authors, and AI context engineers who need fast syntax trees across `100+` languages. |
| **Positioning & Messaging** | Universal `MIT`-licensed incremental C11 parser generator and query DSL that deliver sub-millisecond keystroke updates and error-tolerant trees. |
| **Distribution & Acquisition Channels** | Ubiquitous GitHub ecosystem (`tree-sitter/tree-sitter`, `27,823` stars, `v0.27.3`), Cargo crates, `WASM` browser builds, and OSS-Fuzz validation. |
| **Pricing, Packaging & Monetization** | Pure `MIT` open-source infrastructure (`$0` license cost) backed by community grammar maintainers and major editor adopters. |
| **Sales Motion & Adoption Loop** | Library-first adoption: teams embed Rust bindings or the C11 runtime, write `.scm` queries, and reuse query dialects (`v0.26+`–`v0.27+`). |
| **Ecosystem, Partnerships & Moats** | Wide adoption across Zed, Helix, Neovim, Emacs, and `100+` community grammars plus zero-copy `Input` callbacks and `QueryCursor` bounds. |
| **Retention, Expansion & Risks** | Standard `.scm` queries drive retention. Handwritten C `scanner.c` safety risks, grammar ABI churn, and optional `wasmtime-c-api` bloat add friction. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & trait-wrapper attribution story:** Wrap static `tree-sitter` C11 grammars behind Sharbh's `SyntaxEngine` trait (`ADR-0002`, `FF-014`). Keep `MIT` attribution and `ropey` + `TokenStore` zero-copy `Input` callbacks intact.
* **Permissive fork/fallback hedge & supply-chain governance:** Ban dynamic `wasmtime-c-api` grammar loads in `srx-editor`, and add byte-size fallbacks on minified files. Audit every `scanner.c` through Sharbh's non-Cargo SBOM and fuzz gate.
* **Boundary messaging:** Sharbh wraps `tree-sitter` instead of a premature `100+` grammar rewrite because syntax trees are `Foundation` infrastructure. Semantic types stay in `ast-grep-core`, `SCIP`, and `LSP 3.18`.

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

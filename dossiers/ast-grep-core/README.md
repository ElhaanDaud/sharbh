# ast-grep-core

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [ast-grep/ast-grep](https://github.com/ast-grep/ast-grep)
* **Access & License:** Open-source, **MIT** (`0.51.x` workspace; link library crate `ast-grep-core` separately from the CLI binary)
* **Language / Stack:** **Rust** library built over Tree-sitter concrete syntax trees (CSTs)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`ast-grep-core`** (`ast-grep/ast-grep`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ast-grep/ast-grep` | SPDX `MIT` | release `0.51.4` | stars `17,147` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `sg scan` and `sg run` lint, query, and rewrite files from local terminals and CI pipelines. |
| **TUI** | Partial | Interactive rewrite confirmation (`-i`) prompts per matched hunk inside terminal sessions. |
| **Desktop GUI** | None | Library, CLI, and LSP server only. |
| **IDE** | Full (`sg lsp`) | Built-in LSP server delivers rule diagnostics and quick fixes to VS Code, Neovim, Zed, and Helix. |
| **Web** | Partial (WASM) | Official web playground compiles `ast-grep-core` and Tree-sitter grammars to WebAssembly. |
| **Mobile** | Library | Pure-Rust crate compiles cleanly without Node or Python runtimes. |
| **Tablet** | Library | Same embedded Rust crate target as mobile. |
| **TV** | None | Structural code-analysis engine only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Project config discovery (`sgconfig.yml`):** Declares `ruleDirs`, `testConfigs`, and `utilDirs` for workspace-wide scan rules and reusable utility matchers.
* **Mutual-exclusion flag (`--rule` vs. `--config`):** `sg scan --rule <file.yml> --json=pretty|stream` runs one ad-hoc rule file and conflicts with `--config`.
* **Batch rewrite flag (`-U` / `--update-all`):** `sg run --pattern <pat> --rewrite <tmpl> --lang <lang> -U` applies deterministic AST rewrites in place across matched files.
* **Structured output modes (`--json=pretty|stream`):** Streams newline-delimited JSON findings for CI collectors without buffering large monorepo scans in memory.
* **Traversal guard (`stopBy`):** YAML rule key bounds `inside` and `has` ancestry walks (`neighbor`, `end`, or nested rule) to prevent quadratic scans.

---

## Core Concepts & Technical Mechanisms

`ast-grep-core` compiles declarative structural patterns and relational YAML rule predicates into Tree-sitter CST matchers and rewrite plans. Unlike regex or line-oriented scanners, matching respects lexical scope, nesting depth, trivia (whitespace/comments), and node kinds across every language with a permissive Tree-sitter grammar.

Key technical primitives Sharbh uses directly:

* **Pattern & Metavariable Engine:** Matches concrete syntax fragments with typed metavariables (`$EXPR`, `$$$ARGS`, `$_`) against Tree-sitter nodes, binding subtrees for downstream predicates and fix templates.
* **Relational Constraints:** Combines `kind`, `pattern`, `regex`, `inside`, `has`, `precedes`, `follows`, and boolean combinators (`all`, `any`, `not`) with optional `stopBy` depth bounds to keep traversal predictable on large files.
* **Deterministic Rewrites (`fix`):** Emits byte-range text replacements derived from captured metavariable spans without invoking an LLM, keeping rewrites reproducible and diff-friendly.
* **In-Process Library Surface:** Exposes Rust traits (`Language`, `Doc`, `Pattern`, `Matcher`, `AstGrep`) independent of the CLI runner, Node bindings, or Python bindings.
* **Utility & Test Rules (`utilDirs`, `testConfigs`):** Shares named sub-rules across packs and verifies valid/invalid fixtures before deployment in CI.

### Tier 0 Structural Check Pipeline inside `srx-verify`

```mermaid
flowchart LR
    A["Worktree Diff (Changed Files)"] --> B["Tree-sitter Parse Cache"]
    B --> C["ast-grep-core Rule Engine"]
    C --> D["Findings + Byte-Range Fixes"]
    D --> E["SARIF 2.1.0 / Tier 0 Gate (under 200 ms)"]
```

---

## Release Notes and Feature Evolution

* **`0.51.4` (verified `2026-12-19`, `17,147` stars):** Maintains an active `MIT` Rust workspace with zero GPL linkage and separates `ast-grep-core` from CLI and scripting wrappers.
* **Structured YAML rule engine:** Adds reusable `utilDirs` matchers, `testConfigs` snapshot suites, `stopBy` traversal guards, and declarative `fix:` rewrite templates.
* **Streaming JSON output:** Ships `--json=pretty` and `--json=stream` modes on `sg scan` for low-memory CI ingestion across large repositories.
* **Editor integration (`sg lsp`):** Serves real-time rule diagnostics and auto-fix code actions directly to editors without separate plugin daemons.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `sgconfig.yml` (`ruleDirs`, `testConfigs`, `utilDirs`) | Project root | Declares rule folders, test fixtures, and shared utility matchers | `.srx/rules/` content-hashed rule manifest |
| `sg scan --config` vs. `--rule` | CLI | `--config` loads full suite; `--rule` runs one YAML file (mutually exclusive) | `srx verify --tier 0` vs. `srx search --ast` |
| `--json=pretty\|stream` | CLI output | Formats findings as pretty array or newline-delimited stream | `SARIF 2.1.0` and `srx` structured JSONL |
| `sg run --pattern --rewrite --lang` | Rewrite mode | Runs one-shot pattern match and replacement for target grammar | Ephemeral AST refactor preview with diff hunk gate |
| `-U` / `--update-all` | Rewrite mode | Writes matched replacements directly to disk without prompts | Explicit user-approved patch apply inside worktree |
| `stopBy` + `fix:` | YAML rule | Bounds ancestor/descendant search depth and sets byte-range rewrite | Mandatory timeout and `stopBy` defaults in `srx-verify` |

---

## Developer Workflow Analysis

1. **Zero-token Tier 0 gate:** On every worktree edit, `srx-verify` parses changed files once and executes `ast-grep-core` rules in under `200 ms`.
2. **Ad-hoc structural search:** Developers run `sg run --pattern` style queries via `srx search --ast` to locate call shapes without fragile regex escapes.
3. **Rule-backed code migration:** Teams write one YAML rule with `pattern`, `stopBy`, and `fix:`, verify fixtures via `testConfigs`, and preview rewrites before `-U`.
4. **Defect-to-rule promotion:** After a review catches a recurring bug class, Sharbh promotes the pattern into a permanent Tier 0 `srx-verify` rule.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `17,147` GitHub stars (`ast-grep/ast-grep`, release `0.51.4`, pushed `2026-12-19`, SPDX `MIT`).
* **Tier 0 target latency:** Sharbh targets sub-`200 ms` execution per changed-file batch inside `srx-verify`; measured `srx-verify` p95 remains `Unmeasured` until Checkpoint `0E`.
* **Grammar footprint:** Exact RAM and binary overhead depend on the selected `tree-sitter-*` grammar set compiled into `srx-verify` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure in-process CST matcher with zero network egress and zero shell execution inside `ast-grep-core`; host runners must cap rule regex cost and traversal depth.
* **CVEs and advisories:** No major NVD CVE entries disclosed for `ast-grep/ast-grep` as of `2026-12-20`; monitor bundled `tree-sitter-*` C grammar crates separately.
* **Regex and traversal DoS (pain point):** Untrusted rule packs without `stopBy` bounds or regex timeouts can stall CI workers on large generated files.
* **Offset mismatch bugs (pain point):** Mixing Tree-sitter byte offsets with `ropey` character indices or LSP UTF-16 units corrupts edits on multi-byte Unicode text.

---

## Architectural Trade-offs & Limitations

* **Syntax-only scope:** `ast-grep-core` operates per file on Tree-sitter CSTs without cross-file symbol resolution, type inference, or interprocedural taint tracking. Complex vulnerability classes require pairing it with `srx-index` (SCIP/LSP symbol graphs) and `srx-oracle` verification lanes.
* **Grammar license heterogeneity:** `ast-grep-core` itself is **MIT**, but each `tree-sitter-*` C grammar crate ships its own license and C build step. Under Section 17.2 of the landscape matrix, Sharbh's CI audits every grammar crate individually via `cargo-about` and non-Cargo SBOM checks.
* **Byte-index coordinate conversion:** Tree-sitter and `ast-grep-core` report byte offsets, whereas `ropey 1.6.x` uses `char` indices and LSP uses UTF-16 code units. Unchecked casts corrupt non-ASCII edits.
* **Untrusted rule regex DoS:** User- or skill-supplied rule packs can contain expensive regex predicates or unbounded `inside`/`has` traversals if executed without timeouts or `stopBy` defaults.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust, MIT-licensed library crate (`0.51.x`) already proven inside commercial reviewers (including CodeRabbit's sandboxed review pipeline).
* Delivers deterministic, zero-token structural linting, API-migration checks, and security smell detection across dozens of languages in milliseconds.
* Eliminates subprocess startup overhead and JSON serialization when linked directly into a Rust worker.

### How Sharbh Outperforms or Uses It
* **Linked directly as a `Foundation` inside `srx-verify`:** Runs as part of the Tier 0 (`<200 ms`) deterministic check lane before any LLM subagent spends tokens reviewing a diff.
* **Wrapped behind Sharbh's `StructuralRuleEngine` trait:** Isolates `ast-grep-core 0.51.x` API churn from `srxd` and `srx-editor`; coordinates cross an explicit `ByteOffset` / `CharOffset` / `Utf16UnitOffset` wrapper.
* **Extended with cross-file context from `srx-index`:** Combines `ast-grep-core` hits with local SCIP/LSP call-site graphs, `ChangeId` provenance, and defect-to-rule promotion fixtures so recurring bugs become permanent Tier 0 checks instead of repeat LLM prompts.
* **Offline & CAS-pinned rule packs:** Ships built-in rules inside the workspace and pins user/repo rule packs by content hash under `Cedar` policy so rules never execute arbitrary shell commands or download grammar binaries at runtime.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never links `ast-grep-core` or C `tree-sitter-*` grammars into the idle `<50 MB` `srxd` process; keeps parsing isolated inside disposable `srx-verify` and `srx-index` binaries.
* Never bundles the standalone `ast-grep` CLI binary or npm/Python wrappers; never permits network fetches for grammars during offline builds.
* Refuses to treat syntactic pattern hits as complete security proofs—every finding feeds a risk-tiered lane (`Tier 0 <200 ms`, `Tier 1 sec`, `Tier 2 min+`) with explicit severity and verification provenance.

---

## Primary Sources

* [ast-grep GitHub Repository](https://github.com/ast-grep/ast-grep)
* [ast-grep Official Documentation](https://ast-grep.github.io)
* [ast-grep-core Crate Docs](https://docs.rs/ast-grep-core)
* [ast-grep Releases (`0.51.4`)](https://github.com/ast-grep/ast-grep/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.1, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

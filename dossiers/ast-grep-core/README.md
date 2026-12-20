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

## Core Concepts & Technical Mechanisms

`ast-grep-core` compiles declarative structural patterns and relational YAML rule predicates into Tree-sitter CST matchers and rewrite plans. Unlike regex or line-oriented scanners, matching respects lexical scope, nesting depth, trivia (whitespace/comments), and node kinds across every language with a permissive Tree-sitter grammar.

Key technical primitives Sharbh uses directly:

* **Pattern & Metavariable Engine:** Matches concrete syntax fragments with typed metavariables (`$EXPR`, `$$$ARGS`, `$_`) against Tree-sitter nodes, binding subtrees for downstream predicates and fix templates.
* **Relational Constraints:** Combines `kind`, `pattern`, `regex`, `inside`, `has`, `precedes`, `follows`, and boolean combinators (`all`, `any`, `not`) with optional `stopBy` depth bounds to keep traversal predictable on large files.
* **Deterministic Rewrites (`fix`):** Emits byte-range text replacements derived from captured metavariable spans without invoking an LLM, keeping rewrites reproducible and diff-friendly.
* **In-Process Library Surface:** Exposes Rust traits (`Language`, `Doc`, `Pattern`, `Matcher`, `AstGrep`) independent of the CLI runner, Node bindings, or Python bindings.

### Tier 0 Structural Check Pipeline inside `srx-verify`

```mermaid
flowchart LR
    A["Worktree Diff (Changed Files)"] --> B["Tree-sitter Parse Cache"]
    B --> C["ast-grep-core Rule Engine"]
    C --> D["Findings + Byte-Range Fixes"]
    D --> E["SARIF 2.1.0 / Tier 0 Gate (under 200 ms)"]
```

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

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6, Section 17.1, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# ast-grep-core

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [ast-grep/ast-grep](https://github.com/ast-grep/ast-grep)
* **Access & License:** Open-source, **MIT** (`0.51.x` workspace; link library crate `ast-grep-core` separately from the CLI binary)
* **Language / Stack:** **Rust** library built over Tree-sitter concrete syntax trees (CSTs)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`ast-grep-core`** (`ast-grep/ast-grep`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ast-grep/ast-grep` | SPDX `MIT` | release `0.51.4` | stars `17,158` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **Project config discovery (`sgconfig.yml`):** Declares `ruleDirs`, `testConfigs`, and `utilDirs` cleanly at workspace root for reproducible scan suites.
* **Streaming JSON output (`--json=pretty|stream`):** Emits newline-delimited JSON findings on `sg scan` so CI collectors scan monorepos with bounded RAM.
* **Explicit `stopBy` traversal guard:** Bounds `inside` and `has` ancestry walks (`neighbor`, `end`, or nested rule) to avoid quadratic CST scans.
* **Batch vs. interactive rewrite modes:** Supports prompt-based `-i` hunks alongside `-U` / `--update-all` in-place rewrites with mutually exclusive `--rule` / `--config` flags.
* **Built-in LSP integration (`sg lsp`):** Serves real-time structural rule diagnostics and quick-fix actions directly to Neovim, Zed, Helix, and VS Code.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Pure-Rust `MIT` library (`17,147` stars, `0.51.4`) delivering deterministic zero-token AST checks in milliseconds. | Syntax-only per-file CST scope — lacks cross-file types, symbol resolution, and interprocedural taint tracking. |
| Typed metavariables (`$EXPR`, `$$$ARGS`, `$_`), relational rules (`inside`, `has`), `stopBy`, and `fix:` rewrites. | Each `tree-sitter-*` C grammar crate ships its own license and C build step needing individual audit. |
| Exposes clean library traits (`Language`, `Doc`, `Pattern`, `Matcher`, `AstGrep`) independent of Node/Python CLI. | Byte-vs-char-vs-UTF-16 offset casts corrupt multi-byte Unicode edits unless wrapped explicitly. |
| Proven in production reviewers with `testConfigs`, `utilDirs`, streaming JSON, and built-in `sg lsp`. | Untrusted YAML rule packs with expensive regexes or missing `stopBy` bounds can stall CI workers. |

| Opportunities | Threats |
| :--- | :--- |
| Link `ast-grep-core` directly inside `srx-verify` Tier 0 (`<200 ms`) ahead of expensive LLM review passes. | Unchecked community rule regexes or unbounded `inside`/`has` walks create ReDoS/traversal DoS risks. |
| Promote recurring review defects into permanent Tier 0 YAML rules with fixture tests (`testConfigs`). | C grammar crate license heterogeneity could slip non-allowlisted SPDX tags past naive audits. |
| Combine `ast-grep-core` hits with `srx-index` `SCIP`/`LSP` call-site graphs and `ChangeId` provenance. | Treating syntax-only matches as full security proofs misses deeper interprocedural vulnerabilities. |
| Pin built-in and repo rule packs by content hash under `Cedar` policy for zero-network offline scans. | Mixing Tree-sitter byte offsets with `ropey` char indices creates subtle Unicode rewrite corruption. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Embed `ast-grep-core` (`MIT`) behind `StructuralRuleEngine` in `srx-verify` Tier 0 (`<200 ms`) paired with `srx-index` call-site graphs.
* **WO (Weaknesses + Opportunities):** Enforce typed `ByteOffset`/`CharOffset`/`Utf16UnitOffset` wrappers, mandatory `stopBy` defaults, and regex timeouts.
* **ST (Strengths + Threats):** Pin rule packs by content hash offline under `Cedar` and audit every bundled `tree-sitter-*` crate via `cargo-about` and non-Cargo SBOM checks.
* **WT (Weaknesses + Threats):** Never link `ast-grep-core` or C grammars into idle `<50 MB` `srxd` or fetch grammars over the network during offline builds.

## Competitive Positioning and TCO

| Dimension | `ast-grep-core` (`0.51.4`) | Direct Rivals (regex / Semgrep / LLM review) | Sharbh (`srx-verify` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` pure-Rust library; \$0 license with zero token spend per scan. | LLM review: recurring token bill. Semgrep rules: source-available limits. | `MIT` core running Tier 0 rules at \$0 token cost in `<200 ms`. |
| **Idle Footprint** | Tier 0 p95 and grammar RAM remain `Unmeasured` until Checkpoint `0E`. | Semgrep/Python: heavier process start. LLM: API RTT. | Zero bytes in `<50 MB` `srxd`; isolated inside disposable `srx-verify`. |
| **Offline / Air-Gap** | 100% offline local CST matching and rewrites. | Cloud LLM reviewers require internet; Semgrep often syncs rules. | 100% offline content-hashed rule packs with zero runtime downloads. |
| **Extensibility** | YAML rules, `utilDirs`, `testConfigs`, `fix:`, `--json=stream`, `sg lsp`. | Regex: fragile. Semgrep: cross-file taint (non-MIT rules). | `StructuralRuleEngine` + `SCIP`/`LSP` context + defect-to-rule promotion. |
| **Governance / License** | `MIT` (`ast-grep/ast-grep`, `17,147` stars; audit grammars per crate). | Semgrep Rules License v1.0 excluded from Sharbh. | `MIT` core repo; `cargo-about` audits every grammar crate. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **PR Reviewer / Tech Lead** | Catch recurring API smells and bug classes automatically before LLM tokens burn. | Syntax-only hits miss cross-file context; regex rules break on formatting/comments. | Low: YAML rule packs and `testConfigs` stay plain Git files. | Tier 0 `srx-verify` (`<200 ms`) with `SARIF 2.1.0` + defect-to-rule promotion. |
| **Migration / Refactor Engineer** | Apply deterministic AST rewrites across hundreds of files cleanly with diff review. | Non-ASCII Unicode offset bugs corrupt patches if byte/char types mix. | Low: standard Tree-sitter patterns port cleanly across tools. | Explicit `ByteOffset`/`CharOffset`/`Utf16UnitOffset` wrapper + hunk preview. |
| **AppSec Architect** | Enforce permissive-license structural checks offline without source-available rules. | Unbounded repo rules risk regex/traversal DoS and grammar license drift. | Low: open `MIT` YAML rule format with zero vendor lock-in. | Content-hashed rule packs + mandatory `stopBy`/timeouts + SBOM audit. |

## STRIDE Threat Model

| Threat Category | Attack Vector in `ast-grep-core` | Current Mitigation (`0.51.4`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious repo supplies fake utility rules shadowing built-in security packs. | Separate `ruleDirs` / `utilDirs` config keys. | Hash-pin built-in rules separately; repo rules cannot disable `UserGlobal` checks. |
| **Tampering** | Crafted Unicode edit triggers wrong byte-vs-char offset replacement. | Byte-offset AST rewrite ranges inside core library. | Enforce typed `ByteOffset`/`CharOffset`/`Utf16UnitOffset` conversions in wrapper. |
| **Repudiation** | Ad-hoc `-U` rewrite modifies repo files without traceable rule provenance. | Interactive `-i` prompt and structured JSON stream output. | Emit `SARIF 2.1.0` + rule content hash into `srx-audit` before applying edits. |
| **Information Disclosure** | External grammar fetch or rule sync leaks private repo metadata. | Pure in-process local matcher; zero network I/O. | Ban runtime grammar fetches; enforce 100% offline `srx-verify` scans. |
| **Denial of Service** | Hostile regex predicate or unbounded `inside`/`has` rule stalls CI worker. | Optional `stopBy` YAML key bounds ancestry walks. | Enforce default `stopBy` bounds, regex timeouts, and file-size cutoffs. |
| **Elevation of Privilege** | Bundled C `tree-sitter-*` scanner bug executes inside host daemon. | Zero shell execution inside `ast-grep-core`. | Run `srx-verify` in disposable `Tier2OsSandbox` worker — never in `srxd`. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unbounded `inside`/`has` rule hangs scan** | Medium | High | CI Tier 0 gate exceeds `<200 ms` budget or times out. | Per-rule watchdog timer inside `srx-verify`. | Enforce mandatory `stopBy` defaults and kill timed-out rule cleanly. |
| **Unicode offset mismatch corrupts rewritten file** | High | Medium | Garbled UTF-8 or broken syntax after batch rewrite. | Post-rewrite UTF-8 / parse validity assertion. | Convert via typed offset wrapper and roll back invalid hunk immediately. |
| **Grammar crate slips non-allowlisted license** | High | Low | CI license gate blocks release build compliance. | `cargo-about` and non-Cargo SBOM audit failure. | Replace or remove non-compliant grammar crate before merge. |
| **Syntax-only rule misses taint vulnerability** | High | High | False sense of security on complex injection bug. | Escalated Tier 1/2 review or `srx-oracle` failure. | Label findings explicitly by tier; pair with `SCIP`/LSP and `srx-oracle`. |
| **Untrusted rule pack slows scans via ReDoS** | Medium | Medium | Saturated CPU inside worker during PR checks. | Regex execution timeout alert in worker log. | Quarantine untrusted pack; require linear-time regex or `Cedar` sign-off. |
| **Linked C grammars bloat idle `srxd` binary** | Low | Medium | Higher RSS and slower builds across core daemon. | CI `srxd --no-default-features` linkage check. | Isolate `ast-grep-core` strictly inside disposable `srx-verify`/`srx-index`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, AI code-review vendors (such as CodeRabbit), and Rust toolmakers who need deterministic AST search and rewrites across Tree-sitter languages. |
| **Positioning & Messaging** | Positions as a fast, zero-token `MIT` structural lint and rewrite engine that avoids fragile regexes and non-OSS Semgrep rule licenses. |
| **Distribution & Acquisition Channels** | Distributes through `ast-grep/ast-grep` (`17,158` stars, `0.51.4`), `crates.io` (`ast-grep-core`), `sg lsp` IDE integrations, and its WASM web playground. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source CLI and embeddable Rust crate library; no commercial SaaS wall gates `sgconfig.yml`, `testConfigs`, or `--json=stream`. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption: engineers test patterns in the playground, add `sgconfig.yml` CI gates, and embed `ast-grep-core` traits inside agent reviewers. |
| **Ecosystem, Partnerships & Moats** | Rich `Tree-sitter` multi-language grammar reach, typed metavariables (`$EXPR`, `$$$ARGS`), `stopBy` bounds, and commercial adoption inside AI review pipelines. |
| **Retention, Expansion & Risks** | Syntax-only CST scope misses cross-file taint; C grammar crate licenses need per-crate audits; unguarded regexes or missing `stopBy` bounds cause CI DoS. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & trait-wrapper attribution:** Credit `ast-grep-core` (`MIT`, `0.51.4`) as a `Foundation` crate wrapped behind Sharbh's `StructuralRuleEngine` trait and typed offset wrappers (`ByteOffset`, `CharOffset`, `Utf16UnitOffset`).
* **Permissive fork hedge & supply-chain governance:** Audit every bundled `tree-sitter-*` C grammar via `cargo-about`, pin rule packs by content hash under `Cedar`, and enforce timeouts plus `stopBy` defaults.
* **Boundary messaging:** Wrap `ast-grep-core` inside disposable `srx-verify` Tier 0 (`<200 ms`) and `srx-index` workers instead of an early fork, and never link grammars into `<50 MB` `srxd`.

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

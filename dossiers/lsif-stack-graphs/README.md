# LSIF / stack-graphs

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [github/stack-graphs](https://github.com/github/stack-graphs)
* **Access & License:** **Archived upstream** — `stack-graphs` (`Apache-2.0 OR MIT`, **archived September 9, 2025**); `LSIF` legacy Microsoft spec (code `MIT`, docs `CC-BY`; archived reference indexers)
* **Language / Stack:** Legacy formats — Rust/Tree-sitter rule engine (`tree-sitter-stack-graphs`) and JSON vertex/edge stream (`LSIF`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **LSIF / `stack-graphs`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `github/stack-graphs` | SPDX `Apache-2.0` | release `tree-sitter-stack-graphs-v0.10.0` | stars `876` | pushed `2025-09-09` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Deprecated | `tree-sitter-stack-graphs` CLI (`v0.10.0`) frozen read-only since `2025-09-09`. |
| **TUI** | None | Indexer library and CLI only. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | Deprecated | Replaced inside modern editors by `LSP` and `SCIP` indexes. |
| **Web** | None | Legacy `LSIF.dev` retired; GitHub code nav shifted internally. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Release artifact:** Final tag `tree-sitter-stack-graphs-v0.10.0` (archived `2025-09-09`).
* **Migration target:** Active code-intelligence pipelines use `SCIP` Protobuf emitters (`rust-analyzer scip`, `scip-typescript`, `scip-python`).
* **Core caveat:** Archived `.tsg` grammar rules break silently on newer Rust/TypeScript/Python syntax revisions.

---

## Core Concepts & Technical Mechanisms

This dossier tracks two **archived, superseded** code-intelligence indexing formats replaced industry-wide by **`SCIP`** (Protobuf) paired with `tree-sitter` and live `LSP`.

* **`LSIF` (Language Server Index Format):** Legacy Microsoft specification encoding precomputed compiler symbol graphs as verbose line-delimited JSON vertices and edges.
* **`LSIF` archive status:** Microsoft reference indexers (`lsif-node`, `lsif-java`) and `LSIF.dev` are archived; Sourcegraph dropped `LSIF` in favor of `SCIP`.
* **`stack-graphs` (`github/stack-graphs`):** GitHub's incremental, file-local name-binding graph engine built atop `tree-sitter` queries (`tree-sitter-stack-graphs`) for compiler-free cross-file navigation.
* **September 9, 2025 archival:** GitHub archived `github/stack-graphs` read-only on `2025-09-09`, ending maintenance and updates.
* **Declarative `.tsg` rule authoring:** Mapped language scoping and symbol references via custom graph-construction DSL scripts per grammar.
* **Compiler-free trade-off:** Approximated "go to definition" and "find references" without CI builds while struggling with macros, generics, and type inference.
* **`~8x` JSON size bloat (`LSIF`):** Verbose newline-delimited JSON vertex/edge streams expand disk size and ingestion time compared to compact `SCIP` Protobuf.
* **Modern `SCIP` replacement:** Compiler-native indexers (`rust-analyzer`, `gopls`, `scip-typescript`) emit compact binary Protobuf symbol graphs.
* **Incremental `tree-sitter` still active:** While `stack-graphs` is archived, upstream `tree-sitter` remains active for fast local AST parsing and chunking.
* **Historical study value:** Records why hand-written cross-file name-resolution rules fail to scale cleanly across evolving language editions.

```mermaid
flowchart LR
    Old1["Legacy LSIF (NDJSON Vertices / Edges)"] -. "8x Bloat / Archived" .-> Dead["Superseded Formats"]
    Old2["stack-graphs (Tree-sitter .tsg Rules)"] -. "Archived 2025-09-09" .-> Dead
    New["Sharbh srx-index (3-Layer Active Stack)"] --> L1["Layer 1: tree-sitter (Local AST / Chunks)"]
    New --> L2["Layer 2: SCIP Protobuf (Cross-File Graph)"]
    New --> L3["Layer 3: Live LSP (Unsaved Buffers / Diagnostics)"]
```

---

## Release Notes and Feature Evolution

* **`LSIF` retirement:** Microsoft reference indexers archived and Sourcegraph replaced `LSIF` NDJSON with compact `SCIP` Protobuf.
* **`tree-sitter-stack-graphs-v0.10.0` (`2025-09-09`):** Final release before GitHub archived `github/stack-graphs` read-only (`876` stars).
* **Active baseline (verified `2026-12-20`):** `tree-sitter` remains active for local AST parsing while cross-file semantic indexing standardized on `SCIP` + live `LSP`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Format | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `LSIF` NDJSON | Index format | Verbose vertex/edge JSON (`~8x` bloat) | Replaced by compact `SCIP` Protobuf |
| `tree-sitter-stack-graphs` | CLI / crate | Archived `v0.10.0` (`2025-09-09`) | Excluded; use active `tree-sitter` |
| `.tsg` rule files | Grammar DSL | Hand-written cross-file scoping rules | Official compiler/LSP `SCIP` emitters |
| `rust-analyzer scip` | Replacement | Compiler-accurate Rust `SCIP` graph | Layer 2 in `srx-index` |
| Live `LSP` | Replacement | Unsaved buffers + diagnostics | Layer 3 in `srx-index` |

---

## Developer Workflow Analysis

1. **Legacy `LSIF` flow:** CI ran archived language indexers, emitting bloated NDJSON vertex/edge dumps for static code viewing.
2. **Legacy `stack-graphs` flow:** Maintainers authored per-language `.tsg` rules to approximate cross-file definitions without invoking compilers.
3. **Failure modes:** Syntax updates (Rust Edition 2024, proc-macros, generics) broke `.tsg` rules silently while `LSIF` bloated caches.
4. **Sharbh approach:** Uses active 3-layer `srx-index` combining `tree-sitter` AST chunking, `SCIP` Protobuf cross-file graphs, and live `LSP` diagnostics.

---

## Empirical Metrics and Benchmarks

* **Adoption & archival baseline:** `github/stack-graphs` reached `876` GitHub stars at `tree-sitter-stack-graphs-v0.10.0`, archived read-only **`2025-09-09`**.
* **Format size ratio:** Legacy `LSIF` JSON streams are roughly **`8x` larger** and slower to ingest than equivalent `SCIP` Protobuf indexes.
* **Measured runtime benchmarks:** No maintained post-2025 accuracy benchmarks exist for archived `.tsg` rule sets (`Unmeasured` on Rust Edition 2024 macros/generics).

---

## Security Posture, CVEs, and User Pain Points

* **Read-only archived upstream:** Zero security fixes, grammar updates, or Rust Edition 2024 support for `stack-graphs` or `LSIF` reference tools.
* **Brittle `.tsg` rule maintenance (pain point):** Authoring and debugging language-specific stack-graph rules scales poorly as language syntax evolves.
* **Incomplete semantic accuracy:** Misses proc-macros, trait dispatch, generics, and type-directed resolution compared to compiler-backed `SCIP`/`LSP`.
* **`~8x` storage & ingestion waste (`LSIF`):** Bloats local caches and slows cold indexing on monorepos.
* **No unified live/offline story:** Static `LSIF` cannot reflect unsaved buffer edits directly alongside compiler diagnostics.
* **CVEs and advisories:** Archived read-only upstream; no post-`2025-09-09` security patches will ship.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Proved offline symbol indexing (`LSIF`) and incremental AST-based name binding (`stack-graphs`, `876` stars) speed up cross-file code search. |
| **Weaknesses** | Both ecosystems archived/superseded (`stack-graphs` read-only `2025-09-09`); `LSIF` carries `~8x` NDJSON bloat; `.tsg` rules rot on macros and generics. |
| **Opportunities** | Combining active `tree-sitter` + compact `SCIP` Protobuf + live `LSP` inside `srx-index` with zero custom `.tsg` maintenance. |
| **Threats** | Silent stale definitions and unpatched dependency drift if contributors pull archived `stack-graphs` crates into `srx`. |

### Strategic Takeaways

* **SO:** Standardize `srx-index` on the active 3-layer stack (`tree-sitter`, `SCIP` Protobuf, live `LSP`).
* **WO:** Keep `tree-sitter` strictly for fast local AST parsing and chunking rather than compiler-free cross-file resolution.
* **ST:** Block archived `stack-graphs` and `LSIF` reference crates from Sharbh's Cargo graph.
* **WT:** Eliminate `~8x` NDJSON index bloat by ingesting compact `SCIP` Protobuf graphs only.

---

## Competitive Positioning and TCO

| Dimension | `LSIF` (Archived) | `stack-graphs` (Archived) | `Sharbh` (`srx-index`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` / `CC-BY` (archived) | `Apache-2.0` (archived) | `MIT` core (`$0`) | Active OSS only |
| **Index Footprint** | `~8x` NDJSON bloat | `.tsg` rules + graph DB | Compact `SCIP` Protobuf | Small local cache |
| **Offline / Air-Gap** | Static dump only | Offline, incomplete types | Offline `SCIP` + live `LSP` | Full `AirgapLocal` |
| **Language Accuracy** | Compiler-backed (frozen) | Misses macros/generics | Compiler-accurate `SCIP`/`LSP` | Zero rule rot |
| **Sharbh Status** | **Disqualified** | **Disqualified** | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Monorepo Engineer** | Fast cross-file go-to-definition. | `LSIF` bloats disks `~8x`; slow ingest. | Low; swap emitter to `SCIP`. | Compact `SCIP` Protobuf in `srx-index`. |
| **Language Tooling Dev** | Avoid breaking syntax-rule DSLs. | Archived `.tsg` rules fail Edition 2024. | Low; adopt official LSP/`SCIP`. | Compiler-native emitter path. |
| **Coding Agent Operator** | Ground edits on accurate symbol graphs. | Incomplete heuristic refs mislead agents. | Zero; Sharbh ships 3-layer stack. | `tree-sitter` + `SCIP` + live `LSP`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malformed index maps symbol to decoy file. | Repo-scoped indexing. | Verify index hash against `HEAD` commit. |
| **Tampering** | Poisoned `LSIF`/`.tsg` skews agent context. | Static read-only files. | Re-generate `SCIP` inside `srx-sandbox`. |
| **Repudiation** | Stale symbol ref blamed on wrong commit. | None in bare dumps. | Tag `SCIP` snapshots with `ChangeId`. |
| **Information Disclosure** | External index upload leaks private symbols. | Local CLI option. | Full `AirgapLocal` local index DB. |
| **Denial of Service** | `~8x` NDJSON bomb exhausts disk/RAM on ingest. | Manual file-size limits. | Compact `SCIP` + bounded parser caps. |
| **Elevation of Privilege** | Unpatched bug in archived crate parser. | Read-only archive warning. | Exclude archived crates from Cargo graph. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Archived `.tsg` breaks on new syntax** | High | High | Wrong or missing symbol links | CI grammar test | Use compiler-backed `SCIP` + live `LSP`. |
| **`~8x` `LSIF` disk/ingest exhaustion** | Medium | High | Slow cold index on monorepos | Cache size alert | Standardize on `SCIP` Protobuf. |
| **Unpatched vuln in read-only repo** | High | Medium | Parser crash or security risk | Dependency audit | Keep `stack-graphs` out of `Cargo.lock`. |
| **Proc-macro / trait resolution miss** | High | High | Agent edits wrong symbol | Build failure | Rely on live `LSP` diagnostics. |
| **Stale index vs unsaved buffer** | Medium | High | Outdated navigation hints | Version mismatch | Overlay live `LSP` over cached `SCIP`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Historically targeted monorepo platform teams (`LSIF`) and compiler-free code navigation maintainers (`stack-graphs` `.tsg` grammar authors) before `SCIP` standardized offline symbol graphs. |
| **Positioning & Messaging** | GitHub positioned `stack-graphs` (`876` stars) as incremental `tree-sitter` cross-file navigation without CI builds, while Microsoft positioned `LSIF` as precomputed compiler NDJSON symbol dumps. |
| **Distribution & Acquisition Channels** | Previously distributed via `github/stack-graphs` (`tree-sitter-stack-graphs-v0.10.0`), crates, and `LSIF.dev`; both ecosystems are now archived (`stack-graphs` read-only since `2025-09-09`). |
| **Pricing, Packaging & Monetization** | Released at `$0` (`Apache-2.0 OR MIT` for `stack-graphs`; `MIT`/`CC-BY` for `LSIF`), with zero active commercial offering post-archival; historical adoption metrics remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Historical loop required CI `LSIF` dump generation (`~8x` larger than `SCIP`) or hand-writing brittle `.tsg` scoping rules per language revision. |
| **Ecosystem, Partnerships & Moats** | Any former moat evaporated when Sourcegraph replaced `LSIF` with compact `SCIP` Protobuf and GitHub archived `github/stack-graphs` on `2025-09-09`. |
| **Retention, Expansion & Risks** | Zero ongoing maintenance, silent breakage on Rust Edition 2024 proc-macros and generics, `~8x` disk bloat, and unpatched archive CVEs drive forced migration away (`Undisclosed` legacy tail). |

### Sharbh Counter-GTM Playbook

* Remove archived risk cleanly by disqualifying `github/stack-graphs` (`2025-09-09` read-only) and legacy `LSIF` crates from `Cargo.lock` and CI symbol pipelines.
* Migrate code-intelligence workflows to `MIT` pure-Rust `srx-index`, pairing active `tree-sitter` AST chunking, compact `SCIP` Protobuf graphs (`rust-analyzer scip`, `scip-typescript`), and live `LSP` diagnostics.
* Counter brittle `.tsg` rule rot and `~8x` NDJSON cache bloat with compiler-native `SCIP` emitters tagged by `ChangeId`, running inside `srx-sandbox` under `AirgapLocal` defaults.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Historically proved offline precomputed symbol indexes (`LSIF`) and incremental syntax-graph binding (`stack-graphs`) can accelerate cross-file navigation.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Excluded completely from Sharbh's `MIT` Cargo graph, runtime binaries, and release archives.
* **Active 3-layer `srx-index`:** Unites **`tree-sitter`** (incremental AST chunking), **`SCIP`** (compact Protobuf cross-file graph), and live **`LSP`** (compiler-accurate diagnostics and unsaved buffers).
* **Zero grammar-rule rot:** Relies on official compiler and `LSP` emitters for cross-file precision instead of maintaining custom `.tsg` DSL rules.

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on archived, read-only code-intelligence repositories (`2025-09-09`).
* Carrying `~8x` JSON vertex/edge bloat inside local index databases.
* Approximating macro-heavy languages with fragile hand-written name-binding rules.

---

## Primary Sources

* [github/stack-graphs GitHub repository (archived)](https://github.com/github/stack-graphs)
* [SCIP Code Intelligence Protocol specification](https://github.com/sourcegraph/scip)
* [LSIF historical overview and SCIP migration](https://sourcegraph.com/blog/announcing-scip)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

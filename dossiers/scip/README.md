# SCIP (`scip-code/scip`)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [scip-code/scip](https://github.com/scip-code/scip) *(moved from `sourcegraph/scip`)* | [scip-code.org](https://scip-code.org)
* **Access & License:** Open-source, **Apache-2.0** (governed by Core Steering Committee incl. Sourcegraph, Meta, Uber)
* **Language / Stack:** **Protocol Buffers (`scip.proto`)** schema + **Go** `scip` CLI + multi-language indexers (`rust-analyzer`, `scip-typescript`, `scip-python`, `scip-java`, `scip-clang`)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `scip-code/scip` | SPDX `Apache-2.0` | release `v0.10.0` | stars `942` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

* **Document-centric Protobuf schema (`scip.proto`):** Replaces sprawling `LSIF` vertex-edge JSON graphs with typed binary records grouped by document, occurrences, definitions, references, and symbol relationships.
* **Compact binary artifact (`index.scip`):** Compresses typed compiler output into Protocol Buffers payloads that measure `~8x` smaller and ingest `~3x` faster than legacy `LSIF` JSON.
* **Deterministic canonical symbol IDs:** Encodes indexer, package manager, version, and descriptor path in readable strings such as `rust-analyzer cargo srx-proto 0.0.1` without a central ID server.
* **Compiler-accurate language indexers:** Decouples index generation from query serving across `rust-analyzer`, `scip-typescript`, `scip-python`, `scip-java`, and `scip-clang`.
* **Native Rust HIR export:** Emits `index.scip` directly from `rust-analyzer scip .` via typed HIR and trait-solver analysis.
* **LSIF migration converter:** Translates legacy verbose `LSIF` JSON dumps into compact binary `index.scip` files through `scip convert`.
* **Inline CI snapshot harness:** Verifies indexer accuracy in CI; `scip snapshot` annotates source lines with symbol definitions and references.
* **Incremental Merkle alignment:** Maps file-scoped document records to `SHA-256` Merkle trees so `srx-index` skips unchanged subtrees on re-ingest.
* **Multi-vendor SEP governance:** Coordinates `scip.proto` evolution through public SCIP Enhancement Proposals (`SEP`) under a steering committee (`Sourcegraph`, `Meta`, `Uber`).
* **Bounded Rust wire decoding:** Reads `index.scip` inside `srx-index` with `prost` and strict byte-size ceilings to bound `srx-index.db` row allocations.
* **Sandboxed indexer execution:** Runs external compilers (`rust-analyzer`, `tsc`, `javac`) inside `srx-sandbox` under `ResourceLeaseBroker` caps to isolate untrusted build scripts.
* **Hybrid editor and agent query:** Fuses `SCIP` symbol graphs with `tree-sitter` PageRank, `FTS5`, `BM25`, and `LSP 3.18` inside `srx-agent`.

```mermaid
flowchart LR
    Ra["rust-analyzer / scip-ts / scip-py / scip-clang"] --> Proto["index.scip (scip.proto Binary)"]
    Lsif["Legacy LSIF JSON"] --> Conv["scip convert"]
    Conv --> Proto
    Proto --> Db["srx-index.db (SQLite Symbol Graph + FTS5)"]
    Db --> Nav["Go-to-Def / References / Agent Context"]
```

---

## Release Notes and Feature Evolution

* **`v0.10.0` (verified `2026-12-20`, `939` stars):** Advances the `Apache-2.0` `scip-code/scip` repo (moved from `sourcegraph/scip`) under multi-company steering governance.
* **SEP governance model:** Manages `scip.proto` schema updates through public SCIP Enhancement Proposals backed by Sourcegraph, Meta, and Uber.
* **LSIF conversion (`scip convert`):** Translates verbose legacy LSIF JSON dumps into compact binary `index.scip` artifacts (`~8x` smaller, `~3x` faster ingestion).
* **Native Rust emission:** `rust-analyzer scip .` exports typed compiler symbol occurrences directly into canonical `scip.proto` format.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `rust-analyzer scip .` | CLI indexer | Emits `index.scip` from typed HIR analysis | Runs inside `srx-sandbox` under lease caps |
| `scip convert` | CLI tool | Converts legacy LSIF JSON to binary SCIP | Optional migration helper for old repos |
| `scip snapshot` | CI harness | Annotates source lines to test indexer accuracy | Optional verification test for indexers |
| Bounded protobuf decode cap | Reader policy | Rejects oversized `.scip` files before allocation | Enforced inside `srx-index` (`prost`) |
| Canonical symbol IDs | Schema field | Encodes manager, package, version, descriptor | Key column inside `srx-index.db` |

---

## Developer Workflow Analysis

1. **Background symbol indexing:** `srx-index` launches `rust-analyzer scip .` or `scip-typescript` inside `srx-sandbox` with `ResourceLeaseBroker` limits.
2. **Incremental Merkle ingest:** Only files with changed SHA-256 content hashes re-ingest into `srx-index.db`, skipping unchanged subtrees.
3. **Hybrid code retrieval:** Cross-file symbol graphs fuse with `tree-sitter` PageRank repo-maps and `FTS5`/`BM25` search inside `srx-agent`.
4. **Local navigation parity:** Human editors and agents share identical go-to-definition and find-references results with zero SaaS code host.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `~8x` smaller and `~3x` faster than LSIF; `Apache-2.0` multi-company governance (`v0.10.0`, `939` stars); deterministic cross-repo symbol IDs; compiler-accurate indexers (`rust-analyzer`, `scip-typescript`, `scip-python`, `scip-clang`). |
| **Weaknesses** | Heavy batch indexing runs full compilers; requires external indexer toolchains; minor-version skew across indexers; complements rather than replaces live `LSP 3.18` or `FTS5`. |
| **Opportunities** | Gives `srx-index` precise local cross-file references and call-site context without a cloud code host. |
| **Threats** | Untrusted repo indexers executing `cargo`/`npm`/`tsc` build scripts; oversized `.scip` protobuf DoS; schema drift across indexer releases. |

### Strategic Takeaways

* **SO:** Ingest `index.scip` into `srx-index.db` (`ADR-0002`, `FF-014`) alongside `tree-sitter`, `FTS5`/`BM25`, and Merkle subtree invalidation.
* **WO:** Keep `tree-sitter` and `FTS5` instant for live editing while compiler SCIP runs lazily in background workers.
* **ST:** Execute every external indexer (`rust-analyzer`, `tsc`, etc.) strictly inside `srx-sandbox` with CPU/RAM leases.
* **WT:** Cap protobuf decode sizes in `srx-index` before parsing externally downloaded `.scip` artifacts.

---

## Competitive Positioning and TCO

| Dimension | `SCIP` (`scip-code/scip`) | Alternatives (`LSIF` JSON, `tree-sitter` only, Cloud Code Search) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`Apache-2.0`); local compute | Cloud search bills per repo/seat | Zero SaaS fee; local SQLite index |
| **Idle Footprint** | Static `.scip` on disk (`0 MB` idle) | `LSIF` `~8x` larger disk/parse cost | Compact `srx-index.db` + Merkle cache |
| **Offline / Air-Gap** | `100%` offline after toolchains install | Cloud hosts require internet | `AirgapLocal` default |
| **Extensibility** | Multi-language (`rust-analyzer`, TS, Python, C++) | `tree-sitter` syntax-only (no types) | SCIP + `tree-sitter` + `LSP 3.18` |
| **Governance / License** | `Apache-2.0` (SEP steering committee) | Proprietary cloud indexing | `MIT` core + `prost` wire reader |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Monorepo Developer** | Jump to exact typed references offline | `grep` and syntax-only scans return false hits | Low; standard `index.scip` artifact | Local `srx-index.db` symbol graph |
| **Agent Context Engineer** | Supply precise call-site context cheaply | Blind greps waste tokens and miss callers | Low; canonical deterministic symbol IDs | Fused SCIP + PageRank slices |
| **CI Platform Owner** | Replace bloated `LSIF` pipelines | `LSIF` JSON balloons storage and ingest time | Low via `scip convert` | `~8x` smaller, `~3x` faster ingest |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged `.scip` artifact lists false definitions | Content-hash provenance in `srx-index.db` | Untrusted CI artifact import |
| **Tampering** | Crafted protobuf breaks symbol graph state | Bounded `prost` decode + schema validation | Logic bug in malformed ID parser |
| **Repudiation** | Unrecorded external indexer version skew | Store indexer version/digest with index | Stale cached `.scip` after upgrade |
| **Information Disclosure** | Indexer reads secrets while running build scripts | Run inside `srx-sandbox` with stripped env | Project files readable inside sandbox |
| **Denial of Service** | Massive `.scip` bomb or compiler runaway | Decode byte cap + `ResourceLeaseBroker` | Heavy CPU during first batch index |
| **Elevation of Privilege** | Malicious repo `build.rs`/`tsc` during indexing | Full OS sandbox confinement (`srx-sandbox`) | Kernel exploit if sandbox bypassed |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Missing language indexer binary** | Low | High | One language's precision | `srx doctor` probe | Fall back to `tree-sitter` + `FTS5` |
| **Schema skew across indexer versions** | Medium | Medium | Partial symbol ingest | Version check on `scip.proto` header | Skip unsupported fields; warn user |
| **Oversized `.scip` exhausts RAM** | High | Low | `srx-index` worker | Hard decode byte ceiling | Reject artifact; re-index locally |
| **Slow CI indexer stalls startup** | Medium | Medium | Background refresh | Async worker timeout | Serve cached Merkle index immediately |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Monorepo developers, agent context engineers, and CI code-intelligence teams who replace bloated `LSIF` JSON dumps with fast typed symbol graphs. |
| **Positioning & Messaging** | Open `Apache-2.0` Protobuf code-intelligence schema (`scip.proto`, `~8x` smaller and `~3x` faster than LSIF) with deterministic cross-repo symbol IDs. |
| **Distribution & Acquisition Channels** | `scip-code/scip` GitHub (`942` stars, `v0.10.0`), `scip-code.org`, `rust-analyzer scip .`, `scip-typescript`/`scip-python`/`scip-clang`, and `scip convert`. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open specification and Go CLI governed by a multi-company Core Steering Committee (Sourcegraph, Meta, Uber) via public SEPs. |
| **Sales Motion & Adoption Loop** | Ecosystem adoption spreads as compilers ship native `index.scip` emission (`rust-analyzer`) and code hosts/ADEs ingest uniform binary symbol artifacts offline. |
| **Ecosystem, Partnerships & Moats** | Multi-vendor SEP governance (moved from `sourcegraph/scip` to `scip-code/scip`) and broad compiler-accurate indexer support prevent vendor lock-in. |
| **Retention, Expansion & Risks** | Batch compiler indexing is heavier than syntax-only `tree-sitter`, fast minor updates risk schema skew, and repo build scripts inside indexers pose RCE hazards. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait attribution:** Adopt `scip.proto` (`Apache-2.0`) as `Foundation` inside `srx-index` (`ADR-0002`, `FF-014`). Ingest `index.scip` via bounded `prost` decoding into `srx-index.db` alongside `tree-sitter` PageRank, `FTS5`/`BM25`, and SHA-256 Merkle invalidation.
* **Fallback hedge and supply-chain governance:** Execute external indexers (`rust-analyzer scip .`, `scip-typescript`) strictly inside `srx-sandbox` under `ResourceLeaseBroker` CPU/RAM caps. Enforce protobuf decode byte limits, and fall back to `tree-sitter` + `FTS5` when a language indexer is absent.
* **Boundary messaging:** Consume open `scip.proto` as Sharbh's symbol-graph interchange standard instead of a proprietary wire schema. Deliver SaaS-free local navigation inside `MIT` core code.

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

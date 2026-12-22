# deja-vu

* **Category:** Section 8. Local LLMs, Rust Agent SDKs, Memory/QA/SRE/Eval & AI Languages
* **Source / Distribution:** [vshulcz/deja-vu](https://github.com/vshulcz/deja-vu)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Go** offline **BM25** full-text index, **`MCP`** server, hook adapters, `npm` wrapper
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`deja-vu`** (`vshulcz/deja-vu`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vshulcz/deja-vu` | SPDX `MIT` | release `v0.26.1` | stars `1,960` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `deja`, `deja handoff`, `deja restore`, `deja blame`, `deja secrets --scrub`, `deja audit`, `deja sync ssh`, and `deja share`. |
| **TUI** | None | No interactive terminal workspace ships upstream. |
| **Desktop GUI** | None | No native desktop application exists. |
| **IDE** | None | Connects through `MCP` and hooks rather than an embedded editor. |
| **Web** | None | No standalone browser workspace exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Global redaction opt-out:** Setting `DEJA_NO_REDACT=1` disables index-time secret scrubbing globally across the shell environment.
* **Cross-machine SSH sync:** `deja sync ssh` transfers redacted index entries across developer machines over SSH.
* **Retroactive multi-agent scan:** Automatically indexes existing on-disk session transcripts across `43` coding agents.
* **Local `MCP` server:** Exposes past transcript search, handoff, and blame queries directly to active agents.

---

## Core Concepts & Technical Mechanisms

`deja-vu` (`vshulcz/deja-vu`) is an `MIT` Go binary (`1,955` stars) providing zero-cloud offline BM25 memory by scanning local session transcripts from `43` coding agents (`Claude Code`, `Codex`, `Cursor`, `OpenCode`, `Gemini CLI`, and others) with index-time secret redaction.

* **Retroactive transcript scanning:** Discovers and indexes existing local disk logs from `43` coding agents immediately after install.
* **Zero-cloud BM25 engine:** Runs lexical full-text retrieval offline with zero LLM calls, zero API keys, and zero remote services.
* **Index-time secret redaction:** Replaces matched API keys, tokens, and PEM blocks with `[redacted:<kind>]` placeholders before writing to the index.
* **Transfer-time safety:** Applies the same redaction pass during `deja sync ssh` and `deja share` exports.
* **Cross-agent handoff:** `deja handoff` summarizes prior context so a different coding agent can resume unfinished tasks.
* **File restore and transcript blame:** `deja restore` and `deja blame` trace which past turn touched a file and recover lost edits.
* **Local secret audit:** `deja secrets --scrub` and `deja audit` inspect stored transcripts and remove leaked credentials.
* **Upstream schema drift:** Maintaining regex/log parsers for `43` unversioned JSONL and SQLite schemas creates continuous breakage.
* **Lexical-only retrieval:** Pure BM25 misses semantic synonyms, AST structure, and `SCIP` symbol links.
* **Opt-out redaction hazard:** `DEJA_NO_REDACT=1` disables secret scrubbing globally when exported in a shell environment.

```mermaid
flowchart LR
    Logs["43 Agent Transcripts on Disk (JSONL / SQLite)"] -.fragile schema.-> Scan["deja-vu Scanner (Go)"]
    Scan --> Redact["Regex Redaction ([redacted:<kind>])"]
    Redact --> BM25["Offline BM25 Index"]
    BM25 --> Out["CLI (handoff / restore / blame / sync ssh) + MCP"]
    Sharbh["Sharbh srx-memory (Typed srxd Events + Fail-Closed srx-redact + Hybrid BM25/SCIP)"] -.supersedes.-> BM25
```

---

## Release Notes and Feature Evolution

* **`v0.26.1` (verified `2026-12-20`, `1,955` stars):** Mature `MIT` release supporting `43` agent log formats, redaction audits, `deja sync ssh`, and `MCP` integration.
* **High iteration velocity:** Updated `2026-12-19` to keep pace with changing upstream transcript formats.
* **Packaging:** Distributed as a single Go binary plus optional `npm` wrapper.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `deja` search | CLI / MCP | Offline BM25 transcript search | Hybrid BM25 + `SCIP` + vector (`srx-memory`) |
| `deja handoff` | Workflow | Passes context between agents | Native `srx-kernel` `Run`/`Task` handoff |
| `deja restore` / `blame` | Recovery | Restores edits and attributes turns | `srx-vcs` `ChangeId` + `srx-audit.db` |
| `deja secrets --scrub` | Security | Scrubs matched secrets post-hoc | Mandatory pre-write `srx-redact` |
| `deja sync ssh` | Sync | Transfers redacted index via SSH | Encrypted `iroh` P2P CRDT (`srx-store`) |
| `DEJA_NO_REDACT=1` | Env var | Disables redaction globally | Blocked fail-closed by `Cedar` policy |

---

## Developer Workflow Analysis

1. **Retroactive install:** User installs `deja-vu` via Go binary or `npm` wrapper; scanner indexes existing transcripts from `43` agents on disk.
2. **Offline recall:** Agent queries `deja-vu` over `MCP` to recall past fixes, handoffs, or file edits without cloud API calls.
3. **Audit and sync:** Developer runs `deja secrets --scrub` or `deja audit` and shares sanitized indexes over `deja sync ssh`.
4. **Sharbh upgrade:** `srxd` writes structured schema-versioned events straight into `srx-memory`, runs fail-closed `srx-redact` with zero global opt-outs, and links every hit to `ChangeId` commits and `SCIP` symbols (`ADR-0001`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,955` GitHub stars on `vshulcz/deja-vu`, release `v0.26.1`, pushed `2026-12-19`, SPDX `MIT`.
* **Agent format breadth:** Indexes local logs across `43` coding agents.
* **Index size and query latency:** Exact BM25 build speed and p95 latency on multi-gigabyte transcript histories remain `Unmeasured`.
* **Secret recall rate:** Precision and recall against non-standard corporate tokens remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Strong offline privacy posture:** Zero cloud calls, zero LLM indexing tokens, and default `[redacted:<kind>]` scrubbing reduce accidental exposure.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `vshulcz/deja-vu` `v0.26.1` as of `2026-12-20`.
* **Fragile 43-agent scraping (pain point):** Frequent upstream JSONL/SQLite changes break parsers silently and drop recent history.
* **Global opt-out risk (pain point):** `DEJA_NO_REDACT=1` silently turns off secret scrubbing across entire sessions.
* **Pattern-only limits (pain point):** Regex matchers miss custom internal credentials and non-standard tokens.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong adoption (`1,955` stars, `v0.26.1`); `MIT` single Go binary; zero-cloud offline BM25; immediate retroactive recall across `43` agents; built-in `[redacted:<kind>]` scrubbing, `handoff`, `restore`, `blame`, and `sync ssh`. |
| **Weaknesses** | Brittle log parsers tied to `43` unversioned schemas; regex-only redaction; lexical-only BM25 misses semantic/`SCIP` links; `DEJA_NO_REDACT=1` opt-out hazard; CLI-only surface. |
| **Opportunities** | Combining zero-cloud BM25 speed with typed `srxd` event stores, fail-closed `srx-redact`, and hybrid `SCIP` + optional local embeddings. |
| **Threats** | Native ADE memory ledgers emitted directly by daemons reducing demand for post-hoc external log scrapers. |

### Strategic Takeaways

* **SO:** Write schema-versioned events directly from `srxd` into `srx-memory` so primary recall never scrapes external logs.
* **WO:** Pair pure-Rust BM25 with `SCIP` symbol links and optional local embeddings for code-aware hybrid search.
* **ST:** Keep `srx-redact` fail-closed with entropy plus format checks and block global opt-out env vars via `Cedar`.
* **WT:** Restrict third-party transcript ingestion strictly to optional read-only legacy importers.

---

## Competitive Positioning and TCO

| Dimension | `deja-vu` (`v0.26.1`) | Cloud Memory SaaS | `Sharbh` (`srx-memory`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `MIT` (`$0`, zero API cost) | Subscription SaaS | `MIT` core (`$0`, offline) | Zero cloud cost |
| **Data Source** | Scrapes `43` external logs | Cloud ingestion SDK | Native typed `srxd` events | Zero schema drift |
| **Retrieval Model** | Lexical BM25 only | Cloud vector / graph | Hybrid BM25 + `SCIP` + local vec | Code-aware recall |
| **Redaction Policy** | Regex (`DEJA_NO_REDACT=1` opt-out) | Vendor-managed | Fail-closed `srx-redact` (`Cedar`) | Zero global bypass |
| **Surfaces** | CLI + `MCP` | Web dashboards | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Polyglot Agent User** | Search past sessions across multiple CLIs offline. | Upstream log churn breaks transcript parsers. | Low; read-only legacy importer. | Typed `srx-memory` + legacy import. |
| **Security Engineer** | Keep credentials out of indexed prompts and handoffs. | `DEJA_NO_REDACT=1` and regex-only limits. | Low; clear redaction semantics. | Fail-closed `srx-redact` + `Cedar`. |
| **Maintainer** | Jump from a past decision to the exact diff. | Text logs lack `ChangeId` and symbol links. | Zero; native VCS binding. | Direct `ChangeId` + `SCIP` links. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Crafted transcript injects fake past fix advice. | Local disk ownership boundary. | Sign session events inside `srx-audit.db`. |
| **Tampering** | Poisoned log entry alters `deja handoff` summary. | Local index file permissions. | BLAKE3 content-addressed `srx-memory` logs. |
| **Repudiation** | Disputed turn attribution during `deja blame`. | Scraped transcript timestamps. | Bind attribution to `ChangeId` and daemon logs. |
| **Information Disclosure** | `DEJA_NO_REDACT=1` indexes raw API keys/PEMs. | Default regex scrubbing (`[redacted:<kind>]`). | Block global opt-outs via `Cedar` + entropy checks. |
| **Denial of Service** | Massive unpruned transcripts bloat BM25 index. | Local binary storage. | Bounded retention, compression, and CAS dedup. |
| **Elevation of Privilege** | Retrieved transcript triggers prompt injection. | Read-only search results. | Tag recalled history as untrusted context data. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Agent updates JSONL/SQLite format** | Medium | High | Missing recent sessions in recall | Parser warning | Primary `srx-memory` uses versioned `srxd` schema. |
| **Custom secret slips past regex** | High | Medium | Credential persisted in index | `deja audit` check | Entropy + format `srx-redact` + brokered keys. |
| **`DEJA_NO_REDACT=1` left set in shell** | Critical | Low | Plaintext secrets written everywhere | Env audit check | Disallow redaction opt-outs inside `srx-policy`. |
| **BM25 misses renamed symbol history** | Low | High | Duplicate debugging work | Developer frustration | Hybrid BM25 + `SCIP` symbol links. |
| **`deja share` exports private notes** | High | Low | Internal context leaked externally | Manual review | Explicit `Cedar` gate + human diff preview. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Polyglot terminal developers who switch among `Claude Code`, `Codex`, `Cursor`, `OpenCode`, and `Gemini CLI` and want offline recall without cloud memory SaaS. |
| **Positioning & Messaging** | Zero-cloud `MIT` `Go` binary (`v0.26.1`) that turns existing local session logs from `43` coding agents into instant `BM25` recall, `handoff`, `restore`, and `blame`. |
| **Distribution & Acquisition Channels** | GitHub open source (`1,960` stars snapshot on `vshulcz/deja-vu`), single `Go` binary downloads, `npm` wrapper distribution, and `MCP` server setups. |
| **Pricing, Packaging & Monetization** | Completely free `MIT` binary (`$0`, zero API keys, zero LLM indexing tokens, zero cloud subscription tiers). |
| **Sales Motion & Adoption Loop** | Zero-config retroactive PLG: install once and let `deja-vu` index `43` local agent logs with `[redacted:<kind>]` scrubbing. Attach `MCP` or run `deja handoff` and `deja sync ssh`. |
| **Ecosystem, Partnerships & Moats** | Immediate cold-start value across `43` external agent formats plus `deja secrets --scrub`, `deja audit`, `restore`, and `blame` utilities. |
| **Retention, Expansion & Risks** | Brittle log scrapers break whenever upstream `JSONL`/`SQLite` schemas shift, lexical `BM25` misses `SCIP` symbol links, and `DEJA_NO_REDACT=1` disables scrubbing globally. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target maintainers tired of broken `43`-agent log scrapers, missing symbol links across renamed files, and global `DEJA_NO_REDACT=1` security opt-out hazards.
* **Concrete migration and PoV:** Import legacy transcripts read-only into `srx-memory` written directly by typed `srxd` events. Back recall with fail-closed `srx-redact` (`Cedar`), `ChangeId` links, `SCIP` + `BM25`, and `iroh` CRDT sync in `srx-store` (`ADR-0001`).
* **Crisp counter-messaging:** Eliminate third-party log scrapers completely with schema-versioned daemon memory, mandatory entropy-plus-format secret redaction, and code-aware `ChangeId` + `SCIP` attribution across all six surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes deja-vu Effective Today

* Solves cold-start agent memory offline with zero cloud cost or LLM tokens (`1,955` stars).
* Ships index-time secret scrubbing (`[redacted:<kind>]`), `deja secrets --scrub`, and `deja audit`.
* Unifies history, handoff, restore, and blame across `43` coding agents in one `MIT` Go binary and `MCP` server.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native `srx-memory` ledger:** Writes structured, schema-versioned session events straight from `srxd` with zero brittle log scrapers (`ADR-0001`).
* **Fail-closed `srx-redact`:** Strips credentials at write time using entropy plus format rules under `Cedar` policies that block global opt-out flags.
* **Hybrid retrieval and legacy import:** Pairs pure-Rust BM25 with `SCIP` symbol links and optional local embeddings while keeping read-only legacy importers strictly optional.

### Structural Weaknesses Sharbh Refuses to Inherit

* Brittle parsers tied to `43` unversioned third-party transcript schemas.
* Environment variables that disable secret redaction silently for an entire workspace.
* Lexical-only search disconnected from `ChangeId` commits, AST symbols, or proofs.

---

## Primary Sources

* [vshulcz/deja-vu GitHub repository](https://github.com/vshulcz/deja-vu)
* [deja-vu Releases (`v0.26.1`)](https://github.com/vshulcz/deja-vu/releases)
* [Model Context Protocol Specification](https://modelcontextprotocol.io/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

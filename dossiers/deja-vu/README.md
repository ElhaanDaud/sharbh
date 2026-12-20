# deja-vu

* **Category:** Section 8. Local LLMs, Rust Agent SDKs, Memory/QA/SRE/Eval & AI Languages
* **Source / Distribution:** `https://github.com/vshulcz/deja-vu` (single Go binary, npm wrapper, `MCP` server)
* **Access & License:** **MIT**
* **Language / Stack:** **Go** offline **BM25** full-text index with local **MCP** and hook adapters
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vshulcz/deja-vu` | SPDX `MIT` | release `v0.26.1` | stars `1,955` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `deja`, `deja handoff`, `deja restore`, `deja blame`, `deja secrets`, and `deja audit`. |
| **TUI** | None | No interactive terminal workspace exists. |
| **Desktop GUI** | None | No native desktop app exists. |
| **IDE** | None | Connects through `MCP` and hooks rather than an embedded editor. |
| **Web** | None | No browser workspace exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard interface exists. |

---

## Core Concepts and Technical Mechanisms

* **Local transcript index:** `deja-vu` scans session logs from 43 coding agents already stored on disk and builds an offline BM25 index.
* **Zero-cloud operation:** Core search runs locally with zero LLM calls, zero API keys, and zero remote services.
* **Retroactive memory:** New installs immediately search past sessions across Claude Code, Codex, Cursor, OpenCode, and Gemini CLI.
* **Index-time redaction:** Secret scanners scrub API keys, tokens, and PEM blocks into `[redacted:<kind>]` markers before index writes.
* **Export safety:** Cross-machine sync (`deja sync ssh`) and `deja share` run the same redaction rules at transfer time.
* **Developer utilities:** Commands cover cross-agent handoff, file restore, transcript blame, and local secret audits (`deja secrets --scrub`).

---

## Architectural Trade-offs and Limitations

* **Schema drift across 43 agents:** Upstream JSONL and SQLite transcript formats change frequently, which breaks fragile regex parsers.
* **Pattern-only redaction:** Regex secret detectors miss custom credentials, domain secrets, and private business text inside tool outputs.
* **Lexical BM25 limits:** Pure BM25 misses semantic synonyms and code symbol graphs compared to hybrid symbol-plus-vector search.
* **Opt-out risk:** Environment flags like `DEJA_NO_REDACT=1` disable redaction globally when set in a shell.
* **No unified ADE ownership:** `deja-vu` reads external logs after the fact rather than emit structured events from one daemon.

---

## How Sharbh Surpasses or Uses This

### What Makes deja-vu Effective Today

* Solves cold-start agent memory by search over local transcripts on disk with zero cloud cost.
* Runs index-time secret redaction with `[redacted:<kind>]` markers and explicit audit commands.
* Unifies history across separate coding agents through one offline BM25 binary and `MCP` server.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native `srx-memory` ledger:** Sharbh writes structured, schema-versioned session events straight from `srxd` with zero brittle log scrapers.
* **Fail-closed secret scrub:** `srx-redact` strips credentials at write time with high-entropy checks, format rules, and `Cedar` policies that block global opt-out flags.
* **Hybrid retrieval:** `srx-memory` pairs pure-Rust BM25 with `SCIP` symbol links and optional local embeddings for code-aware recall.
* **Optional transcript import:** Sharbh includes read-only importers for legacy agent logs without reliance on external formats as the primary store.

### Structural Weaknesses Sharbh Refuses to Inherit

* Brittle parsers tied to 43 unversioned third-party transcript schemas.
* Environment variables that disable secret redaction silently for an entire workspace.
* Lexical-only search with zero link to `ChangeId` commits, AST symbols, or proofs.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

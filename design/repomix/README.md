# Repomix (`yamadashy/repomix`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source Repository:** `https://github.com/yamadashy/repomix`
* **Access and License:** Open-source **`MIT`**
* **Language / Stack:** TypeScript / Node.js CLI (plus ecosystem `repomix-rs` ports), Tree-sitter compression, and Secretlint checks
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `yamadashy/repomix` | SPDX `MIT` | release `v1.19.0` | stars `30,024` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

Repomix packs an entire software repository into one structured XML, Markdown, or JSON file for LLM consumption.

* **Repository filtering:** Honors `.gitignore`, skips binary assets, and supports include/exclude glob patterns.
* **Token accounting:** Reports exact token counts per file and for the whole bundle to guard context-window limits.
* **Tree-sitter `--compress`:** Extracts function signatures, types, and module skeletons while it drops implementation bodies.
* **Secretlint scan:** Scans output files for leaked API keys, tokens, and credentials before export.

---

## Architectural Trade-offs and Limitations

* **Monolithic snapshot model:** Repacking an entire repo wastes tokens on unchanged files during iterative multi-turn coding.
* **Node.js startup cost:** Runs out-of-process with JavaScript overhead instead of sharing a live workspace AST cache.
* **Static output file:** Produces a point-in-time dump that drifts stale as soon as an agent edits code.
* **Heuristic secret scan:** Secretlint helps as defense-in-depth, yet cannot replace host-side credential isolation or egress scanning.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Combines `.gitignore` filtering, per-file token budgets, Tree-sitter skeleton mode, and secret scanning in one simple command.
* Gives developers quick visibility into which files dominate prompt token cost.

### How Sharbh Outperforms or Uses It

* **Incremental `srx-index`:** Sharbh maintains live Tree-sitter ASTs, `SCIP` symbol graphs, and SQLite FTS5 indexes in Rust. Agents pull only changed or relevant skeletons instead of whole-repo dumps.
* **Exact `models.dev`-backed budgets:** Token accounting runs inside `srx-agent` against the active model's real window and cost tiers.
* **Optional export command:** Sharbh offers a pure-Rust repo-bundle exporter with built-in secret scrubbing and `CAS` storage.

### Structural Weaknesses Sharbh Refuses to Inherit

* Static full-repo dumps that invalidate prompt KV caches on every edit.
* Duplicate Node.js CLI runtimes parsing files outside `srx-index`.
* Reliance on post-hoc regex scans instead of zero-secret child environments.

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Code2Prompt Dossier](../code2prompt/README.md)
* [Headroom Dossier](../headroom/README.md)
* [Design Directory Index](../INDEX.md)

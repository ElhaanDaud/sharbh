# Context Mode (`mksglu/context-mode`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source Repository:** `https://github.com/mksglu/context-mode` (formerly `claude-context-mode`)
* **Access and License:** Source-available **Elastic License 2.0 (`ELv2`)** — excluded from bundling; clean-room reference only
* **Language / Stack:** Node.js MCP server and plugin (`~/.context-mode`), polyglot subprocess runner (`ctx_execute`), and SQLite FTS5/BM25 index
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mksglu/context-mode` | SPDX `NOASSERTION` | release `v2.2.22` | stars `42,988` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

Context Mode virtualizes large MCP tool payloads and shell outputs so raw multi-kilobyte dumps do not flood the agent context window.

* **Polyglot sandbox (`ctx_execute`):** Runs data-heavy commands inside subprocesses across Node.js, Python, Bash, Go, and Rust.
* **SQLite FTS5 + BM25 indexing:** Indexes raw stdout, browser DOM snapshots, docs, and GitHub issue lists inside a local SQLite database.
* **Query-driven slicing:** Returns only short BM25-ranked snippets that match the agent query. Reported payload cuts reach `95–99%`.
* **Session continuity:** Tracks active files, constraints, and checkpoints locally to survive long sessions and context resets.

---

## Architectural Trade-offs and Limitations

* **Non-OSI `ELv2` license:** `ELv2` bars hosted-service competition and violates Sharbh's Cargo and bundle allowlist in [AGENTS.md](../../AGENTS.md).
* **Subprocess sandbox gap:** Running arbitrary Node.js or Python scripts via `ctx_execute` lacks Landlock, seccomp, or Seatbelt kernel isolation.
* **Duplicate SQLite store:** Storing a separate `~/.context-mode` database fragments indexing state outside Sharbh's unified `srx-index.db`.
* **Extra MCP server hop:** Adds Node.js startup cost and tool-schema tokens on every agent session.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Replaces huge raw tool dumps with indexed SQLite FTS5/BM25 retrieval over local output payloads.
* Extends effective coding session duration by keeping active files and constraints visible across compactions.

### How Sharbh Outperforms or Uses It

* **Clean-room pure-Rust FTS5 virtualization:** Sharbh indexes large tool outputs inside `srx-index.db` (per [ADR-0003](../../adr/0003-search.md)) with zero `ELv2` code copied.
* **Confined execution:** Sharbh executes ephemeral scripts inside `WASI 0.3` or confined `psychoscript` sandboxes (per [ADR-0007](../../adr/0007-sandbox.md)) under `Tier 1`/`Tier 2` isolation.
* **Unified `HolisticCheckpoint`:** Session state lives inside `srx-kernel.db`, never in a fragmented plugin directory.

### Structural Weaknesses Sharbh Refuses to Inherit

* `ELv2` source-available licensing inside core ADE components.
* Unconfined Node.js and Python subprocesses running arbitrary agent code.
* Separate SQLite index files outside `srx-index`.

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [ADR-0003: Local Search Backend](../../adr/0003-search.md)
* [ADR-0007: PTC and Extension Boundary](../../adr/0007-sandbox.md)
* [Design Directory Index](../README.md)

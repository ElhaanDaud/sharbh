# Context Mode (`mksglu/context-mode`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source / Distribution:** [mksglu/context-mode](https://github.com/mksglu/context-mode)
* **Access & License:** Source-available, non-OSI **Elastic License 2.0 (`ELv2`)** (formerly `claude-context-mode`; excludes hosted-service competition; excluded from Sharbh bundling, clean-room reference only)
* **Language / Stack:** Node.js MCP server and plugin (`~/.context-mode/context.db`), polyglot subprocess runner (`ctx_execute`), and SQLite `FTS5` / `BM25` index
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Context Mode (`mksglu/context-mode`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mksglu/context-mode` | SPDX `NOASSERTION` | release `v2.2.22` | stars `42,988` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Context Mode (`v2.2.22`) virtualizes large MCP tool payloads, fetched docs, and shell output so raw multi-kilobyte dumps do not flood coding-agent context windows.

* **Think-in-code execution (`ctx_execute`):** Runs short scripts across Node.js, Python, Bash, Go, and Rust subprocesses, returning only concise `stdout` instead of raw multi-file payloads.
* **Batch and file helpers:** Ships `ctx_batch_execute` for parallel command/query batches and `ctx_execute_file` for targeted file transformation outside model context.
* **SQLite `FTS5` + `BM25` knowledge index:** Chunks Markdown docs, DOM snapshots, and tool outputs by headings/code blocks into a per-project SQLite database (`~/.context-mode/context.db`).
* **Query-driven retrieval (`ctx_search`):** Ranks stored chunks with `BM25` so agents pull only relevant snippets instead of rereading full files (reported 95–99% payload reduction).
* **URL and doc ingestion:** Provides `ctx_index` and `ctx_fetch_and_index` to fetch external documentation directly into SQLite without polluting prompt history.
* **Lifecycle session continuity:** Hooks `PreToolUse`, `PostToolUse`, `PreCompact`, and `SessionStart` to snapshot active files, decisions, tasks, and errors across auto-compaction.
* **Diagnostic CLI tools:** Includes `ctx_stats`, `ctx_doctor`, and `ctx_upgrade` for inspecting index savings, database health, and plugin versions.
* **Elastic License 2.0 boundary:** Distributes source under `ELv2`, forbidding managed or paid third-party hosted offerings and blocking inclusion in Sharbh's `MIT` core.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Diagnostic commands (`ctx_stats`, `ctx_doctor`, `ctx_upgrade`) and plugin setup runners. |
| TUI | None | Operates invisibly behind MCP tool calls and agent lifecycle hooks. |
| Desktop GUI | None | No standalone desktop GUI. |
| IDE | Partial | Integrates as an MCP server and hook plugin inside Claude Code, Cursor, Pi, and compatible clients. |
| Web | None | No hosted IDE web surface (`ELv2` restricts managed third-party hosting). |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Per-project store path:** Writes indexed chunks and session events inside `~/.context-mode/context.db`, outside repo-tracked or unified ADE databases.
* **Legacy name redirect:** Formerly published as `claude-context-mode` before rebranding to `context-mode` for multi-client MCP compatibility.
* **Hook event wiring:** Requires registering `PreToolUse`, `PostToolUse`, `PreCompact`, and `SessionStart` hooks to preserve continuity across compactions.
* **Runtime prerequisite:** Depends on Node.js plus whichever scripting interpreters (`python3`, `bash`, `go`, `rustc`) `ctx_execute` invokes.

---

## Architecture

```mermaid
flowchart LR
  Agent["Coding Agent Loop"] --> Hooks["Lifecycle Hooks (PreCompact / SessionStart)"]
  Agent --> Exec["ctx_execute / ctx_batch_execute (Subprocess)"]
  Agent --> Fetch["ctx_index / ctx_fetch_and_index"]
  Exec --> FTS["~/.context-mode/context.db (SQLite FTS5 + BM25)"]
  Fetch --> FTS
  FTS --> Search["ctx_search (Ranked Snippets Only)"]
```

* Sharbh replaces the Node.js MCP hop and separate `ELv2` store with unified `srx-index.db` virtualization and `WASI 0.3` / `psychoscript` sandboxing.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `42,988` GitHub stars, release `v2.2.22`, pushed `2026-12-20`, SPDX `NOASSERTION` (`mksglu/context-mode`, `ELv2` license).
* **Reported token reduction:** Upstream documentation claims 95–99% payload reduction on verbose tool outputs and fetched docs via `ctx_execute` and `BM25` slicing.
* **Benchmark note:** Sharbh contains no measured latency or retry-rate comparison between `context-mode` and native `srx-index` + `CAS` virtualization.

---

## Architectural Trade-offs, Security & User Pain Points

* **Non-OSI `ELv2` license:** Violates Sharbh's `MIT` Cargo and bundle allowlist in [AGENTS.md](../../AGENTS.md) and prohibits commercial hosted deployments.
* **Unconfined subprocess risk:** Running arbitrary agent-authored Python, Node.js, or Bash via `ctx_execute` lacks `Landlock`, `seccomp`, or `Seatbelt` kernel isolation.
* **Fragmented SQLite state:** Maintaining `~/.context-mode/context.db` duplicates full-text indexes outside `srx-index.db` and creates stale-cache drift.
* **Extra Node.js MCP hop:** Adds process startup overhead and permanent tool-schema prompt tokens across every agent session.
* **URL fetch egress exposure:** `ctx_fetch_and_index` pulls remote content directly from the MCP host unless gated by explicit egress allowlists and prompt-injection filtering.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Practical demonstration of shifting raw tool dumps out of LLM context into local SQLite `FTS5` / `BM25` search (`ctx_search`).
* Thoughtful `PreCompact` and `SessionStart` hook integration that keeps active files, errors, and decisions visible across long sessions.

### How Sharbh Outperforms or Uses It
* **Clean-room pure-Rust virtualization:** Indexes large tool outputs, docs, and logs directly inside `srx-index.db` (per [ADR-0003](../../adr/0003-search.md)) with zero `ELv2` code copied.
* **Kernel-confined execution:** Replaces raw subprocess `ctx_execute` with `WASI 0.3` and confined `psychoscript` PTC execution (per [ADR-0007](../../adr/0007-sandbox.md)) under `Tier 1`/`Tier 2` isolation.
* **Unified `HolisticCheckpoint`:** Persists session continuity, decisions, and active files inside `srx-kernel.db`, eliminating fragmented plugin directories.
* **Policy-gated doc fetches:** Routes remote documentation fetches through `AgentPolicyGate` and the host egress proxy before indexing.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `ELv2` source-available code, prompts, or schemas inside Sharbh core crates or bundles.
* No unconfined Node.js/Python subprocess runners executing arbitrary agent-generated scripts.
* No duplicate `~/.context-mode` SQLite stores competing with `srx-index.db`.

---

## Primary Sources

* [mksglu/context-mode GitHub repository](https://github.com/mksglu/context-mode)
* [Context Mode documentation portal](https://mksg.lu/)
* [Elastic License 2.0 overview](https://www.elastic.co/licensing/elastic-license)

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [ADR-0003: Local Search Backend](../../adr/0003-search.md)
* [ADR-0007: PTC and Extension Boundary](../../adr/0007-sandbox.md)
* [Design Directory Index](../README.md)

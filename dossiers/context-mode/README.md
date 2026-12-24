# Context Mode (`mksglu/context-mode`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source / Distribution:** [mksglu/context-mode](https://github.com/mksglu/context-mode)
* **Access & License:** Source-available, non-OSI **Elastic License 2.0 (`ELv2`)** (formerly `claude-context-mode`; excludes hosted-service competition; excluded from Sharbh bundling, clean-room reference only)
* **Language / Stack:** Node.js MCP server and plugin (`~/.context-mode/context.db`), polyglot subprocess runner (`ctx_execute`), and SQLite `FTS5` / `BM25` index
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Context Mode (`mksglu/context-mode`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mksglu/context-mode` | SPDX `NOASSERTION` | release `v2.2.23` | stars `43,508` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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
* **Elastic License 2.0 boundary:** Distributes source under `ELv2`, forbidding managed or paid third-party hosted offerings and blocking inclusion in Sharbh's `Apache-2.0` core.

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

## Release Notes and Evolution

* **Rebrand and multi-client shift (`v2.2.22`, pushed `2026-12-20`):** Originally published as `claude-context-mode`, the project renamed to `context-mode` (`mksglu/context-mode`, `42,988` stars) to serve Claude Code, Cursor, Pi, and compatible MCP clients.
* **Index and sandbox expansion:** Releases pair a polyglot subprocess runner (`ctx_execute`, `ctx_batch_execute`, `ctx_execute_file`) with SQLite `FTS5` + `BM25` search (`ctx_index`, `ctx_fetch_and_index`, `ctx_search`).
* **Lifecycle continuity:** Plugin updates hook `PreToolUse`, `PostToolUse`, `PreCompact`, and `SessionStart` to persist active files, decisions, tasks, and errors across auto-compaction.
* **Diagnostics suite:** Ships `ctx_stats`, `ctx_doctor`, and `ctx_upgrade` for savings reports, health checks, and version upgrades.
* **License constraint:** Source uses non-OSI **Elastic License 2.0 (`ELv2`)** (GitHub SPDX reports `NOASSERTION`), blocking managed third-party hosting and Sharbh `MIT` bundling.
* **Release-history note:** Per-tag changelog entries before `v2.2.22` are unverified in local cache.

---

## Settings, Configuration, and Feature Matrix

| Tool / Hook / Path | Purpose | Runtime Prerequisite | Sharbh Mapping (`srx-index` / `srx-kernel`) |
| --- | --- | --- | --- |
| `ctx_execute` | Run script, return concise `stdout` | Node.js + target interpreter | `WASI 0.3` / `psychoscript` (`ADR-0007`) |
| `ctx_batch_execute` | Parallel command/query batch | Node.js subprocesses | Bounded `srx-kernel` batch tool |
| `ctx_execute_file` | Transform file outside prompt | Node.js + file access | Kernel-confined CAS transform |
| `ctx_index` / `ctx_fetch_and_index` | Chunk docs/URLs into SQLite | Host network egress | Egress-gated `srx-index.db` (`ADR-0003`) |
| `ctx_search` | `BM25` snippet retrieval | `~/.context-mode/context.db` | Hybrid `BM25` + vector `srx-index.db` |
| `ctx_stats` / `ctx_doctor` / `ctx_upgrade` | Savings, health, updates | Plugin CLI | Native `srx` telemetry + diagnostics |
| `PreToolUse` / `PostToolUse` | Intercept verbose tool payloads | Client hook config | Built-in `srx` context virtualization |
| `PreCompact` / `SessionStart` | Persist state across compaction | Client hook config | `HolisticCheckpoint` in `srx-kernel.db` |

* **Store location:** Writes `~/.context-mode/context.db` per user home rather than inside a unified ADE database.
* **Interpreter chain:** `ctx_execute` invokes `python3`, `bash`, `go`, `rustc`, or Node.js installed on the host.

---

## Developer Workflow Analysis

1. **Install MCP server and hooks:** A developer registers `context-mode` as a Node.js MCP plugin and wires `PreToolUse`, `PostToolUse`, `PreCompact`, and `SessionStart`.
2. **Offload heavy output:** Instead of dumping multi-kilobyte logs or files into chat, the agent runs `ctx_execute` or `ctx_execute_file` to emit concise `stdout`.
3. **Index docs and URLs:** Large Markdown docs, DOM snapshots, or fetched pages enter `~/.context-mode/context.db` chunked by headings and code blocks.
4. **Retrieve focused snippets:** The agent queries `ctx_search` (`FTS5` + `BM25`) to read only ranked excerpts (upstream claims `95–99%` payload reduction).
5. **Survive compaction:** Before and after compaction, hooks reload active files, tasks, errors, and decisions.
6. **Audit savings:** Developers run `ctx_stats` and `ctx_doctor` to inspect database health and reported token cuts.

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

## SWOT Analysis

* **Strengths:** Strong pattern for virtualizing large payloads into SQLite `FTS5`/`BM25`, cross-client MCP hooks, and `42,988` GitHub stars (`v2.2.22`).
* **Weaknesses:** Non-OSI `ELv2` license blocks Sharbh bundling and hosted offerings; adds a Node.js MCP hop, duplicate SQLite store, and unconfined subprocesses.
* **Opportunities:** Clean-room adoption of tool-output virtualization and `PreCompact` continuity cuts prompt tokens inside `srx-index.db` (`ADR-0003`).
* **Threats:** Unconfined `ctx_execute` scripts and ungated `ctx_fetch_and_index` URL fetches expand prompt-injection and host-compromise surface.

---

## Competitive Positioning and TCO

| Dimension | Context Mode (`v2.2.22`) | Sharbh `srx-index` + `WASI` Target |
| --- | --- | --- |
| License | Source-available `ELv2` (non-OSI) | Clean-room `MIT` core |
| Runtime | Node.js MCP + host interpreters | Native Rust inside `srxd` |
| Storage | Separate `~/.context-mode/context.db` | Unified `srx-index.db` + `srx-kernel.db` |
| Script sandbox | Unconfined subprocesses | `WASI 0.3` / `psychoscript` (`ADR-0007`) |
| URL fetch gate | Direct MCP host fetch | `AgentPolicyGate` + egress proxy |
| Schema overhead | Permanent MCP tool schemas | In-daemon virtualization, zero hop |

* **Compliance TCO:** Building a clean-room `MIT` replacement avoids `ELv2` legal review friction and eliminates Node.js plugin drift.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Token-conscious engineer:** Wants verbose logs and docs out of prompt history without losing searchable facts.
* **Multi-client MCP user:** Wants identical `ctx_search` behavior across Claude Code, Cursor, and Pi.
* **Enterprise security lead:** Wants sandboxed script transforms and egress-checked doc fetches without `ELv2` terms.
* **Switching costs:** Low; developers drop `~/.context-mode/context.db` caches and use native `srx-index` retrieval with no repo schema migration required.

---

## STRIDE Threat Model

| Category | Risk in Context Mode (`v2.2.22`) | Mitigation in Sharbh (`srx-index` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Spoofed external doc replaces indexed truth | Verify origin + tag fetched chunks with `TrustRank` |
| **Tampering** | Prompt injection hidden inside fetched HTML/docs | Filter ingested content before `srx-index.db` write |
| **Repudiation** | Unaudited `ctx_execute` shell/script actions | Record confined execution receipts in `srx-audit.db` |
| **Information Disclosure** | Script reads host secrets or dumps env vars | Run inside `WASI 0.3` / `Tier 1–2` OS isolation |
| **Denial of Service** | Unbounded index growth or runaway subprocess | Quota-cap CAS/index storage + CPU/wall timeouts |
| **Elevation of Privilege** | Arbitrary Python/Node/Bash executes on host | Remove unconfined host runner; gate via `Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `ELv2` code leaks into core | License violation for `MIT` repo | High | License scan in CI | Strict clean-room study; zero copied files |
| Unconfined `ctx_execute` escape | Host file or secret modification | High | Sandbox policy violation | Require `WASI 0.3` / `psychoscript` confinement |
| Stale `~/.context-mode` cache | Agent reads outdated docs | Medium | File hash / mtime mismatch | Content-addressed `srx-index.db` invalidation |
| Missing host interpreter | Tool call fails mid-loop | Low | Subprocess exit ENOENT | Embedded `WASI` / `psychoscript` runtime |
| Malicious fetched URL | Indirect prompt injection | High | Egress / taint filter alert | Host egress allowlist + `TrustRank` quarantine |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Token-conscious solo developers and multi-client `MCP` users on `Claude Code`, `Cursor`, and `Pi` seeking 95–99% payload reduction on verbose logs and docs. |
| **Positioning & Messaging** | Rebranded from `claude-context-mode` to `Context Mode` (`v2.2.23`, `43,508` stars) as universal context virtualization using `ctx_execute` and SQLite `FTS5`/`BM25`. |
| **Distribution & Acquisition Channels** | Spreads virally via `mksglu/context-mode`, npm plugin installs, and `PreToolUse`/`PostToolUse`/`PreCompact`/`SessionStart` hook setups across `MCP` clients. |
| **Pricing, Packaging & Monetization** | Source-available under non-OSI `Elastic License 2.0` (`ELv2`, GitHub SPDX `NOASSERTION`), free for local self-use while forbidding managed third-party hosted services (`Undisclosed` commercial plan). |
| **Sales Motion & Adoption Loop** | Instant bottom-up install: developers register `ctx_execute` and `ctx_search`, measure claimed savings with `ctx_stats`, and standardize hooks across client setups. |
| **Ecosystem, Partnerships & Moats** | Gains traction from multi-client `MCP` hook portability and high star velocity, though `ELv2` blocks commercial ADE bundling and hosted multi-tenant adoption. |
| **Retention, Expansion & Risks** | Risks compliance rejections over `ELv2`, unconfined host subprocesses in `ctx_execute`, duplicate `~/.context-mode/context.db` drift, and ungated URL fetch egress. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams blocked by non-OSI `ELv2` licensing restrictions, unconfined Python/Node/Bash `ctx_execute` scripts, or extra Node.js `MCP` overhead.
* **Migration & proof-of-value:** Replace `~/.context-mode/context.db` and Node.js hooks cleanly with native `MIT` `srx-index.db` virtualization (`ADR-0003`), `WASI 0.3`/`psychoscript` execution (`ADR-0007`), `HolisticCheckpoint` in `srx-kernel.db`, and `AgentPolicyGate` URL filtering.
* **Counter-messaging:** Keep 95%+ verbose-payload virtualization inside a single `MIT` pure-Rust `srxd` binary with zero `ELv2` legal friction and real kernel isolation.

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

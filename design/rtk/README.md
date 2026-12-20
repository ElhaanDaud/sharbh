# RTK — Rust Token Killer (`rtk-ai/rtk`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source Repository:** `https://github.com/rtk-ai/rtk`
* **Access and License:** Open-source **`Apache-2.0`** core (commercial governance features offered under `RTK Pro`)
* **Language / Stack:** Zero-dependency statically linked Rust CLI proxy binary
* **Sharbh Verdict:** **`Supersede`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rtk-ai/rtk` | SPDX `Apache-2.0` | release `v1.4.0` | stars `90,432` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts and Technical Mechanisms

RTK sits between a shell and an AI coding agent to strip noisy terminal output before it enters the LLM context window.

* **Command output filters:** Intercepts `git status`, `cargo test`, `pytest`, `npm test`, `ls`, and `docker logs` stdout and stderr streams.
* **Noise removal:** Strips ANSI progress bars, passing test noise, blank lines, and redundant headers. It keeps counts, file lists, and failure traces.
* **Claimed performance:** Cuts `60–90%` of raw command-output tokens with roughly `10–25 ms` execution overhead per command.
* **Agent integration:** Hooks into Claude Code, Cursor, Aider, Windsurf, Cline, OpenCode, and Copilot via shell wrappers or hooks.

---

## Architectural Trade-offs and Limitations

* **Shell-only scope:** RTK misses MCP JSON arrays, file reads, RAG chunks, system-prompt "hello tax", and provider KV-cache drift.
* **Lossy output without recovery:** Dropping lines permanently can hide context and force extra agent retry turns that erase net token savings.
* **Independent eval variance:** External tests show strong raw stdout cuts, yet total session-cost savings depend on retry behavior and non-shell traffic.
* **Wrapper fragility:** Shell-alias interception misses commands invoked directly via exec syscalls or embedded PTY runners.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Ships as a fast, zero-dependency Rust binary with low latency overhead.
* Targets the highest-noise developer commands (`cargo test`, `pytest`, `git status`, and container logs) with readable summaries.

### How Sharbh Outperforms or Uses It

* **Native PTY-stream filter inside `srx-pty` and `srx-agent`:** Sharbh applies structured output reducers directly on typed `OSC 133` command blocks with zero shell-alias hacks.
* **Lossless `CAS` recovery:** Unlike lossy filtering, Sharbh writes full raw stdout and stderr to `CAS`. Agents fetch exact slices with `read_cas_span` instead of rerunning slow builds.
* **Full-stack token budget:** Sharbh pairs shell filtering with JSON compaction, SQLite FTS5 slicing, KV-cache prefix pinning, `<1k`-token prompts, and `SKILL.md` stubs.

### Structural Weaknesses Sharbh Refuses to Inherit

* Lossy terminal truncation without recoverable raw storage.
* Shell-only coverage that leaves MCP payloads and system prompts uncompressed.
* Separate `RTK Pro` commercial governance split outside Sharbh's `Cedar` policy engine.

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Headroom Dossier](../headroom/README.md)
* [Terminal and Multiplexer Feature Spec](../../features/terminal.md)
* [Design Directory Index](../INDEX.md)

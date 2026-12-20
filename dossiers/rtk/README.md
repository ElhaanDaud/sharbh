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

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Zero-dependency Rust binary (`rtk init`, `rtk gain`, rewritten proxy commands). |
| **TUI** | None | Prints formatted savings summaries to stdout. |
| **Desktop GUI** | None | No desktop app ships. |
| **IDE** | Indirect | Wires `PreToolUse` shell hooks into Claude Code, Cursor, Copilot CLI, Gemini CLI, and Cline. |
| **Web** | None | No hosted IDE ships (commercial `RTK Pro` governance is separate). |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Hook installer flags:** `rtk init -g --agent <cursor|gemini|codex> --dry-run` previews and installs global or per-agent rewrite hooks.
* **Savings dashboard:** `rtk gain --history` reports cumulative bytes and estimated tokens stripped over time.
* **Config exclusions:** `~/.config/rtk/config.toml` defines `exclude_commands` lists to leave sensitive or raw-output commands untouched.

---

## Core Concepts and Technical Mechanisms

RTK sits between a shell and an AI coding agent to strip noisy terminal output before it enters the LLM context window.

* **Command output filters:** Intercepts `git status`, `cargo test`, `pytest`, `npm test`, `ls`, and `docker logs` stdout and stderr streams.
* **Noise removal:** Strips ANSI progress bars, passing test noise, blank lines, and redundant headers. It keeps counts, file lists, and failure traces.
* **Claimed performance:** Cuts `60–90%` of raw command-output tokens with roughly `10–25 ms` execution overhead per command.
* **Agent integration:** Hooks into Claude Code, Cursor, Aider, Windsurf, Cline, OpenCode, and Copilot via `PreToolUse` hooks or shell wrappers.
* **Config-driven exclusions:** Reads `~/.config/rtk/config.toml` (`exclude_commands`) so callers opt specific commands out of compression.

```mermaid
flowchart LR
    Call["Agent Shell Tool Call"] --> Hook["PreToolUse Hook / rtk Proxy"]
    Hook --> Filter["Command Output Filter (cargo / git / pytest)"]
    Filter --> Summary["Compressed Summary (60-90% Smaller)"]
    Summary --> Ctx["LLM Context Window"]
```

---

## Release Notes and Feature Evolution

* **`v1.4.0` (`pushed 2026-12-18`, `90,432` stars, `Apache-2.0` core plus `RTK Pro`):** Zero-dependency Rust CLI proxy adding `rtk init -g --agent --dry-run`, `rtk gain --history`, Unix `PreToolUse` hook rewrites, and `~/.config/rtk/config.toml` exclusions.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / File / Hook | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Agent hook setup** | `rtk init -g --agent <name> --dry-run` | Previews or writes global agent rewrite hooks | Native `srx-pty` `OSC 133` reducers |
| **Savings audit** | `rtk gain --history` | Shows saved bytes and estimated tokens | `srx stats --tokens` |
| **User config** | `~/.config/rtk/config.toml` | `exclude_commands`, awareness levels | Typed `.srx/config.toml` |
| **Transparent rewrite** | `PreToolUse` hook | Rewrites shell commands to `rtk <cmd>` | Lossless `CAS` + `read_cas_span` |
| **Commercial tier** | `RTK Pro` | Separate enterprise governance controls | Built-in `MIT` `Cedar` engine |

---

## Developer Workflow Analysis

1. **Preview integration:** Developer runs `rtk init -g --agent cursor --dry-run` to inspect planned hook edits before writing disk files.
2. **Intercept commands:** Agent shell calls pass transparently through the `PreToolUse` hook into `rtk`'s rewrite registry.
3. **Measure savings:** Developer runs `rtk gain --history` to verify token reductions across `git`, `cargo test`, and `pytest`.
4. **Tune exclusions:** Developer adds raw-required tools to `exclude_commands` inside `~/.config/rtk/config.toml`.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `90,432` GitHub stars (`rtk-ai/rtk`, release `v1.4.0`, pushed `2026-12-18`).
* **Claimed output reduction:** Reports `60–90%` raw stdout token savings at `10–25 ms` per command.
* **Net session cost:** End-to-end token savings including retry turns after lossy drops remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Lossy output hazard (pain point):** Dropping failure context without raw storage forces agents to rerun slow builds.
* **Shell-only blind spot (pain point):** Misses large MCP JSON arrays, file reads, RAG chunks, and KV-cache drift.
* **Wrapper bypass:** Direct `exec` syscalls or embedded PTY runners sidestep shell-alias rewrites.
* **Commercial governance split:** Keeps team policy controls inside closed `RTK Pro` instead of `Apache-2.0` core.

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

## Primary Sources

* [rtk-ai/rtk GitHub Repository](https://github.com/rtk-ai/rtk)
* [RTK Releases (`v1.4.0`)](https://github.com/rtk-ai/rtk/releases)

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Headroom Dossier](../headroom/README.md)
* [Terminal and Multiplexer Feature Spec](../../features/terminal.md)
* [Design Directory Index](../README.md)

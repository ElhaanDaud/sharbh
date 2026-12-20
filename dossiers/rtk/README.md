# RTK — Rust Token Killer (`rtk-ai/rtk`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source / Distribution:** [rtk-ai/rtk](https://github.com/rtk-ai/rtk)
* **Access & License:** Open-source core, **Apache-2.0** (commercial governance features sold separately under `RTK Pro`)
* **Language / Stack:** Zero-dependency statically linked Rust CLI wrapper and background proxy daemon (`rtk-proxy`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **RTK — Rust Token Killer (`rtk-ai/rtk`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rtk-ai/rtk` | SPDX `Apache-2.0` | release `v1.4.0` | stars `90,432` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Zero-dependency Rust binary (`rtk init`, `rtk gain`, `rtk-proxy`, rewritten proxy commands). |
| **TUI** | None | Prints formatted savings summaries to stdout; non-interactive filter pipeline. |
| **Desktop GUI** | None | No desktop app ships. |
| **IDE** | Indirect | Wires `PreToolUse` shell hooks into Claude Code, Cursor, Copilot CLI, Gemini CLI, Windsurf, and Cline. |
| **Web** | None | No hosted IDE ships (commercial `RTK Pro` governance/analytics are separate). |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Hook installer flags:** `rtk init -g --agent <cursor|gemini|codex> --dry-run` previews and installs global or per-agent rewrite hooks without hand-editing JSON settings.
* **Savings dashboard:** `rtk gain --history` reports cumulative bytes and estimated tokens stripped per command family over time.
* **Config exclusions:** `~/.config/rtk/config.toml` defines `exclude_commands` lists to leave sensitive or raw-output commands untouched.
* **`tee` raw-output recovery:** Mirrors raw stdout/stderr when compacted output truncates diagnostic clues needed on retries.
* **`rtk-proxy` API daemon:** Sits between agent clients and LLM provider endpoints to trim redundant payload bytes while protecting KV-cache prefixes.

---

## Core Concepts and Technical Mechanisms

RTK (`v1.4.0`) intercepts noisy developer CLI stdout/stderr and provider traffic to cut LLM token consumption (reported 60–90% on raw command outputs) with low Rust execution overhead.

* **Command-specific output reducers:** Filters `git status`, `cargo test`, `pytest`, `npm test`, `ls`, and `docker logs` streams by stripping ANSI progress bars, passing-test noise, blank lines, and redundant headers while keeping counts, file lists, and failure traces.
* **Transparent `PreToolUse` hooks:** Installs agent hooks that rewrite commands such as `git status` or `cargo test` through `rtk` without requiring manual prompt changes.
* **Background `rtk-proxy` daemon:** Inspects API traffic to strip redundant bytes and support routing selected calls to lower-cost models while preserving prompt-cache prefixes.
* **Raw `tee` and recovery paths:** Duplicates or falls back to raw output streams when full debugging visibility or error recovery is needed.
* **Config-driven exclusions and passthrough:** Reads `~/.config/rtk/config.toml` (`exclude_commands`) and leaves unrecognized binaries untouched on stdout/stderr.
* **Multi-client onboarding:** Supports Claude Code, Cursor, Aider, Windsurf, Cline, OpenCode, and Copilot via `rtk init` hooks and wrapper configs.
* **Zero-dependency static binary:** Compiles cleanly to a single fast Rust binary with roughly `10–25 ms` reported command overhead.
* **Commercial split (`RTK Pro`):** Separates permissive `Apache-2.0` local filtering from commercial team governance and analytics.

```mermaid
flowchart LR
    Call["Agent Shell Tool Call"] --> Hook["PreToolUse Hook / rtk Proxy"]
    Hook --> Filter["Command Output Filter (cargo / git / pytest)"]
    Filter --> Summary["Compressed Summary (60-90% Smaller)"]
    Filter --> Tee["tee Raw Recovery Path"]
    Summary --> Ctx["LLM Context Window"]
```

---

## Release Notes and Feature Evolution

* **`v1.4.0` (`pushed 2026-12-18`, `90,432` stars, `Apache-2.0` core plus `RTK Pro`):** Zero-dependency Rust CLI proxy adding `rtk init -g --agent --dry-run`, `rtk gain --history`, Unix `PreToolUse` hook rewrites, `rtk-proxy`, and `~/.config/rtk/config.toml` exclusions.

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

* **Adoption snapshot:** `90,432` GitHub stars (`rtk-ai/rtk`, release `v1.4.0`, pushed `2026-12-18`, SPDX license `Apache-2.0`).
* **Claimed output reduction:** Reports `60–90%` raw stdout token savings at `10–25 ms` per command.
* **Net session cost:** End-to-end token savings including retry turns after lossy drops remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Lossy output hazard (pain point):** Dropping failure context without raw storage forces agents to rerun slow builds and erodes net token savings.
* **Shell-only blind spot (pain point):** Misses large MCP JSON arrays, file reads, RAG chunks, `<hello tax>` system prompts, and KV-cache drift.
* **Wrapper bypass and fragility:** Direct `exec` syscalls, embedded PTY runners, quoted pipelines, and nested shells break or bypass `PreToolUse` rewrites.
* **Commercial governance split:** Keeps team policy controls inside closed `RTK Pro` instead of `Apache-2.0` core.
* **Proxy trust boundary:** Routing LLM provider keys through a separate `rtk-proxy` daemon widens secret exposure unless anchored in a single host egress proxy.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Zero-dependency static Rust binary delivering low-overhead reductions across the noisiest developer commands (`cargo test`, `pytest`, `git status`, `docker logs`).
* Practical `PreToolUse` automation, `rtk init`, `rtk gain --history`, and `tee` raw-recovery patterns for terminal-heavy coding agents.

### How Sharbh Outperforms or Uses It
* **Native `OSC 133` PTY reducers:** Applies deterministic pure-Rust shell, JSON, and AST reducers directly on typed `OSC 133` blocks inside `srx-pty` and `srx-agent` — zero shell-alias hacks.
* **Always-on lossless `CAS`:** Streams full raw stdout and stderr into `srx-cas`; agents fetch exact missing lines via `read_cas_span` instead of rerunning slow builds.
* **Full-stack token engine:** Combines command filtering with SQLite `FTS5`/`BM25` slicing, KV-cache prefix pinning, `<1k`-token minimal prompts, and `SKILL.md` stubs.
* **Single egress and policy plane:** Replaces separate `rtk-proxy` and `RTK Pro` governance with Sharbh's `AgentPolicyGate`, `Cedar` rules, and host credential-injecting egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* No lossy command truncation lacking mandatory lossless `CAS` recovery.
* No shell-only optimization leaving MCP JSON payloads and system prompts bloated.
* No separate commercial governance daemon outside Sharbh's unified `MIT` core and `Cedar` policy engine.

---

## Primary Sources

* [rtk-ai/rtk GitHub repository](https://github.com/rtk-ai/rtk)
* [RTK Releases (`v1.4.0`)](https://github.com/rtk-ai/rtk/releases)
* [RTK official site and documentation](https://www.rtk-ai.app/)

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Headroom Dossier](../headroom/README.md)
* [Terminal and Multiplexer Feature Spec](../../features/terminal.md)
* [Design Directory Index](../README.md)

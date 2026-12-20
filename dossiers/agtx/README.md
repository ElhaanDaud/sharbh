# agtx (`fynnfluegge/agtx`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [fynnfluegge/agtx](https://github.com/fynnfluegge/agtx)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Rust TUI (~94% of codebase), SQLite blackboard (`~/.config/agtx/`), dedicated `tmux` server (`agtx server tmux`), built-in `stdio` MCP server (`agtx mcp-serve`), optional QR-paired mobile web monitor over LAN/Tailscale
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **agtx** (`fynnfluegge/agtx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fynnfluegge/agtx` | SPDX `Apache-2.0` | release `v1.0.7` | stars `1,770` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`agtx` (`v1.0.7`) is a Rust-native terminal-first "blackboard" orchestrator managing multiple CLI coding agents (`Claude Code`, `Codex`, `Cursor`, `OpenCode`, `Grok`, `Gemini CLI`) in parallel over isolated Git worktrees and `tmux` panes.

* **Five-stage SQLite Kanban blackboard:** Tracks task lifecycles across *Backlog*, *Planning*, *Running*, *Review*, and *Done* with dependency edges stored in `~/.config/agtx/`.
* **Per-phase agent handovers:** Lets different models or CLI harnesses own planning, implementation, and review while keeping state strictly on the SQLite blackboard rather than shared terminal scrollback.
* **Built-in `stdio` MCP (`agtx mcp-serve`):** Exposes board reads, task creation, skill bundles (`/agtx:sweep`, `/agtx:oneshot`), and phase transitions directly to orchestrator agents.
* **Per-task Git worktree isolation:** Provisions one isolated worktree under `.agtx/worktrees/` per active task so parallel edits never collide in the main checkout.
* **Dedicated `tmux` server (`agtx server tmux`):** Runs each task inside an isolated `tmux` window so operators can jump in live to inspect output or answer permission prompts.
* **QR-paired mobile monitoring:** Offers an optional local LAN/Tailscale web app for checking board progress away from the keyboard without SSH.
* **Permissive Rust reuse base:** ~94% pure Rust under `Apache-2.0`, making its blackboard schema and handover state concepts clean to adapt behind Sharbh traits.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `agtx`, `agtx server tmux`, and `agtx mcp-serve` subcommands. |
| TUI | Full | Flagship Rust Kanban terminal UI navigating tasks, panes, and live agent statuses. |
| Desktop GUI | None | Terminal-first; no native desktop GUI app. |
| IDE | Indirect | Works alongside IDE agents via `agtx mcp-serve` and skill commands (`/agtx:sweep`, `/agtx:oneshot`). |
| Web | Partial | Optional QR-paired mobile monitoring web view over Wi-Fi or Tailscale. |
| Mobile | Partial | Browser-based monitoring via QR pairing; no native iOS/Android app. |
| Tablet | Partial | Same mobile web view. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **MCP server entrypoint:** `agtx mcp-serve` connects orchestrator agents over `stdio` JSON-RPC to query and advance Kanban tasks.
* **Skill triggers:** `/agtx:oneshot` runs unattended end-to-end tasks; `/agtx:sweep` decomposes objectives and pushes cleanup tasks onto the board.
* **Isolated tmux socket:** `agtx server tmux` avoids colliding with a user's personal default `tmux` server.
* **Local config path:** Stores SQLite databases and settings under `~/.config/agtx/` and task worktrees under `.agtx/worktrees/`.

---

## Architecture

```mermaid
flowchart LR
  Kanban["agtx 5-Stage Schema (Backlog to Done)"] --> IR["srx-kernel Task DAG IR (SQLite Leases + Idempotency)"]
  IR --> WT["APFS clonefile / Linux FICLONE CoW Worktrees"]
  WT --> PTY["srx-pty (Pure Rust, No tmux, under 15 MB)"]
  PTY --> Cache["Shared sccache + CAS + srx-index LSP Cache"]
  Cache --> Ref["Sequential Refinery Queue + srx-oracle Holdouts"]
```

* Wrapping `agtx`'s blackboard concepts inside `srx-kernel` keeps DAG scheduling, single-lease claiming, and `srx-pty` completely free of external `tmux` or `GLIBC` fragility.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `1,770` GitHub stars, release `v1.0.7`, pushed `2026-12-19`, SPDX license `Apache-2.0` (`fynnfluegge/agtx`).
* **Code composition:** Roughly 94% Rust, backed by SQLite and external `tmux`.
* **Benchmark note:** Sharbh contains no measured cold-worktree creation comparison between plain `git worktree` (`.agtx/worktrees/`) and `APFS clonefile` / `FICLONE` CoW cloning.

---

## Architectural Trade-offs, Security & User Pain Points

* **Worktree build duplication:** Fresh `.agtx/worktrees/` directories duplicate `target/` and `node_modules/` unless backed by shared build caches or CoW clones.
* **Cold cross-worktree LSP:** No unified language-server index spans worktrees, forcing cold re-indexing per task.
* **Unseeded worktrees:** Gitignored `.env` files and local dependencies do not appear automatically without custom setup scripts.
* **Hard `tmux` dependency:** Reduces non-POSIX portability, causes nested prefix conflicts, and lacks structured `OSC 7501`/`7577` status codes.
* **`GLIBC` binary mismatches:** Prebuilt Linux binaries hit version mismatches on older distros; flat boards also lack transactional single-lease fencing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean `Apache-2.0` Rust (~94%) SQLite blackboard separating *Backlog*, *Planning*, *Running*, *Review*, and *Done* with per-phase model handovers.
* Built-in `agtx mcp-serve` makes multi-agent board coordination scriptable from external CLIs.

### How Sharbh Outperforms or Uses It
* **`Foundation` schema wrapped inside `srx-kernel`:** Adapts the Kanban state model and handover logic into Sharbh's **Task DAG IR**, adding dependency edges, `idempotency_key` + `request_sha256` deduplication, and `UNIQUE WHERE released_at IS NULL` single-lease claiming.
* **Replaces `tmux` with `srx-pty`:** Uses crash-isolated pure-Rust `srx-pty` (`<15 MB` base RSS, `alacritty_terminal`, `prepareHandover`, `OSC 133`/`7501`/`7577`) — zero external `tmux` binary.
* **CoW worktrees and Refinery merges:** Combines `APFS clonefile` / `FICLONE`, shared `sccache`/`CAS`, LRU LSP caching (`srx-index`), and sequential **Refinery** verify-before-merge gated by `srx-oracle`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No hard runtime dependency on external `tmux` or `GLIBC`-sensitive prebuilt binaries.
* No flat Kanban board lacking DAG edges, single-lease fencing, or Refinery verification queues.
* No unsandboxed CLI workers bypassing `srx-sandbox`, host egress proxies, or `HolisticCheckpoint` rollback.

---

## Primary Sources

* [fynnfluegge/agtx GitHub repository](https://github.com/fynnfluegge/agtx)
* [agtx MCP and workflow overview](https://github.com/fynnfluegge/agtx#readme)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# agtx (`fynnfluegge/agtx`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [fynnfluegge/agtx](https://github.com/fynnfluegge/agtx)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Rust TUI (~94% of codebase), SQLite blackboard (`~/.config/agtx/`), dedicated `tmux` server (`agtx server tmux`), built-in `stdio` MCP server (`agtx mcp-serve`), optional QR-paired mobile web monitor over LAN/Tailscale
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **agtx** (`fynnfluegge/agtx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fynnfluegge/agtx` | SPDX `Apache-2.0` | release `v1.0.7` | stars `1,770` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v1.0.7` (verified `2026-12-19`, `1,770` stars):** Ships a ~94% Rust `Apache-2.0` five-stage Kanban blackboard orchestrator (`Backlog`, `Planning`, `Running`, `Review`, `Done`).
* **Built-in MCP server (`agtx mcp-serve`):** Exposes board reads, task creation, phase transitions, and `/agtx:sweep` / `/agtx:oneshot` skills over `stdio` JSON-RPC.
* **Isolated `tmux` server (`agtx server tmux`):** Avoids colliding with personal default `tmux` sockets while running each task in `.agtx/worktrees/`.
* **QR-paired mobile web monitor:** Adds optional LAN/Tailscale board status viewing without SSH access.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `~/.config/agtx/` SQLite DB | User state | Stores 5-stage Kanban tasks and dependency edges | Adapted into `srx-kernel` Task DAG IR |
| `.agtx/worktrees/` | Workspace | One Git worktree per active task | Upgraded to `APFS clonefile` / `FICLONE` CoW |
| `agtx server tmux` | Runtime | Dedicated isolated `tmux` socket | Replaced by pure-Rust `srx-pty` (`<15 MB`) |
| `agtx mcp-serve` | MCP server | `stdio` JSON-RPC task/board control | Mediated by single `AgentPolicyGate` |
| `/agtx:sweep`, `/agtx:oneshot` | Skill triggers | Decomposes tasks or runs end-to-end loops | Mapped to `srx-flow` Task DAG phases |

---

## Developer Workflow Analysis

1. **Five-stage handovers:** Different CLI agents own *Planning*, *Running*, and *Review* while passing structured state through SQLite instead of scrollback.
2. **Parallel worktree dispatch:** Each task gets an isolated checkout so concurrent edits never collide on `main`.
3. **Live inspection:** Operators attach directly to agent panes or check progress via the optional QR-paired LAN/Tailscale web view.
4. **Sharbh upgrade path:** Replaces external `tmux` and flat boards with `srx-pty`, CoW clones, `idempotency_key` fencing, and sequential `Refinery` merges.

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

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | ~94% pure-Rust `Apache-2.0` (`v1.0.7`, `1,770` stars); clean 5-stage SQLite blackboard; per-phase model handovers; built-in `agtx mcp-serve`; QR mobile web monitor. |
| **Weaknesses** | Hard external `tmux` dependency; `GLIBC`-sensitive Linux binaries; duplicated `target/`/`node_modules/` per worktree; cold per-worktree LSP; lacks single-lease fencing. |
| **Opportunities** | Provides a proven permissive schema pattern adapted directly into `srx-kernel`'s Task DAG IR (`ADR-0002`). |
| **Threats** | Nested `tmux` prefix clashes; unseeded `.env` friction; unsandboxed CLI workers bypassing egress proxies or rollback checkpoints. |

### Strategic Takeaways

* **SO:** Adapt `agtx`'s 5-stage blackboard and handover model into `srx-kernel` (`ADR-0002`) with `idempotency_key` and single-lease SQLite fencing.
* **WO:** Replace plain `git worktree` duplication and cold LSPs with `APFS clonefile`/`FICLONE`, shared `sccache`/`CAS`, and `srx-index` LRU LSP cache.
* **ST:** Drop the hard `tmux` dependency in favor of pure-Rust `srx-pty` (`<15 MB` RSS, `OSC 133`/`7501`/`7577`).
* **WT:** Wrap every worker inside `srx-sandbox`, `HolisticCheckpoint`, and sequential `Refinery` verification queues.

---

## Competitive Positioning and TCO

| Dimension | `agtx` (`v1.0.7`) | Alternatives (`Gas Town`, `Vibe Kanban`, `srxd`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS (`Apache-2.0`); local CLI agents | SaaS boards bill per seat | Zero license fee; single Rust stack |
| **Idle Footprint** | Lean Rust TUI + external `tmux` server | Electron boards eat hundreds of MiB | `<50 MB` `srxd` + `<15 MB` `srx-pty` |
| **Offline / Air-Gap** | Local SQLite + optional LAN/Tailscale | Cloud boards require internet | `AirgapLocal` default |
| **Extensibility** | `agtx mcp-serve` + `/agtx:*` skills | Varied webhook/script APIs | Task DAG IR + `Refinery` queue |
| **Governance / License** | `Apache-2.0` (~94% Rust) | Mixed OSS / proprietary | `MIT` core + single-lease fencing |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Terminal Orchestrator User** | Run multiple CLI agents on one board | Scrollback handovers lose task context | Low; SQLite blackboard model | Task DAG IR + `srx-pty` |
| **Multi-Model Operator** | Hand off planning, coding, and review | One model stuck doing every stage | Low; per-phase agent assignment | `Refinery` + `srx-oracle` gates |
| **Cross-OS Developer** | Avoid `tmux` and `GLIBC` breakage | Nested prefixes and Linux binary drift | Zero; no `tmux` inside Sharbh | Pure-Rust `srx-pty` + CoW clones |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthorized LAN client opens mobile web UI | Optional pairing QR over LAN/Tailscale | Shared local Wi-Fi eavesdropping |
| **Tampering** | Concurrent agents overwrite shared task row | Single-lease SQLite fencing in `srx-kernel` | Unfenced flat board in raw `agtx` |
| **Repudiation** | Unlogged phase transitions or `/agtx:oneshot` runs | `srx-audit.db` transition log in Sharbh | Raw `tmux` scrollback purged |
| **Information Disclosure** | `.env` copied into task worktrees | Zero `.env` copy on CoW clone default | User custom setup script leak |
| **Denial of Service** | Duplicate `target/`/`node_modules/` fills disk | Shared `sccache` / `CAS` / CoW clones | Heavy concurrent `cargo` builds |
| **Elevation of Privilege** | Unsandboxed CLI agent runs host commands | Wrap workers inside `srx-sandbox` | Raw `agtx` inherits user privileges |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Double-claim on flat Kanban board** | High | Medium | Duplicate edits | `UNIQUE WHERE released_at IS NULL` | Enforce single-lease fencing in `srx-kernel` |
| **`tmux` missing or version clash** | Medium | Medium | Broken pane launch | Startup probe | Replace with built-in `srx-pty` |
| **Disk exhaustion from worktree builds** | High | High | Host disk space | CoW clone + disk check | Share `sccache`/`CAS` across worktrees |
| **Old Linux `GLIBC` launch crash** | Medium | Low | Prebuilt binary | CI musl/baseline build | Ship portable Rust binary |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first developers and multi-model operators who run `Claude Code`, `Codex`, `Cursor`, `OpenCode`, `Grok`, and `Gemini CLI` in parallel. |
| **Positioning & Messaging** | Markets a fast ~94% Rust five-stage SQLite Kanban blackboard that coordinates CLI agents across Git worktrees without SaaS seats. |
| **Distribution & Acquisition Channels** | Grows organically via GitHub (`fynnfluegge/agtx`, `v1.0.7`, `1,770` stars, pushed `2026-12-19`) and developer word-of-mouth for `tmux` worktree workflows. |
| **Pricing, Packaging & Monetization** | Distributes free `Apache-2.0` OSS binaries and source with `$0` license fees; users supply their own CLI agents and model keys. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption: start `agtx` TUI, spawn `.agtx/worktrees/` tasks over `agtx server tmux`, and wire `agtx mcp-serve` or `/agtx:oneshot`. |
| **Ecosystem, Partnerships & Moats** | Integrates across six major agent CLIs via `stdio` MCP (`agtx mcp-serve`) plus an optional QR-paired LAN/Tailscale mobile web monitor. |
| **Retention, Expansion & Risks** | Hard `tmux` dependency, Linux `GLIBC` mismatches, duplicated `target/` or `node_modules/` builds, cold per-worktree LSPs, and absent single-lease fencing. |

### Sharbh Counter-GTM Playbook

* Credit `agtx`'s permissive `Apache-2.0` five-stage blackboard schema as a `Foundation` pattern wrapped inside `srx-kernel` Task DAG IR traits (`ADR-0002`).
* Hedge `tmux` and `GLIBC` fragility with pure-Rust `srx-pty` (`<15 MB` RSS), `APFS clonefile` / `FICLONE` clones, and `UNIQUE WHERE released_at IS NULL` leases.
* Explain clearly why Sharbh wraps `agtx`'s state-transition model behind `srx-kernel`, `Refinery`, and `srx-oracle` rather than fork a `tmux`-bound TUI prematurely.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean `Apache-2.0` Rust (~94%) SQLite blackboard separating *Backlog*, *Planning*, *Running*, *Review*, and *Done* with per-phase model handovers.
* Built-in `agtx mcp-serve` makes multi-agent board coordination scriptable from external CLIs.

### How Sharbh Outperforms or Uses It
* **`Foundation` schema wrapped inside `srx-kernel` (`ADR-0002`):** Adapts the Kanban state model and handover logic into Sharbh's **Task DAG IR**, adding dependency edges, `idempotency_key` + `request_sha256` deduplication, and `UNIQUE WHERE released_at IS NULL` single-lease claiming.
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

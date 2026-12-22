# OMX (`oh-my-codex`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [Yeachan-Heo/oh-my-codex](https://github.com/Yeachan-Heo/oh-my-codex)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **TypeScript / Node.js** CLI wrapper over **OpenAI Codex CLI** + **`.omx/`** durable state + **`tmux`** parallel teams + `.codex/hooks.json`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMX (`oh-my-codex`)** (`Yeachan-Heo/oh-my-codex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Yeachan-Heo/oh-my-codex` | SPDX `MIT` | release `v0.27.4` | stars `33,974` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OMX (`oh-my-codex`, `v0.27.0`) layers persistent state, native lifecycle hooks, workflow skills, a live HUD, and `tmux` parallel worktree teams directly atop the **OpenAI Codex CLI** without forking it.

* **Non-destructive Codex layering:** Wraps official Codex extension points cleanly so upstream CLI releases install without manual fork rebases.
* **`.omx/` durable state directory:** Stores logs, checkpoints, mode flags, plans, and ledgers locally under `.omx/` to survive session restarts.
* **Canonical `AGENTS.md` scaffolding:** Generates and maintains repository-scoped `AGENTS.md` instructions via `omx setup`.
* **Native Codex hooks (`.codex/hooks.json`):** Registers `PreToolUse` and `PostToolUse` lifecycle hooks plus `omx tmux-hook` event routing.
* **Staged workflow skills pipeline:** Chains `$deep-interview` (alignment) -> `$ralplan` (architecture/trade-offs) -> `$ultragoal` or `$team` (parallel execution), plus `$code-review` and `$ultraqa`.
* **Parallel `tmux` team runner (`omx team`):** Launches `omx team N:executor "<task>"` inside an active `$TMUX` session with each worker isolated inside `.omx/team/...` Git worktrees.
* **Team lifecycle controls:** Provides `omx team status`, `omx team resume`, and `omx team shutdown` for managing long-running waves.
* **Live HUD status bar:** Surfaces active worker roles, phase state, progress counters, and token/runtime telemetry during parallel runs.
* **Environment preflight (`omx doctor`):** Validates Codex, `tmux`, hook wiring, and config integrity before launching teams.
* **One-way lineage from `oh-my-claudecode`:** Translates proven Claude Code harness patterns into OpenAI Codex CLI conventions.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Node.js CLI (`omx setup`, `omx doctor`, `omx team`, `omx tmux-hook`). |
| TUI | `tmux` HUD | Live status HUD and multi-pane execution hosted inside `tmux` (`$TMUX`). |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | Indirect | Operates beside editors through `.omx/`, `AGENTS.md`, and Codex hooks. |
| Web | Not shipped | No hosted web workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Required env var:** `omx team` requires an active `$TMUX` session to spawn isolated executor panes.
* **Subcommands & hooks:** `omx setup`, `omx doctor`, `omx tmux-hook`, `omx team N:executor "<task>"`, `status`, `resume`, `shutdown`; injects `PreToolUse`/`PostToolUse` into `.codex/hooks.json`.
* **State paths:** Mutable plans/checkpoints live in `.omx/` and per-worker worktrees inside `.omx/team/...`.

---

## Architecture

```mermaid
flowchart LR
    Dev["Developer ($TMUX Session)"] --> CLI["omx CLI (Node.js v0.27.0)"]
    CLI --> Skills["$deep-interview / $ralplan / $team / $ultraqa"]
    CLI --> Hooks[".codex/hooks.json (PreToolUse / PostToolUse)"]
    CLI --> Team["omx team N:executor (tmux Panes)"]
    Team --> WT[".omx/team/... Git Worktrees"]
    Team --> State[".omx/ Flat-File State + Live HUD"]
```

---

## Release Notes and Evolution

* **Flagship release snapshot (`v0.27.0`, pushed `2026-12-20`):** `Yeachan-Heo/oh-my-codex` (`33,965` stars, `MIT`) ports `oh-my-claudecode` harness concepts onto the OpenAI Codex CLI without forking upstream.
* **Hooks and worktree teams:** Wires `PreToolUse` and `PostToolUse` inside `.codex/hooks.json`, adds `omx tmux-hook`, and spawns `omx team N:executor "<task>"` inside `.omx/team/...` Git worktrees.
* **Skill pipeline and live HUD:** Chains `$deep-interview`, `$ralplan`, `$ultragoal` or `$team`, `$code-review`, and `$ultraqa` with a live `tmux` HUD and `omx doctor` preflight.
* **Lifecycle controls:** Ships `omx team status`, `omx team resume`, and `omx team shutdown` for long-running worker waves.
* **Release-history note:** Detailed per-tag changelog diffs before `v0.27.0` are unverified in local cache.

---

## Settings, Configuration, and Feature Matrix

| Command / Path / Env | Purpose | Requirement | Sharbh Mapping (`srx-kernel` / `srx-ui`) |
| --- | --- | --- | --- |
| `omx setup` | Scaffolds `AGENTS.md` + hooks | Codex CLI installed | Canonical `.agents/` + `flow agents render` |
| `omx doctor` | Validates Codex, `tmux`, hooks | Local env | Native `srx` preflight checks |
| `omx tmux-hook` | Event routing across `tmux` | Active `$TMUX` | In-daemon `srxd` event bus |
| `omx team N:executor "<task>"` | Spawns parallel worktree team | Active `$TMUX` | CoW worktree fan-out (`ADR-0006`) |
| `omx team status/resume/shutdown` | Manages worker wave lifecycle | `.omx/team/...` | `srx-kernel.db` single-lease control |
| `.codex/hooks.json` | `PreToolUse` / `PostToolUse` | Codex CLI | Built-in `srx` policy hooks |
| `.omx/` directory | Flat-file plans, logs, flags | Local disk | `srx-kernel.db` + `srx-audit.db` (`specs/kernel.md`) |
| Live HUD | Active roles, phase, counters | `tmux` status bar | Native `srx-ui` / `ratatui` HUD |

* **Mandatory env var:** `omx team` requires `$TMUX` to create isolated executor panes.
* **Skill progression:** `$deep-interview` feeds `$ralplan`, which feeds `$ultragoal` or `$team`, followed by `$code-review` and `$ultraqa`.

---

## Developer Workflow Analysis

1. **Setup and preflight:** A developer runs `omx setup` to generate `AGENTS.md` and `.codex/hooks.json`, then runs `omx doctor` to confirm `tmux` and Codex wiring.
2. **Alignment and planning:** Inside `$TMUX`, the user invokes `$deep-interview` and `$ralplan` to lock architecture and trade-offs into `.omx/`.
3. **Parallel team launch:** `omx team N:executor "<task>"` creates per-worker Git worktrees inside `.omx/team/...` and opens `tmux` panes.
4. **Live monitoring:** The HUD shows worker roles, active phases, progress counters, and runtime telemetry.
5. **Wave management:** Operators inspect or control long runs with `omx team status`, `omx team resume`, and `omx team shutdown`.
6. **Review and QA:** Teams finish with `$code-review` and `$ultraqa`, saving outputs in `.omx/` across restarts.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v0.27.0` carries `33,965` GitHub stars with daily-active commits pushed `2026-12-20`.
* **Measured runtime benchmarks:** Upstream publishes no reproducible parallel-writer collision rate, idle-RSS, or SWE-bench delta tables (`unmeasured` multi-worker `.omx/` contention overhead).
* **Dependency tax:** Adds Node.js + external `tmux` + Codex CLI process supervision layers per active workspace.

---

## Architectural Trade-offs, Security & User Pain Points

* **Single-vendor CLI lock-in:** Deeply coupled to OpenAI Codex CLI flags, `.codex/hooks.json`, and `tmux` assumptions rather than a provider-agnostic ADE kernel.
* **Flat-file concurrency races:** Multiple workers mutating `.omx/` files lack ACID SQLite transactions, idempotency keys, or append-only audit separation.
* **Memory-poisoning exposure:** Persisting unfiltered worker notes directly into `.omx/` risks carrying stale assumptions or prompt injections into later waves.
* **Mandatory `tmux` dependency:** `omx team` fails outside `$TMUX`, adding terminal-multiplexer friction on native desktop or SSH setups.
* **Full checkout cost:** Uses standard Git worktrees instead of APFS `clonefile` / Linux `FICLONE` CoW cloning.

---

## SWOT Analysis

* **Strengths:** Non-destructive Codex CLI layering, live HUD, staged `$deep-interview`/`$ralplan`/`$team` skills, `omx doctor`, and `33,965` stars (`MIT`).
* **Weaknesses:** Single-vendor Codex lock-in, mandatory `$TMUX` runtime, flat-file `.omx/` concurrency races, and full Git checkout worktree cost.
* **Opportunities:** Its HUD, preflight checks, and staged skills map cleanly into `srx-ui`, `ratatui`, and ACID SQLite state (`specs/kernel.md`).
* **Threats:** Parallel writers mutating flat `.omx/` files risk corrupted state, stale assumptions, or memory poisoning across waves.

---

## Competitive Positioning and TCO

| Dimension | OMX (`v0.27.0`) | Sharbh `srx-kernel` + `srx-ui` Target |
| --- | --- | --- |
| Primary runtime | Node.js + `tmux` + Codex CLI | Pure Rust `srxd` + `srx-ui` (`MIT`) |
| State store | Flat files in `.omx/` | ACID `srx-kernel.db` + `srx-audit.db` |
| Worktree cost | Standard full Git worktrees | APFS `clonefile` / `FICLONE` CoW |
| Terminal requirement | Requires active `$TMUX` | Works on CLI, TUI, Desktop, IDE, Web |
| Memory hygiene | Unfiltered notes in `.omx/` | `TrustRank` + secret scrubbing |
| Vendor coupling | OpenAI Codex CLI flags/hooks | Multi-provider `srx-llm` (`ADR-0006`) |

* **Operational TCO:** Dropping mandatory `tmux` and flat-file race debugging lowers maintenance across desktop, SSH, and parallel wave setups.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Codex CLI team lead:** Wants parallel worktree workers and a live HUD without maintaining a Codex fork.
* **Workflow designer:** Wants structured `$deep-interview` to `$ralplan` to `$team` handoffs persisted locally.
* **Reliability engineer:** Wants atomic single-lease claiming instead of unguarded `.omx/` writes.
* **Switching costs:** Low; Sharbh imports existing `.omx/` Markdown plans one-way into `.srx/` while removing the `$TMUX` prerequisite.

---

## STRIDE Threat Model

| Category | Risk in OMX (`v0.27.0`) | Mitigation in Sharbh (`srx-kernel`) |
| --- | --- | --- |
| **Spoofing** | Stale worker writes over active `.omx/` state | `UNIQUE WHERE released_at IS NULL` single lease |
| **Tampering** | Concurrent flat-file race corrupts checkpoints | ACID SQLite + `idempotency_key` + `request_sha256` |
| **Repudiation** | Missing tamper-proof audit trail in `.omx/` | Append-only `srx-audit.db` (`specs/kernel.md`) |
| **Information Disclosure** | Secrets copied into persistent `.omx/` notes | Secret scrubbing before memory persistence |
| **Denial of Service** | Heavy full Git checkouts exhaust disk/IO | APFS `clonefile` / Linux `FICLONE` CoW clones |
| **Elevation of Privilege** | Poisoned worker note steers later waves | `TrustRank` tagging + `Cedar` policy gating |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Missing `$TMUX` session | `omx team` refuses to launch | Low | `omx doctor` check fails | Native `srx-pty` and `srx-ui` multiplexing |
| `.omx/` concurrent write race | Lost checkpoint or corrupt log | High | Parse error on resume | Transactional SQLite WAL (`srx-kernel.db`) |
| Memory poisoning across waves | Stale/injected instruction reused | High | `TrustRank` untrusted flag | `TrustRank` quarantine + secret scrubbing |
| Full worktree IO bottleneck | Slow multi-worker startup | Medium | High clone wall-time | CoW `clonefile` / `FICLONE` worktrees |
| Codex CLI hook schema drift | `.codex/hooks.json` stops firing | Medium | Preflight hook error | First-party `srx` hooks + multi-provider routing |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | `OpenAI Codex CLI` power users, parallel-team leads, and workflow designers that want durable `.omx/` plans, `tmux` worker waves, and a live terminal HUD without custom forks. |
| **Positioning & Messaging** | Markets non-destructive orchestration (`v0.27.4`, `33,974` stars) atop `Codex CLI` via `$deep-interview`, `$ralplan`, `$ultragoal`, `$team`, `$code-review`, `$ultraqa`, `omx doctor`, and `.codex/hooks.json`. |
| **Distribution & Acquisition Channels** | Distributed via `Yeachan-Heo/oh-my-codex` GitHub (`33,974` stars), `npm` installs, `omx setup` scaffolding, and `oh-my-claudecode` (`OMC`) ecosystem cross-pollination. |
| **Pricing, Packaging & Monetization** | Pure `MIT` open source at `$0` with `None` disclosed commercial plans; user TCO comes from `OpenAI Codex CLI` API or subscription usage across parallel `omx team` panes. |
| **Sales Motion & Adoption Loop** | Fast bottom-up install inside `$TMUX` via `omx setup`, `omx doctor`, and `omx team N:executor`; expansion stops at CLI and `tmux` HUD because Desktop, Web, and Mobile UIs are absent. |
| **Ecosystem, Partnerships & Moats** | Clean `oh-my-claudecode` workflow parity, `omx team status`/`resume`/`shutdown` lifecycle commands, and non-destructive `.codex/hooks.json` setup create sticky `Codex CLI` habits. |
| **Retention, Expansion & Risks** | Mandatory `$TMUX` requirement, `.omx/` flat-file concurrency races, unfiltered memory-poisoning exposure, full Git checkout IO cost, and single-vendor `Codex CLI` lock-in restrict team scale. |

### Sharbh Counter-GTM Playbook

* **Concurrency & `$TMUX` displacement wedge:** Capture `OMX` users hit by mandatory `$TMUX` failures, `.omx/` flat-file race corruption, slow full-checkout worktrees, or single-vendor `OpenAI Codex CLI` lock-in.
* **ACID kernel & one-way `.omx/` migration path:** Import `.omx/` plans one-way into `.srx/` and move flat files into ACID `srx-kernel.db` (`UNIQUE WHERE released_at IS NULL`, `idempotency_key`, `request_sha256`) plus `srx-audit.db` (`specs/kernel.md`). Stream the HUD over `AdeSpanEvent` into `srx-ui` and `srx-pty` with APFS `clonefile` or `FICLONE` CoW clones (`ADR-0001`, `ADR-0006`).
* **Crisp counter-messaging:** Frame `OMX` as a Node.js plus `tmux` wrapper bound to one CLI hook schema. `MIT` Sharbh delivers ACID lease safety, `TrustRank` memory hygiene, and multi-provider `srx-llm` across CLI, TUI, Desktop, IDE, and Web.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved developers value a **live HUD**, staged `$deep-interview` -> `$ralplan` -> `$team` skills, `omx doctor` preflight checks, and durable repo-local state across restarts.

### How Sharbh Outperforms or Uses It

* **Native pure-Rust HUD & `.srx/` kernel (`Supersede`):** Streams typed `AdeSpanEvent` and worker-lease updates straight from `srxd` and `srx-kernel.db` into `srx-ui` and `ratatui` under `MIT`—zero Node.js polling or mandatory `tmux` ([ADR-0001](../../adr/0001-ui.md), [ADR-0006](../../adr/0006-transport.md)).
* **Transactional ACID separation:** Splits mutable DAG state (`srx-kernel.db`) from append-only audit/breaker ledgers (`srx-audit.db`) with `idempotency_key` + `request_sha256` and `UNIQUE WHERE released_at IS NULL` single-lease claiming ([specs/kernel.md](../../specs/kernel.md)).
* **`TrustRank` + CoW worktrees + importer:** Tags persisted memory with `TrustRank`, accelerates parallel branches via APFS `clonefile` / Linux `FICLONE`, and imports existing `.omx/` plans one-way into `.srx/`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Coordinating parallel multi-agent writers over unguarded flat files in `.omx/`.
* Tying orchestration, HUDs, and lifecycle hooks to one vendor's CLI wrapper and mandatory `tmux`.
* Writing unfiltered tool outputs into persistent memory without `TrustRank` tagging or secret scrubbing.

---

## Primary Sources

* [Yeachan-Heo/oh-my-codex GitHub repository](https://github.com/Yeachan-Heo/oh-my-codex)
* [OMX v0.27.0 releases](https://github.com/Yeachan-Heo/oh-my-codex/releases)
* [OpenOrchestrators OMX overview](https://openorchestrators.org)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Claude Squad

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [smtg-ai/claude-squad](https://github.com/smtg-ai/claude-squad)
* **Access & License:** Strong network copyleft, **AGPL-3.0**
* **Language / Stack:** Go CLI/TUI wrapping external `tmux`, `git worktree`, and GitHub CLI (`gh`) for parallel coding agents
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Claude Squad** (`smtg-ai/claude-squad`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `smtg-ai/claude-squad` | SPDX `AGPL-3.0` | release `v1.0.20` | stars `9,006` | pushed `2026-11-13` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Claude Squad (`v1.0.20`) is an `AGPL-3.0` Go TUI dashboard addressing the sequential agent bottleneck by running multiple terminal coding agents in parallel across isolated `git worktree` directories and persistent `tmux` sessions.

* **Multi-agent fleet TUI:** Supervises concurrent instances of `Claude Code`, `Codex`, `Gemini CLI`, `Aider`, `OpenCode`, `Amp`, or custom CLI commands inside one dashboard.
* **Persistent `tmux` session per agent:** Wraps each task inside its own `tmux` session so agents continue running across TUI detach, terminal close, or `SSH` disconnect.
* **Dedicated `git worktree` per task:** Creates an isolated worktree and branch per agent without heavy Docker VMs or full repository clones, eliminating file collisions.
* **Inline diff review:** Surfaces per-agent git diffs directly inside the TUI so operators inspect, accept, or discard edits before merging.
* **GitHub CLI (`gh`) push/PR hooks:** Integrates branch push, pull, and PR creation workflows via external `gh` commands.
* **Auto-accept ("yolo") mode (`-y` / `--autoyes`):** Bypasses interactive agent confirmation prompts for unattended background runs.
* **Background execution loop:** Lets operators pause, switch between active agent panes, and monitor multiple long-running jobs concurrently.
* **Custom program flags:** Launches arbitrary terminal commands inside the same `tmux` + worktree wrapper via CLI configuration.
* **Zero native PTY/VCS engine:** Delegates all terminal multiplexing to external `tmux` servers and all VCS work to shelled-out `git` subprocesses.
* **Clean-room `AGPL-3.0` boundary:** Strong copyleft strictly forbids copying source code, prompts, or linking modules into Sharbh's `MIT` repository.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `cs` Go CLI launches sessions, configures agent binary flags, and passes `-y`/`--autoyes`. |
| TUI | Full | Primary terminal dashboard listing agents, live pane previews, and diff views over `tmux`. |
| Desktop GUI | None | Terminal-only application. |
| IDE | None | Runs in external terminals; no native IDE extension. |
| Web | None | No built-in web UI. |
| Mobile | None | Reachable only indirectly over mobile `SSH` + `tmux`. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Auto-accept flags:** `-y` / `--autoyes` enables unattended auto-approval without OS sandbox confinement—exposing host files and credentials.
* **Custom agent program:** `-p` lets operators substitute `aider`, `codex`, `gemini`, `opencode`, `amp`, or custom wrapper scripts instead of default `claude`.
* **External prerequisites:** Requires `tmux`, `git`, and optionally `gh` installed on `PATH` before launching sessions.
* **Config storage:** Stores instance metadata and session config locally under user config directories paired with hidden worktree folders inside target repos.

---

## Architecture

```mermaid
flowchart LR
  Op["Operator Terminal"] --> TUI["Claude Squad TUI (Go, AGPL-3.0)"]
  TUI --> Tmux["External tmux Server (1 Session per Agent)"]
  TUI --> Git["External git CLI (1 Worktree per Agent)"]
  Tmux --> A1["Claude Code / Codex / Gemini / Aider"]
  Git --> A1
  A1 --> Diff["Inline Diff Preview + gh Push"]
```

* Orchestrating external `tmux` and `git` processes from a Go TUI lowers implementation effort, yet forfeits OS sandboxing, semantic agent status signals, and automated merge queues.

---

## Release Notes and Feature Evolution

* **`v1.0.20` (`pushed 2026-11-13`, `9,003` stars, `AGPL-3.0`):** Supervises parallel `Claude Code`, `Codex`, `Gemini CLI`, `Aider`, `OpenCode`, `Amp`, or custom `-p` agents inside external `tmux` sessions and `git worktree` directories, with inline diff review, `gh` PR hooks, and `-y`/`--autoyes` unattended mode.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Binary / Prerequisite | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **CLI binary** | `cs` (Go) | Launches fleet dashboard over `tmux` | Pure-Rust `srx` CLI + TUI |
| **Auto-accept mode** | `-y`, `--autoyes` | Unconfined yolo auto-approval | Autonomy x Sandbox x Egress matrix |
| **Custom program** | `-p <cmd>` | Swaps `claude` for `aider`, `codex`, `opencode` | First-party `srx-agent` + `ACP` |
| **External tools** | `tmux`, `git`, optional `gh` | Must exist on `PATH` pre-launch | Built-in `srx-pty` + `srx-vcs` (`gix`) |
| **Metadata store** | User config dir + hidden worktree folder | Tracks session list and branches | `srx-kernel.db` + `refs/sharbh/*` |

---

## Developer Workflow Analysis

1. **Install prerequisites:** Operator installs `tmux`, `git`, and optionally `gh` before starting `cs`.
2. **Spawn fleet:** Developer launches multiple agents (`-p codex`, `-p aider`, etc.), each pinned to one `tmux` session and `git worktree`.
3. **Review inline diffs:** Operator inspects per-agent diffs inside the TUI and pauses or switches panes over SSH.
4. **Push manually:** Developer resolves merge collisions manually and opens PRs via external `gh` hooks.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `9,003` GitHub stars, release `v1.0.20`, pushed `2026-11-13`, license `AGPL-3.0`.
* **Process layering:** Each agent spawns a Go TUI monitor, external `tmux` server session, shell, and `git` subprocesses—heavier than Sharbh's native `srx-pty` + `srx-vcs` design.
* **Benchmark note:** Sharbh contains no measured idle-RSS or latency benchmark comparing Claude Squad `v1.0.20` against `srx-pty`.

---

## Architectural Trade-offs, Security & User Pain Points

* **`AGPL-3.0` strong copyleft:** Blocks source reuse, vendoring, or linking inside Sharbh's `MIT` pure-Rust core.
* **External `tmux` + `git` dependency:** Installs no native PTY engine, VT parser, or worktree manager—breaking when `tmux` versions skew or nesting inside existing multiplexers.
* **Unsafe "yolo" auto-accept mode:** Running `-y` / `--autoyes` with full host-user filesystem, environment, and network access puts credentials and unrelated repos at risk.
* **Manual merge collisions:** Parallel worktrees collide at merge time with zero sequential merge queue, blind holdout verification, or atomic checkpoint rollback.
* **No semantic agent protocol:** Polls pane text heuristically instead of receiving structured `OSC 7501` status events or `ACP v2` lifecycle messages.

---

## SWOT Analysis

* **Strengths**
  * Popular `9,003`-star terminal fleet UX pairing one persistent session with one worktree per agent.
  * Inline diff preview and `-p` program flag work across `Claude Code`, `Codex`, `Aider`, and `OpenCode`.
  * Survives SSH disconnects and terminal closes through persistent `tmux` sessions.
* **Weaknesses**
  * Strong `AGPL-3.0` copyleft blocks code reuse, vendoring, or linking inside `MIT` Sharbh.
  * Depends on external `tmux`, `git`, and `gh` binaries; breaks on version skew or nested multiplexers.
  * `-y`/`--autoyes` runs with full host permissions and zero OS sandbox confinement.
* **Opportunities**
  * Sharbh implements fleet supervision natively on `srx-pty`, `srx-vcs` CoW worktrees, and `Refinery`.
  * Enforces Autonomy x Sandbox x Egress compiled to Z3-analyzable `Cedar` policies.
* **Threats**
  * Parallel worktrees collide at merge time without a sequential verify-before-merge queue.
  * Heuristic pane-text scraping misses structured `OSC 7501` or `ACP v2` agent states.

---

## STRIDE Threat Model

| Category | Threat in `Claude Squad` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Ambiguous pane scraping mistakes app text for prompt | False idle/ready status triggers input | Typed `OSC 7501` + `ACP v2` events (`ADR-0005`) |
| **Tampering** | `-y`/`--autoyes` lets compromised agent edit host | Unrelated repos or dotfiles modified | Hard-block `Dark Factory x Tier 3`; `Cedar` (`ADR-0007`) |
| **Repudiation** | Ephemeral `tmux` scrollback lacks signed receipt | Cannot audit which prompt caused diff | `srx-audit.db` bound to `ChangeId` (`specs/kernel.md`) |
| **Information Disclosure** | Host-user env exposes API keys to every agent | Credentials leaked into prompts/logs | Zero-secret worker env + host proxy (`ADR-0007`) |
| **Denial of Service** | Unbounded parallel agents exhaust CPU/RAM | Laptop freezes with active `tmux` fleet | `ResourceLeaseBroker` + `5` SQLite breakers |
| **Elevation of Privilege** | `-y` auto-accept runs shell with full user rights | Complete host takeover on prompt inject | Tier-1 microVM / Tier-2 OS isolation (`ADR-0008`) |

---

## Competitive Positioning and TCO

| Dimension | `Claude Squad` (`v1.0.20`, Clean-Room Ref) | Sharbh (`srx-pty` + `srx-vcs` + `Refinery`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | `AGPL-3.0` (strong copyleft) | `MIT` pure-Rust core | Auditable `MIT` |
| **Pricing / TCO** | Free OSS; `tmux` + manual merge cost | Free single binary; automated `Refinery` | Zero copyleft risk |
| **Idle RSS / Footprint** | Go TUI + `tmux` + shell + `git` (`Unmeasured`) | Detached `srx-pty` + `srxd` | `<15 MB` PTY base |
| **Offline / Air-Gap** | Local TUI offline (wrapped CLIs vary) | Offline `srx-agent` + local weights | `AirgapLocal` default |
| **Auto-Accept Safety** | Unconfined `-y`/`--autoyes` yolo mode | `Cedar` Autonomy x Sandbox x Egress | Fail-closed matrix |
| **Merge Integration** | Manual collision resolution + `gh` | Sequential `Refinery` + `srx-oracle` | Zero merge chaos |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Parallel CLI engineer:** Supervises multiple coding agents in one dashboard; switching to `srx` removes `tmux` nesting and version-skew friction.
* **Security team:** Bans unsandboxed `-y` auto-accept runs; migration to `Cedar` sandbox tiers ends yolo-mode risk.
* **Permissive-license team:** Excludes `AGPL-3.0` tools from internal stacks; clean-room `MIT` Rust removes legal lock-in.
* **Multi-branch operator:** Stops manual worktree merge collisions; moving to `Refinery` eliminates post-task cleanup friction.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **Yolo-mode host compromise** | `-y`/`--autoyes` runs with no sandbox | Host secrets read or repos wiped | Critical | Hard-block unsafe pairings + `ADR-0008` microVM |
| **`AGPL-3.0` contamination** | Copying Go TUI code into `MIT` repo | Strong copyleft obligation triggered | Critical | Strict clean-room `MIT` Rust (`ADR-0005`) |
| **Merge-time collisions** | Parallel worktrees edit overlapping files | Manual rebase rework or broken main | High | Sequential `Refinery` + `srx-oracle` holdouts |
| **Heuristic scrape drift** | Wrapped CLI updates TUI spinner/layout | False attention or completion alerts | Medium | Structured `OSC 7501` + `ACP v2` signals |
| **`tmux` nesting breakage** | Operator launches `cs` inside `tmux` | Prefix key collisions and broken panes | Low | Built-in `srx-pty` daemon replaces `tmux` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal engineers who supervise parallel CLI agents (`Claude Code`, `Codex`, `Aider`, `OpenCode`) across isolated branches. |
| **Positioning & Messaging** | Single Go TUI fleet dashboard pairs one persistent `tmux` session and `git worktree` per agent with inline diff review. |
| **Distribution & Acquisition Channels** | Open-source `AGPL-3.0` GitHub repository (`9,006` stars, `v1.0.20`) spread through terminal developer blogs and Go binary releases. |
| **Pricing, Packaging & Monetization** | Free `AGPL-3.0` CLI (`$0`); operators supply external `tmux`, `git`, `gh`, and LLM subscriptions (`Undisclosed` commercial plans). |
| **Sales Motion & Adoption Loop** | Developers install `cs` to eliminate manual tab switching, swap binaries via `-p`, and standardize parallel worktrees across teams. |
| **Ecosystem, Partnerships & Moats** | Model-neutral `-p` support across six rival CLIs plus `gh` PR hooks build fast community adoption without vendor lock-in. |
| **Retention, Expansion & Risks** | Persistent `tmux` sessions keep SSH users; `AGPL-3.0` blocks commercial embedding while `-y` yolo runs and merge collisions burn teams. |

### Sharbh Counter-GTM Playbook

* Displace `cs` where `AGPL-3.0` legal blocks, `tmux` nesting breaks, worktree merge collisions, and unconfined `-y`/`--autoyes` runs stall team rollout.
* Migrate parallel fleet workflows to `MIT` `srx-pty` (`<15 MB` base, `ADR-0005`), `srx-vcs` CoW worktrees, and `Refinery` + `srx-oracle` merge queues (`ADR-0007`, `ADR-0008`).
* Counter heuristic pane scraping and yolo host access with native `OSC 7501` telemetry and Z3-checked `Cedar` autonomy matrices.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Validated the ergonomic model of supervising parallel CLI coding agents in one dashboard with one isolated `git worktree` and persistent session per agent.
* Inline diff inspection and branch shortcuts keep operator review lightweight without juggling raw terminal tabs.
* Supports swapping across multiple CLI coding agents (`Claude Code`, `Codex`, `Gemini CLI`, `Aider`, `OpenCode`).

### How Sharbh Outperforms or Uses It
* **Native pure-Rust fleet dashboard:** Implements multi-agent worktree supervision natively on `srx-kernel` (`<50 MB` idle `srxd`), `srx-pty` (`<15 MB` base RSS, replacing `tmux`), and `srx-vcs` (APFS `clonefile` / Linux `FICLONE` CoW worktrees + `gix` read path). Zero Go, zero `tmux`, zero `AGPL-3.0`.
* **Safe autonomy replacing "yolo":** Separates Autonomy Mode (`Manual`, `Pair/XP`, `Supervised Wave`, `Dark Factory`), Sandbox Tier (`Tier 1 microVM`, `Tier 2 OS NS/LSM or Seatbelt`, `Tier 3 worktree-only`), and Egress Tier (`Airgap-Local`, `LAN/VPN-Mesh`, `Internet-Relay`) compiled to Z3-analyzable `Cedar`. Unsafe pairings (such as `Dark Factory × Tier 3`) hard-block by default.
* **Automated Refinery merge queue:** Feeds finished branches into a sequential verify-before-merge queue gated by `srx-oracle` blind holdouts (`VerificationEnvelope`) and 5 persistent SQLite circuit breakers.
* **First-party + BYOA flexibility:** Drives native pure-Rust `srx-agent` by default while supporting optional BYO-subscription `ACP` CLI escape hatches strictly out-of-process (`Interop`).

### Structural Weaknesses Sharbh Refuses to Inherit
* No `AGPL-3.0` copyleft code, prompts, or verbatim schemas inside Sharbh's `Apache-2.0` core.
* No external `tmux` server dependency or Go wrapper indirection.
* No unsandboxed `-y` auto-accept execution holding full host-user permissions.

---

## Primary Sources

* [smtg-ai/claude-squad GitHub repository](https://github.com/smtg-ai/claude-squad)
* [smtg-ai/claude-squad releases (v1.0.20)](https://github.com/smtg-ai/claude-squad/releases)
* [GNU Affero General Public License v3.0](https://www.gnu.org/licenses/agpl-3.0.html)

---

## Cross-References

* [ADR-0005: Virtual Terminal Engine](../../adr/0005-vt.md)
* [ADR-0007: Sandbox and Isolation Policy](../../adr/0007-sandbox.md)
* [ADR-0008: MicroVM Sandbox Tier](../../adr/0008-microvm.md)
* [Sharbh Kernel Specification](../../specs/kernel.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

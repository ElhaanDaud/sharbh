# dmux

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [standardagents/dmux](https://github.com/standardagents/dmux)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / `Node.js` (18+) TUI multiplexer wrapping external `tmux` (3.0+) and `git` (2.20+) worktrees
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **dmux** (`standardagents/dmux`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `standardagents/dmux` | SPDX `MIT` | release `v5.11.1` | stars `1,835` | pushed `2026-08-16` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `dmux` `Node.js` CLI launches multiplexed `tmux` sessions and runs lifecycle hooks. |
| **TUI** | Full | Interactive terminal pane menu (`m`), file browser, diff preview, and multi-agent launcher atop `tmux`. |
| **Desktop GUI** | None | Terminal-only tool; sends native macOS notification alerts. |
| **IDE** | None | Runs inside terminals; no native IDE extension. |
| **Web** | None | No hosted web interface. |
| **Mobile** | None | Reachable only indirectly over mobile `SSH` + `tmux`. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Pane action menu (`m`):** Central keyboard shortcut exposing merge, PR creation, file browser, rename, and pane close/cleanup actions.
* **Inference setup:** Configures optional provider keys or OpenAI-compatible endpoints on first run purely for automatic branch naming, titles, and commit messages.
* **Multi-agent prerequisites:** At least one supported CLI agent binary must already be installed on `$PATH` alongside `Node.js 18+`, `tmux 3.0+`, and `git 2.20+`.
* **Hooks directory:** Supports custom pre-/post-merge and worktree-creation shell hooks inside repo/user config.

---

## Core Concepts and Technical Mechanisms

`dmux` (`v5.11.1`, `MIT`, `1,835` stars, `dmux.ai`) is a TypeScript/`Node.js` terminal multiplexer designed to run multiple CLI coding agents concurrently inside isolated `tmux` panes backed by dedicated `git worktree` directories and branches.

* **Per-pane `git worktree` isolation:** Gives each agent task an independent working copy and unique branch so concurrent edits never collide inside one shared directory.
* **Wide coding-CLI roster:** Supports `Claude Code`, `Codex`, `OpenCode`, `Cline CLI`, `Gemini CLI`, `Qwen CLI`, `Amp`, `pi`, `Cursor CLI`, `GitHub Copilot CLI`, `Crush`, plus plain shell panes.
* **Multi-select goal launches:** Launches multiple agents simultaneously against the same prompt in separate worktrees for side-by-side A/B model evaluation.
* **AI-powered naming and summaries:** Calls a configured inference provider (API key, custom OpenAI endpoint, or subscription login) to generate branch names, pane titles, commit messages, and summaries.
* **Smart merging and PR creation:** Opens a pane menu (`m`) to merge completed branches back into `main` or push and create GitHub Pull Requests.
* **Durable terminal resume state:** Restores last observed working directories for shell panes and tracks agent conversation resume state across pane recreation.
* **Built-in worktree file browser:** Searches files and previews code diffs scoped strictly to a pane's worktree without leaving `dmux`.
* **Lifecycle hooks:** Executes user scripts on worktree creation, pre-merge, and post-merge events.
* **Multi-project sessions and alerts:** Manages multiple repositories inside one session with pane visibility toggles and native macOS attention notifications.
* **External runtime prerequisites:** Requires `Node.js 18+`, `tmux 3.0+`, and `git 2.20+` installed separately on `PATH`.

```mermaid
flowchart LR
  Op["Operator Terminal"] --> Node["dmux TUI / Launcher (Node.js / TS, MIT)"]
  Node --> Tmux["External tmux 3.0+ (1 Pane per Task)"]
  Node --> WT["External git 2.20+ Worktree per Pane"]
  Tmux --> A1["Claude Code / Codex / OpenCode / Gemini"]
  WT --> A1
  A1 --> Menu["Pane Menu (m): Diff Browser / Merge / PR"]
```

---

## Release Notes and Feature Evolution

* **`v5.11.1` (`1,835` stars, pushed `2026-08-16`):** Mature `MIT` release supporting 11+ coding CLIs, multi-select A/B launches, resume state, and built-in worktree diff browsing.
* **Maintenance cadence:** Snapshot shows slower push cadence since `2026-08-16` relative to daily-pushed pure-Rust ADEs.
* **Sharbh intake status (verified `2026-12-20`):** Optional external **`Interop`** only; replaced natively by `srx-vcs`, `srx-pty`, and `srx-kernel`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `m` | TUI key | Opens merge, PR, diff, rename, close menu | Native `srx` palette & review canvas |
| `Node.js 18+` / `tmux 3.0+` | Host dep | Required external runtimes on `PATH` | Zero external deps in `srxd` |
| `git 2.20+` | Host dep | Required for per-pane worktrees | Native CoW worktrees (`srx-vcs`) |
| Lifecycle hooks | Repo config | Pre-/post-merge & worktree shell scripts | `Cedar`-gated task hooks |
| Inference provider key | Env / config | Generates branch names & summaries | Host egress proxy (`srx-llm`) |

---

## Developer Workflow Analysis

1. **Multi-agent A/B launch:** Operator selects one prompt across multiple coding CLIs; `dmux` creates one `git worktree` and one `tmux` pane per agent.
2. **Inspection and diffing:** Operator previews diffs inside the built-in worktree browser and monitors macOS attention notifications.
3. **Merge and PR cleanup:** Operator presses `m` to merge into `main` or push a GitHub PR manually, resolving any branch conflicts outside a sequential verify queue.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,835` GitHub stars, release `v5.11.1`, pushed `2026-08-16`, license `MIT`.
* **Layered overhead:** Running `Node.js 18+`, external `tmux 3.0+`, and `git 2.20+` subprocesses consumes more startup latency and memory than one native pure-Rust daemon (`srxd` + `srx-pty` `<15 MB` base RSS).
* **Benchmark note:** Sharbh contains no measured idle-RSS or spawn-latency benchmark comparing `dmux` `v5.11.1` against `srx-vcs` CoW worktrees (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Three external runtime deps:** Requires `Node.js 18+`, `tmux 3.0+`, and `git 2.20+` just to orchestrate parallel panes.
* **Zero OS sandboxing or egress control:** Spawned CLI agents inherit full host-user filesystem permissions, raw env secrets, and unrestricted network access.
* **Manual merge conflict burden:** Parallel worktrees prevent edit collisions during coding, yet divergent branches merge manually without a sequential verify-before-merge queue.
* **No semantic terminal telemetry:** Lacks native `OSC 133`/`7501` command-block status parsing, GPU text rendering, or inline diff review canvas.
* **Slowed recent cadence:** Last pushed snapshot date `2026-08-16` lags active pure-Rust ADEs pushed daily.
* **CVE status:** `Undisclosed` in repo snapshot; inherited risk comes from unsandboxed child CLI agents and lifecycle shell hooks.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` license; ergonomic multi-select A/B launches; wide CLI agent roster; built-in worktree file browser and macOS alerts.
* **Weaknesses:** Requires `Node.js 18+`, `tmux 3.0+`, and `git 2.20+`; zero OS sandboxing or egress proxy; manual merge conflict resolution.
* **Opportunities:** Borrow multi-select A/B prompt launch UX and lightweight pane-menu ergonomics inside `srx` TUI/GUI.
* **Threats:** Unsandboxed child agents expose host credentials; newer pure-Rust multiplexers (`srxd` + `srx-pty`) erase the `Node.js`/`tmux` tax.

### Strategic Takeaways

* Keep `dmux` strictly as an optional external `Interop` convenience for operators already living in `tmux` + `Node.js`.
* Build native CoW worktrees, persistent PTY panes, OS sandboxing, and Refinery queues directly in pure Rust.

---

## Competitive Positioning and TCO

| Dimension | `dmux` (`MIT` wrapper) | Raw `tmux` + scripts | `srxd` + `srx-pty` + `srx-vcs` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `ISC` (`$0`) | `MIT` (`$0`) | Core strictly `MIT` |
| **Runtime Deps** | `Node.js 18+` + `tmux` + `git` | `tmux` + shell + `git` | Single pure-Rust binary | Zero external deps |
| **Idle Footprint** | `Node.js` + `tmux` + `git` (`Unmeasured`) | Low `tmux` server | `<15 MB` base `srx-pty` RSS | `<50 MB` idle RSS |
| **Sandbox / Egress** | None (host-user perms) | None (host-user perms) | `Cedar` + `Landlock`/Seatbelt | Fail-closed default |
| **Merge Safety** | Manual `m` menu merge | Manual `git merge` | Sequential Refinery queue | Verify-before-merge |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **CLI Power User** | Run A/B coding agents in panes. | Unsandboxed host creds and raw merges. | Low; keep CLI agents via `ACP`. | Native `srx-pty` + `srx-vcs`. |
| **Solo Rust Dev** | Isolate parallel edits cheaply. | `Node.js` + `tmux` + `git` prerequisites. | Zero; single binary install. | APFS `clonefile` / `FICLONE`. |
| **Security Lead** | Bound agent file & network access. | Zero OS isolation in `dmux`. | Low; wrap behind `Cedar`. | Fail-closed host egress proxy. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious binary on `$PATH` hijacks agent call. | Relies on host `$PATH`. | Pin approved agent binaries in config. |
| **Tampering** | Repo lifecycle hook runs arbitrary shell code. | User-configured scripts. | Gate hooks behind `Cedar` trust prompt. |
| **Repudiation** | Unlogged manual merge from `m` menu. | Standard Git commit log. | Require `VerificationEnvelope` before merge. |
| **Information Disclosure** | Spawned agent reads host SSH/API keys. | None inside `dmux`. | Strip raw env; inject via egress proxy. |
| **Denial of Service** | Unbounded parallel worktrees fill disk. | Manual pane cleanup. | Enforce worktree quotas and CoW clones. |
| **Elevation of Privilege** | Child CLI executes unconstrained host commands. | None inside `dmux`. | Run workers inside `Landlock`/Seatbelt. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unsandboxed agent leaks secrets** | Critical | Medium | Host credential compromise | Egress/env audit | Move agents under `srx-kernel` proxy. |
| **Manual merge breaks `main`** | High | High | Red CI / conflict debris | Post-merge test failure | Gate merges through Refinery queue. |
| **Missing `tmux` or `Node.js` dep** | Low | Medium | Launcher fails to start | `srx doctor` check | Use dependency-free `srx` binary. |
| **Branch/worktree leak after crash** | Medium | Medium | Orphaned disk usage | `git worktree list` | SQLite lease reaper in `srx-vcs`. |
| **Upstream maintenance stall** | Low | Medium | Unpatched CLI adapters | Release watch | Keep `dmux` non-critical `Interop`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets terminal-native developers and CLI power users who already live in `tmux` and run concurrent A/B coding agents across `git worktree` panes. |
| **Positioning & Messaging** | Positions `dmux` (`v5.11.1`) as a lightweight `MIT` multi-agent `tmux` launcher (`dmux.ai`) across 11+ CLIs including `Claude Code`, `Codex`, `OpenCode`, and `Gemini CLI`. |
| **Distribution & Acquisition Channels** | Distributes organically via GitHub (`standardagents/dmux`, `1,835` stars, pushed `2026-08-16`), `npm`, and peer sharing across `tmux` communities. |
| **Pricing, Packaging & Monetization** | Ships `MIT` OSS at `$0` (`Undisclosed` commercial offerings); relies on user-owned agent subscriptions or API keys for branch-name generation. |
| **Sales Motion & Adoption Loop** | Lands instantly inside existing `Node.js 18+`, `tmux 3.0+`, and `git 2.20+` setups via multi-select A/B launches and the `m` merge/PR menu. |
| **Ecosystem, Partnerships & Moats** | Relies on breadth across external coding CLIs, built-in worktree diff previews, macOS alerts, and lifecycle hooks rather than deep lock-in moats. |
| **Retention, Expansion & Risks** | Faces churn risk from slowed pushes since `2026-08-16`, triple runtime dependencies, zero OS sandboxing of host credentials, and manual merge conflicts. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Support `dmux` as an optional out-of-process `Interop` wrapper for `tmux` veterans. Gate external agent calls behind `ACP`, `Cedar` policy, and the host egress proxy (`ADR-0001`, `ADR-0005`, `FF-TRM-002`).
* **Zero-lock-in land-and-expand path:** Let users shift pane-by-pane to native `srx-pty` (`<15 MB` base RSS), APFS `clonefile` / Linux `FICLONE` CoW worktrees (`srx-vcs`), SQLite single-lease claims, and sequential `Refinery` queues (`ADR-0002`, `ADR-0006`).
* **Boundary messaging:** Keep `dmux` strictly optional and unbundled so Sharbh requires zero `Node.js 18+` or `tmux 3.0+` prerequisites and enforces `Landlock`/`Seatbelt` isolation by default (`ADR-0003`, `ADR-0004`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `MIT`-licensed workflow pairing automatic `git worktree` isolation, consistent naming, and resumable chat tracking across a wide CLI agent roster.
* Multi-select launches simplify side-by-side A/B model evaluations inside existing `tmux` environments.
* Built-in worktree file browser and pane menu speed up quick diffs and PR creation.

### How Sharbh Outperforms or Uses It

* **Optional external `Interop` only:** Users already running `tmux` + `Node.js` may invoke `dmux` out-of-process alongside Sharbh—never required, bundled, or used as primary runtime. External agents remain behind CLI/`ACP` boundaries, `Cedar` policy, and the host egress proxy (`ADR-0001`, `ADR-0005`, `FF-TRM-002`).
* **Native pure-Rust replacement:** `srx-vcs` + `srx-kernel` replace `Node.js`/`tmux` using APFS `clonefile` / Linux `FICLONE` CoW worktrees, single-lease SQLite claiming (`UNIQUE WHERE released_at IS NULL`), `srx-pty` persistent panes (`<15 MB` base RSS), and sequential **Refinery** verify-before-merge queues (`ADR-0002`, `ADR-0006`).
* **Hardened isolation:** Executes agents under `Autonomy × Sandbox × Egress` compiled to `Cedar` (`Landlock`/`seccomp`, microVM, or Seatbelt) with credential-injecting egress proxies (`ADR-0003`, `ADR-0004`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No `Node.js 18+` or `tmux 3.0+` prerequisites inside core worktree orchestration.
* No unsandboxed parallel agent execution holding ambient host-user permissions and secrets.
* No uncoordinated parallel branch merging lacking a sequential verify-before-merge Refinery queue.

---

## Primary Sources

* [standardagents/dmux GitHub repository](https://github.com/standardagents/dmux)
* [dmux official site](https://dmux.ai/)
* [standardagents/dmux releases (v5.11.1)](https://github.com/standardagents/dmux/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# mprocs

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [pvolok/dekit](https://github.com/pvolok/dekit) *(renamed from `pvolok/mprocs`)*
* **Access & License:** Open-source, **MIT** *(verified on `pvolok/dekit` snapshot)*
* **Language / Stack:** Rust TUI binary (`mprocs`/`dekit`), `YAML`/`JSON` config (`mprocs.yaml`), optional TCP JSON control API (`--server` / `--ctl`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **mprocs** (`pvolok/mprocs`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pvolok/dekit` | SPDX `MIT` | release `v0.12.0` | stars `2,857` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`mprocs` (now hosted at `pvolok/dekit`, `v0.12.0`) is a lightweight `MIT`-licensed Rust TUI that launches and supervises multiple concurrent interactive commands, dev servers, watchers, and CLI tools inside one terminal window.

* **Isolated per-process panes:** Unlike line-prefixing runners (`concurrently`), assigns every command its own pseudo-terminal pane and independent scrollback buffer so logs never interleave.
* **Interactive child control:** Lets developers switch focus into running child panes to scroll output or drive interactive CLIs and editors (`vim`, `nvim`, `jest --watch`).
* **Declarative `mprocs.yaml` / JSON config:** Declares process names, shell commands, working directories (`cwd`), and environment variables (`env`) in one repository file.
* **Dynamic runtime management:** Starts, stops, restarts, adds, or removes supervised processes live inside the TUI without editing config files.
* **`package.json` script discovery:** Loads scripts automatically from `Node.js` `package.json` files for zero-config frontend/backend startup.
* **Scriptable TCP JSON control (`--server` / `--ctl`):** Exposes a JSON control endpoint over TCP so external scripts, editors, or agents add processes, send keys, restart commands, or inspect status.
* **Cross-platform Rust binary:** Compiles natively on Linux, macOS, and Windows with minimal startup overhead (`cargo install`, `brew`, `npm`, `AUR`).
* **Repo rename (`pvolok/dekit`):** Continuation repository under `pvolok/dekit` carries `MIT` SPDX metadata, release `v0.12.0`, and active commits through `2026-12-19`.
* **No detach/reattach durability:** Closing the TUI terminates all managed child processes unless nested manually inside `tmux` or `screen`.
* **No agentic/ADE primitives:** Lacks CoW worktrees, OS sandboxing, `OSC 7501` status parsing, code editing, or merge queues.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Binary flags select config files (`mprocs.yaml`), `--npm`, `--server`, and `--ctl` remote control. |
| TUI | Full | Primary interactive Rust TUI showing process sidebar, live PTY viewport, and restart/stop controls. |
| Desktop GUI | None | Terminal-only application. |
| IDE | None | Invoked in external terminals or embedded IDE terminal panes; no native plugin. |
| Web | None | No built-in web UI. |
| Mobile | None | Reachable only indirectly over mobile `SSH`. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Remote control flags:** `--server <addr:port>` binds the TCP JSON control server; `--ctl '<json>'` dispatches control commands from external scripts.
* **`package.json` mode:** `--npm` imports npm scripts straight into the TUI process list without authoring `mprocs.yaml`.
* **Distribution channels:** Ships on `crates.io` (`cargo install mprocs`), Homebrew (`pvolok/mprocs/mprocs`), `npm` binary wrapper, and Arch AUR.
* **Nested persistence workaround:** Users commonly wrap `mprocs` inside `tmux` because closing the TUI kills child processes.

---

## Architecture

```mermaid
flowchart LR
  Cfg["mprocs.yaml / package.json"] --> TUI["mprocs / dekit TUI (Rust, MIT)"]
  Ctl["External Scripts (--ctl JSON)"] --> TCP["Optional TCP Control Port (--server)"]
  TCP --> TUI
  TUI --> P1["Child PTY 1 (API Server)"]
  TUI --> P2["Child PTY 2 (Bundler / Watcher)"]
  TUI --> P3["Child PTY 3 (Test Runner / CLI)"]
```

* Binding child PTY lifetimes directly to the TUI process keeps architecture simple, yet drops crash-isolation, detach/reattach persistence, and authenticated IPC.

---

## Release Notes and Feature Evolution

* **Verified snapshot (`v0.12.0`, pushed `2026-12-19`):** Continuation repo `pvolok/dekit` (renamed from `pvolok/mprocs`) holds `2,857` GitHub stars under the `MIT` license.
* **Per-process PTY isolation:** Replaced interleaved line-prefix logging with dedicated pseudo-terminal panes and independent scrollback buffers per supervised command.
* **Declarative config and auto-import:** Supports `mprocs.yaml` / JSON configs and `--npm` script discovery from `package.json`.
* **Scriptable control endpoint:** Added `--server <addr:port>` and `--ctl '<json>'` TCP JSON control for programmatic process management and key forwarding.
* **Scope boundary:** Keeps child PTY lifetimes bound to the TUI process, requiring external `tmux` nesting for detach/reattach durability.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Scope | Upstream Mechanism | Sharbh Clean-Room Replacement |
| --- | --- | --- | --- |
| `mprocs.yaml` / JSON | Config file | Declares process names, shell commands, `cwd`, and `env` maps. | Unified `.srx/` process-group manifest attached to CoW worktrees. |
| `--npm` | CLI flag | Auto-loads scripts straight from `package.json` into the sidebar. | Project-aware task discovery inside `srx-pty` and `srx` CLI. |
| `--server <addr:port>` | CLI flag | Exposes optional TCP JSON control listener for automation. | Partitioned `UDS` RPC sockets (`client`, `worker`, `admin`) with peer auth. |
| `--ctl '<json>'` | CLI flag | Sends JSON commands to start, stop, restart, or type into panes. | Capability-gated `srx` CLI IPC with `Cedar` policy enforcement. |
| Live TUI pane actions | TUI | Starts, stops, restarts, adds, or removes commands interactively. | Persistent `srx-pty` sessions rendered across GPU, `Ratatui` TUI, and web. |
| Child scrollback | PTY | Dedicated scrollback buffer per running command inside the TUI. | Durable daemon-owned PTY buffers with `OSC 133`/`7501` status badges. |

---

## Developer Workflow Analysis

1. **Define process list:** The developer writes `mprocs.yaml` (or passes `--npm`) listing API servers, bundlers, watchers, and interactive CLIs.
2. **Launch TUI supervisor:** Running `mprocs` starts each command in its own PTY pane with isolated scrollback and live restart controls.
3. **Script via `--ctl`:** External editors or agents dispatch JSON commands over `--server` TCP to restart services or send keystrokes.
4. **Harden in Sharbh:** Sharbh builds persistent `pty` and `pipe` supervision inside `srx-pty` with daemon durability, peer-authenticated `UDS` IPC, CoW worktree scoping, and group teardown watchdogs.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,857` GitHub stars, release `v0.12.0`, pushed `2026-12-19`, license `MIT` (`pvolok/dekit`).
* **Startup profile:** Lightweight native Rust binary starts rapidly with far lower idle memory than Electron/Node.js supervisors.
* **Benchmark note:** Sharbh contains no measured idle-RSS comparison between `pvolok/dekit` `v0.12.0` and `srx-pty`.

---

## Architectural Trade-offs, Security & User Pain Points

* **No detach/reattach persistence:** Exiting the TUI kills every running server, watcher, and test suite, forcing users to nest `mprocs` inside `tmux` or `screen`.
* **Unauthenticated TCP control port:** Raw TCP `--server` lacks kernel peer-credential checks (`SO_PEERCRED`/`LOCAL_PEERCRED`) and `Cedar` capability enforcement by default.
* **No worktree scoping:** Processes run directly against the active directory with no CoW worktree isolation or per-task teardown groups.
* **No OS sandboxing:** Managed commands inherit full host-user filesystem, environment, and network access.
* **Missing semantic status:** Renders raw terminal panes without `OSC 133`/`7501` exit/blocked badges or integrated diff review.

---

## SWOT Analysis

* **Strengths:** Fast `MIT` Rust TUI, isolated PTY scrollback per command, clean `mprocs.yaml` and `--ctl` ergonomics, and active `v0.12.0` cadence (`2,857` stars).
* **Weaknesses:** Exiting the TUI kills every child process, raw TCP `--server` lacks peer auth, no CoW worktree scoping, and zero OS sandboxing.
* **Opportunities:** Validates parallel dev-server UX that Sharbh delivers persistently inside `srx-pty` beside diffs, port forwarding, and `OSC 7501` status badges.
* **Threats:** Nested `tmux` workarounds fragment developer ergonomics, and unauthenticated TCP control listeners expose keystroke injection on localhost.

---

## STRIDE Threat Model

| Threat | Upstream Exposure | Sharbh Mitigation |
| --- | --- | --- |
| Spoofing | Any local process can connect to an unauthenticated `--server` TCP port. | Use `UDS` IPC enforcing `SO_PEERCRED`/`LOCAL_PEERCRED` and `LOCAL_PEERPID`. |
| Tampering | Unauthenticated `--ctl` JSON can inject arbitrary keystrokes into active shells. | Require per-launch capability tokens and `Cedar` policy authorization per call. |
| Repudiation | Raw pane scrollback lacks audit records for automated restarts or commands. | Log control RPC invocations and exit statuses in `srx-audit.db`. |
| Information Disclosure | Child processes inherit full host environment secrets without isolation. | Scope worker environments and protect credentials behind host egress proxies. |
| Denial of Service | Closing the TUI terminates active servers, or runaway children orphan ports. | Persist PTYs in `srxd` and enforce `SIGTERM` -> 3 s -> `SIGKILL` group cleanup. |
| Elevation of Privilege | Commands run directly on the host filesystem without sandbox limits. | Run supervised task groups inside scoped worktrees and OS sandboxes. |

---

## Competitive Positioning and TCO

| Capability / Dimension | `mprocs` / `dekit` (`v0.12.0`) | `tmux` + Line Runners | Sharbh `srx-pty` Daemon |
| --- | --- | --- | --- |
| License | `MIT` | `ISC` (`tmux`) / `MIT` runners | Core `MIT` |
| Runtime stack | Single Rust TUI binary | C daemon + Node/shell scripts | Native Rust `srx-pty` (`<15 MB` base RSS) |
| Detach / reattach | None (needs `tmux` nesting) | Native detach/reattach | Native daemon persistence across clients |
| Control plane security | Unauthenticated TCP JSON | Local Unix socket | Peer-auth `UDS` + `Cedar` capability tokens |
| Air-gap / offline mode | Fully offline | Fully offline | Fully offline |
| Operating cost / TCO | Free; extra `tmux` friction | Config drift across tools | Zero nesting; unified ADE + worktree groups |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Full-stack developer:** Needs API servers, bundlers, and test watchers running side by side with isolated logs and single-key restarts.
* **Automation / agent engineer:** Needs scriptable process control to restart servers and read status without brittle screen-scraping hacks.
* **Remote SSH operator:** Needs running dev servers to survive dropped laptops, closed GUIs, and flaky SSH connections.
* **Switching friction and migration:** Importing `mprocs.yaml` entries into `.srx/` removes `tmux` nesting churn while preserving declarative process lists.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| --- | --- | --- | --- | --- |
| Accidental service teardown | User closes TUI window or SSH drops | All dev servers and watchers die | High | Host PTYs inside persistent `srxd` daemon decoupled from UI lifetimes. |
| Local keystroke injection | Untrusted script sends `--ctl` JSON to TCP port | Arbitrary shell command execution | Critical | Remove raw TCP listener; enforce peer-auth `UDS` and capability checks. |
| Cross-branch port collision | Multiple tasks run inside one working tree | Flaky tests and overwritten artifacts | High | Scope supervised groups to isolated CoW worktrees with dynamic port allocation. |
| Missing status signal | Raw PTY output hides exit codes or hangs | Operator or agent waits on dead process | Medium | Parse `OSC 133`/`7501` semantic states and display live exit badges. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Full-stack and monorepo engineers who run multiple local dev servers, bundlers, and test watchers inside one terminal window. |
| **Positioning & Messaging** | Markets a fast `MIT` Rust TUI (`mprocs`/`dekit`) that assigns each process its own interactive PTY pane instead of interleaved log lines. |
| **Distribution & Acquisition Channels** | Distributes via `pvolok/dekit` (`2,857` stars, `v0.12.0`), `crates.io`, Homebrew (`pvolok/mprocs/mprocs`), `npm` binary wrapper, and Arch AUR. |
| **Pricing, Packaging & Monetization** | Ships `MIT` open-source binaries at zero cost across Linux, macOS, and Windows; commercial monetization or paid support stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses zero-friction CLI adoption: run `mprocs --npm` on an existing `package.json` or write `mprocs.yaml` and wire `--ctl` JSON scripts. |
| **Ecosystem, Partnerships & Moats** | Builds stickiness via declarative `mprocs.yaml` files, `--npm` script discovery, and `--server`/`--ctl` TCP automation from external editors. |
| **Retention, Expansion & Risks** | Retains users through fast Rust ergonomics; TUI-bound process death on exit (`tmux` nesting) and unauthenticated TCP `--server` block durable ADE use. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target developers tired of nested `tmux` workarounds when SSH drops or closed windows kill running `mprocs` dev servers.
* **Migration & proof-of-value motion:** Import `mprocs.yaml` process groups into `.srx/` on `srx-pty` (`<15 MB` base RSS) and `srxd` (`ADR-0005`, `ADR-0006`). Add `UDS` peer auth, `Cedar` gates (`ADR-0007`), and `OSC 133`/`7501` status badges.
* **Counter-messaging:** Ephemeral TUI supervisors drop active servers on disconnect and expose unauthenticated TCP ports. Sharbh persists every PTY inside `srxd` across TUI, GPU desktop, and web surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean, fast `MIT` Rust TUI for supervising parallel dev servers, bundlers, and watchers with isolated scrollback and one-key restarts.
* Declarative `mprocs.yaml` and `--ctl` JSON scripting validate the ergonomics of machine-controlled sibling processes.
* Cross-platform native binary installs across `Cargo`, Homebrew, `npm`, and Linux distros.

### How Sharbh Outperforms or Uses It
* **Persistent supervision inside `srx-pty`:** Integrates `mprocs`-style parallel command supervision (interactive `pty` plus file-backed `pipe` processes) natively in `srx-pty` (`<15 MB` base RSS). Closing GUIs or `SSH` clients never kills running servers.
* **Authenticated `UDS` RPC replacing raw TCP:** Replaces `--server` TCP listeners with `srxd`'s partitioned Unix sockets (`client`, `worker`, `admin`) enforcing `SO_PEERCRED`/`LOCAL_PEERCRED` + `LOCAL_PEERPID`, per-launch capability tokens, and `Cedar` policies.
* **Worktree-aware process groups:** Attaches supervised processes to specific CoW worktrees and `srx-kernel` lifecycle watchdogs (`SIGTERM` -> 3 s -> `SIGKILL` group cleanup).
* **Unified ADE views:** GPU and `Ratatui` SSH/CLI clients display `OSC 133`/`7501` badges right beside code diffs, port forwarding, and agent logs—zero `tmux` nesting needed.

### Structural Weaknesses Sharbh Refuses to Inherit
* No ephemeral TUI-bound process lifetime lacking detach/reattach durability.
* No unauthenticated parallel TCP control server duplicating the ADE's IPC boundary.
* No un-sandboxed process runner lacking worktree scoping and group cleanup.

---

## Primary Sources

* [pvolok/dekit GitHub repository (renamed from mprocs)](https://github.com/pvolok/dekit)
* [mprocs crate on crates.io](https://crates.io/crates/mprocs)
* [pvolok/dekit releases (v0.12.0)](https://github.com/pvolok/dekit/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [VT / Terminal ADR](../../adr/0005-vt.md)
* [Transport ADR](../../adr/0006-transport.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [Kernel Specification](../../specs/kernel.md)
* [Design Directory Index](../README.md)

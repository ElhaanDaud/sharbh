# mprocs

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [pvolok/dekit](https://github.com/pvolok/dekit) *(renamed from `pvolok/mprocs`)*
* **Access & License:** Open-source, **MIT** *(verified on `pvolok/dekit` snapshot)*
* **Language / Stack:** Rust TUI binary (`mprocs`/`dekit`), `YAML`/`JSON` config (`mprocs.yaml`), optional TCP JSON control API (`--server` / `--ctl`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **mprocs** (`pvolok/mprocs`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pvolok/dekit` | SPDX `MIT` | release `v0.12.0` | stars `2,857` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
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

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Clean, fast `MIT` Rust TUI for supervising parallel dev servers, bundlers, and watchers with isolated scrollback and one-key restarts.
* Declarative `mprocs.yaml` and `--ctl` JSON scripting validate the ergonomics of machine-controlled sibling processes.
* Cross-platform native binary installs easily across `Cargo`, Homebrew, `npm`, and Linux distros.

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
* [Design Directory Index](../README.md)

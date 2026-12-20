# mprocs

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [pvolok/dekit](https://github.com/pvolok/dekit) *(renamed from `pvolok/mprocs`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust TUI, YAML, TCP JSON control API
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **mprocs** (`pvolok/mprocs`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pvolok/dekit` | SPDX `MIT` | release `v0.12.0` | stars `2,857` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Parallel Interactive Process Supervision:** Launches and manages multiple concurrent interactive commands, dev servers, watchers, and TUIs from a single declarative `mprocs.yaml` config, presenting each process in an isolated pane with independent scrollback, focus, stop, and restart controls.
* **Scriptable TCP JSON Control Server:** Optional `--server` / `--ctl` interface exposing a JSON protocol over TCP so external scripts, editors, and automation pipelines can send keys, restart processes, add commands, or query status programmatically.
* **Lightweight Rust TUI:** Renders process lists and multiplexed pseudo-terminals directly inside a host terminal with minimal startup time and MIT licensing. *(Search sources reference a continuation project named `dekit`, whose exact license was not separately verified.)*

---

## Architectural Trade-offs & Limitations

* **No Detach / Reattach Persistence:** Closing the `mprocs` TUI terminates all child processes. Users who need builds or servers to survive disconnects must nest `mprocs` inside `tmux` or `screen`.
* **Control Socket Security & Scope:** The `--server` TCP listener acts as a command-control channel rather than a multi-client remote terminal server, and raw TCP lacks OS peer-credential enforcement (`SO_PEERCRED` / `LOCAL_PEERCRED`) and `Cedar` capability checks by default.
* **Local-Only Process Model:** Lacks copy-on-write git worktrees, OS sandboxing (`Landlock`/microVM), egress filtering, `OSC 7501` status parsing, or integrated code editing/diff review.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides fast, declarative YAML-configured supervision of parallel dev servers and interactive commands with per-process scrollback and one-key restarts.
* Demonstrates the utility of a machine-readable JSON control channel (`--ctl`) letting automation start, stop, or interact with sibling background processes.

### How Sharbh Outperforms or Uses It
* **Persistent supervision inside `srx-pty`:** Sharbh folds `mprocs`-style parallel command supervision (both interactive `pty` processes and file-backed `pipe` processes) directly into `srx-pty` (`<15 MB` base RSS). Unlike `mprocs`, closing the GUI or SSH TUI never kills running servers or builds.
* **Authenticated Unix-socket RPC instead of TCP:** Sharbh drops the parallel TCP JSON server in favor of `srxd`'s framed Unix domain sockets (`client`, `worker`, `admin`), enforcing kernel peer credentials (`SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID`), per-launch capability tokens, and `Cedar` policy authorization.
* **Worktree-aware process groups:** Supervised processes attach to specific CoW worktrees and `srx-kernel` lifecycle watchdogs (`Witness`-style health checks, automatic restart policies, and non-zero exit process-group cleanup with `SIGTERM` -> 3 s -> `SIGKILL`).
* **Native ADE controls:** Both the GPU client and `Ratatui` SSH/CLI client display live `OSC 133`/`7501` exit/status marks alongside code diffs, port forwarding, and agent logs — removing the need to nest `mprocs` inside `tmux`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Ephemeral TUI-bound process lifetime with no detach/reattach durability.
* Unauthenticated or parallel TCP control server duplicating the ADE's IPC boundary.
* Unverified continuation dependencies (`dekit` license unverified — excluded from Sharbh's Cargo graph).
* Clean-room boundary: Sharbh implements parallel process supervision natively inside `srx-pty` and `srx-kernel` under `MIT OR Apache-2.0`.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

# opencode-pty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust Edition 2024 (`packages/process-daemon/`, npm `@opencode/pty`, `portable-pty 0.9.0` + `libghostty-vt` linked via `links = "ghostty-vt"`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`opencode-pty`** (`anomalyco/opencode`, `packages/process-daemon/`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode` | SPDX `MIT` | release `v2.6.6` | stars `234,617` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`opencode-pty` (integrated inside `anomalyco/opencode` as `packages/process-daemon/` and published as `@opencode/pty`) is a crash-isolated Rust PTY and pipe process daemon designed around strict actor ownership and authoritative VT checkpoints.

* **Isolated actor-per-PTY threads:** Allocates one blocking reader thread, one blocking writer thread, one child-wait thread, and one actor thread owning all VT parser state (`portable-pty 0.9.0` + `libghostty-vt`) so borrowed handles never cross threads.
* **Bounded replay and atomic resize checkpoints:** Retains bounded raw output keyed by absolute byte offsets with explicit truncation markers, publishing an authoritative post-resize VT checkpoint before subsequent bytes to prevent reflow desynchronization on reattach.
* **Controller and observer backpressure:** Permits at most one active controller per PTY; promotion, canonical resize, and input execute atomically in actor order, while stalled observers disconnect once bounded buffers fill.
* **Output coalescing:** Batches adjacent PTY output chunks at 8 KiB, 1 ms, or before the next non-output event to cut IPC framing overhead.
* **Dual `pty` and `pipe` process modes:** Supports terminal-free merged stdout/stderr pipes writing to absolute `output_path` targets with symlink/reparse rejection, empty signal masks, isolated process groups, 1 s EOF grace, and `SIGTERM` then `SIGKILL` cleanup after 3 s.
* **Bounded `read_rows` queries:** Tracks effective titles (`user_title` > `OSC 0/2` > creation title) and serves owned row snapshots under a 1 MiB JSON-escaped budget inside an 8 MiB transport frame cap.
* **Strict child environment:** Spawns pipe jobs strictly with the requested `env` map — zero inherited daemon environment or injected `TERM` / `COLORTERM`.
* **Authenticated local IPC:** Binds a private Unix domain socket (or Windows named pipe) with an atomic registration file supporting lifecycle ownership and handoffs.
* **Deepest foreground process tracking:** Refreshes TTY-attached child process names accurately across shells, nested subshells, and background jobs so status bars report live executables.
* **Deterministic signal escalation:** Distinguishes clean child exit from lingering PTY EOF so daemon restarts never leak zombie descendants holding open master/slave descriptors.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Headless daemon binary invoked by OpenCode host clients and `@opencode/pty` SDK. |
| TUI | None | Backend PTY daemon only; rendering lives in connected TUI/Desktop/IDE clients. |
| Desktop GUI | None | Feeds OpenCode Desktop terminals via local IPC. |
| IDE | Indirect | Supplies persistent terminals to OpenCode IDE integrations. |
| Web | Indirect | Streams authoritative VT checkpoints to remote browser clients through OpenCode host. |
| Mobile | Indirect | Allows thin mobile clients to reattach live terminal snapshots cleanly. |
| Tablet | Indirect | Same host-proxied snapshot and replay path. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Monorepo relocation:** Moved from standalone `opencode-pty` into `anomalyco/opencode` under `packages/process-daemon/` (npm `@opencode/pty`).
* **Native link key:** Cargo manifest uses `links = "ghostty-vt"`, pulling a pinned Zig toolchain and bundled C++ helpers (`simdutf`, Highway, Wuffs) during builds.
* **Transport frame ceiling:** Caps IPC frames at 8 MiB and JSON-escaped `read_rows` responses at 1 MiB to bound daemon heap growth.
* **Process-group cleanup:** Applies 1 s EOF grace for lingering pipe descendants before escalating non-zero exits from `SIGTERM` to `SIGKILL` after 3 s.

---

## Architecture

```mermaid
flowchart LR
  Client["UI / Agent Clients"] --> IPC["Partitioned UDS (client / worker / admin)"]
  IPC --> Auth["SO_PEERCRED / LOCAL_PEERCRED + Cap Token"]
  Auth --> Actor["srx-pty Actor (Pure-Rust alacritty_terminal)"]
  Actor --> Replay["Bounded Offset Replay + Atomic Resize Checkpoints"]
  Actor --> Pipe["Pipe / PTY Workers (8 KiB or 1 ms Coalesce)"]
  Pipe --> OSC["OSC 133 / 7501 / 7577 to srx-kernel"]
```

* Adopting `opencode-pty`'s clean-room thread/replay invariants while defaulting to pure-Rust `alacritty_terminal` eliminates the mandatory Zig compiler toolchain.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `234,617` GitHub stars, release `v2.6.6`, pushed `2026-12-20`, SPDX license `MIT` (`anomalyco/opencode`).
* **Coalescing and frame limits:** `8 KiB` / `1 ms` output coalescing, `1 MiB` `read_rows` payload cap, `8 MiB` IPC frame cap, `1 s` EOF grace, `3 s` `SIGTERM`-to-`SIGKILL` timeout.
* **Benchmark note:** Sharbh contains no measured throughput or RSS comparison between `libghostty-vt` and pure-Rust `alacritty_terminal` inside `srx-pty`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Mandatory Zig and C++ toolchain:** Hard-linking `libghostty-vt` pulls Zig, `simdutf`, Highway, and Wuffs into every clean build, complicating cross-compilation and audits.
* **No N-1 protocol-skew negotiation:** Designed for OpenCode's tightly coupled host rather than independent `srxd` upgrades across live persistent PTYs.
* **Missing capability-token socket partitioning:** Lacks per-launch cryptographic tokens layered over `SO_PEERCRED`/`LOCAL_PEERCRED` plus `Cedar` spawn/signal gates.
* **No native agent telemetry markers:** Does not track `OSC 7501` agent states, token-authenticated `OSC 7577` resume hints, `srx-oracle` taint isolation, or `HolisticCheckpoint` WAL manifests.
* **Host-specific lifecycle:** Assumes OpenCode's TypeScript host rather than an ADE daemon with `<15 MB` base RSS and zero eviction of live PTYs.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Textbook Rust daemon invariants: isolated reader/writer/actor threads, bounded offset replay, atomic resize checkpoints, 8 KiB / 1 ms coalescing, and clean controller/observer separation.
* Safe pipe execution preventing symlink truncation attacks and orphaned descendant process groups across Unix and Windows.

### How Sharbh Outperforms or Uses It
* **Clean-room `srx-pty` daemon:** Implements the actor-per-PTY, replay, coalescing, and pipe invariants in pure Rust (`<15 MB` base RSS, `<50 ms` start, never evicted with live PTYs) aligned to Sharbh's Rust baseline (`Edition 2024`, Cargo resolver `3`, stable `1.100.x`, rolling MSRV `1.92.0+`).
* **Pure-Rust default VT engine:** Defaults to `alacritty_terminal` (never holding `FairMutex<Term>` across Tokio `.await`), placing optional `libghostty-vt` behind a `VtBackend` trait ADR.
* **N-1 skew and hardened IPC:** Adds N-1 `proto_minor` negotiation, `prepareHandover` live transfers, and partitioned `client`/`worker`/`admin` Unix sockets with capability tokens layered over `SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID`.
* **First-class agent OSC markers:** Extends `OSC 0/2` with `OSC 133` prompt marks, `OSC 7501` agent status, and token-authenticated `OSC 7577` resume records routed to `srx-kernel` and `AccessKit`.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory Zig toolchain or `ghostty-vt` C++ helpers on the default build path.
* No missing N-1 protocol-skew negotiation, capability-token socket partitioning, or `Cedar`-gated spawn/signal policies.
* Clean-room boundary: studies public `MIT` invariants independently with zero copied schemas or TypeScript host coupling.

---

## Primary Sources

* [anomalyco/opencode GitHub repository](https://github.com/anomalyco/opencode)
* [OpenCode process-daemon package](https://github.com/anomalyco/opencode/tree/dev/packages/process-daemon)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

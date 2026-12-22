# opencode-pty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust Edition 2024 (`packages/process-daemon/`, npm `@opencode/pty`, `portable-pty 0.9.0` + `libghostty-vt` linked via `links = "ghostty-vt"`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`opencode-pty`** (`anomalyco/opencode`, `packages/process-daemon/`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode` | SPDX `MIT` | release `v2.6.6` | stars `234,930` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Evolution

* **Monorepo consolidation (`anomalyco/opencode`, `v2.6.6`, pushed `2026-12-20`):** The upstream project moved standalone `opencode-pty` into `packages/process-daemon/` and publishes the client binding as `@opencode/pty` under `MIT`.
* **VT parser and PTY stack:** Cargo manifests pair `portable-pty 0.9.0` with `libghostty-vt` via `links = "ghostty-vt"`, which requires a pinned Zig toolchain and bundled C++ helpers (`simdutf`, Highway, Wuffs).
* **Hardened IPC and frame caps:** Recent releases enforce a private Unix domain socket (or Windows named pipe) with atomic registration files, an `8 MiB` frame cap, and a `1 MiB` JSON-escaped `read_rows` cap.
* **Deterministic pipe lifecycle:** Updates separate clean exit from lingering PTY EOF with a `1 s` EOF grace period and a `3 s` escalation from `SIGTERM` to `SIGKILL`.
* **Release-history note:** Sharbh records verified snapshot `v2.6.6` (`234,617` stars); per-tag daemon changelog entries before `v2.6.6` are unverified in local cache.

---

## Settings, Configuration, and Feature Matrix

| Setting / Parameter | Mechanism | Default / Limit | Sharbh Mapping (`srx-pty` / `srxd`) |
| --- | --- | --- | --- |
| Process mode | `pty` or `pipe` spawn mode | Both supported | `srx-pty` dual mode (`ADR-0005`) |
| Output coalescing | Adjacent chunk batching | `8 KiB` or `1 ms` | `srx-pty` actor coalesce buffer |
| `read_rows` cap | JSON-escaped row snapshot | `1 MiB` payload | Bounded `read_rows` RPC response |
| IPC frame cap | Transport framing limit | `8 MiB` frame | Partitioned UDS frame limit |
| Pipe EOF grace | Post-exit drain window | `1 s` grace | Deterministic pipe drain timer |
| Signal escalation | `SIGTERM` then `SIGKILL` | `3 s` timeout | Process-group reaper timer |
| Pipe `output_path` | Absolute merged stdout/stderr path | Rejects symlinks / reparse | Fail-closed target validation |
| Child `env` map | Explicit environment map | Zero inherited daemon vars | Clean spawn env (`ADR-0007`) |
| Native VT key | `links = "ghostty-vt"` | Mandatory Zig + C++ | Pure-Rust `alacritty_terminal` default |
| Title precedence | Effective terminal title | `user_title` > `OSC 0/2` > create | Extended with `OSC 133/7501/7577` |

* **Precedence order:** `user_title` overrides `OSC 0/2`, which overrides creation title; explicit `env` maps never inherit daemon variables or injected `TERM` / `COLORTERM`.
* **Local IPC control:** Clients connect through an authenticated local Unix domain socket (or Windows named pipe) with an atomic registration file.

---

## Developer Workflow Analysis

1. **Daemon spawn and registration:** The OpenCode host starts `packages/process-daemon/`, which binds a private local socket and writes an atomic registration file.
2. **Actor allocation:** Each `pty` session spawns four dedicated threads (reader, writer, child-wait, and VT actor) so borrowed handles never cross thread boundaries.
3. **Coalesced streaming and resize:** The actor batches output at `8 KiB` or `1 ms`, tracks absolute byte offsets with truncation markers, and publishes an atomic post-resize VT checkpoint before later bytes.
4. **Controller handoff and observer backpressure:** At most one active controller sends input or resize commands; stalled observers disconnect once bounded buffers fill.
5. **Bounded `pipe` jobs:** Headless commands write merged stdout/stderr to validated absolute `output_path` targets with zero inherited environment and empty signal masks.
6. **Clean shutdown:** After child exit, the daemon waits `1 s` for EOF and escalates lingering process groups from `SIGTERM` to `SIGKILL` after `3 s`.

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

## SWOT Analysis

* **Strengths:** Strict actor-per-PTY ownership, atomic post-resize VT checkpoints, `8 KiB`/`1 ms` coalescing, safe symlink-rejecting `pipe` execution, and `MIT` license (`234,617` stars).
* **Weaknesses:** Mandatory Zig and C++ toolchain via `links = "ghostty-vt"`, tight coupling to OpenCode's TypeScript host, and no N-1 protocol-skew negotiation.
* **Opportunities:** Its clean-room thread, replay, and pipe invariants map directly into a pure-Rust `srx-pty` daemon with lower build complexity (`ADR-0005`).
* **Threats:** Upstream changes in `libghostty-vt` or bundled C++ helpers (`simdutf`, Highway, Wuffs) increase audit burden and cross-compilation breakage.

---

## Competitive Positioning and TCO

| Dimension | `opencode-pty` (`v2.6.6`) | Sharbh `srx-pty` Target |
| --- | --- | --- |
| Primary runtime | Rust + `libghostty-vt` (Zig/C++) | Pure Rust (`alacritty_terminal`) |
| Build toolchain | Cargo + pinned Zig + C++ | Cargo only (`Edition 2024`, resolver `3`) |
| Base daemon RSS | Unmeasured in Sharbh | Target `<15 MB`, zero live-PTY eviction |
| Protocol skew | Coupled to OpenCode host | N-1 `proto_minor` + `prepareHandover` |
| Auth and policy | Local UDS / named pipe | Partitioned UDS + cap token + `Cedar` (`ADR-0007`) |
| Agent markers | `OSC 0/2` title tracking | `OSC 0/2` + `133` + `7501` + `7577` |

* **Engineering TCO:** Removing Zig and bundled C++ helpers cuts clean-build toolchain setup, CVE triage, and cross-target packaging maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Agent-host engineer:** Wants crash-isolated PTYs that survive UI restarts and reattach with zero reflow corruption.
* **Terminal power user:** Wants accurate foreground process titles and fast coalesced output during heavy builds.
* **Security engineer:** Wants symlink-safe `pipe` targets, clean child environments, and capability-gated spawn and signal actions.
* **Switching costs:** Low for greenfield `srx-pty` adoption; developers migrating from OpenCode gain pure-Rust builds and native `OSC 7501`/`7577` agent telemetry while preserving familiar PTY/pipe semantics.

---

## STRIDE Threat Model

| Category | Risk in `opencode-pty` | Mitigation in Sharbh (`srx-pty`) |
| --- | --- | --- |
| **Spoofing** | Local peer connects without per-launch cap token | Partitioned `client`/`worker`/`admin` UDS + `SO_PEERCRED`/`LOCAL_PEERCRED` + `LOCAL_PEERPID` + cap token |
| **Tampering** | Symlink/reparse attack on `pipe` `output_path` | Preserve fail-closed absolute path and symlink/reparse rejection |
| **Repudiation** | Unaudited spawn or signal calls across hosts | Record spawn, resize, and signal events in append-only `srx-audit.db` |
| **Information Disclosure** | Daemon env or `TERM` leak into child jobs | Keep explicit `env`-only spawn map plus secret scrubbing (`ADR-0007`) |
| **Denial of Service** | Slow observer or huge `read_rows` exhausts heap | Keep `8 MiB` frame cap, `1 MiB` `read_rows` cap, and stalled-observer drop |
| **Elevation of Privilege** | Unchecked spawn/signal from untrusted agents | Gate PTY spawn, attach, and signals through `Cedar` policy (`ADR-0007`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Resize reflow desync | Garbled reattached TUI rows | High | Post-resize offset mismatch | Atomic post-resize VT checkpoint before later bytes |
| Stalled observer client | Actor thread blocks output | High | Bounded observer buffer full | Drop stalled observer; keep active controller running |
| Orphaned pipe descendant | Zombie FD holds daemon open | Medium | EOF hangs after child exit | `1 s` EOF grace then `SIGTERM` to `SIGKILL` after `3 s` |
| Zig/C++ build breakage | Failed cross-platform release | Medium | Clean CI compile failure | Default to pure-Rust `alacritty_terminal` behind `VtBackend` |
| Daemon upgrade mid-session | Dropped live PTY handles | High | `proto_minor` mismatch | N-1 protocol negotiation + `prepareHandover` live transfer |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent-host engineers and terminal harness builders needing crash-isolated persistent PTYs and safe `pipe` execution behind TypeScript hosts. |
| **Positioning & Messaging** | `MIT` actor-per-PTY Rust process daemon (`packages/process-daemon/`, `v2.6.6`, `234,930` stars) with atomic resize checkpoints and symlink-safe pipes. |
| **Distribution & Acquisition Channels** | Embedded inside `anomalyco/opencode` and published as `@opencode/pty` on npm, backed by `portable-pty 0.9.0` and `libghostty-vt`. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source infrastructure component shipped as part of `OpenCode`; standalone commercial pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developers adopt `@opencode/pty` via the `OpenCode` host to avoid zombie child descriptors, garbled resize reflows, and slow observer stalls. |
| **Ecosystem, Partnerships & Moats** | Four-thread actor ownership, `8 KiB`/`1 ms` coalescing, `1 MiB` `read_rows` caps, and `3 s` `SIGTERM`-to-`SIGKILL` cleanup set high reliability standards. |
| **Retention, Expansion & Risks** | Mandatory pinned Zig and C++ (`simdutf`, Highway, Wuffs) build toolchains, no N-1 `proto_minor` skew, and `Unmeasured` RSS vs `alacritty_terminal` slow adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target systems engineers blocked by Zig/C++ cross-compilation failures or live PTY drops during daemon upgrades without `prepareHandover`.
* **Migration and proof-of-value:** Adopt clean-room actor, replay, and `pipe` invariants inside pure-Rust `srx-pty` (`<15 MB` base RSS, `<50 ms` start, `alacritty_terminal` default) with N-1 `proto_minor` skew, `SO_PEERCRED` + cap-token UDS, `Cedar` gates, and `OSC 133`/`7501`/`7577` (`ADR-0005`, `ADR-0007`).
* **Counter-messaging:** Keep crash-isolated persistent PTYs and deterministic pipe cleanup without Zig toolchains, bundled C++ dependencies, or TypeScript host coupling.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Textbook Rust daemon invariants: isolated reader/writer/actor threads, bounded offset replay, atomic resize checkpoints, 8 KiB / 1 ms coalescing, and clean controller/observer separation.
* Safe pipe execution preventing symlink truncation attacks and orphaned descendant process groups across Unix and Windows.

### How Sharbh Outperforms or Uses It
* **Clean-room `srx-pty` daemon:** Implements the actor-per-PTY, replay, coalescing, and pipe invariants in pure Rust (`<15 MB` base RSS, `<50 ms` start, never evicted with live PTYs) aligned to Sharbh's Rust baseline (`Edition 2024`, Cargo resolver `3`, stable `1.100.x`, rolling MSRV `1.92.0+`, [ADR-0005](../../adr/0005-vt.md)).
* **Pure-Rust default VT engine:** Defaults to `alacritty_terminal` (never holding `FairMutex<Term>` across Tokio `.await`), placing optional `libghostty-vt` behind a `VtBackend` trait ADR.
* **N-1 skew and hardened IPC:** Adds N-1 `proto_minor` negotiation, `prepareHandover` live transfers, and partitioned `client`/`worker`/`admin` Unix sockets with capability tokens layered over `SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID` ([ADR-0007](../../adr/0007-sandbox.md)).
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

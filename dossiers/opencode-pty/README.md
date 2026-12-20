# opencode-pty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust Edition 2024 (`0.6.1`, MSRV `1.90`, `portable-pty` + `ghostty-vt`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`opencode-pty`** (`anomalyco/opencode`, `packages/process-daemon/`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode` | SPDX `MIT` | release `v2.6.6` | stars `234,617` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Isolated Actor-Per-PTY Architecture:** Uses one dedicated blocking reader thread, one dedicated blocking writer thread, and one actor thread owning all VT parser state per terminal (`portable-pty 0.9.0` + `libghostty-vt` linked via `links = "ghostty-vt"`). No borrowed `libghostty` handle ever crosses a thread boundary, and parser callbacks never perform blocking PTY writes or IPC.
* **Bounded Raw Replay & Ordered Checkpoints:** Retains bounded raw output keyed by absolute byte offsets with explicit truncation markers. Every PTY resize and parser resize executes as one ordered actor command, publishing an authoritative post-resize VT checkpoint before subsequent output bytes — preventing reflow and alternate-screen desynchronization on reattach.
* **Controller / Observer Semantics & Backpressure:** Allows at most one active controller per PTY; observers must be promoted before writing or resizing, and promotion, canonical resize, and input execute atomically in actor order. Controllers receive backpressure; slow observers are disconnected once bounded buffers fill. Adjacent output coalesces at 8 KiB, 1 ms, or before the next non-output event.
* **Dual Process Modes (`pty` and `pipe`):** Supports both full emulated PTYs and terminal-free pipe processes (stdout/stderr merged in order to an absolute `output_path` with symlink/reparse rejection, empty signal mask, isolated process group, 1 s EOF grace on lingering descendants, and non-zero exit group cleanup via `SIGTERM` then `SIGKILL` after 3 s).
* **Authoritative Metadata & Bounded Row Reads:** Tracks effective titles (`user_title` > latest `OSC 0/2` > creation title), refreshes deepest TTY-attached foreground processes, and serves `read_rows` queries under a 1 MiB JSON-escaped payload budget inside an 8 MiB transport frame cap. Snapshots contain owned values only.
* **Strict Child Environment:** Spawns pipe processes with exactly the requested `env` map (zero inherited daemon environment or injected `TERM`/`COLORTERM`).

---

## Architectural Trade-offs & Limitations

* **MSRV & Zig Build Coupling:** Pins Rust Edition 2024 with MSRV `1.90` (above Sharbh's workspace MSRV floor of `1.88.0`) and hard-links `ghostty-vt`, pulling in a pinned Zig toolchain and bundled C++ helpers (`simdutf`, Highway, Wuffs) on every build.
* **Single-Generation Protocol & Missing Capability Auth:** Designed specifically for OpenCode's TypeScript host rather than a hardened multi-worker ADE kernel. It lacks explicit N-1 `proto_minor` protocol-skew negotiation across live daemon upgrades, per-launch cryptographic capability tokens layered over `SO_PEERCRED`/`LOCAL_PEERCRED`, and `Cedar` policy gates.
* **Unbounded Feature Separation from ADE Control Plane:** Does not track `OSC 7501` agent status states, token-guarded `OSC 7577` resume records, `srx-oracle` taint isolation, or `HolisticCheckpoint` WAL manifests.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Documents clear, verifiable invariants for a crash-isolated multi-PTY daemon in Rust: single-reader/single-writer/single-actor ownership, bounded absolute-offset replay, explicit truncation, atomic resize checkpoints, 8 KiB / 1 ms output coalescing, and clean separation of child exit from PTY EOF.
* Handles both interactive PTYs and deterministic file-backed pipe processes safely across Unix and Windows (preventing symlink truncation attacks and zombie descendant groups).
* Separates authoritative controller writes from observer backpressure handling so a stalled consumer cannot freeze a running build or agent.

### How Sharbh Outperforms or Uses It
* **Reference invariants for `srx-pty`:** Sharbh clean-room implements `opencode-pty`'s actor-per-PTY invariants — bounded replay, atomic resize checkpoints, coalesced fanout, controller/observer promotion, and merged-pipe process execution — inside its own `srx-pty` binary (`<15 MB` base RSS, `<50 ms` start, never evicted with live PTYs) aligned to Sharbh's **`1.88.0`** workspace MSRV floor.
* **Pure-Rust default VT engine:** Instead of hard-linking `ghostty-vt` (and forcing Zig onto every contributor), `srx-pty` defaults to pure-Rust `alacritty_terminal` (never holding `FairMutex<Term>` across Tokio `.await`) and gates optional `libghostty-vt` behind a `VtBackend` trait ADR.
* **N-1 skew & hardened IPC:** `srx-pty` adds explicit N-1 `proto_minor` negotiation and `prepareHandover` state transfer so `srxd` upgrades never kill live PTYs. It layers per-launch capability tokens atop OS peer credentials (`SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID`) across partitioned `client`, `worker`, and `admin` Unix sockets — ensuring `Tier 3` child processes inherit zero control sockets.
* **First-class agent telemetry:** Extends `OSC 0/2` tracking with `OSC 133` prompt marks, `OSC 7501` status updates, and token-authenticated `OSC 7577` resume hints routed straight into `srx-kernel` and `AccessKit`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Mandatory Zig compiler / `ghostty-vt` linkage on the default build path and MSRV `1.90` bump above Sharbh's `1.88.0` floor.
* Missing N-1 protocol-skew negotiation, capability-token socket auth, and `Cedar`-governed spawn/signal boundaries.
* Clean-room boundary: Sharbh studies public MIT `SPEC.md` invariants and independently authors `srx-pty` without copying verbatim schemas or coupling to OpenCode's TypeScript host.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

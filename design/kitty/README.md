# Kitty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [kovidgoyal/kitty](https://github.com/kovidgoyal/kitty)
* **Access & License:** Open-source, **GPL-3.0**
* **Language / Stack:** C, Python, Go
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kitty** (`kovidgoyal/kitty`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kovidgoyal/kitty` | SPDX `GPL-3.0` | release `v0.51.1` | stars `36,151` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Kitty Graphics Protocol (`APC _ G ... ST`):** Standard Application Program Command (`ESC _` ... `ESC \`) protocol enabling terminal applications to transmit PNG, JPEG, or raw RGB/RGBA raster images inline with chunked transfer, alpha blending, cell-relative placement, and z-index layering above or below text.
* **Kitty Keyboard Protocol (`CSI > flags u`):** Progressive enhancement protocol fixing legacy terminal input ambiguities (such as `Ctrl+I` vs. `Tab`, `Ctrl+M` vs. `Enter`, or independent `Shift`/`Alt`/`Ctrl`/`Super` chords). Uses `CSI > flags u` to push/toggle enhancement flags and encodes unambiguous key press, repeat, and release events as `CSI <unicode_or_keycode> ; <modifiers> u`.
* **Remote-Control Socket API (`kitty @`):** Unix-domain-socket automation interface allowing scripts and external tools to launch windows/tabs, inspect scrollback, send keystrokes, and adjust layouts programmatically.
* **GPU-Accelerated Terminal & Kittens:** Combines a C/OpenGL rendering core with Python/Go extensions ("kittens") for diffs, Unicode pickers, image viewing, and SSH shell integration.

---

## Architectural Trade-offs & Limitations

* **GPL-3.0 Copyleft Incompatibility:** Strict GPL-3.0 licensing prohibits linking, vendoring, or copying Kitty source code into Sharbh's `MIT` core binaries.
* **Multi-Language Runtime Stack (C + Python + Go):** Requires C compilation, a Python runtime for kittens, and Go helpers rather than a single memory-safe Rust binary.
* **Host-Socket Security Boundary:** Generic remote-control sockets (`kitty @`) exposing arbitrary text injection and screen capture expand local privilege-escalation risk unless gated by explicit per-launch authentication and policy checks.
* **Terminal-Only Scope:** Lacks integrated code editing (`ropey` + Tree-sitter), persistent daemon restart survival independent of GUI windows, CoW worktree orchestration, and `Cedar`-verified sandboxing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Defines the two most widely adopted modern terminal wire specifications — the **Kitty graphics protocol** (`APC _ G ... ST`) and the **Kitty keyboard protocol** (`CSI > flags u`) — supported across Neovim, modern TUIs, and competing terminals.
* Demonstrates practical local Unix-socket automation (`kitty @`) for scripting terminal windows and inspecting output.

### How Sharbh Outperforms or Uses It
* **Clean-room protocol interoperability (`Interop`):** Sharbh implements wire-level compatibility with the public Kitty graphics (`APC _ G ... ST` chunked RGB/RGBA/PNG placement and z-ordering) and Kitty keyboard (`CSI > flags u` enhancement stack and press/repeat/release event encoding) specifications cleanly inside `srx-pty` and `srx-ui` — plus clean compatibility when Sharbh's `Ratatui` SSH/CLI client runs *inside* an outer Kitty terminal. Zero GPL-3.0 code is ever linked or copied.
* **Superior socket control model:** Rather than mirroring `kitty @`'s unconstrained terminal-injection socket, Sharbh routes programmatic pane/session control through `srxd`'s partitioned Unix domain sockets (`client`, `worker`, `admin`) guarded by OS peer credentials (`SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID`), per-launch capability tokens, and Z3-analyzable `Cedar` policies.
* **Pure-Rust runtime & persistence:** Eliminates the C + Python + Go stack and adds crash-isolated `srx-pty` persistence (`<15 MB` base RSS) surviving UI restarts, plus full 16-track ADE workflows offline.

### Structural Weaknesses Sharbh Refuses to Inherit
* GPL-3.0 copyleft licensing contaminating permissive `MIT OR Apache-2.0` distribution.
* C + Python + Go runtime footprint inside core terminal tooling.
* Unauthenticated or coarse-grained remote-control socket APIs allowing arbitrary child sessions to hijack sibling panes.
* Clean-room boundary: Sharbh targets public wire specifications strictly; zero Kitty source code, kittens, or verbatim schemas are included.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

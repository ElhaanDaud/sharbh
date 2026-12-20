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

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kitty @` remote control and `kitty +kitten` tools (`diff`, `icat`, `ssh`, `unicode-input`). |
| **TUI** | Partial | Hosts TUI apps with unambiguous Kitty keyboard and graphics wire protocols. |
| **Desktop GUI** | Full | Cross-platform C/OpenGL GPU terminal across macOS and Linux. |
| **IDE** | None | Terminal emulator only; no integrated code editor or LSP client. |
| **Web** | None | No browser or `wasm32` frontend ships. |
| **Mobile** | None | No native mobile app ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV display surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Socket remote control:** `allow_remote_control socket` and `listen_on unix:/tmp/mykitty` expose `kitty @ --to unix:/tmp/mykitty` scripting.
* **Graphics wire spec:** `APC _ G ... ST` transmits chunked PNG, RGB, or RGBA images with cell-relative placement and z-index layering.
* **Keyboard wire spec:** `CSI > flags u` pushes progressive enhancement flags and emits press, repeat, and release chords unambiguously.

---

## Core Concepts and Technical Mechanisms

* **Kitty Graphics Protocol (`APC _ G ... ST`):** Standard Application Program Command (`ESC _` ... `ESC \`) protocol letting terminal apps draw PNG, JPEG, or raw RGB/RGBA raster images inline with chunked transfer, alpha blending, cell-relative placement, and z-index layering.
* **Kitty Keyboard Protocol (`CSI > flags u`):** Progressive enhancement protocol fixing legacy input ambiguities (`Ctrl+I` vs. `Tab`, `Ctrl+M` vs. `Enter`) and encoding press, repeat, and release events as `CSI keycode ; modifiers u`.
* **Remote-control socket API (`kitty @`):** Unix-domain-socket interface allowing scripts and tools to launch windows/tabs, inspect scrollback, send keystrokes, and adjust layouts programmatically.
* **GPU terminal and kittens:** Combines a C/OpenGL rendering core with Python and Go helpers ("kittens") for diffs, Unicode pickers, image viewing, and SSH shell integration.

```mermaid
flowchart LR
    Tui["Neovim / TUI / Agent"] --> Proto["Kitty Graphics (APC _ G) + Keyboard (CSI u)"]
    Script["Automation (kitty @ --to)"] --> Sock["Unix Socket (listen_on)"]
    Proto --> Core["Kitty C / OpenGL Core (GPL-3.0)"]
    Sock --> Core
    Core --> Kit["Python / Go Kittens (icat / diff / ssh)"]
```

---

## Release Notes and Feature Evolution

* **`v0.51.1` (`pushed 2026-12-20`, `36,151` stars, `GPL-3.0`):** Maintains the C/OpenGL GPU renderer, Python/Go kittens ecosystem, Kitty Graphics (`APC _ G ... ST`), Kitty Keyboard (`CSI > flags u`), and `kitty @` remote control.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Main config** | `kitty.conf` | Fonts, colors, layouts, keymaps | Typed `.srx/config.toml` |
| **Remote control** | `allow_remote_control socket`, `listen_on unix:/tmp/mykitty` | Enables local socket automation | Partitioned `srxd` UDS + `Cedar` |
| **Control CLI** | `kitty @ --to unix:/tmp/mykitty launch --type=window` | Launches panes, reads scrollback, sends text | `srx` CLI over `srx-proto` |
| **Graphics protocol** | `APC _ G ... ST` | Inline PNG/RGB/RGBA with z-index | Clean-room `srx-pty` / `srx-ui` |
| **Keyboard protocol** | `CSI > flags u` | Press, repeat, and release chord disambiguation | Clean-room `srx-pty` support |

---

## Developer Workflow Analysis

1. **Socket configuration:** Developer adds `allow_remote_control socket` and `listen_on unix:/tmp/mykitty` to `kitty.conf`.
2. **Rich TUI editing:** Developer runs Neovim or Sharbh `Ratatui` TUI inside Kitty using unambiguous `CSI > flags u` keyboard chords.
3. **Inline media and diffs:** Kittens (`icat`, `diff`) draw images and side-by-side diffs inline through `APC _ G ... ST`.
4. **Scripted layouts:** Automation scripts drive tabs and scrollback inspection through `kitty @ --to unix:/tmp/mykitty`.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `36,151` GitHub stars (`kovidgoyal/kitty`, release `v0.51.1`, pushed `2026-12-20`).
* **Runtime footprint:** Exact C + Python + Go idle RSS and throughput comparisons against `srx-pty` (`<15 MB` base RSS) remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Unconstrained `kitty @` sockets allowing text injection and screen capture widen local privilege-escalation risk unless tightly scoped.
* **License incompatibility (`GPL-3.0`):** Prohibits linking, vendoring, or copying Kitty code into Sharbh's `MIT` core.
* **Multi-language weight (pain point):** Requires C compilation, Python for kittens, and Go helpers instead of one Rust binary.

---

## Architectural Trade-offs and Limitations

* **GPL-3.0 copyleft incompatibility:** Strict GPL-3.0 licensing prohibits linking, vendoring, or copying Kitty source code into Sharbh's `MIT` core binaries.
* **Multi-language runtime stack (C + Python + Go):** Requires C compilation, a Python runtime for kittens, and Go helpers rather than a single memory-safe Rust binary.
* **Host-socket security boundary:** Generic remote-control sockets (`kitty @`) exposing arbitrary text injection and screen capture expand local privilege-escalation risk unless gated by explicit per-launch authentication and policy checks.
* **Terminal-only scope:** Lacks integrated code editing (`ropey` + Tree-sitter), persistent daemon restart survival independent of GUI windows, CoW worktree orchestration, and `Cedar`-verified sandboxing.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Defines the two most widely adopted modern terminal wire specifications — the **Kitty graphics protocol** (`APC _ G ... ST`) and the **Kitty keyboard protocol** (`CSI > flags u`) — supported across Neovim, modern TUIs, and competing terminals.
* Shows practical local Unix-socket automation (`kitty @`) for scripting terminal windows and inspecting output.

### How Sharbh Outperforms or Uses It
* **Clean-room protocol interoperability (`Interop`):** Sharbh implements wire-level compatibility with the public Kitty graphics (`APC _ G ... ST` chunked RGB/RGBA/PNG placement and z-ordering) and Kitty keyboard (`CSI > flags u` enhancement stack and press/repeat/release event encoding) specifications cleanly inside `srx-pty` and `srx-ui` — plus clean compatibility when Sharbh's `Ratatui` SSH/CLI client runs *inside* an outer Kitty terminal. Zero GPL-3.0 code is ever linked or copied.
* **Superior socket control model:** Rather than mirroring `kitty @`'s unconstrained terminal-injection socket, Sharbh routes programmatic pane/session control through `srxd`'s partitioned Unix domain sockets (`client`, `worker`, `admin`) guarded by OS peer credentials (`SO_PEERCRED` / `LOCAL_PEERCRED` + `LOCAL_PEERPID`), per-launch capability tokens, and Z3-analyzable `Cedar` policies.
* **Pure-Rust runtime and persistence:** Eliminates the C + Python + Go stack and adds crash-isolated `srx-pty` persistence (`<15 MB` base RSS) surviving UI restarts, plus full 16-track ADE workflows offline.

### Structural Weaknesses Sharbh Refuses to Inherit
* GPL-3.0 copyleft licensing contaminating permissive `MIT` distribution.
* C + Python + Go runtime footprint inside core terminal tooling.
* Unauthenticated or coarse-grained remote-control socket APIs allowing arbitrary child sessions to hijack sibling panes.
* Clean-room boundary: Sharbh targets public wire specifications strictly; zero Kitty source code, kittens, or verbatim schemas are included.

---

## Primary Sources

* [kovidgoyal/kitty GitHub Repository](https://github.com/kovidgoyal/kitty)
* [Kitty Graphics Protocol Specification](https://sw.kovidgoyal.net/kitty/graphics-protocol/)
* [Kitty Keyboard Protocol Specification](https://sw.kovidgoyal.net/kitty/keyboard-protocol/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# Alacritty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [alacritty/alacritty](https://github.com/alacritty/alacritty) | [alacritty.org](https://alacritty.org)
* **Access & License:** Open-source, **Apache-2.0 OR MIT** (`LICENSE-APACHE`, `LICENSE-MIT`)
* **Language / Stack:** **Rust** (`alacritty_terminal` crate, `winit`, `glutin`, OpenGL 3.3 / GLES 2.0 custom shaders, `ConPTY` on Windows)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `alacritty/alacritty` | SPDX `Apache-2.0` | release `v0.17.0` | stars `66,541` | pushed `2026-12-10` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `alacritty msg` IPC socket commands plus `-e`, `--working-directory`, `--config-file`, and `-o key=val` overrides. |
| **TUI** | None | Desktop terminal emulator; deliberately delegates tabs, splits, and persistence to `tmux` or window managers. |
| **Desktop GUI** | Native | Linux/BSD (X11 and Wayland), macOS, and Windows (`ConPTY`). |
| **IDE** | None | Terminal emulator only; `alacritty_terminal` embeds inside external Rust IDEs and multiplexers. |
| **Web** | None | No `wasm32` browser frontend (OpenGL/GLES bound). |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard view. |

### Hidden Flags, Environment Variables, and Wrappers

* **IPC control (`alacritty msg`):** Creates windows, updates live TOML options (`config --reset`), and queries config over `ALACRITTY_SOCKET` on Linux/macOS and named pipes on Windows.
* **Environment variables:** `ALACRITTY_LOG`, `ALACRITTY_WINDOW_ID`, `ALACRITTY_SOCKET`, and `LIBGL_ALWAYS_SOFTWARE` control tracing, IPC routing, and software rendering fallback.
* **Config migration:** `alacritty migrate` converts legacy YAML configs to the TOML format adopted in `v0.13+`.
* **Downstream wrappers:** `alacritty_terminal` serves as the VT core in multiple Rust terminals, agent wrappers, and test harnesses.

---

## Core Concepts and Technical Mechanisms

* **Clean library split (`alacritty_terminal`):** Isolates VT/ANSI parsing (`vte` crate), ring-buffer cell `Grid<Cell>`, damage tracking (`TermDamage`), selection, vi-mode motion, search, and OS PTY I/O (`tty::unix` / `tty::windows` via `ConPTY`) from windowing and OpenGL rendering.
* **Custom OpenGL shader pipeline:** Streams changed cell instances and rasterized glyph atlas coordinates directly to GPU vertex/fragment shaders (OpenGL 3.3 Core or GLES 2.0 fallback), cutting CPU overhead on high-throughput stdout floods.
* **Event-driven damage tracking:** Tracks dirty rows and rectangles per PTY frame so idle or partial updates avoid redrawing the entire terminal grid.
* **Strict TOML configuration:** Validates keys strictly with live hot-reload support and per-window `alacritty msg config` overrides.
* **Minimalist scope:** Refuses tabs, split panes, session servers, image rendering (Kitty graphics/Sixel), and built-in ligatures to keep code size and complexity low.
* **Cross-platform windowing:** Uses `winit` and `glutin` across X11, Wayland, macOS, and Windows with IME preedit handling.
* **Zero-width and reflow fixes:** Recent `v0.16`–`v0.17` releases hardened text reflow on resize, zero-width combining characters, and GPU robustness recovery.

```mermaid
flowchart LR
    Pty["OS PTY / ConPTY"] --> EventLoop["mio Event Loop (vte Parser)"]
    EventLoop --> Term["alacritty_terminal Grid and Damage"]
    Term --> FairMutex["FairMutex Snapshot"]
    FairMutex --> Renderer["OpenGL / GLES Shaders (glutin)"]
    Input["winit Key / IME Events"] --> Pty
```

---

## Release Notes and Feature Evolution

* **`v0.13+` TOML shift:** Replaced legacy YAML configuration with validated `alacritty.toml` and added `alacritty migrate`.
* **`v0.16.0` (Oct 2025):** Added Vi motions (`*`, `#`, `{`, `}`), `Y` yank-to-EOL action, `alacritty msg get-config`, and `/etc/alacritty/alacritty.toml` system fallback.
* **`v0.17.0` (Apr 2026, `pushed 2026-12-10`, `66,541` stars):** Added TOML 1.1 syntax support, `WheelUp`/`WheelDown` mouse bindings, automatic X11 IME disable in Vi mode, `ParagraphUp` off-by-one fix, `get-config` binding output fix, and GPU robustness recovery.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Flag / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Config files** | `alacritty.toml`, `/etc/alacritty/alacritty.toml` | Live hot-reload; TOML 1.1 syntax (`v0.17+`) | Typed TOML `ConfigLayer` |
| **IPC & CLI overrides** | `alacritty msg get-config`, `config --reset`, `-e`, `--working-directory`, `--config-file`, `-o key=val` | Live per-window updates over `ALACRITTY_SOCKET` or named pipe | `srx config inspect` / `reload` |
| **Environment vars** | `ALACRITTY_SOCKET`, `ALACRITTY_WINDOW_ID`, `ALACRITTY_LOG`, `LIBGL_ALWAYS_SOFTWARE` | Tracing, IPC routing, and software GL fallback | `srx-ui` backend override + tracing |
| **Vi mode bindings** | `[keyboard].bindings` (`mode = "Vi\|~Search"`) | `Ctrl+Shift+Space` toggles Vi mode; `h/j/k/l`, `*`, `#`, `{`, `}`, `Y` | Native scrollback Vi mode in `srx-ui` |
| **Mouse bindings** | `[mouse].bindings` (`WheelUp`, `WheelDown`) | Explicit wheel event actions (`v0.17+`) | `srx-ui` declarative input table |
| **X11 IME guard** | Vi mode runtime behavior (`v0.17+`) | Disables IME automatically in Vi mode on X11 | IME-safe leader handling in `srx-ui` |

---

## Developer Workflow Analysis

1. **Minimalist TOML setup:** Developer configures fonts, colors, and bindings in `alacritty.toml` (falling back to `/etc/alacritty/alacritty.toml`) and converts old configs with `alacritty migrate`.
2. **High-throughput log monitoring:** OpenGL/GLES instanced shaders and damage tracking render heavy build logs with low CPU load.
3. **Keyboard scrollback navigation:** Developer presses `Ctrl+Shift+Space` to enter Vi mode, jumps paragraphs with `{`/`}`, searches words with `*`/`#`, and yanks lines with `Y` while X11 IME stays disabled.
4. **External multiplexer pairing:** Developer runs `alacritty msg get-config` for debugging, applies live `-o` overrides, and pairs Alacritty with `tmux`, `zellij`, or `srx-pty` for persistent sessions.

---

## Empirical Metrics and Benchmarks

* **Throughput reputation:** Widely used as the baseline pure-Rust GPU terminal in `vttest` and large-`cat` throughput comparisons because OpenGL instancing keeps frame times low under sustained multi-MB/s logs.
* **Exact comparative metrics:** Per-byte throughput, idle RSS, and cold-start latency inside Sharbh `srx-pty` vs. `libghostty-vt` remain `Unmeasured` until Checkpoint `0B` benchmark harness runs.
* **Maturity and scale:** `66,541` GitHub stars and active `v0.17.0` release cadence (`2026-12-10`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure terminal emulator; spawned shells inherit full host user privileges. Parses untrusted VT/OSC sequences inside memory-safe Rust (`vte` + `alacritty_terminal`).
* **CVEs and advisories:** No major memory-corruption CVEs disclosed in the core rendering loop as of `2026-12-20`. Hardening centers on ANSI/OSC escape filtering and `OSC 52` clipboard control.
* **GPU driver friction (pain point):** Hybrid graphics laptops (Optimus/Wayland) and older OpenGL drivers periodically trigger context creation failures, transparency glitches, or flickering, including partial robustness crashes patched in `v0.17`.
* **Sparse docs (pain point):** Users note documentation relies primarily on commented default TOML templates and manpages rather than structured guides.
* **Missing modern protocols (pain point):** Deliberate refusal of tabs, splits, Kitty graphics, Sixel, and persistent mux daemons forces users to pair Alacritty with `tmux`, `zellij`, or `srx-pty`.

---

## Architectural Trade-offs and Limitations

* **No multiplexer or crash persistence:** Closing the OS window terminates every shell process running inside it.
* **Missing graphics protocols:** `alacritty_terminal` omits native Kitty graphics and Sixel decoding, requiring host-side extensions for inline agent previews and screenshots.
* **OpenGL legacy dependency:** Relies on OpenGL 3.3 / GLES 2.0 rather than native Metal, Vulkan, DX12, or WebGPU pipelines.
* **No ligature shaping:** Omits native font ligature shaping inside the cell renderer.

---

## How Sharbh Surpasses or Uses This

### What Makes Alacritty Effective Today

* Dual-licensed `Apache-2.0 OR MIT` pure-Rust `alacritty_terminal` crate compiles offline with zero Zig or C/C++ build dependencies.
* Clean separation between `Term<T>` / `Grid<Cell>` state, `FairMutex` snapshots, and `winit`/`glutin` rendering makes it straightforward to embed headless inside `srx-pty`.

### How Sharbh Outperforms or Uses It

* **Default `VtBackend` `Foundation` (`srx-pty`):** Sharbh embeds `alacritty_terminal` as the default zero-C-ABI pure-Rust VT engine behind the `VtBackend` trait (`ADR-0002`, `FF-004`). Contributors build and test `srx-pty` offline with Cargo alone.
* **Adds persistence, graphics, and agent protocols:** Layers crash-isolated daemon persistence (`prepareHandover`, `CMD_FENCED_WRITE`), `OSC 133`/`7501`/`7577` agent status tracking, Kitty `t=d`/`OSC 1337` image peek, and punycode link-safety cards on top of the VT cell grid.
* **Unified `srx-ui` rendering:** Replaces Alacritty's standalone OpenGL loop with Sharbh's Metal/Vulkan/DX12/WebGPU surface renderer and `Ratatui` SSH fallback. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Window-bound PTY lifetimes that kill active agent tasks on UI crash or update.
* Absence of Kitty/Sixel graphics, ligatures, tabs, splits, and session persistence.
* OpenGL-only GPU coupling vulnerable to hybrid Linux driver quirks.
* Unconfined child shells running without `Cedar` policies or OS sandboxes.

---

## Primary Sources

* [Alacritty GitHub Repository](https://github.com/alacritty/alacritty)
* [Alacritty Official Site and Releases](https://alacritty.org)
* [alacritty_terminal Crate Docs](https://docs.rs/alacritty_terminal)
* [Alacritty Security Advisories](https://github.com/alacritty/alacritty/security/advisories)

---

## Cross-References

* [Ghostty Dossier](../ghostty/README.md)
* [WezTerm Dossier](../wezterm/README.md)
* [Zellij Dossier](../zellij/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

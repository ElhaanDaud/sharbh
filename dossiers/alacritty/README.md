# Alacritty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [alacritty/alacritty](https://github.com/alacritty/alacritty) | [alacritty.org](https://alacritty.org)
* **Access & License:** Open-source, **Apache-2.0 OR MIT** (`LICENSE-APACHE`, `LICENSE-MIT`)
* **Language / Stack:** **Rust** (`alacritty_terminal` crate, `winit`, `glutin`, OpenGL 3.3 / GLES 2.0 custom shaders, `ConPTY` on Windows)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `alacritty/alacritty` | SPDX `Apache-2.0` | release `v0.17.0` | stars `66,636` | pushed `2026-12-20` | verified `2026-12-23` (`github-api`)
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
* **IPC socket control (`alacritty msg`):** Creates windows, queries settings (`get-config`), and applies live overrides (`config --reset`) over `ALACRITTY_SOCKET` or Windows named pipes.
* **Keyboard-first Vi mode (`v0.16`–`v0.17`):** Supports `Ctrl+Shift+Space` Vi navigation with `*`, `#`, `{`, `}`, `Y` yank-to-EOL, and automatic X11 IME disabling inside Vi mode.
* **TOML 1.1 and system fallback:** Loads `alacritty.toml` with `/etc/alacritty/alacritty.toml` fallback, live hot-reload, explicit `WheelUp`/`WheelDown` mouse bindings, and `alacritty migrate` YAML conversion.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dual-licensed `Apache-2.0 OR MIT` pure-Rust `alacritty_terminal` crate compiles offline with zero C/C++ or Zig deps. | Window-bound emulator with zero tabs, splits, session daemon, or crash persistence. |
| High maturity (`66,541` stars, `v0.17.0`), clean `Term<T>` / `Grid<Cell>` / `FairMutex` split, and `ConPTY` support. | Omits native Kitty graphics, Sixel image decoding, and font ligature shaping. |
| Memory-safe `vte` ANSI/OSC parser with custom OpenGL/GLES instanced shaders and dirty-frame damage tracking. | Relies on OpenGL 3.3 / GLES 2.0 rather than Metal, Vulkan, DX12, or WebGPU pipelines. |
| Strict TOML 1.1 hot-reload config, `alacritty msg` IPC, and enhanced Vi mode (`v0.16`–`v0.17`). | Hybrid Linux GPU drivers (Optimus/Wayland) hit periodic context crashes and sparse guide docs. |

| Opportunities | Threats |
| :--- | :--- |
| Embed `alacritty_terminal` as Sharbh's default zero-C-ABI `VtBackend` inside crash-isolated `srx-pty`. | Modern GPU terminals (`ghostty`, `wezterm`, `warp`) ship tabs, splits, ligatures, and Kitty/Sixel natively. |
| Layer `OSC 133`/`7501`/`7577` agent badges, Kitty `t=d` image peek, and punycode link cards on top of `Grid<Cell>`. | OpenGL driver deprecations (macOS/hybrid Linux) increase maintenance burden vs. `wgpu`/Metal/Vulkan. |
| Pair `alacritty_terminal` with `srx-ui` native Metal/Vulkan/DX12/WebGPU and `Ratatui` SSH fallback. | Pure terminal scope pushes AI-era developers toward integrated agentic multiplexers. |
| Benchmark `alacritty_terminal` directly against `libghostty-vt` inside Checkpoint `0B` to tune throughput. | Crafted `OSC 52` clipboard or escape floods still require host-side filtering policies. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Wrap `alacritty_terminal` (`Apache-2.0 OR MIT`) as Sharbh's default pure-Rust `VtBackend` inside `srx-pty` (`ADR-0002`, `FF-004`).
* **WO (Weaknesses + Opportunities):** Replace Alacritty's standalone OpenGL loop and window-bound lifetime with `srxd` persistence plus `srx-ui` modern GPU rendering.
* **ST (Strengths + Threats):** Keep Cargo-only offline builds while layering `OSC 7501`, Kitty/Sixel peek, and link-safety cards cleanly above the grid.
* **WT (Weaknesses + Threats):** Never inherit window-bound PTYs, OpenGL-only coupling, or unsandboxed child shells in Sharbh.

## Competitive Positioning and TCO

| Dimension | Alacritty (`v0.17.0`) | Direct Rivals (`ghostty` / `wezterm`) | Sharbh (`srx-pty` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0 OR MIT`; \$0 license, tiny maintenance cost. | `ghostty`: `MIT`. `wezterm`: `MIT`. | `MIT` pure-Rust core; \$0 license wrapping `alacritty_terminal`. |
| **Idle Footprint** | Per-byte throughput and idle RSS vs. `libghostty-vt` remain `Unmeasured` until Checkpoint `0B`. | `ghostty`: Zig SIMD VT + native Metal/GTK. `wezterm`: `wgpu`/GL + Lua 5.4. | `<15 MB` `srx-pty` daemon with headless `alacritty_terminal` (zero GL in daemon). |
| **Offline / Air-Gap** | 100% offline local emulator and Cargo offline builds. | Both operate offline locally (`ghostty` requires Zig toolchain). | 100% offline Cargo builds across all six Sharbh surfaces. |
| **Extensibility** | `alacritty.toml`, `alacritty msg` IPC, Vi/mouse bindings, `alacritty_terminal` crate. | `ghostty`: `libghostty` C ABI. `wezterm`: Lua 5.4 + mux domains. | Typed TOML `ConfigLayer`, `srx-proto`, `OSC 7501`, `MCP`, and `WASI 0.3`. |
| **Governance / License** | `Apache-2.0 OR MIT` (`alacritty/alacritty`, `66,541` stars). | `ghostty`: `MIT`. `wezterm`: `MIT` (`NOASSERTION` classifier). | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Systems Builder** | Embed a clean, pure-Rust VT parser and cell grid offline with zero C/Zig toolchain. | Must build tabs, persistence, graphics, and agent protocols separately on top. | Low: `alacritty_terminal` crate embeds behind clean `VtBackend` trait. | Ships pre-integrated inside `srx-pty` with `prepareHandover` and `CMD_FENCED_WRITE`. |
| **Minimalist Tiling User** | Tail huge build logs fast with Vi scrollback navigation and zero UI bloat. | Closing the window kills running shells; lacks native image previews and ligatures. | Low: `alacritty.toml` colors and Vi bindings translate cleanly to TOML. | Same fast keyboard scrollback paired with crash-surviving `srxd` sessions. |
| **Hybrid-GPU Linux User** | Run a stable GPU terminal across X11/Wayland Optimus laptops without driver crashes. | OpenGL 3.3 / GLES 2.0 quirks trigger context failures or flicker on mixed GPUs. | Low: zero proprietary session state locked inside Alacritty. | Modern Metal/Vulkan/DX12/WebGPU `srx-ui` pipeline with clean `Ratatui` SSH fallback. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Alacritty | Current Mitigation (`v0.17.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Crafted terminal title, hyperlink, or punycode URL tricks user into clicking phishing target. | Standard OSC parsing; minimal built-in URL warning UI. | Punycode/homograph link-safety preview cards inside `srx-ui` before open. |
| **Tampering** | Malicious ANSI/OSC flood corrupts terminal state or abuses `OSC 52` clipboard writes. | Memory-safe `vte` + `alacritty_terminal` parser and `OSC 52` controls. | Strict `OSC` allowlist, bounded parser buffers, and `Cedar`-gated clipboard policy. |
| **Repudiation** | Unlogged shell commands run inside ephemeral window-bound PTYs disappear on close. | No built-in session audit ledger. | Hash-chained `srx-audit` WAL capturing PTY lifecycle and `OTLP` spans. |
| **Information Disclosure** | Unauthorized local process connects to `ALACRITTY_SOCKET` or queries config/clipboard. | Local user socket permissions; `OSC 52` write/read controls. | Permissioned `srx-proto` `UDS` / Named Pipe with explicit client auth and read-deny defaults. |
| **Denial of Service** | Massive stdout escape flood or GPU robustness error freezes/crashes terminal window. | Dirty damage tracking and `v0.17` GPU robustness recovery. | Headless `srx-pty` decouples parsing from GPU so UI crashes never kill running shells. |
| **Elevation of Privilege** | Child shell or `alacritty msg` `-e` spawn executes arbitrary commands with user UID. | Pure emulator only; zero sandbox around child shells. | Wrap agent shells in `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or `Tier1MicroVm`. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **UI or OpenGL crash kills all running shells** | High | Medium | Active builds, SSH tunnels, and coding agents terminate abruptly. | OS crash dialog or missing window on Wayland/Optimus. | Run `alacritty_terminal` headless inside `srx-pty` daemon; reattach UI without losing shells. |
| **Hybrid GPU driver triggers flicker or context loss** | Medium | High | Unusable terminal rendering until `LIBGL_ALWAYS_SOFTWARE` set. | OpenGL context error on startup or visual tearing. | Use native `wgpu`/Metal/Vulkan/DX12 renderer with automatic software/TUI fallback. |
| **Missing Kitty/Sixel blocks inline agent visuals** | Low | High | Screenshots and diagrams fall back to external image viewers. | Missing image output from CLI agent tools. | Layer Kitty `t=d` and `OSC 1337` image peek above `VtBackend` grid in `srx-ui`. |
| **Unfiltered `OSC 52` overwrites host clipboard** | Medium | Medium | Remote hostile output injects unintended paste payload. | Unexpected clipboard content after SSH/log `cat`. | Default `OSC 52` read-deny and explicit `Cedar`-gated clipboard write notices. |
| **Malicious homograph URL deceives operator** | Medium | Low | User opens phishing or unintended external domain. | Visual check fails on punycode/IDN link. | Show decoded punycode destination card before launching system browser. |
| **Sparse config docs cause invalid TOML errors** | Low | Medium | Startup warnings or dropped bindings after upgrade. | TOML parse error banner in window. | Provide validated TOML schema, `srx doctor`, and guided error diagnostics. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Minimalist tiling-window-manager users, Linux/BSD/macOS/Windows engineers tailing heavy logs, and Rust systems builders embedding `alacritty_terminal`. Targets operators who pair emulators with `tmux`, `zellij`, or custom mux daemons. |
| **Positioning & Messaging** | Frames Alacritty as a minimalist, fast, GPU-accelerated pure-Rust terminal that refuses tabs, splits, and image bloat. Emphasizes OpenGL 3.3 / GLES 2.0 instanced shaders, damage tracking, and strict TOML 1.1 configuration. |
| **Distribution & Acquisition Channels** | Driven by `66,560` GitHub stars (`alacritty/alacritty`, `v0.17.0`), `alacritty.org`, OS distro repositories, and crates.io (`alacritty_terminal`). Reputation in `vttest` and large-`cat` throughput comparisons fuels organic adoption. |
| **Pricing, Packaging & Monetization** | Free open-source software under dual `Apache-2.0 OR MIT` (`LICENSE-APACHE`, `LICENSE-MIT`). No commercial product, hosted service, or paid enterprise tier is disclosed (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Zero-friction adoption via `alacritty.toml` (with `/etc/alacritty/alacritty.toml` fallback and `alacritty migrate` from YAML). Users script live overrides via `alacritty msg` and adopt Vi mode (`Ctrl+Shift+Space`) for keyboard scrollback. |
| **Ecosystem, Partnerships & Moats** | Clean `alacritty_terminal` split (`vte` parser, `Grid<Cell>`, `TermDamage`, `FairMutex`, `ConPTY`) forms a durable pure-Rust VT moat. Mature `v0.17.0` stability and offline Cargo builds anchor downstream embedders. |
| **Retention, Expansion & Risks** | Low complexity and clean core CVE history retain purists. Window-bound PTY death, missing Kitty/Sixel and ligatures, OpenGL driver quirks on hybrid Optimus/Wayland laptops, and sparse prose docs limit standalone ADE expansion. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & trait-wrapper attribution:** Embed `alacritty_terminal` (`Apache-2.0 OR MIT`) as Sharbh's default pure-Rust `VtBackend` `Foundation` crate inside `srx-pty` (`ADR-0002`, `FF-004`) with full attribution. Keep offline Cargo-only builds free of mandatory C/C++ or Zig toolchains.
* **Fork/fallback hedge & supply-chain governance:** Isolate `alacritty_terminal` behind the `VtBackend` trait alongside opt-in `libghostty-vt` so throughput regressions or missing features never block `srx-pty`. Audit updates through `cargo-deny` and Checkpoint `0B` benchmarks.
* **Boundary messaging:** Sharbh wraps `alacritty_terminal` instead of forking prematurely to benefit from mature `vte` and `ConPTY` maintenance. Above the headless cell grid, Sharbh ships `srxd` persistence, Metal/Vulkan/DX12/WebGPU `srx-ui`, Kitty `t=d`/`OSC 1337` image peek, and `Cedar` policies under `MIT`.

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

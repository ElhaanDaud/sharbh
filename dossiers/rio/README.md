# Rio

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [raphamorim/rio](https://github.com/raphamorim/rio)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust, `sugarloaf` (`wgpu`), `rio-vt`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Rio** (`raphamorim/rio`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `raphamorim/rio` | SPDX `MIT` | release `v0.5.32` | stars `7,832` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launch flags (`-e`/`--command`, `-w`/`--working-dir`) open terminal windows directly. |
| **TUI** | None | Desktop GPU emulator; delegates persistent multiplexing to `tmux` or `screen`. |
| **Desktop GUI** | Full | Pure-Rust `wgpu` terminal targeting macOS (Metal), Linux (Vulkan), and Windows (DX12). |
| **IDE** | None | Terminal emulator only; no integrated code editor or LSP client. |
| **Web** | Partial | `sugarloaf` targets WebGPU/WASM in browser experiments. |
| **Mobile** | None | No native mobile app ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV display surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Live TOML hot-reload:** Saving `$HOME/.config/rio/config.toml` re-renders colors, window chrome, and navigation immediately.
* **Custom `TERM` entry:** Advertises `xterm-rio` or `rio` by default, which requires matching terminfo on remote SSH hosts.
* **RetroArch shaders:** Optional `slang-shaders` post-processing runs on WebGPU paths only (not native Metal/Vulkan fast paths).

---

## Core Concepts and Technical Mechanisms

* **`sugarloaf` cross-platform GPU engine:** Pure-Rust rendering crate built on `wgpu` targeting Metal (macOS), Vulkan (Linux), DX12 (Windows), and WebGPU/WASM with unified text shaping and atlas rendering.
* **Modular crates (`rio-vt`, `librio`):** Separates the ANSI/VT parser (derived from Alacritty's `vte`) and terminal state from windowing chrome.
* **Native splits and shader pipeline:** Provides horizontal and vertical pane splits, Kitty graphics/keyboard protocol support, and optional `slang-shaders`.

```mermaid
flowchart LR
    Cfg["~/.config/rio/config.toml (Live Reload)"] --> App["Rio Desktop Shell (MIT)"]
    App --> Vt["rio-vt / librio (vte Parser)"]
    Vt --> Sugar["sugarloaf GPU Engine (wgpu)"]
    Sugar --> Back["Metal / Vulkan / DX12 / WebGPU"]
```

---

## Release Notes and Feature Evolution

* **`v0.5.32` (`pushed 2026-12-20`, `7,832` stars, `MIT`):** Active pure-Rust GPU terminal release pairing `sugarloaf`, `rio-vt`, native splits, Kitty graphics/keyboard support, and optional WebGPU `slang-shaders`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Main config** | `$HOME/.config/rio/config.toml` | Live-reloaded on save (`theme`, `confirm-before-quit`) | Typed `.srx/config.toml` |
| **Window options** | `[window]` | `width`, `height`, `opacity`, `blur`, `mode` (`Windowed`) | `srx-ui` window config |
| **Navigation mode** | `[navigation]` | `Native` OS tabs or `Rio` built-in tabs/splits | `srx-ui` workspace splits |
| **Editor launch** | `[editor]` | `program` (for example `"nvim"`), `args` | Built-in `srx-editor` |
| **SSH `TERM` identity** | `xterm-rio` / `rio` | Requires matching remote terminfo DB | Standard `xterm-256color` |

---

## Developer Workflow Analysis

1. **Live TOML tuning:** Developer edits `~/.config/rio/config.toml` and watches themes, blur, and font shaping update live.
2. **Split workspace setup:** Developer configures `[navigation] mode = "Rio"` for GPU-accelerated horizontal and vertical splits.
3. **Rich TUI sessions:** Developer launches Neovim or coding agents using Kitty keyboard and graphics protocol support.
4. **Crash survival:** For persistent agent runs, developer wraps shells inside `tmux`, `zellij`, or `srx-pty` because closing Rio terminates child PTYs.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `7,832` GitHub stars (`raphamorim/rio`, release `v0.5.32`, pushed `2026-12-20`).
* **Idle RSS and frame pacing:** Exact `sugarloaf` GPU throughput and idle RSS comparisons against `srx-pty` (`<15 MB`) and `srx-ui` remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure terminal emulator; spawned shells inherit full host user privileges with zero `Cedar` or OS sandbox gates.
* **Custom `terminfo` SSH friction (pain point):** Advertising `xterm-rio` breaks capabilities on unconfigured remote hosts.
* **No daemon persistence (pain point):** Closing the window terminates every active child shell and agent.

---

## Architectural Trade-offs and Limitations

* **No persistent session daemon:** Closing the Rio window terminates child shells unless the user nests `tmux`, `screen`, or `mosh` inside it.
* **Shader backend asymmetry:** RetroArch `slang-shaders` filters depend on the `wgpu` WebGPU backend and do not run across native Metal or Vulkan fast paths.
* **Custom `terminfo` SSH friction:** Advertising custom `xterm-rio` or `rio` `TERM` entries causes capability errors on remote SSH hosts lacking the matching terminfo database installed.
* **Terminal-only scope:** Omits built-in code editing, semantic command blocks (`OSC 133`/`7501`/`7577`), multi-agent worktree orchestration, session persistence, and OS sandbox/policy governance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proves pure-Rust `wgpu` text rendering (`sugarloaf`) spans macOS, Linux, Windows, and browser/WASM targets from one codebase.
* Cleanly factors VT emulation (`rio-vt`, `librio`) away from presentation chrome under permissive `MIT` terms.
* Supports native GPU-accelerated pane splits with low per-frame rendering cost.

### How Sharbh Outperforms or Uses It
* **Unified ADE GPU surface:** Sharbh evaluates `MIT` `sugarloaf` glyph-atlas and shaping patterns alongside its ADR-gated GPU UI candidates (`gpui` Apache-2.0, `rune` MIT, `iced` MIT). Unlike Rio, Sharbh renders terminals, the `ropey` + Tree-sitter editor, structural diffs, command blocks, and agent controls inside one unified GPU surface without duplicating rendering engines.
* **Crash-isolated daemon persistence:** Every terminal pane attaches to `srx-pty` (`<15 MB` base RSS, surviving window/daemon restarts) rather than tying child shell lifetime to the GUI window.
* **Standard `terminfo` compatibility:** Sharbh advertises well-supported `TERM` values over SSH (`xterm-256color` / negotiated feature queries for Kitty keyboard/graphics and `OSC 133`/`7501`/`7577`) so remote hosts work without custom terminfo installation.
* **Full-stack security and orchestration:** Integrates CoW worktrees, `Cedar` authorization, `srx-sandbox` isolation, and `VerificationEnvelope` gates inside `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Window-bound PTY lifetime where closing or crashing the GUI kills running shells and agents.
* Non-portable custom `TERM` identifiers (`xterm-rio`/`rio`) that break unconfigured remote SSH hosts.
* Backend-dependent shader features and terminal-only product boundaries lacking persistence, editor integration, or agent orchestration.
* Clean-room boundary: Sharbh may reference `MIT` `sugarloaf` GPU rendering ideas during the UI framework ADR without inheriting Rio's standalone terminal architecture.

---

## Primary Sources

* [raphamorim/rio GitHub Repository](https://github.com/raphamorim/rio)
* [Rio Official Documentation](https://rioterm.com/docs)
* [Rio Releases (`v0.5.32`)](https://github.com/raphamorim/rio/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Canario](../canario/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

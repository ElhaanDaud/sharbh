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

## Core Concepts & Technical Mechanisms

* **`sugarloaf` Cross-Platform GPU Engine:** Custom pure-Rust rendering library built on `wgpu` targeting Metal (macOS), Vulkan (Linux), DX12 (Windows), and WebGPU/WASM in browsers with unified text shaping and atlas rendering.
* **Modular Crates (`rio-vt`, `librio`):** Separates the ANSI/VT parser (derived from Alacritty's `vte`) and core terminal state from the desktop windowing shell.
* **Native Splits & Shader Pipeline:** Provides built-in horizontal and vertical pane splits alongside optional RetroArch `slang-shaders` post-processing filters on WebGPU paths.

---

## Architectural Trade-offs & Limitations

* **No Persistent Session Daemon:** Closing the Rio window terminates child shells unless the user manually nests `tmux`, `screen`, or `mosh` inside it.
* **Shader Backend Asymmetry:** RetroArch `slang-shaders` filters depend on the `wgpu` WebGPU backend and do not run across native Metal or Vulkan fast paths.
* **Custom `terminfo` SSH Friction:** Advertising custom `xterm-rio` or `rio` `TERM` entries causes capability errors on remote SSH hosts lacking the matching terminfo database installed.
* **Terminal-Only Scope:** Omits built-in code editing, semantic command blocks (`OSC 133`/`7501`/`7577`), multi-agent worktree orchestration, session persistence, and OS sandbox/policy governance.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proves pure-Rust `wgpu` text rendering (`sugarloaf`) can span macOS, Linux, Windows, and browser/WASM targets from one codebase.
* Cleanly factors VT emulation (`rio-vt`, `librio`) away from presentation chrome under permissive MIT terms.
* Supports native GPU-accelerated pane splits with low per-frame rendering cost.

### How Sharbh Outperforms or Uses It
* **Unified ADE GPU surface:** Sharbh evaluates MIT `sugarloaf` glyph-atlas and shaping patterns alongside its ADR-gated GPU UI candidates (`gpui` Apache-2.0, `rune` MIT, `iced` MIT). Unlike Rio, Sharbh renders terminals, the `ropey` + Tree-sitter editor, structural diffs, command blocks, and agent controls inside one unified GPU surface without duplicating rendering engines.
* **Crash-isolated daemon persistence:** Every terminal pane attaches to `srx-pty` (`<15 MB` base RSS, surviving window/daemon restarts) rather than tying child shell lifetime to the GUI window.
* **Standard `terminfo` compatibility:** Sharbh advertises well-supported `TERM` values over SSH (`xterm-256color` / negotiated feature queries for Kitty keyboard/graphics and `OSC 133`/`7501`/`7577`) so remote hosts work without custom terminfo installation.
* **Full-stack security & orchestration:** Integrates CoW worktrees, `Cedar` authorization, `srx-sandbox` isolation, and `VerificationEnvelope` gates inside `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Window-bound PTY lifetime where closing or crashing the GUI kills running shells and agents.
* Non-portable custom `TERM` identifiers (`xterm-rio`/`rio`) that break unconfigured remote SSH hosts.
* Backend-dependent shader features and terminal-only product boundaries lacking persistence, editor integration, or agent orchestration.
* Clean-room boundary: Sharbh may reference MIT `sugarloaf` GPU rendering ideas during the UI framework ADR without inheriting Rio's standalone terminal architecture.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Canario](../canario/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

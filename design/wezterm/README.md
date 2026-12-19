# WezTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust (`portable-pty`, `wezterm-term`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **WezTerm (`portable-pty`)** (`wezterm/wezterm`)

---

## Core Concepts & Technical Mechanisms

* **Modular Rust Workspace Crates:** Factors cross-platform PTY lifecycle primitives (`portable-pty` `0.9.0`) and terminal emulation logic (`wezterm-term`) into standalone MIT-licensed crates usable independently of the desktop GUI.
* **Cross-Platform PTY Spawning & Resize:** Abstracts Unix `openpty`/`forkpty`/termios and Windows ConPTY creation, child command execution, environment isolation, and dynamic `winsize` resize ioctls behind a single Rust trait surface.
* **Built-In Multiplexer & Multi-Backend GUI (Excluded):** The full WezTerm application adds an embedded Lua configuration/scripting engine, Unix-socket/SSH/TLS domains, a headless `wezterm-mux-server` for detach/reattach, and OpenGL/WebGPU/software renderers across macOS, Linux, and Windows.

---

## Architectural Trade-offs & Limitations

* **Low Maintainer Bus Factor & Slow Merge Cadence:** Maintenance is heavily concentrated around a single lead maintainer (`@wez`), and `portable-pty` (`0.9.0`) moves slowly for custom low-level `termios` or file-descriptor flags (such as strict FD inheritance sealing or specialized signal masks).
* **Monolithic GUI & Lua Overhead (Excluded):** Pulling in the full WezTerm desktop app drags in an embedded Lua runtime with script-latency overhead and a large configuration API surface unsuitable for a lean Rust ADE kernel.
* **`wezterm-mux-server` Resize Storms (Excluded):** The upstream multiplexer serializes full pane/viewport state and has documented latency and high-CPU spikes during rapid resize storms over remote or Wayland links.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as the de facto permissive (`MIT`) pure-Rust crate (`portable-pty 0.9.0`) for cross-platform Unix PTY and Windows ConPTY spawning, I/O piping, and resizing.
* Eliminates hand-rolled platform-specific `unsafe` PTY setup boilerplate across macOS and Linux.

### How Sharbh Outperforms or Uses It
* **Direct `Foundation` reuse of `portable-pty`:** Sharbh links MIT-licensed `portable-pty` (`0.9.0`) strictly inside its crash-isolated `ade-pty-shim` binary behind an internal PTY abstraction trait — keeping vendor fallback ready if custom `termios`, `PR_SET_PDEATHSIG`, or close-on-exec FD sealing flags are needed beyond upstream release cadence.
* **Excludes `wezterm-mux-server` and Lua GUI:** Sharbh does not adopt WezTerm's monolithic GUI, Lua scripting engine, or `wezterm-mux-server` transport. Instead, `ade-pty-shim` pairs `portable-pty` with `alacritty_terminal` (default) in an actor-per-PTY loop supporting bounded absolute-offset replay, atomic post-resize checkpoints, 8 KiB / 1 ms output coalescing, N-1 `proto_minor` skew, and `prepareHandover`.
* **Hardened IPC & sandboxing:** Rather than WezTerm's SSH/TLS mux domains, local control uses framed Unix domain sockets authenticated with OS peer credentials (`SO_PEERCRED` / `LOCAL_PEERCRED`) and capability tokens, while child processes execute under `ade-sandbox` (`Landlock`/seccomp, microVM, or macOS Seatbelt Tier 2) and `Cedar` policies.
* **Single-source configuration:** Avoids a parallel Lua configuration runtime; Sharbh keeps config declarative and verifiable alongside `.ade/` and `AGENTS.md`.

### Structural Weaknesses Sharbh Refuses to Inherit
* `wezterm-mux-server` full-viewport serialization CPU spikes under rapid remote/Wayland resize storms.
* Monolithic GUI bundling and Lua scripting latency/attack surface inside the PTY daemon.
* Direct exposure to `portable-pty` API churn or slow upstream merge cadence — isolated behind Sharbh's internal trait with a clean vendor/patch escape hatch.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

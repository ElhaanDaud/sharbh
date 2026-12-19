# Alacritty

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Access & License:** Open-source, **Apache-2.0 OR MIT**
* **Language / Stack:** Rust (`alacritty_terminal`, `vte`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Alacritty (`alacritty_terminal`)** (`alacritty/alacritty`)

---

## Core Concepts & Technical Mechanisms

* **Decoupled Headless VT State Machine:** Separates the streaming ANSI/VT parser (`vte 0.15.x`, Paul Williams state-machine design) and terminal cell grid (`alacritty_terminal 0.26.x`) completely from windowing, fonts, and GPU rendering (`crossfont`/`copypasta` live in the outer Alacritty app).
* **Throughput-Oriented Grid & Scrollback:** Optimized for raw byte-ingestion throughput (`vtebench` benchmark leader) with compact cell storage, ring-buffer scrollback, selection tracking, vi-mode cursor logic, and damage-line tracking so renderers redraw only dirty rows.
* **Permissive Pure-Rust Crate Boundary:** Dual-licensed `Apache-2.0 OR MIT` (`alacritty_terminal` MSRV `1.85.0`, well below Sharbh's `1.88.0` workspace floor) with zero Zig, C, or C++ toolchain dependencies.

---

## Architectural Trade-offs & Limitations

* **No Native Inline Graphics or Font Ligatures:** By upstream design, `alacritty_terminal` omits Sixel and the Kitty graphics protocol (`APC _ G ... ST`), and the Alacritty renderer omits font ligatures.
* **OpenGL-Only Upstream GUI (Excluded):** The outer Alacritty desktop binary targets OpenGL ES 2.0+ only (no native Metal, Vulkan, or `wgpu` backend) and omits tabs, splits, and session persistence.
* **`FairMutex<Term>` Contention Hazard:** `alacritty_terminal`'s built-in `FairMutex<Term>` synchronizes PTY reads with UI reads. Holding that lock across a Tokio `.await` point risks deadlocks or stalls under heavy stdout bursts.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Supplies a battle-tested, dual `Apache-2.0 OR MIT`, zero-FFI pure-Rust VT parser (`vte 0.15.x`) and cell-grid engine (`alacritty_terminal 0.26.x`) with high `vtebench` throughput and clean damage-tracking APIs.
* Decouples terminal state cleanly from windowing so Sharbh can embed it inside a headless daemon without pulling in OpenGL or `winit`.

### How Sharbh Outperforms or Uses It
* **Default `VtBackend` inside `ade-pty-shim`:** Sharbh links `alacritty_terminal` + `vte` as its default pure-Rust VT core behind an internal `VtBackend` trait — guaranteeing zero mandatory Zig/C/C++ build steps on the default compile path and staying well inside the `<15 MB` base RSS target.
* **Strict actor ownership (no `FairMutex` across `.await`):** Following actor-per-PTY isolation, `ade-pty-shim` never holds `FairMutex<Term>` across any Tokio `.await`. One dedicated synchronous actor thread owns the `Term` grid exclusively, coalesces adjacent output (8 KiB / 1 ms), publishes atomic post-resize checkpoints, and emits owned snapshots.
* **Layered modern protocols:** Sharbh extends the pure-Rust parser path with clean-room handlers for `OSC 133` (semantic prompt/command blocks), `OSC 7501` (program status), token-guarded `OSC 7577` (resume hints), Kitty keyboard progressive enhancement (`CSI > flags u`), and clean-room Kitty graphics (`APC _ G`) forwarding where the attached GPU surface supports it.
* **Optional `libghostty-vt` alternative:** Deployments needing upstream `libghostty-vt` reflow or native protocol parsing can opt in behind the same `VtBackend` trait ADR gate without rewriting `ade-pty-shim` or `ade-ui`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Holding `FairMutex<Term>` across async boundaries causing Tokio stalls or reader/UI starvation.
* Alacritty's OpenGL-only GUI, missing native splits/tabs, and absence of daemon persistence.
* Permanently omitting inline graphics, ligatures, or `OSC 133`/`7501`/`7577` semantic agent protocols — Sharbh layers these cleanly above `alacritty_terminal` and inside its unified GPU renderer.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)

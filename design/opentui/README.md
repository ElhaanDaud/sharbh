# OpenTUI

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [anomalyco/opentui](https://github.com/anomalyco/opentui)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Zig core + Rust, TypeScript, React, Solid bindings
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenTUI** (`anomalyco/opentui`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opentui` | SPDX `MIT` | release `v0.9.19` | stars `14,178` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Native Zig Scene-Graph & Layout Core:** Pushes TUI layout calculation (Flexbox patterns), cell buffers, diff-based ANSI frame serialization, and animation primitives down into a native Zig engine (`@opentui/core` / Zig package via `build.zig.zon`).
* **Multi-Language Bindings:** Exposes the Zig renderer through FFI bindings optimized for Bun/Node.js TypeScript, React, Solid, and Rust, powering OpenCode's interactive terminal UI and even experimental rich terminal views (such as Three.js terminal rendering).
* **Standalone Zero-JS Zig Mode:** Allows Zig programs to pass an explicit allocator and I/O strategy directly to an OpenTUI `Context`, rendering frames synchronously to memory buffers, file descriptors, or `.ansi` snapshots with no JavaScript event loop.

---

## Architectural Trade-offs & Limitations

* **Mandatory Zig Toolchain & FFI Boundary:** Adopting OpenTUI inside a Rust workspace introduces a Zig compiler build requirement and C/FFI bindings (adding non-Cargo SBOM auditing overhead tracked in Section 17.2 of the landscape matrix).
* **JS-Ecosystem Gravity:** Most ergonomics, component abstractions, and active binding churn target Bun/TypeScript, React, and Solid rather than pure-Rust `Send`/`Sync` widget trees.
* **TUI-Only Output Model:** Targets character-cell terminal rendering rather than unified GPU vector rendering, crisp sub-pixel typography, inline rich previews, or native OS accessibility trees (`AccessKit`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Separates layout/scene-graph computation and ANSI cell diffing into a fast native engine capable of driving reactive TUIs across TypeScript, React, Solid, and Rust.
* Supports deterministic snapshot rendering directly to `.ansi` buffers for automated visual testing.
* Powers OpenCode's responsive terminal interface under a permissive MIT license.

### How Sharbh Outperforms or Uses It
* **Pure-Rust `Ratatui` baseline:** Sharbh keeps `Ratatui` (`0.30.x`, modular `ratatui-core`/`widgets`/`crossterm`, MIT) as its pure-Rust SSH/CLI client baseline, pairing it with `taffy` (MIT) layout ideas where helpful. Contributors need only the standard Rust toolchain (`rustc` `1.88.0+`) — zero Zig compiler required for default builds.
* **Dual GPU + TUI surface from one daemon:** While `Ratatui` covers headless SSH and minimal terminals cleanly, Sharbh's primary local desktop client uses a native GPU UI (ADR-gated `gpui`/`rune`/`iced`) with native `AccessKit` accessibility, `ropey` + Tree-sitter editing, and sub-16 ms scrolling — capabilities no ANSI cell buffer can match.
* **Snapshot testability without JS FFI:** Both Sharbh's `Ratatui` test backend and headless GPU verification (e.g., `rune-drive` if selected) run natively in `cargo nextest` with zero Bun/Node/Zig cross-language debugging.
* **Explicit non-Cargo gate:** Any future evaluation of OpenTUI's Zig core remains fenced behind Section 17.2's non-Cargo SBOM and license audit gate.

### Structural Weaknesses Sharbh Refuses to Inherit
* Mandatory Zig compiler build dependency inside a pure-Rust default workspace.
* Cross-language FFI overhead and API surface shaped around Bun/React/Solid bindings.
* Relying exclusively on ANSI cell output for the primary desktop ADE experience.
* Clean-room boundary: Sharbh studies OpenTUI's scene-graph layout and ANSI snapshot-testing concepts while keeping `Ratatui` pure Rust (`MIT OR Apache-2.0`).

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

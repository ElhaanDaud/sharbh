# OpenTUI

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [anomalyco/opentui](https://github.com/anomalyco/opentui)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Zig** native core + C ABI (`opentui.h`) + Yoga Flexbox + **Rust** (`opentui`, `opentui-sys`), **TypeScript**, **React 19+**, and **Solid** bindings
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenTUI** (`anomalyco/opentui`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opentui` | SPDX `MIT` | release `v0.9.19` | stars `14,178` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenTUI (`anomalyco/opentui`) replaces pure-JS terminal renderers with a native **Zig** scene-graph engine exposed through a C ABI (`opentui.h`) to **Rust**, **TypeScript/Bun**, **React 19+**, and **Solid**.

* **Native Zig scene-graph core:** Pushes cell buffers, diff-based ANSI frame serialization, frame scheduling, raw mouse/keyboard routing, and animation timelines (`useTimeline`) into Zig.
* **Yoga Flexbox layout engine:** Computes box sizing, nesting, and responsive positioning natively via Yoga bindings instead of JS layout passes.
* **C ABI & FFI bindings (`opentui.h`):** Connects native Zig scene nodes synchronously to Bun FFI, experimental Node.js (`v26.4.0+`) FFI, and Rust crates (`opentui`, `opentui-sys`).
* **JS/TS package family:** Ships `@opentui/core` (imperative `TextRenderable`/`Box` API), `@opentui/react` (`React 19+` JSX renderer), and `@opentui/solid` (fine-grained signal reactivity).
* **v0.9 Slot Trees:** Allows extensions and plugins to inject UI safely into named nested slots across Core, React, Solid, and Rust trees.
* **Satellite ecosystem packages:** Splits `@opentui/keymap` (command routing), `@opentui/qrcode`, `@opentui/ssh` (embedded SSH TUI hosting), and `@opentui/three` (WebGPU 3D bridge).
* **Rich terminal media:** Supports Kitty graphics protocol extensions, native image/video pipelines, audio streaming, clipboard hooks, and a built-in debug console overlay.
* **Zero-JS standalone Zig mode:** Accepts an explicit allocator and I/O handle to render frames straight to memory buffers, file descriptors, or `.ansi` snapshot files.
* **No arbitrary FPS caps:** Bypasses Node Ink-style throttling timers to drive smooth animated dashboards and high-frequency agent streaming logs.
* **Production proof in OpenCode:** Serves as the live interactive terminal UI powering OpenCode sessions under a permissive `MIT` license.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Indirect | Library framework consumed by CLI/TUI applications such as OpenCode. |
| TUI | Primary | Native Zig scene graph rendering over ANSI terminals and `@opentui/ssh`. |
| Desktop GUI | Not shipped | Targets character-cell terminals rather than native desktop GPU windows. |
| IDE | Not shipped | No standalone code editor surface. |
| Web | Partial (`@opentui/keymap`) | Command routing helper and experimental WebGPU bridge; not a browser IDE. |
| Mobile | Not shipped | No native iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Build toolchain (`build.zig.zon`):** Native builds require Zig plus Yoga dependencies; JS bindings target Bun FFI or Node.js `v26.4.0+` experimental FFI.
* **Snapshot rendering:** Standalone Zig `Context` outputs deterministic `.ansi` frames for regression testing without a live TTY.
* **Rust crates:** `opentui` and `opentui-sys` wrap the native C ABI for Rust callers; `@opentui/ssh` exposes TUIs directly over SSH.

---

## Architecture

```mermaid
flowchart LR
    Apps["Rust (opentui) / TS (@opentui/core) / React 19 / Solid"] --> FFI["C ABI (opentui.h / opentui-sys)"]
    FFI --> Core["Native Zig Scene Graph & Slot Trees (v0.9)"]
    Core --> Yoga["Yoga Flexbox Layout"]
    Core --> Media["Kitty Graphics / Clipboard / Audio"]
    Core --> Out["ANSI Cell Diff / @opentui/ssh / .ansi Snapshots"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** `v0.9.19` carries `14,178` GitHub stars with active commits pushed `2026-12-18`.
* **Runtime requirement:** Node.js usage requires `v26.4.0+` experimental FFI; Bun uses native low-overhead FFI bindings.
* **Measured runtime benchmarks:** Upstream publishes no standardized p99 frame-time or idle-RSS comparison against pure-Rust `Ratatui` (`unmeasured` head-to-head RSS/CPU).

---

## Architectural Trade-offs, Security & User Pain Points

* **Mandatory Zig compiler + FFI boundary:** Introducing Zig (`build.zig.zon`) and C ABI wrappers (`opentui-sys`) adds non-Cargo toolchain friction and SBOM auditing burden inside a pure-Rust workspace.
* **JS/TS ecosystem gravity:** Active component libraries, hooks (`useTimeline`), and API churn optimize for Bun/React/Solid rather than idiomatic `Send`/`Sync` Rust widgets.
* **Character-cell ceiling:** Cannot match native desktop GPU vector rendering, sub-pixel font shaping, or OS accessibility trees (`AccessKit`).
* **Experimental Node FFI stability:** Running outside Bun relies on Node.js experimental FFI surfaces subject to breaking runtime changes.
* **Debugging cross-language crashes:** Memory bugs or allocator mismatches across Zig/C/Rust/JS boundaries complicate diagnostics compared to safe Rust.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Separates scene-graph layout (`Yoga`), Slot Trees (`v0.9`), and ANSI cell diffing into a fast `MIT`-licensed native core driving OpenCode cleanly.
* Deterministic `.ansi` snapshot rendering simplifies automated TUI regression testing.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `Ratatui` baseline (`Supersede`):** Sharbh uses modular `Ratatui` (`ratatui-core`, `ratatui-widgets`, `crossterm`, `MIT`) plus `taffy` layout patterns inside its `MIT` core—requiring zero Zig compiler for default builds.
* **Dual GPU + TUI from one daemon:** `srxd` feeds both headless SSH `Ratatui` clients and a native GPU desktop UI (`AccessKit`, `ropey`, `tree-sitter`, sub-16 ms scrolling).
* **Pure-Rust snapshot tests:** `Ratatui` test backends execute inside `cargo nextest` with zero Bun, Node, or Zig FFI debugging.

### Structural Weaknesses Sharbh Refuses to Inherit

* Requiring a Zig compiler toolchain inside default pure-Rust builds.
* Cross-language C ABI debugging overhead across Bun/React/Solid/Zig layers.
* Limiting primary desktop ergonomics to character-cell ANSI grids.

---

## Primary Sources

* [anomalyco/opentui GitHub repository](https://github.com/anomalyco/opentui)
* [OpenTUI official documentation](https://opentui.com)
* [@opentui/core package on npm](https://www.npmjs.com/package/@opentui/core)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

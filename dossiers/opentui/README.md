# OpenTUI

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [anomalyco/opentui](https://github.com/anomalyco/opentui)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **Zig** native core + C ABI (`opentui.h`) + Yoga Flexbox + **Rust** (`opentui`, `opentui-sys`), **TypeScript**, **React 19+**, and **Solid** bindings
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenTUI** (`anomalyco/opentui`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opentui` | SPDX `MIT` | release `v0.9.19` | stars `14,186` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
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

## Release Notes and Feature Evolution

* **`v0.9.19` (`pushed 2026-12-18`, `14,178` stars, `MIT`):** Ships native Zig scene-graph core (`opentui.h` C ABI), Yoga Flexbox layout, `v0.9` Slot Trees across Core/React/Solid/Rust, `@opentui/ssh`, `@opentui/keymap`, `@opentui/three`, and deterministic `.ansi` snapshot rendering.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Crate / Package | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Build manifest** | `build.zig.zon` | Compiles Zig core + Yoga dependencies | Pure-Rust `Cargo.toml` (zero Zig) |
| **C ABI header** | `opentui.h`, `opentui`, `opentui-sys` | Bridges Zig nodes to Rust, Bun, Node `v26.4.0+` | Native `Ratatui` widgets |
| **JS/TS renderers** | `@opentui/core`, `@opentui/react`, `@opentui/solid` | Imperative, React 19, and signal APIs | Single `srx-ui` + `Ratatui` core |
| **Remote & media** | `@opentui/ssh`, Kitty graphics, `useTimeline` | SSH TUI hosting, animations, debug overlay | `srxd` SSH + `srx-pty` |
| **Snapshot test** | Standalone Zig `Context` `.ansi` output | Renders deterministic ANSI frames offline | `Ratatui` `cargo nextest` backend |

---

## Developer Workflow Analysis

1. **Install toolchain:** Developer installs Zig plus Yoga deps (`build.zig.zon`) and targets Bun FFI or Node `v26.4.0+` experimental FFI.
2. **Compose scene tree:** Author builds nodes in `@opentui/core`, React 19, Solid, or Rust `opentui` with `v0.9` Slot Trees.
3. **Render over terminal or SSH:** Core computes Yoga Flexbox layout and emits diff-based ANSI frames with Kitty media support.
4. **Verify snapshots:** CI checks deterministic `.ansi` frames without requiring a live interactive TTY.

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

## SWOT Analysis

* **Strengths**
  * Fast native Zig scene-graph core with Yoga Flexbox, `v0.9` Slot Trees, and `MIT` license (`14,178` stars).
  * Deterministic `.ansi` snapshots simplify headless TUI regression testing in CI.
  * Powers live OpenCode terminal sessions without Ink-style FPS throttle timers.
* **Weaknesses**
  * Mandatory Zig compiler (`build.zig.zon`) and `opentui-sys` C ABI add non-Cargo build friction.
  * Node.js support relies on experimental `v26.4.0+` FFI surfaces subject to breaking churn.
  * Character-cell ANSI ceiling lacks GPU vector rendering, sub-pixel fonts, and `AccessKit`.
* **Opportunities**
  * Sharbh uses pure-Rust `Ratatui` (`MIT`) plus `taffy` layout patterns with zero Zig dependency.
  * Feeds both SSH `Ratatui` TUIs and native GPU desktops (`srx-ui`) from one `srxd` daemon.
* **Threats**
  * Cross-language memory bugs across Zig, C, Rust, and JS complicate crash diagnostics.
  * JS/TS ecosystem gravity steers APIs toward Bun/React rather than safe Rust widgets.

---

## STRIDE Threat Model

| Category | Threat in `OpenTUI` | Impact | Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious Slot Tree plugin replaces trusted UI prompt | Operator approves fake action | Pure-Rust typed widgets + signed plugins (`ADR-0001`) |
| **Tampering** | Allocator mismatch across Zig/C/Rust/JS FFI boundary | Memory corruption or silent UB | 100% safe Rust `Ratatui` + `cargo nextest` |
| **Repudiation** | Unlogged ANSI debug overlay hides command events | Missing audit trail of user actions | Typed `srx-audit.db` events per action |
| **Information Disclosure** | `@opentui/ssh` or clipboard hook leaks sensitive text | Terminal secrets leave intended pane | `Cedar` clipboard/session isolation (`ADR-0005`) |
| **Denial of Service** | Uncapped animation loop (`useTimeline`) saturates CPU | Sluggish SSH or agent log streaming | Backpressure-bounded `srx-pty` frame scheduler |
| **Elevation of Privilege** | Unsafe C ABI wrapper parses untrusted Kitty payload | Memory safety exploit in host process | Bounds-checked pure-Rust `srx-pty` parser (`ADR-0005`) |

---

## Competitive Positioning and TCO

| Dimension | `OpenTUI` (`v0.9.19`) | Sharbh (`Ratatui` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License** | `MIT` (Zig + C ABI + JS packages) | `MIT` pure-Rust core | Auditable `MIT` |
| **Pricing / TCO** | Free OSS; Zig + multi-runtime SBOM cost | Free Cargo-only build; low ops cost | Zero extra compiler |
| **Idle RSS / Footprint** | Zig + Bun/Node FFI heap (`Unmeasured`) | Pure-Rust `Ratatui` + `srx-pty` | `<15 MB` daemon base |
| **Offline / Air-Gap** | Local library; requires Zig + Bun/Node | Cargo-vendored pure-Rust offline build | `AirgapLocal` default |
| **Desktop / Accessibility** | Character-cell ANSI only (no `AccessKit`) | GPU `srx-ui` + `AccessKit` + TUI parity | Six-surface parity |
| **Memory Safety** | Cross-language Zig/C/Rust/JS FFI | Safe Rust end-to-end | Zero FFI crashes |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Pure-Rust TUI engineer:** Ships fast terminal UIs without non-Cargo compilers; switching to `Ratatui` removes Zig and C ABI build friction.
* **SSH-first operator:** Runs responsive remote sessions with snapshots; moving to `srxd` + `Ratatui` keeps testability with lower runtime friction.
* **Accessibility-conscious team:** Supports screen readers and GPU vector UIs; migration off ANSI-only grids ends platform lock-in.
* **Security engineer:** Audits one Cargo lockfile instead of Zig/Bun/Node trees; switching to pure Rust eliminates FFI-boundary review friction.

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Cause | Effect | Severity | Detection & Sharbh Prevention |
| :--- | :--- | :--- | :--- | :--- |
| **Cross-FFI memory crash** | Allocator mismatch across Zig/C/JS | TUI crashes mid-agent session | High | Safe Rust `Ratatui` + zero C ABI (`ADR-0001`) |
| **Experimental FFI break** | Node.js `v26.4.0+` alters FFI ABI | Bindings fail to build or run | Medium | Cargo-only pure-Rust toolchain |
| **Non-Cargo build failure** | Missing Zig compiler on air-gapped CI | Release build halts unexpectedly | Medium | Single `cargo build` with vendored crates |
| **ANSI accessibility gap** | Character-cell UI lacks `AccessKit` tree | Screen-reader users blocked | High | Dual GPU `srx-ui` + `AccessKit` (`ADR-0001`) |
| **Debug frame flood** | Uncapped animation redraws slow PTY | Laggy input on slow SSH links | Low | Adaptive frame cap in `srx-pty` (`ADR-0005`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CLI and coding-agent builders who want React 19, Solid, TypeScript/Bun, or Rust terminal UIs without Node Ink frame throttling. |
| **Positioning & Messaging** | Positions as a native Zig scene-graph terminal engine (`opentui.h` C ABI + Yoga Flexbox) built for high-frequency agent streams. |
| **Distribution & Acquisition Channels** | Distributes `MIT` packages (`v0.9.19`, 14,186 stars) via `anomalyco/opentui`, `opentui.com`, npm (`@opentui/core`, `@opentui/react`, `@opentui/solid`), and `crates.io`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source library across Zig, C, Rust, and JS/TS packages; no paid tier or commercial support (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Developer-led framework adoption: install `@opentui/core` or `opentui-sys`, compose `v0.9` Slot Trees, test `.ansi` snapshots, and deploy via `@opentui/ssh`. |
| **Ecosystem, Partnerships & Moats** | Proven in production as the live TUI engine inside `OpenCode`, plus satellite packages (`@opentui/keymap`, `@opentui/qrcode`, `@opentui/three`). |
| **Retention, Expansion & Risks** | Slot Trees and `OpenCode` visibility drive retention, while Zig (`build.zig.zon`), experimental Node `v26.4.0+` FFI, and zero `AccessKit` support (`Unmeasured` RSS) limit reach. |

### Sharbh Counter-GTM Playbook

* Displace OpenTUI in Rust-first teams stalled by mandatory Zig (`build.zig.zon`) toolchains, cross-language `opentui-sys` C ABI crashes, or missing `AccessKit` screen-reader trees.
* Offer a pure-Rust `Cargo`-only path (`Ratatui` `ratatui-core`, `ratatui-widgets`, `crossterm`, `taffy`) inside `srxd` and `srx-pty` (`ADR-0001`, `ADR-0005`) for SSH TUIs and GPU `srx-ui`.
* Counter JS/Zig FFI complexity with one `MIT` pure-Rust dependency tree, `cargo nextest` snapshot checks, `Cedar` clipboard isolation, and `srx-audit.db` action logs.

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

* [ADR-0001: Cross-Platform UI Architecture](../../adr/0001-ui.md)
* [ADR-0005: Virtual Terminal Engine](../../adr/0005-vt.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

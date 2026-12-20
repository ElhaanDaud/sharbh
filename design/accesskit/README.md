# AccessKit

* **Category:** Section 13. Voice-First Coding, Dictation & Accessibility (Domain E)
* **Source / Distribution:** [AccessKit/accesskit](https://github.com/AccessKit/accesskit)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** (`accesskit` `0.25.x`, `accesskit_consumer` `0.39.x`, `accesskit_macos` `0.27.x` over `objc2`/`NSAccessibility`, `accesskit_unix` `0.24.x` over `zbus`/`AT-SPI`, `accesskit_winit` / `accesskit_xplat`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`AccessKit`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `AccessKit/accesskit` | SPDX `BSD-3-Clause` | release `accesskit_winit-v0.34.3` | stars `1,589` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

AccessKit supplies a retained, cross-platform accessibility tree for custom GPU-rendered (`wgpu`, Metal, Vulkan) user interfaces that do not rely on OS-native widget toolkits. Applications construct and incrementally mutate a tree of `Node` entries carrying roles (`Role`), bounding geometry, `TextRun` payloads, focus and selection ranges, and executable accessibility actions, then push delta `TreeUpdate` batches to OS-specific adapters:

* **macOS (`accesskit_macos`):** Translates the retained tree into Cocoa `NSAccessibility` objects via `objc2`, exposing UI panels, diffs, and agent transcript panes to VoiceOver, Switch Control, and macOS Dictation.
* **Linux (`accesskit_unix`):** Publishes tree nodes and property-change signals across the session `AT-SPI` bus over D-Bus via `zbus`, serving Orca and Linux assistive clients across both X11 and Wayland desktops.
* **Window-loop integration (`accesskit_winit` / `accesskit_consumer`):** Decouples producer UI state from OS accessibility queries so assistive clients inspect the last committed snapshot without blocking the main render thread on IPC round-trips.

Inside Sharbh, this enables custom GPU editors, diff views, Kanban boards, and terminal panes to stay visible to screen readers and OS voice/dictation tools without dropping back to Electron or WebKit.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Pure Rust crates compiling against platform IPC/ObjC bridges (`objc2` on macOS, `zbus`/D-Bus on Linux) with no C++ browser engine or runtime garbage collector.
* **Terminal grid-to-tree mismatch:** Raw character-cell terminal grids map poorly to linear `TextRun` or `Role::Terminal` nodes. Exposing split panes, ANSI borders, and box-drawing glyphs directly causes screen readers to interleave unrelated columns and read decorative glyphs aloud.
* **High-frequency streaming saturation:** Unthrottled build logs, `cat`, or full-screen TUIs (`htop`) generate thousands of cell mutations per second. Pushing every frame delta straight over `AT-SPI`/D-Bus saturates the desktop accessibility bus and spikes CPU usage in `accesskit_consumer` and Orca.
* **Multi-line text parity:** Historically, `accesskit_macos` and `accesskit_unix` have lagged Windows UIA on complex multi-line editable and rich-text range APIs. Exact feature parity for multi-line editable text navigation in `accesskit_unix 0.24` / `accesskit_macos 0.27` remains unverified and requires integration testing against VoiceOver and Orca.
* **Licensing & supply-chain posture:** Dual-licensed **MIT OR Apache-2.0**, fully inside Sharbh's Cargo license allowlist.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Only mature **MIT OR Apache-2.0** Rust infrastructure bridging custom GPU/`wgpu` UI surfaces to both macOS `NSAccessibility` (VoiceOver) and Linux `AT-SPI` (Orca) without embedding web views.
* Incremental `TreeUpdate` snapshots cleanly decouple producer layout frames from assistive client action/focus queries.
* Eliminates platform-specific Objective-C/D-Bus boilerplate inside UI widgets and integrates with Rust GPU toolkits (`egui`, `Bevy`, `Slint`, `Freya`, `Xilem`, and custom renderers).

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Mandatory accessibility layer in Sharbh's GPU desktop client, isolated behind a single workspace adapter crate so OS-specific `objc2`/`zbus` dependencies and upstream `accesskit` minor-version churn stay outside `srxd` and `srx-editor`.
* **Semantic terminal flattening:** Rather than dumping raw character-cell matrices, Sharbh groups terminal panes using `OSC 133` (prompt/command/output zones) and `OSC 7501` (program status) markers, stripping box-drawing noise and exposing foldable command blocks as structured tree nodes.
* **Coalesced 10–15 Hz viewport virtualization:** Streaming PTY output is coalesced onto a 10–15 Hz update cadence and bounded to the active viewport plus nearby scrollback window, keeping D-Bus/`AT-SPI` traffic flat during heavy builds while preserving immediate focus/selection updates on user navigation.
* **Dual role for local automation:** The same retained tree powers clean-room desktop inspection and accessibility-driven UI testing alongside screen-reader support without scraping pixels.

### Structural Weaknesses Sharbh Refuses to Inherit
* Unthrottled per-frame `TreeUpdate` emission over Linux `AT-SPI`/D-Bus during high-volume CLI output.
* Flat character-cell exposure that conflates split panes, gutter marks, and box-drawing glyphs into garbled linear speech.
* Assuming Windows UIA rich-text behavior automatically matches `accesskit_macos` or `accesskit_unix` without VoiceOver/Orca CI verification.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 13)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)

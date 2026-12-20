# ADR-0001: GPU UI Framework

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** 2026-12-19
* **Scope:** Desktop client and `AccessKit` wiring (`srx-ui`)

## Context

Sharbh needs a native GPU desktop client for macOS and Linux. It must share one Unix-socket RPC with the `Ratatui` SSH/CLI baseline.

Four permissive Rust frameworks initially competed for this role: `gpui`, `rune`, `iced`, and `floem`. [design/gui.md](../design/gui.md) expands that audit to 29 libraries, and [design/renderer.md](../design/renderer.md) defines the two-stage `StranglerSeam` gate. Key criteria include build time, license hygiene, widget support, and accessibility.

## Decision

Sharbh adopts **`gpui`** (`Apache-2.0`, `0.3.x`, vendored `[patch.crates-io]`) for the native GPU desktop client. Sharbh keeps `Ratatui` (`MIT`) as the SSH and CLI baseline client.

Sharbh isolates UI code from `srxd` behind the framed Unix-socket RPC protocol and pure `wasm32`-clean `srx-kit` headless models. `gpui 0.3.0` already embeds `AccessKit` (`macos`, `unix`, `windows` UIA). Sharbh patches `gpui_platform_apple` to remove banned `MPL-2.0` `cbindgen`. It also throttles streaming `AccessKit` commits to `10–15 Hz` with `0 ms` flush on focus, typing, and caret moves. Software fallback uses Vulkan `lavapipe` on Linux and `WARP` on Windows.

Sharbh applies retained-mode region caching and automated render-count assertions on every major pane.

## Consequences

### Positive

* `gpui` uses `Apache-2.0` and ships semver releases on `crates.io`.
* Local evidence from `RSCode` proves Electron-free `gpui` speed on M1 Max (`234 MiB` vs `741 MiB` footprint).
* Short iterative Rust builds avoid `rune`'s 25–60 minute fat-LTO release cost.
* Unix-socket isolation lets Sharbh swap the UI crate without changes to `srxd` or workers.

### Trade-offs and Mitigations

* `gpui` omits built-in table and code-editor widgets. Sharbh builds `srx-editor` (`ropey` + `Tree-sitter`), `srx-kit` headless models, and `A11ySubtreeBuilder` extensions explicitly.
* `gpui` uses CoreText (macOS), DirectWrite plus `unicode-bidi` (Windows), and `CosmicTextSystem` plus `swash` (Linux), not `parley`. It also pulls `naga`, `objc2`, and `xkbcommon`. CI tracks binary size and cold-start latency through `ADEMark`.
* `gpui_platform_apple` pulls banned `MPL-2.0` `cbindgen` in `[build-dependencies]`. Sharbh patches `build.rs` to use a checked-in `scene.h` with `size_of` and `offset_of!` ABI tests.
* In-process OS WebViews fail on Wayland and pull `LGPL` plus `openssl-sys`. `v0.1.0` ships zero embedded WebViews (native `tui_fallback` plus `PreviewProxy`); `v0.2.0` adds an optional out-of-process `srx-webview` helper.
* Vulkan `lavapipe` raises frame latency on GPU-less virtual machines. Sharbh directs SSH and headless users to the `Ratatui` TUI baseline.

## First-Party Library and Fork Path

If `gpui` blocks editor widgets, accessibility, or software rendering, Sharbh may fork `Apache-2.0` `gpui` with attribution. Headless models stay in `srx-kit` (`#![forbid(unsafe_code)]`, `wasm32`-clean, zero `gpui`). Sharbh may build a first-party `srx-gui` renderer from permissive `gpui`, `rune`, `rscode`, `taffy`, and `parley` designs (conditional Phase B2 in [design/renderer.md](../design/renderer.md)).

## Future Enhancements

* Add retained-mode partial-damage rendering across scrolled panes and diff views.
* Conditional Phase B2 only: add a pure-CPU `cpu-boot` (`vello_cpu`) fallback renderer if `lavapipe` fails `VER-SURF-30` (Stage 1 uses `lavapipe`/`WARP` or safe `srx-tui` handoff).
* Build the dev/CI-only `srx-drive` harness over ephemeral `0600` UDS (`0x0E00..0x0EFF`, never TCP/WebSocket).
* Support adaptive narrow layouts under `768 px` for split panes and side drawers (`srx-kit::breakpoints` and `srx-kit::tv`).
* Ship single-bundle `srx-web` (`<= 2.0 MiB` gzip: semantic DOM + `Canvas2D` + direct `web-sys` WebGPU `GlyphGrid`, zero `wgpu`/`naga`) over isolated `srx web serve`.
* Rescue single-file inline hunk edit (`i`), unfocused secret-free OS notifications, and `File -> New Window`. Add `Zeta2` + `Cmd+I`, `OSC 133` blocks, and native `Cmd+Shift+V` Markdown/Image preview.

## Alternatives Rejected

* **`rune` (`MIT`, git-pinned):** No stable `crates.io` semver yet. Fat-LTO builds take 25–60 minutes and ~10 GB RAM.
* **`iced` (`MIT`, `0.14`):** Carries `wgpu 27` version skew against standalone `wgpu 31`.
* **`floem` (`MIT`):** Smaller contributor base and fewer production editor references than `gpui`.

## Exit Trigger

Re-open this decision for `rune` or conditional Phase B2 `srx-gui` ([design/renderer.md](../design/renderer.md)) if Phase B1 fails a Hard Fail gate (`W1`–`W4`, `VER-SURF-06`, `VER-SURF-36`, or `Lavapipe` `VER-SURF-30`) or if `rune` ships `crates.io` semver with `<10 min` fat-LTO builds.

## Cross-References

* [ADR Index](./README.md)
* [Renderer Architecture Design](../design/renderer.md)
* [Rust GUI Audit](../design/gui.md)
* [Zed Dossier](../design/zed/README.md)
* [Rune Dossier](../design/opencode-rune/README.md)
* [RSCode Dossier](../design/rscode/README.md)
* [ADEMark Dossier](../design/ademark/README.md)

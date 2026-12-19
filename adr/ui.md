# ADR-0001: GPU UI Framework

* **Status:** Accepted
* **Date:** 2026-12-19
* **Scope:** Desktop client and `AccessKit` wiring (`ade-ui`)

## Context

Sharbh needs a native GPU desktop client for macOS and Linux. It must share one Unix-socket RPC with the `Ratatui` SSH/CLI baseline.

Four permissive Rust frameworks compete for this role: `gpui`, `rune`, `iced`, and `floem`. Key criteria include build time, license hygiene, widget support, and accessibility.

## Decision

Sharbh adopts **`gpui`** (`Apache-2.0`, `0.2.x–0.3.x`) for the native GPU desktop client. Sharbh keeps `Ratatui` (`MIT`) as the SSH and CLI baseline client.

Sharbh isolates UI code from `ade-daemon` behind the framed Unix-socket RPC protocol. Sharbh pairs `gpui` with `AccessKit 0.25.x` (`macos 0.27`, `unix 0.24`) throttled to `10–15 Hz`. Linux software fallback uses Vulkan `lavapipe`.

Sharbh applies retained-mode region caching and automated render-count assertions on every major pane.

## Consequences

### Positive

* `gpui` uses `Apache-2.0` and ships semver releases on `crates.io`.
* Local evidence from `RSCode` proves Electron-free `gpui` speed on M1 Max (`234 MiB` vs `741 MiB` footprint).
* Short iterative Rust builds avoid `rune`'s 25–60 minute fat-LTO release cost.
* Unix-socket isolation lets Sharbh swap the UI crate without changes to `ade-daemon` or workers.

### Trade-offs and Mitigations

* `gpui` omits built-in table, editor, and accessibility widgets. Sharbh builds `ade-editor-core` (`ropey` + `Tree-sitter`) and `AccessKit` adapters explicitly.
* `gpui` pulls `parley`, `swash`, `naga`, `objc2`, and `xkbcommon`. CI tracks binary size and cold-start latency through `ADEMark`.
* Vulkan `lavapipe` raises frame latency on GPU-less virtual machines. Sharbh directs SSH and headless users to the `Ratatui` TUI baseline.

## First-Party Library and Fork Path

If `gpui` blocks editor widgets, accessibility, or software rendering, Sharbh may fork `Apache-2.0` `gpui` with attribution. Sharbh may also build a new first-party `ade-ui-kit` or `sharbh-gpu` crate from permissive designs in `gpui`, `rune` (`MIT`), `rscode` `PartView` (`Apache-2.0`), `taffy` (`MIT`), and `parley`.

## Future Enhancements

* Add retained-mode partial-damage rendering across scrolled panes and diff views.
* Add a pure-CPU `cpu-boot` fallback renderer for headless Linux hosts and virtual machines.
* Build a headless WebSocket UI test driver with PNG and MP4 diff capture (inspired by `rune-drive`).
* Support adaptive narrow layouts under `768 px` for split panes and side drawers.
* Explore a WebGPU `wasm32` thin-client build that speaks the same framed RPC schema.

## Alternatives Rejected

* **`rune` (`MIT`, git-pinned):** No stable `crates.io` semver yet. Fat-LTO builds take 25–60 minutes and ~10 GB RAM.
* **`iced` (`MIT`, `0.14`):** Carries `wgpu 27` version skew against standalone `wgpu 31`.
* **`floem` (`MIT`):** Smaller contributor base and fewer production editor references than `gpui`.

## Exit Trigger

Re-open this decision for `rune` or a first-party `sharbh-gpu` crate if `gpui` blocks `AccessKit` parity or if `rune` ships `crates.io` semver with `<10 min` fat-LTO builds.

## Cross-References

* [ADR Index](./README.md)
* [Zed Dossier](../design/zed/README.md)
* [Rune Dossier](../design/opencode-rune/README.md)
* [RSCode Dossier](../design/rscode/README.md)
* [ADEMark Dossier](../design/ademark/README.md)

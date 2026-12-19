# Feature Spec: Editor and Morphing UI

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `ade-ui`, `ade-tui`, `ade-editor-core`, `ade-icons`, `ade-index-worker`
* **ADRs:** [ADR-0001](../design/adr/ui.md), [ADR-0004](../design/adr/buffer.md)
* **References:** [Feature Matrix](./matrix.md) | [Iconography](../design/ICONOGRAPHY.md) | [RSCode](../design/rscode/README.md) | [Rune](../design/opencode-rune/README.md)

Sharbh pairs an Electron-free GPU desktop client with a first-class SSH/CLI terminal client over one framed Unix-socket RPC.

---

## 1. Core Mechanisms

* **Dual client parity:** Run `gpui` (`Apache-2.0`) for macOS and Linux GPU desktops (`<250 MB` base RSS). Keep `Ratatui` (`MIT`) as the SSH and CLI baseline (`<30 MB` RSS).
* **Software fallback:** Support Vulkan `lavapipe` on GPU-less Linux hosts. Direct headless SSH users to `Ratatui`.
* **Morphing interface:** Rearrange workspace panes dynamically across code, terminal, live DAG, diff review, voice, and collaboration layouts without restarting sessions.
* **Typed rope editor core:** Wrap `ropey 1.6.x` (`MIT`) inside `ade-editor-core` behind `TextBuffer` (per [ADR-0004](../design/adr/buffer.md)). Enforce newtypes for `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` so UTF-8/UTF-16 LSP conversions never silently corrupt ranges.
* **Incremental language intelligence:** Maintain `Tree-sitter` ASTs, `SCIP` symbol indexes, and LRU-evicted `LSP` children (`400 MB–2 GB`) inside `ade-index-worker`.
* **Standardized iconography:** Embed `Lucide` (`ISC`), first-party Sharbh SVGs, and monochrome tray marks via `ade-icons` per [ICONOGRAPHY.md](../design/ICONOGRAPHY.md). Support BMP Unicode and strict ASCII fallbacks in `Ratatui`.
* **Accessibility:** Bind `AccessKit 0.25.x` labels on every icon and control. Throttle live badge updates to `10–15 Hz`. Never encode status by color alone.

---

## 2. Trade-offs and Mitigations

* **Missing `gpui` widgets:** Sharbh builds `ade-editor-core`, data tables, and `AccessKit` adapters explicitly behind traits so a future fork or `sharbh-gpu` swap stays local.
* **LSP child memory spikes:** The Resource Lease Broker evicts idle `LSP` children first under Linux PSI or macOS `memorystatus` pressure.
* **Typing lag regressions:** Enforce retained-mode region caching and automated render-count assertions on every major pane.

---

## 3. Verification Targets

* Track cold-start latency, idle RAM, and typing lag against `ADEMark` baselines (`<250 MB` GPU base, `<30 MB` TUI).
* Run `proptest` round-trips on `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` over emoji and multi-byte UTF-8 fixtures.

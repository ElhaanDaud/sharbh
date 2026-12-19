# Feature Spec: Editor and Morphing UI

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `ade-ui`, `ade-tui`, `ade-editor-core`, `ade-icons`, `ade-index-worker`
* **ADRs:** [ADR-0001](../adr/ui.md), [ADR-0004](../adr/buffer.md)
* **References:** [Feature Matrix](./matrix.md) | [Iconography](../design/ICONOGRAPHY.md) | [RSCode](../design/rscode/README.md) | [Rune](../design/opencode-rune/README.md) | [Sublime Text](../design/sublime-text/README.md) | [Neovim](../design/neovim/README.md) | [LazyVim](../design/lazyvim/README.md) | [Doom Emacs](../design/doom-emacs/README.md)

Sharbh pairs an Electron-free GPU desktop client with a first-class SSH/CLI terminal client over one framed Unix-socket RPC.

---

## 1. Core Mechanisms

* **Dual client parity:** Run `gpui` (`Apache-2.0`) on macOS (Metal), Windows (DirectX), and Linux (Vulkan) at under `250 MB` base RSS. Keep `Ratatui` (`MIT`) as the SSH and CLI baseline on all three platforms at under `30 MB` RSS.
* **Software fallback:** Support Vulkan `lavapipe` on GPU-less Linux hosts. Direct headless SSH users to `Ratatui`.
* **Morphing interface:** Rearrange workspace panes dynamically across code, terminal, live DAG, diff review, voice, and collaboration layouts without restarting sessions.
* **Typed rope editor core:** Wrap `ropey 1.6.x` (`MIT`) inside `ade-editor-core` behind `TextBuffer` (per [ADR-0004](../adr/buffer.md)). Enforce newtypes for `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` so UTF-8/UTF-16 LSP conversions never silently corrupt ranges.
* **Incremental language intelligence:** Maintain `Tree-sitter` ASTs, `SCIP` symbol indexes, and LRU-evicted `LSP` children (`400 MB–2 GB`) inside `ade-index-worker`.
* **Standardized iconography:** Embed `Lucide` (`ISC`), first-party Sharbh SVGs, and monochrome tray marks via `ade-icons` per [ICONOGRAPHY.md](../design/ICONOGRAPHY.md). Support BMP Unicode and strict ASCII fallbacks in `Ratatui`.
* **Accessibility:** Bind `AccessKit 0.25.x` labels on every icon and control. Throttle live badge updates to `10–15 Hz`. Never encode status by color alone.

---

## 2. Keyboard-First and Modal Ergonomics

* **Modal grammar presets:** Ship native Vim (operators, motions, marks, macros) and Helix presets in `ade-editor-core`. Omit legacy C and Elisp code.
* **Multi-cursor and `Goto Anything`:** Support simultaneous column, regex, and incremental-match edits. Pair fuzzy file, symbol (`@`), line (`:`), and command overlays across surfaces.
* **Leader HUD and screen jumps:** Show a live mnemonic `which-key` overlay after `SPC`. Offer two-keystroke screen-jump labels in `ade-ui` and `ade-tui`.
* **Magit-class Git UI:** Stage single hunks or lines, run interactive rebase, and undo via reflog in `ade-vcs`. Require zero companion Git apps.
* **Org-style Git outliner and runbooks:** Store plain-text Markdown, backlinks, tables, and executable blocks in `refs/sharbh/docs/*`. Sync via `loro` with zero `GPL-3.0` Elisp.
* **Declarative config and health checks:** Validate `.ade/` module flags, local tools, and sandbox health with `ade sync` and `ade doctor`.
* **Optional `syntect` fallback:** Use `Tree-sitter`, `SCIP`, and `LSP` first. Permit `MIT` Rust `syntect` for optional `.sublime-syntax` DFA grammar fallback.

---

## 3. Trade-offs and Mitigations

* **Missing `gpui` widgets:** Sharbh builds `ade-editor-core`, data tables, and `AccessKit` adapters explicitly behind traits so a future fork or `sharbh-gpu` swap stays local.
* **LSP child memory spikes:** The Resource Lease Broker evicts idle `LSP` children first under Linux PSI or macOS `memorystatus` pressure.
* **Typing lag regressions:** Enforce retained-mode region caching and automated render-count assertions on every major pane.

---

## 4. Verification Targets

* Track cold-start latency, idle RAM, and typing lag against `ADEMark` baselines (`<250 MB` GPU base, `<30 MB` TUI).
* Run `proptest` round-trips on `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` over emoji and multi-byte UTF-8 fixtures.

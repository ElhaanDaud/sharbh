# Sharbh 0.1.0 Sublime Text Full Multi-Surface Parity

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Feature Freeze](../features/freeze.md) | [Editor Spec](../features/editor.md) | [Surfaces Spec](../specs/surfaces.md) | [Kernel Spec](../specs/kernel.md) | [Sandbox Spec](../specs/sandbox.md) | [Buffer ADR](../adr/0004-buffer.md) | [License ADR](../adr/0019-licensing.md) | [Release Roadmap](./roadmap.md) | [Portal Design](./portal.md) | [Sublime Text Dossier](../dossiers/sublime-text/README.md)

---

## Overview

This document specifies full Sublime Text parity for Sharbh `v0.1.0` (`0.0.1` is the current pre-release repository version targeting `0.1.0`). It spans six surfaces: Desktop GUI (`srx-ui`), SSH TUI (`srx-tui`), Web and PWA (`srx-web`), Mobile and Tablet (`srx-mobile`), CLI (`srx`), and public Website (`srx-site`). All code stays inside the frozen `38` `v0.1.0` crates (`44` workspace crates total across Checkpoints `0A`–`0J`).

Parity covers editing workflows, views, UI, UX, DX, settings, hot-exit snapshots, declarative macros, bookmarks, multi-select split tabs, navigable `Find in Files` results, passive one-way importers, `<100 ms` local-first cold start, `>=100 MiB` safe paged streaming, and public portal routes. Rank 1 security and license walls remain active: sole `Apache-2.0` core (`ADR-0019`), zero embedded Python `3.8`, zero `onig` regex, zero `unsafe` memory maps, zero `.sublime-build` execution, zero browser storage in `srx-web` (`FF-185`, strict-CSP zero-storage web shell), and the frozen 8-symbol `extern "C"` C-ABI `srx_mobile.h` in `srx-mobile` (`FF-186`, mobile parity contract).

---

## The Problem

Five verified gaps prevent full Sublime Text parity across Sharbh surfaces in `v0.1.0`:

* **Split editor and workbench models:** `WorkspaceWorkbenchState` holds multi-document `EditorDocument` values (`UndoTree`, Vim/Helix `DefaultModalEngine`, `TokenStore`, `WorkspaceSplitState`), while `IdeBufferSession` holds a linear `UndoRedoStack` without Vim/Helix or `TokenStore`. `srx-tui` has no editor pane, `srx-web` renders read-only workspace views, and `srx-mobile` lacks editing frames.
* **Memory spikes and file-size caps:** Desktop caps files at `512 KiB` and TUI caps files at `256 KiB`. Multiple buffer paths duplicate or flatten full file contents in memory (`original_bytes`, `base_snapshot`, `buffer_text`, `find_in_buffer`, `detect_save_conflict`, `LinearSecretMatcher`, and `DefaultModalEngine::full_text`). `after_buffer_change` recomputes whole-file decorations on each keystroke, and `UndoTree` lacks byte and cursor bounds.
* **Missing Sublime workflows and views:** Core workflows remain absent or incomplete: LIFO multi-cursor edits, column selection, aligned paste, kill-ring, line transforms, soft undo, edit-shifting bookmarks, declarative macros, compound `Goto Anything`, `100k`-file Quick Open, linear-time regex capture replace, navigable `Find in Files`, multi-select split tabs, delta hot-exit, Split Settings Editor, and passive `.sublime-*` importers.
* **CLI, chord, and security-boundary gaps:** `srx` already ships `open_cli.rs` (`FF-165`, Zed CLI parity), but it does not probe exact paths first with `O_NOFOLLOW`, has no warm-instance wait broker, and lacks cross-OS display detection. `KeybindingResolver` lacks generalized multi-stroke chords and cross-platform `Primary+` normalization. Protected-path checks lack linked-worktree `.git` gitfile validation, component-level `O_NOFOLLOW` traversal, and explicit interactive save enforcement.
* **Website gap:** `srx-site` (`sharbh.dev` and `sharbhdev.github.io/sharbh`) has no dedicated Sublime parity showcase, migration guide, benchmark dashboard view, complete editor reference, or browser `wasm32` editing sandbox.

---

## Goals

All goals stay inside the frozen `38` `v0.1.0` crates (`44` total) and reserve `FF-175`–`FF-178` inside `features/freeze.md` (between `FF-174` and `FF-179`):

1. **`FF-175` — Shared headless core (`srx-editor`, `srx-kit`, `srx-policy`):** Converge `EditorDocument` and `IdeBufferSession` into one `wasm32`-clean `EditorSession` with arena-packed `UndoTree` accounting and pre-image spill on budget limits. Deliver full Sublime multi-cursor, soft undo, bookmarks, declarative macros, linear-time `regex` with Unicode case folding and capture transforms, `>=100 MiB` safe paged streaming, single `CompoundGotoQuery` parsing, `100k`-file `QuickOpenPathArena`, and read-only navigable `Find in Files` projection.
2. **`FF-176` — Views, UI, UX, DX, settings, hot-exit, and importers (`srx-kit`, `srx-ui`, `srx-tui`):** Deliver unified `EditorGrid` with multi-select split tabs, Distraction-Free Mode, Minimap, ephemeral live `Goto Anything` preview, Split Settings Editor (`Default` left and `User` right), Keybindings Editor, `KeymapPreset::Sublime` over `Cua` (`UserGlobal` or `Cli` only) with generalized `PendingChord`, Kitty keyboard protocol (`KKP`) negotiation with legacy SSH fallbacks, `0600` per-profile delta hot-exit, `<100 ms` local-first cold start, and passive one-way `.sublime-*` importers.
3. **`FF-177` — Unified CLI, Web, and Mobile parity (`srx`, `srx-proto`, `srxd`, `srx-policy`, `srx-web`, `srx-mobile`):** Upgrade live `open_cli.rs` (`FF-165`) as the single CLI parser and dispatcher with a `srx edit` alias, free opcodes for warm wait-mode IPC, cross-OS surface detection, and hardened Invariant 3c (protected-path policy) human-save checks. Deliver full Sublime editing workflows on `srx-web` (zero browser storage per `FF-185`) and touch-adapted editing frames on `srx-mobile` (frozen 8-symbol `srx_mobile.h` C-ABI per `FF-186`).
4. **`FF-178` — Public website parity (`srx-site`):** Ship `/editor/`, `/migrate/sublime/`, `/benchmarks/`, `/docs/editor/`, `/changelog/`, `/download/`, and an isolated `/learn/play/editor/` `wasm32` sandbox while keeping `script-src 'none'` (`0 B JS`) on all documentation and marketing routes.

---

## Non-Goals

These Rank 1 boundaries stay excluded from `v0.1.0` even under full parity:

* Zero `39`th `v0.1.0` or `45`th workspace crate.
* Zero embedded Python `3.8`, RustPython, Lua, or Package Control plugins (`WASI 0.3` `srx-wasm` replaces plugins).
* Zero `onig` or `onig_sys` C regex crates (`deny.toml` ban list).
* Zero `memmap2` or `unsafe` buffer paging (`#![forbid(unsafe_code)]`).
* Zero `.sublime-build` import or shell execution (`FF-152` `.srx/tasks.toml` runs sandboxed tasks).
* Zero `.sublime-syntax` replacement of `tree-sitter` (`FF-042`).
* Zero `localStorage`, `IndexedDB`, or `ServiceWorker` in `srx-web` (`FF-185`).
* Zero new C-ABI symbols beyond the frozen 8-symbol `srx_mobile.h` (`FF-186`).
* Zero schema changes to `ui-state.v1.json` (`1 MiB` geometry cap) or `srx-kernel.db` (`KERNEL_SCHEMA_VERSION = 5`, `62` tables per `FF-168`).
* Zero writable multi-file `Find in Files` buffer mutations without explicit preview and confirmation.

---

## Critical User Journeys (CUJs)

### CUJ 1: Multi-Cursor, Soft Undo, Bookmarks, and Declarative Macro

* **Given:** A developer opens a source file in Desktop (`srx-ui`), TUI (`srx-tui`), Web (`srx-web`), or Tablet (`srx-mobile`).
* **When:** The user adds matches (`Primary+D`), skips one (`Primary+K Primary+D`), pops two cursors in LIFO order (`Primary+U`), pastes `N` lines across `N` cursors, toggles a bookmark, records a pure-edit macro, and replays it.
* **Then:** Each edit applies in one atomic `UndoTree` step. Macro replay consumes one undo step and respects step and fuel limits. Exceeding the cursor limit returns `CursorLimitExceeded` with zero silent truncation.

### CUJ 2: Compound `Goto Anything` and Live Preview Across `100k` Files

* **Given:** A repository holds `100,000` files, including `@scope/pkg/index.ts` and Windows path `C:\src\a.rs`.
* **When:** The user types `editor.rs@expand`, `main.rs:42:8`, `notes.md#cursor`, `##word`, bare `#Symbol`, or `@scope/pkg/index.ts`, previews results with arrow keys, and presses `Esc` or `Enter`.
* **Then:** Exact paths and `@.../` prefixes resolve before operator split. Highlighted items open as ephemeral previews and `Esc` restores the prior buffer, selection, and scroll. Queries return within `150 ms` (`FF-067`, latency gate). Bare `#` stays `WorkspaceSymbol` in default `Cua` (standard desktop keymap).

### CUJ 3: `>=100 MiB` Streaming File Edit and Linear-Time Regex Replace-All

* **Given:** A user opens a `120 MiB` log file in `srx-ui` (above the `4 MiB` global-decoration guard).
* **When:** The user scrolls, edits, and runs regex `user=(\w+)` to `\U${1}` (or enters a lookbehind pattern `(?<=user=)\w+`).
* **Then:** Paged `TextBuffer` streams windows without `unsafe` maps or full-file copies. Viewport brackets and suspicious-char scans remain active up to `120 MiB`, while global Quick Diff and full fold outlines stay paused above `4 MiB` or `50_000` lines. Replace-All handles every match without `50_000` truncation, spills pre-images on `UndoBudgetExceeded`, and shows an inline diagnostic for lookarounds or backreferences.

### CUJ 4: Unified `srx` and `srx edit -w` (`GIT_EDITOR`) Across Desktop and SSH

* **Given:** A user sets `GIT_EDITOR="srx edit -w"` or runs `FF-165` commands (`srx -w file`, `srx --diff a b`).
* **When:** Git opens `.git/COMMIT_EDITMSG` (or a linked-worktree `<common-git-dir>/worktrees/<name>/COMMIT_EDITMSG`), the user saves interactively and closes, or the GUI process crashes.
* **Then:** Both `srx` and `srx edit` share `open_cli.rs`. Component-level `O_NOFOLLOW` and validated `.git` gitfile checks permit explicit human saves with auto-save forced off and `srx-audit.db` logging. Closing exits `0`, crash exits non-zero, and SSH/headless sessions run `srx-tui` inline. Unrecognized nonexistent bare words without open flags print a typo error.

### CUJ 5: Multi-Select Split Tabs, Split Settings, Hot-Exit, and Passive Importers

* **Given:** A developer enables `keymap_preset = "sublime"` in `UserGlobal`, opens Split Settings, imports a `.sublime-keymap` and `.sublime-project` bundle, selects three tabs together, and quits with unsaved changes.
* **When:** The user restarts Sharbh after an external tool edits one dirty file on disk.
* **Then:** The importer writes an idempotent layer below user overrides, blocks `build_systems` and path escapes, and displays an `ImportReport`. Desktop paints the active viewport in `<100 ms` from cached shaders and restores delta hot-exit journals. External drift shows a non-blocking banner (`Diff vs Disk`, `Keep Draft`, `Reload`). `Primary+Shift+P` opens Command Palette, `Primary+K` acts as prefix chord on all OSes, and `Cmd+I` stays `FF-139` Inline Command in default `Cua`.

### CUJ 6: Web, Mobile, Tablet, and Public Website Parity

* **Given:** A user opens `srx-web` (paired with `srxd`), opens the iOS or Android `srx-mobile` app, or visits `sharbh.dev`.
* **When:** The user edits with multi-cursor and `Find in Files` on `srx-web`, uses the touch action bar and tablet split tabs on `srx-mobile`, or opens `/editor/`, `/migrate/sublime/`, `/benchmarks/`, and `/learn/play/editor/` on `srx-site`.
* **Then:** `srx-web` keeps zero browser storage (`FF-185`) and server-renders workspace chrome with `0 B JS`. `srx-mobile` keeps the frozen 8-symbol `srx_mobile.h` C-ABI (`FF-186`) with zero dynamic web shells. `srx-site` keeps `script-src 'none'` on docs and marketing routes while running the `wasm32` sandbox strictly inside `/learn/play/editor/`.

---

## Technical Plan (Architecture)

### Frozen `FF-175`–`FF-178` Partition (`38` `v0.1.0` / `44` Total Crates)

| Freeze ID | Scope | Primary Crates |
| :--- | :--- | :--- |
| `FF-175` | Converged `EditorSession`, arena-packed `UndoTree`, multi-cursor, soft undo, bookmarks, declarative macros, linear-time `regex`, `>=100 MiB` safe paging, `CompoundGotoQuery`, `QuickOpenPathArena`, `Find in Files` model | `srx-editor`, `srx-kit`, `srx-policy` |
| `FF-176` | Multi-select split tabs, full Sublime views, Split Settings, Keybindings Editor, `KeymapPreset::Sublime`, generalized `PendingChord`, `KKP` fallbacks, `0600` delta hot-exit, `<100 ms` cold start, passive `.sublime-*` importers | `srx-kit`, `srx-ui`, `srx-tui` |
| `FF-177` | Unified `open_cli.rs` + `srx edit` alias, warm wait-mode IPC, Invariant 3c hardening, full `srx-web` editing parity (`FF-185`), full `srx-mobile` editing frames (`FF-186`) | `srx`, `srx-proto`, `srxd`, `srx-policy`, `srx-web`, `srx-mobile` |
| `FF-178` | `srx-site` showcase, migration guide, benchmarks, docs, changelog, download, and `/learn/play/editor/` `wasm32` sandbox | `srx-site`, `srx-drive` |

### System Topology

```mermaid
flowchart LR
    Cli["srx / srx edit (unified open_cli.rs)"] <-->|"SO_PEERCRED / Named Pipe (srx-proto)"| Daemon["srxd (wait-handle and session broker)"]
    Cli -.->|"In-process headless fallback"| Tui["srx-tui (SSH TUI + KKP)"]
    Daemon <-->|"IPC / Push"| Ui["srx-ui (GPUI Desktop)"]
    Daemon <-->|"IPC / Relay"| Web["srx-web (wasm32 + 0 B JS UI, FF-185)"]
    Daemon <-->|"Relay (8-symbol C-ABI, FF-186)"| Mob["srx-mobile (iOS / Android)"]
    Policy["srx-policy (Invariant 3c + SandboxTier 1 and 2 exclusion)"] --> Daemon
    Policy --> Ui
    Policy --> Tui
    Ui --> Kit["srx-kit (EditorGrid, KeymapPreset, PendingChord, Importers)"]
    Tui --> Kit
    Web --> Kit
    Mob --> Kit
    Kit --> Ed["srx-editor (EditorSession, UndoTree, Linear Regex, Paged TextBuffer)"]
    Site["srx-site (sharbh.dev static portal + /learn/play/editor/)"] -->|"Consumes signed receipts + brand"| Bench["srx-drive (ADEMark + VER-SURF)"]
```

All shared editing logic resides inside `wasm32`-clean `srx-editor` and `srx-kit`. Every interactive surface renders views over those shared headless models.

### 1. Headless Core, Undo, Multi-Cursor, Macros, and Paged Streaming (`FF-175`)

* **Single `EditorSession` and `UndoTree`:** Merge `EditorDocument` and `IdeBufferSession` into one headless `EditorSession` inside `srx-editor`, preserving `DefaultModalEngine` (Vim and Helix), `TokenStore` (native `tree-sitter`), and branching `UndoTree`. Retire duplicate linear `UndoRedoStack`, `original_bytes`, and `base_snapshot`. Pack `UndoTree` edits into shared deleted and inserted text arenas with full capacity and cursor-vector byte accounting. Check footprint before mutation. When a bulk edit exceeds the surface undo cap (`16 MiB` desktop, `4 MiB` TUI and mobile), spill a pre-image `FileTurnCheckpoint` blob so the edit stays undoable without pinning RAM. Replay inverse edits atomically and restore cursors on undo and redo.
* **Sublime editing primitives:** Track cursor addition order with monotonic sequence IDs so repeated `pop_last_cursor` pops in exact LIFO order. Seed empty carets from the word under the cursor. Add `add_next_match`, `skip_next_match`, `select_all_matches`, `split_selection_into_lines`, column box select, aligned `N`-to-`N` copy and paste with a bounded kill-ring, selection expansion (word, line, scope, brackets, indentation), line transforms (sort, unique, reverse, shuffle, join, transpose, duplicate, swap), `wrap_paragraph`, and `reindent`. Return `CursorLimitExceeded` instead of silent truncation. Add `SoftUndoStack` linked to `UndoTree` nodes without bumping `BufferRev` on selection-only steps. Add edit-shifting bookmarks. Confine declarative macros to a closed pure-edit `EditorMacroOp` enum with step and fuel limits and zero recursion.
* **Unified linear-time `regex` and `>=100 MiB` safe paging:** Use one pure-Rust `regex` engine (`MIT OR Apache-2.0`, zero `onig`, zero direct `aho-corasick` Unicode regression) with compile and DFA limits, a fast per-line path, and an overlapping `64 KiB` window for multi-line queries. Support `$0`, `$1`, `${name}`, `\U`/`\L`/`\u`/`\l`/`\E` case transforms, and `preserve_case_replace` (matching all-lower, all-upper, or title-case prefixes). Classify lookarounds and backreferences deterministically as `UnsupportedSyntax`. Run Replace-All as a streaming pass without `50_000`-match truncation while enforcing the configured editable limit. Implement `#![forbid(unsafe_code)]` positional page windows (`64–256 KiB` pages, `<= 8 MiB` LRU cache, dirty-page overlay) behind `TextBuffer` for `>=100 MiB` files. Make `after_buffer_change` `O(log N)` pull-on-viewport, keep viewport-windowed brackets and BiDi/control scans active at all file sizes, and gate only global Quick Diff and full fold outlines above `4 MiB` or `50_000` lines. Stream `expected_blake3` conflict detection and chunked secret scanning on save, with disk-backed `revert()`.
* **Single `CompoundGotoQuery`, `100k` Quick Open, and `Find in Files`:** Place one canonical `CompoundGotoQuery` parser in `srx-editor::modal` (wrapped by `srx-kit::workbench` for workbench prefixes). Probe exact paths, protect Windows `[A-Za-z]:` drives, treat `@.../` as a file prefix permitting a rightmost `@symbol`, keep bare `#` as `WorkspaceSymbol` in default `Cua`, and parse `##word` as active-buffer word search. Place a bounded `QuickOpenPathArena` (`100,000` paths, `<= 16 MiB`, symlink-cycle guard, policy predicate injected from `srx-policy::paths`) in `srx-editor::search`, feeding only top-`K` (`100`) ranked matches into `QuickInputState`. Resolve unopened-file `@symbol` and `#word` lazily on the highlighted candidate. Model `Find in Files` as a read-only `ResultAnchor` projection over `WorkspaceSearchReport` with per-file folds, `±N` context lines, `Enter` and `F4` jumps, stale-line badges, and preview-and-confirm Replace in Files.

### 2. Views, UI, UX, Settings DX, Hot-Exit, Cold Start, and Importers (`FF-176`)

* **Unified workbench and views:** Merge `WorkspaceSplitState` into `EditorGrid` and add multi-select split tabs (`2..=4` panes on desktop and tablet, `2` panes at `>=100` cols in TUI, quick-switch list in `80x24` `srx mini`, read-only under `kiosk_tv`). Provide Distraction-Free Mode, Minimap, ephemeral live `Goto Anything` preview (`Esc` restores prior state), Command Palette, Find and Replace panels, Bookmarks gutter, Macro `REC` badge, `Large File` status pill, Side-by-Side Split Settings Editor (`Default` left and `User` right), and Keybindings Editor (`KeybindingEditorModel`). Enforce an aggregate desktop open-buffer budget (`<= 320 MiB` active PSS) and evict inactive clean TUI tabs to path plus `expected_blake3`.
* **Keymap preset and generalized `PendingChord`:** Layer `KeymapPreset::Sublime` over `KeymapMode::Cua` strictly from `UserGlobal` or `Cli` (never `TrustedRepoHead`, so repositories cannot hijack personal keymaps). Generalize `PendingChord` to a bounded stroke sequence (max depth `4`), unifying `Primary+K Primary+D`, `SPC w m`, and TUI `Alt+k d`. Feed pending continuations into `leader_hud` (`which-key`), and cancel on focus change, timeout, or protected overlay push (`ApprovalCard`). Normalize `Primary+` across OSes (`Cmd` on macOS, `Ctrl` on Linux and Windows) with `Unbind` tombstones so `Primary+K` never collides on Linux or Windows and `Primary+Shift+P` opens Command Palette. Keep `Cmd+I` as `FF-139` Inline Command in default `Cua`. In `srx-tui`, probe Kitty keyboard protocol (`KKP`, `CSI ? u`), apply a `25–50 ms` `ESC` disambiguation window for `Alt+` chords, never bind raw `0x09` (`Tab`) to `FF-139`, and expose `<leader>` and `Alt+` fallbacks.
* **Delta-journal hot-exit and `<100 ms` cold start:** Persist `0600` `O_NOFOLLOW` atomic delta journals (`expected_blake3`, edit ops, cursors, bookmarks, split-tab state; `16 MiB` per buffer, `128 MiB` total) under `$XDG_STATE_HOME/srx/hot-exit/<profile_hash>/` without changing `ui-state.v1.json` or `srx-kernel.db`. Exclude sensitive paths and `LinearSecretMatcher`-flagged scratch buffers (prompt on close). Show a non-blocking banner (`Diff vs Disk`, `Keep Draft`, `Reload`) on external disk drift. Meet `<100 ms` local-first desktop cold start (native GPU, cached shaders, active viewport first paint, deferred font verification, background workspace scan, and async `srxd` attach) and `<30 ms` warm-instance open.
* **Passive one-way importers (`srx-kit::sublime_import`, non-`wasm32`):** Run strictly on explicit user trigger, writing to an idempotent `imported-sublime` layer below user overrides with a structured `ImportReport` (`imported`, `downgraded`, `skipped`, `blocked_security`). Support `.sublime-keymap` (allowlisted commands, fail-closed contexts), `.sublime-snippet` (DTD- and entity-free XML/CDATA scanner, `<= 64 KiB`), `.sublime-color-scheme` (depth-bounded `var()` and TextMate-to-`tree-sitter` scope map), `.sublime-project` (confined folders and tighten-only settings; hard-block `build_systems` and path escapes), and `.sublime-macro` (pure `EditorMacroOp` allowlist).

### 3. Unified CLI, Web, and Mobile Parity (`FF-177`)

* **Unified CLI (`open_cli.rs` + `srx edit` alias):** Extend live `crates/srx/src/open_cli.rs` (`FF-165`) as the single target parser and dispatch engine. Probe exact paths with `O_NOFOLLOW` before peeling `:line[:col]`, protect Windows drives, reject `--wait` on directories and non-regular `--diff` paths, and add a `srx edit` subcommand alias. For bare top-level tokens without open flags, fail closed on nonexistent paths with a typo error pointing to `srx edit <new-file>`. Use `specs/surfaces.md` §1.3 cross-OS surface detection (not `DISPLAY`/`WAYLAND_DISPLAY` alone, which breaks macOS and Windows), OS `waitpid()` on cold or SSH launch, and a minimal warm-attach IPC broker in `srxd` with caller-EOF handle reaping, bounded attach watchdog, and Windows Named Pipe server wiring.
* **Invariant 3c hardening (`srx-policy`):** Centralize all sensitive and protected path rules solely in `srx-policy::paths`. Keep `client.sock` out of `SandboxTier 1 and 2`. Walk directories component-by-component with `O_NOFOLLOW`. Resolve linked-worktree `.git` gitfiles strictly via validated `gitdir` canonicalization for transient commit and rebase files. Force auto-save off on protected paths, require an explicit interactive user save gesture (not RPC origin alone), log protected human saves to `srx-audit.db`, and keep `.git/hooks/**`, `.git/config`, `~/.ssh`, `.env`, scanners, indexers, and agent `Cedar` `WriteFile` requests blocked.
* **Web and PWA (`srx-web`, `FF-106`, `FF-185`, `FF-187`):** Render full Sublime views, multi-cursor, soft undo, bookmarks, declarative macros, compound `Goto Anything`, linear-time regex Find and Replace, `Find in Files` results, multi-select split tabs, Split Settings, Distraction-Free Mode, and `KeymapPreset::Sublime` inside `srx-web` using `wasm32`-clean `srx-editor` and `srx-kit` over paired `srxd`. Keep host-side hot-exit and workspace search on `srxd`, keep `0 B JS` server-rendered workspace chrome in `srx-web::ui`, and keep zero `localStorage`, `IndexedDB`, or `ServiceWorker` (`FF-185`).
* **Mobile and Tablet (`srx-mobile`, `FF-088`, `FF-186`):** Preserve the frozen 8-symbol `srx_mobile.h` C-ABI verbatim with zero new C exports and zero dynamic web shells. Extend typed `MobileRequest` and `MobileEvent` frames with touch-adapted Sublime actions (action bar for Add Next, Skip, Split Lines, Soft Undo, Bookmarks, and Macro Play; Goto Anything sheet; Find in Files drawer; Split Settings; tablet side-by-side multi-select split tabs; hardware-keyboard `Primary+` chords; and host-synced encrypted hot-exit drafts via `OfflineDraftQueue`).

### 4. Public Website Parity (`srx-site`, `FF-178`)

* Extend `crates/srx-site/src/routes.rs` with pure-Rust static routes: `/editor/` (feature showcase and comparison), `/migrate/sublime/` (importer guide, compatibility matrix, keymap cheat sheet, `subl`-to-`srx` mapping, Rank 1 security boundary note), `/benchmarks/` (signed `ADEMark` and `srx-drive` cold-start, `100 MiB` streaming, `100k` Quick Open, and RSS charts), `/docs/editor/` (keyboard and settings explorer), `/changelog/`, `/download/` (SHA-256 and Ed25519 verified artifacts across Desktop, TUI, Web, iOS, and Android), and `/learn/play/editor/` (client-only `wasm32` sandbox).
* Keep `script-src 'none'` (`0 B JS`) on all documentation and marketing routes. Scope `'wasm-unsafe-eval'` strictly to `/learn/play/editor/*` matching `WEBSITE_HEADERS_ARCADE`.

---

## Alternatives Considered

### Alternative A: Keep Narrowed `v0.1.0` Core and Defer Full Parity to `v0.2.0`

* **Pros:** Smaller `v0.1.0` implementation wave and lower pre-GA QA surface.
* **Cons:** Leaves hot-exit, macros, bookmarks, split tabs, `Find in Files`, importers, `<100 ms` cold start, `>=100 MiB` streaming, Web, Mobile, and Website incomplete at `v0.1.0`.
* **Reason for Rejection:** Full Sublime parity across views, workflows, settings, website, and Desktop, Web, and Mobile is a hard `v0.1.0` product requirement.

### Alternative B: Add a Dedicated 39th `v0.1.0` Crate (`srx-sublime`)

* **Pros:** Isolates Sublime-specific logic in one package.
* **Cons:** Breaks the frozen `38`-crate `v0.1.0` (`44`-crate total) layout and splits shared editor state.
* **Reason for Rejection:** All parity modules fit inside the existing `srx-editor`, `srx-kit`, `srx-policy`, `srx-proto`, `srxd`, `srx-ui`, `srx-tui`, `srx-web`, `srx-mobile`, `srx-site`, `srx`, and `srx-drive` crates.

### Alternative C: Keep Separate `edit.rs` Parser Alongside `open_cli.rs` (`FF-165`)

* **Pros:** Separates `srx edit` argument parsing from top-level `srx` flags.
* **Cons:** Forks two diverging target parsers and breaks `FF-165` behavior parity.
* **Reason for Rejection:** Extending `open_cli.rs` preserves one canonical parser and gives both `srx -w` and `srx edit -w` identical safety and wait behavior.

### Alternative D: Keep Parallel `EditorDocument`, `IdeBufferSession`, and `TuiEditorState`

* **Pros:** Avoids refactoring existing `srx-ui` modules before adding features.
* **Cons:** Triples editing state machines and risks regressing `UndoTree`, Vim and Helix, or `TokenStore`.
* **Reason for Rejection:** One `wasm32`-clean `EditorSession` in `srx-editor` guarantees consistent behavior across Desktop, TUI, Web, and Mobile.

### Alternative E: Use `onig`, `fancy-regex`, or Direct `aho-corasick` for Search

* **Pros:** `onig` supports lookarounds; `aho-corasick` adds a direct literal matcher.
* **Cons:** `deny.toml` bans `onig` and `onig_sys`; backtracking regex risks ReDoS stalls on `>=100 MiB` files; `aho-corasick` drops Unicode case folding.
* **Reason for Rejection:** One pure-Rust linear-time `regex` engine preserves Unicode case folding, `wasm32` safety, and ReDoS bounds.

### Alternative F: Use `memmap2` for `>=100 MiB` Files

* **Pros:** Avoids explicit page-read loops.
* **Cons:** Requires `unsafe` code and causes `SIGBUS` crashes on external file truncation.
* **Reason for Rejection:** Safe positional page windows satisfy `#![forbid(unsafe_code)]` and eliminate `SIGBUS` crash risk.

### Alternative G: Embed Python `3.8` / Package Control or Execute `.sublime-build`

* **Pros:** Direct runtime compatibility with legacy Sublime packages and build scripts.
* **Cons:** Exposes full host user privileges and executes untrusted repository commands.
* **Reason for Rejection:** Violates Rank 1 fail-closed security (`WASI 0.3` `srx-wasm` and `.srx/tasks.toml` replace them).

### Alternative H: Add `localStorage` to `srx-web` or Expand `srx_mobile.h` Past 8 Symbols

* **Pros:** Simplifies local browser draft caching and adds direct C functions per editing verb.
* **Cons:** Breaks `FF-185` zero-storage CSP rules and `FF-186` ABI freeze.
* **Reason for Rejection:** Host-side `srxd` hot-exit and typed `srx_mobile_send_frame` envelopes preserve both contracts without weakening security.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| **`srx-web` `wasm32` bundle exceeds gzip cap (`<= 2.0 MiB` core / `<8 MB` PWA)** | Blocks `FF-106` / `FF-185` CI gates | Run `wasm-opt` and an automated gzip size gate in CI; gate optional `regex` Unicode tables if needed. |
| **Same-UID non-sandboxed process sends forged `CMD_EDITOR_OPEN`** | Confused-deputy write to protected paths | Require explicit interactive human save gesture inside the UI (auto-save forced off), component `O_NOFOLLOW`, validated gitfiles, and `srx-audit.db` logging. |
| **Regressions during `EditorDocument` / `IdeBufferSession` / `WorkspaceWorkbenchState` unification** | Breaks Vim, Helix, branching undo, or `TokenStore` | Stage delivery in 4 waves with `proptest` round-trips and `srx-drive` visual/parity gates before retiring legacy wrappers. |
| **Unopened `100 MiB` / `100k`-file scans stall UI or exhaust RAM** | Breaches `FF-067` latency and RSS gates | Cap `QuickOpenPathArena` at `16 MiB` and `100k` entries with symlink-cycle checks; run debounced symbol/word scans off the UI thread; page `>=100 MiB` files with `<= 8 MiB` LRU cache. |
| **Orphaned wait handles leak `srxd` connection slots (`MAX_CONCURRENT_CONNS = 64`)** | Blocks future daemon RPCs | Cap `MAX_ACTIVE_WAIT_HANDLES`, reap handles on caller or surface socket `EOF`, and enforce a bounded attach watchdog. |
| **Lookaround or backreference regexes fail on migration** | User friction moving from Sublime | Return deterministic `UnsupportedSyntax` inline diagnostics with rewrite guidance. |
| **Cold-start shader compilation misses `<100 ms` on first boot** | Fails `FF-176` cold-start gate | Cache compiled GPU pipelines to disk, paint active viewport before font hashing/daemon attach, and scope the `<100 ms` gate to warm-shader native GPU tiers (excluding `lavapipe`). |
| **External edits occur while hot-exit holds dirty buffers** | Silent overwrite risk | Check `expected_blake3` on restore and surface a non-blocking conflict banner (`Diff vs Disk`, `Keep Draft`, `Reload`). |
| **Windows Named Pipe gap delays cross-OS `srx edit -w`** | Windows warm attach fails | Wire Windows Named Pipe listener in `srxd` as an explicit Wave 1 task, with `waitpid()` cold launch fallback. |
| **Legacy SSH `Alt+` chords collide with `Esc` cancel** | Broken `Alt+k d` or accidental cancel | Probe `KKP` (`CSI ? u`) at attach and enforce a `25–50 ms` `ESC` disambiguation window when `KKP` is absent. |

---

## Non-Functional Requirements

* **Security and Privacy:** Keep `client.sock` absent from `SandboxTier 1 and 2`. Enforce `Invariant 3c` component-level `O_NOFOLLOW`, validated `.git` gitfiles, interactive save confirmation on protected paths, and `srx-audit.db` logging. Centralize sensitive and protected path lists in `srx-policy::paths`. Exclude sensitive paths and `LinearSecretMatcher`-flagged scratch buffers from hot-exit snapshots. Maintain `script-src 'none'` on `srx-site` docs and zero browser storage in `srx-web` (`FF-185`).
* **Performance and Latency:** Meet `FF-067` upstream gates (`<8 ms` scroll, `<16 ms` `50k`-line type and echo, `<150 ms` `100k`-file Quick Open, `0` extra `PartView` redraws, `<250 MB` GPU base RSS, `<30 MB` TUI base idle RSS) plus `<100 ms` native-GPU cold start, `<30 ms` warm open, and stall-free `>=100 MiB` paged editing and search. Enforce `<= 320 MiB` desktop active PSS and `<= 2.0 MiB` core `wasm32` gzip target.
* **Rollout and Rollback:** Default `keymap_preset` to `Default` (`Cua`) and fall back to `Default` with a warning on unknown values. Keep `srx-proto` opcodes `0x00B0`–`0x00B5` additive and `N-1` compatible. Quarantine unreadable hot-exit manifests to `corrupt/<timestamp>/` without crashing startup.

---

## Additional Resources

* [Design Index](./README.md)
* [Feature Freeze](../features/freeze.md)
* [Editor Spec](../features/editor.md)
* [Surfaces Spec](../specs/surfaces.md)
* [Kernel Spec](../specs/kernel.md)
* [Sandbox Spec](../specs/sandbox.md)
* [Buffer ADR](../adr/0004-buffer.md)
* [License ADR](../adr/0019-licensing.md)
* [Release Roadmap](./roadmap.md)
* [Portal Design](./portal.md)
* [Sublime Text Dossier](../dossiers/sublime-text/README.md)

---

## Future Improvements

* **Optional small-buffer backtracking fallback:** Evaluate a step-budgeted pure-Rust lookaround engine strictly for buffers below `2 MiB` if real migration telemetry shows frequent lookaround queries.
* **Editable `Find in Files` multibuffer:** Evaluate atomic multi-file write-back integrated with `FileTurnCheckpoint` after read-only `Find in Files` stabilizes.
* **Expanded `.sublime-color-scheme` CSS expressions:** Upgrade static `color(... blend(...))` approximations to full dynamic color-mix evaluation.

---

## Detailed Implementation Plan

Delivered in four sequential waves inside the frozen `38` `v0.1.0` (`44` total) crates:

* **Wave 1:** Headless Core (`srx-editor`, `srx-kit`, `srx-policy`) + Unified CLI & IPC (`srx`, `srx-proto`, `srxd`).
* **Wave 2:** Desktop GUI (`srx-ui`) + SSH TUI (`srx-tui`).
* **Wave 3:** Web and PWA (`srx-web`) + Mobile and Tablet (`srx-mobile`).
* **Wave 4:** Website (`srx-site`) + `srx-drive` Gates + Docs and Specs.

### Target Files to Create/Modify

#### Wave 1 — Headless Core, Policy, Protocol, Daemon, and Unified CLI

1. **`Cargo.toml` (Modify)** — Workspace Manifest: Add `regex = { version = "1", default-features = false, features = ["std", "perf", "unicode-perl", "unicode-case"] }` (`MIT OR Apache-2.0`) under `[workspace.dependencies]`.
2. **`crates/srx-editor/Cargo.toml` (Modify)** — Crate Manifest: Add `regex.workspace = true` (zero `aho-corasick`, zero `onig`, `wasm32`-clean with `std` guarded cleanly for `wasm32-unknown-unknown` builds).
3. **`crates/srx-editor/src/paged.rs` (Create)** — Safe Paged Buffer (`FF-175`): Implement `#![forbid(unsafe_code)]` positional page windows (`64–256 KiB` pages, `<= 8 MiB` LRU cache, dirty-page overlay) behind `TextBuffer` for `>=100 MiB` files (host `Read` + `Seek` trait injection to keep `srx-editor` `wasm32`-clean).
4. **`crates/srx-editor/src/session.rs` (Create)** — Converged Headless `EditorSession` (`FF-175`): Unify `EditorDocument` and `IdeBufferSession` state (`TextBuffer`, `MultiCursorState`, `UndoTree`, `SoftUndoStack`, `BookmarkSet`, `DeclarativeMacro`, `DefaultModalEngine`, `TokenStore`, `expected_blake3: [u8; 32]`, `pull-on-viewport` dirty-range tracking, `O(log N)` `FenwickHeightIndex` updates, viewport-windowed bracket and BiDi/control scans, `4 MiB` / `50_000`-line guard solely for global Quick Diff and full fold outlines).
5. **`crates/srx-editor/src/buffer.rs` (Modify)** — Multi-Cursor Core (`FF-175`): Add monotonic selection creation sequence IDs for LIFO `pop_last_cursor`, empty-caret word-under-cursor seeding, `BufferError::CursorLimitExceeded`, `add_next_match`, `skip_next_match`, `select_all_matches`, `split_selection_into_lines`, column box select, aligned `N`-to-`N` copy and paste with bounded kill-ring (`16` entries, `<= 4 MiB`), selection expansion, line transforms (`permute_lines`, `join_lines`, `transpose`, `duplicate_line`, `swap_line`), `wrap_paragraph`, and `reindent`.
6. **`crates/srx-editor/src/history.rs` (Modify)** — Arena-Packed `UndoTree` (`FF-175`): Retire duplicate linear `UndoRedoStack` after adapter bridge; pack `UndoTransaction` deleted and inserted text into shared arenas; include arena capacity, struct overhead, and cursor-vector bytes in `byte_footprint`; perform pre-mutation footprint check returning `UndoBudgetExceeded` for `FileTurnCheckpoint` spill; restore cursors atomically in one `apply_batch`; add `SoftUndoStack` linked to `UndoTree` node IDs.
7. **`crates/srx-editor/src/editing.rs` (Modify)** — Linear-Time `regex` Engine (`FF-175`): Add `use_regex: bool` and `FindError { InvalidRegex, UnsupportedSyntax, CompileLimitExceeded }`. Use unified `regex` (`regex::escape` plus `(?i)` for Unicode case-insensitive literals; `size_limit = 10 MiB`, `dfa_size_limit = 10 MiB`), fast per-line path plus overlapping `64 KiB` multi-line window, `$0`/`$1`/`${name}`, `\U`/`\L`/`\u`/`\l`/`\E` case transforms, `preserve_case_replace`, and streaming `replace_all_in_buffer` without `50_000`-match truncation (checking editable byte cap on expansion).
8. **`crates/srx-editor/src/macros.rs` (Create)** — Declarative Macros (`FF-175`): Define closed `EditorMacroOp` enum (`#[serde(deny_unknown_fields)]`, zero shell/file/agent/UI-intent ops, zero recursion), recorder, replayer (`MAX_MACRO_STEPS = 1_024`, `50 ms` fuel cap, single atomic `UndoTree` transaction), and bookmark store (`BookmarkSet`, cap `1_024`/buffer, edit-shifting anchors).
9. **`crates/srx-editor/src/modal.rs` (Modify)** — Canonical `CompoundGotoQuery` (`FF-175`): Define single `CompoundGotoQuery` and `GotoSuffix` parser (`file@symbol`, `file:line[:col]`, `file#word`, `##word`, bare `#` as `WorkspaceSymbol` in default `Cua`, exact-path probe, Windows `[A-Za-z]:` drive guard, `@.../` prefix allowing rightmost `@symbol`). Replace `DefaultModalEngine::full_text` flattening with range-windowed rope queries.
10. **`crates/srx-editor/src/search.rs` (Modify)** — `QuickOpenPathArena` & `Find in Files` Model (`FF-175`): Add `QuickOpenPathArena` (`100_000` paths, `<= 16 MiB`, symlink-cycle guard, injected path-policy predicate, top-`K = 100` bounded heap) and read-only `FindResultsProjection` (`ResultAnchor`, per-file folds, `±N` context lines, stale-line badge). Replace `search_buffer`'s full-buffer `slice_utf8` with windowed scanning.
11. **`crates/srx-editor/src/lib.rs` (Modify)** — Re-Exports: Export all new `FF-175` types and functions.
12. **`crates/srx-kit/src/overlay.rs` (Modify)** — `KeymapPreset` and Generalized `PendingChord` (`FF-176`): Add `KeymapPreset { Default, Sublime }` (`UserGlobal` or `Cli` only), `PendingChord { strokes: Vec<String> }` (max depth `4`), `Unbind` tombstones, `Primary+` OS normalization (`Primary+Shift+P` for palette in Sublime), `leader_hud` continuation feed, and cancel on focus change, timeout, or protected overlay push (`VER-SURF-27`). Keep `Cmd+I` as `FF-139` in default `Cua`.
13. **`crates/srx-kit/src/workbench.rs` (Modify)** — Unified Splits, Multi-Select Tabs, and Split Settings (`FF-176`): Merge `WorkspaceSplitState` into `EditorGrid`, add `EditorGroup::selected_tabs` (`2..=4` panes desktop/tablet, `2` panes TUI `>=100` cols), wrap `srx_editor::CompoundGotoQuery` for workbench prefixes, feed top-`K = 100` into `QuickInputState`, and add `SplitSettingsModel` (`Default` left / `User` right) plus `KeymapPreset` integration into `KeybindingEditorModel`.
14. **`crates/srx-kit/src/sublime_import.rs` (Create, `#[cfg(not(target_arch = "wasm32"))]`)** — Passive One-Way Importers (`FF-176`): Implement user-triggered `.sublime-keymap`, `.sublime-snippet` (DTD/entity-free XML/CDATA parser, `<= 64 KiB`), `.sublime-color-scheme` (depth-bounded `var()`, TextMate-to-`tree-sitter` scope map), `.sublime-project` (confined folders, tighten-only settings, hard-block `build_systems` and escapes), and `.sublime-macro` (pure `EditorMacroOp` allowlist) returning `ImportReport`.
15. **`crates/srx-policy/src/paths.rs` (Modify)** — Canonical Path Policy & Invariant 3c (`FF-177`): Consolidate `is_sensitive_search_path` and `is_protected_write_path` here. Add `ActorPrincipal { HumanExplicitCli, AgentOrScan }`, component-by-component `O_NOFOLLOW` helper contract, and linked-worktree `.git` gitfile `gitdir` canonicalization for allowlisted transient commit/rebase files while keeping `.git/hooks/**`, `.git/config`, `~/.ssh`, `.env`, and `AgentOrScan` writes denied.
16. **`crates/srx-proto/src/ids.rs`, `crates/srx-proto/src/daemon_rpc.rs`, `crates/srx-proto/src/lib.rs` (Modify)** — Free RPC Opcodes `0x00B0`–`0x00B5` (`FF-177`): Add `WaitHandleId([u8; 16])` and reserve `0x00B0` (`CMD_EDITOR_OPEN`), `0x00B1` (`CMD_EDITOR_WAIT_EVENT`), `0x00B2` (`CMD_EDITOR_SESSION_SYNC`), `0x00B3` (`CMD_EDITOR_EXEC_OP`), `0x00B4` (`CMD_EDITOR_QUICK_OPEN`), and `0x00B5` (`CMD_EDITOR_FIND_IN_FILES`) above `0x00A9` (`FF-189`) with `#[serde(deny_unknown_fields)]` payloads.
17. **`crates/srxd/src/server.rs` and `crates/srxd/src/main.rs` (Modify)** — Warm Wait Broker & Windows Named Pipe (`FF-177`): Dispatch `0x00B0`–`0x00B5`; track wait handles with `MAX_ACTIVE_WAIT_HANDLES` cap, caller/surface EOF reaping, and bounded attach watchdog; add Windows Named Pipe server parity alongside Unix `SO_PEERCRED`; enforce `client.sock` exclusion from `SandboxTier 1 and 2`.
18. **`crates/srx/src/open_cli.rs` and `crates/srx/src/main.rs` (Modify)** — Unified CLI & `srx edit` Alias (`FF-177`): Upgrade `open_cli.rs` (`FF-165`) with exact-path-first `O_NOFOLLOW` probing, directory/`--diff` validation, fail-closed typo checks on nonexistent bare tokens without open flags, `specs/surfaces.md` §1.3 cross-OS display detection, OS `waitpid()` on cold/SSH launch, and warm-attach wait loop (`SIGINT` exit `130`). Expose `srx edit` as a thin subcommand alias calling the same `execute_open_plan`.

#### Wave 2 — Desktop GUI (`srx-ui`) and SSH TUI (`srx-tui`)

19. **`crates/srx-ui/src/hot_exit.rs` (Create)** — Delta-Journal Hot-Exit (`FF-176`): Implement `0600` `O_NOFOLLOW` atomic delta journals (`expected_blake3`, edit ops, cursors, bookmarks, split-tab state; `16 MiB`/buffer, `128 MiB` total) under `$XDG_STATE_HOME/srx/hot-exit/<profile_hash>/`, quarantining corrupt manifests to `corrupt/<timestamp>/`, excluding sensitive and `LinearSecretMatcher`-flagged scratch buffers, and surfacing non-blocking disk-drift conflict banners.
20. **`crates/srx-ui/src/workspace.rs`, `crates/srx-ui/src/ide.rs`, `crates/srx-ui/src/shell.rs`, `crates/srx-ui/src/gpui_app.rs`, `crates/srx-ui/src/daemon.rs`, `crates/srx-ui/src/main.rs` (Modify)** — Desktop Full Parity & `<100 ms` Cold Start (`FF-175`, `FF-176`, `FF-177`): Swap `EditorDocument` and `IdeBufferSession` onto thin adapters over `srx_editor::EditorSession`, wire `EditorGrid` (multi-select split tabs), Distraction-Free Mode, Minimap, ephemeral live `Goto Anything` preview, `Find in Files` results tab, Split Settings Editor, Keybindings Editor, Bookmarks gutter, Macro `REC` badge, `Large File` pill, `<= 320 MiB` aggregate open-buffer cap, disk-backed `revert()` via `O_NOFOLLOW`, streamed BLAKE3 and chunked secret scan on save (forcing auto-save off and requiring interactive save gesture + `srx-audit.db` logging on protected paths), deferred cold-start pipeline (shader cache, active viewport first paint, async `srxd` attach, deferred font hashing and workspace scan), and `0x00B0`–`0x00B5` handlers.
21. **`crates/srx-tui/src/editor.rs` (Create)** and **`crates/srx-tui/src/app.rs`, `render.rs`, `runtime.rs`, `workspace.rs`, `lib.rs` (Modify)** — SSH TUI Full Core Parity (`FF-175`, `FF-176`, `FF-177`): Add `TuiPane::Editor` backed by `srx_editor::EditorSession` (inactive clean tab eviction, `4 MiB` default undo cap, `2` split panes at `>=100` cols, quick-switch in `80x24` `srx mini`, read-only under `kiosk_tv`), primary hardware cursor + styled secondary cursors, `Find in Files` results panel, Split Settings view, `KKP` (`CSI ? u`) negotiation, `25–50 ms` `ESC` disambiguation for `Alt+` chords, `<leader>`/`Alt+` fallbacks, and strict `0x09` `Tab` isolation from `FF-139`.

#### Wave 3 — Web/PWA (`srx-web`) and Mobile/Tablet (`srx-mobile`)

22. **`crates/srx-web/src/editor.rs` (Create)** and **`crates/srx-web/src/ui.rs`, `wasm_client.rs`, `daemon.rs`, `lib.rs` (Modify)** — Web and PWA Full Parity (`FF-177`, `FF-185`): Connect `wasm32`-clean `srx-editor` and `srx-kit` views to paired `srxd` (`0x00B0`–`0x00B5`) for multi-cursor, soft undo, bookmarks, macros, compound `Goto Anything`, linear-time regex Find and Replace, `Find in Files`, multi-select split tabs, Split Settings, Distraction-Free Mode, and `KeymapPreset::Sublime`. Preserve `0 B JS` server-rendered workspace chrome and zero `localStorage`, `IndexedDB`, or `ServiceWorker`.
23. **`crates/srx-mobile/src/editor_frames.rs` (Create)** and **`crates/srx-mobile/src/types.rs`, `companion.rs`, `lib.rs` (Modify)** — Mobile and Tablet Parity Over Frozen 8-Symbol C-ABI (`FF-177`, `FF-186`): Add typed `MobileRequest` and `MobileEvent` frame variants over `srx_mobile_send_frame` and `srx_mobile_poll_event` for touch multi-cursor action bar, soft undo, bookmarks, macro play, Goto Anything sheet, Find in Files drawer, Split Settings, tablet side-by-side multi-select split tabs, hardware-keyboard `Primary+` chords, and host-synced encrypted hot-exit drafts via `OfflineDraftQueue`. Zero changes to `srx_mobile.h`.

#### Wave 4 — Website (`srx-site`), Verification (`srx-drive`), and Docs/Specs

24. **`crates/srx-site/src/editor_pages.rs` (Create)** and **`crates/srx-site/src/routes.rs`, `learn.rs`, `theme.rs`, `verify.rs`, `lib.rs` (Modify)** — Public Website Parity (`FF-178`): Add `/editor/`, `/migrate/sublime/`, `/benchmarks/`, `/docs/editor/`, `/changelog/`, `/download/`, and `/learn/play/editor/` (`wasm32` sandbox). Keep `script-src 'none'` on docs/marketing routes and scope `'wasm-unsafe-eval'` strictly to `/learn/play/editor/*`.
25. **`crates/srx-drive/src/gates.rs` and `crates/srx-drive/src/workloads.rs` (Modify)** — Full Verification Gates (`FF-067`, `FF-175`–`FF-178`): Add `VER-SURF-69` through `VER-SURF-78` covering `100k` compound Quick Open (`<150 ms`), `120 MiB` paged streaming and regex Replace-All, `<100 ms` native-GPU cold start and `<30 ms` warm open, hot-exit crash recovery and `expected_blake3` conflict banner, hostile `.sublime-*` importer rejection, `srx edit -w` crash wakeup + macOS/Windows surface detection, `Invariant 3c` symlink/gitfile/same-UID protection, `KKP`/`0x09` TUI isolation, `srx-web` zero-storage CSP + `wasm32` gzip cap, and `srx-mobile` 8-symbol ABI check.
26. **Documentation and Specifications (Modify):** Update `features/freeze.md` (fill reserved `FF-175`–`FF-178`, extend Section 12), `features/README.md`, `features/editor.md`, `specs/surfaces.md`, `specs/kernel.md`, `specs/proto.md`, `specs/sandbox.md`, `design/roadmap.md`, `design/portal.md`, and `dossiers/sublime-text/README.md` (replacing stale `FF-EDT-001`).

### Verification Plan

* **Compilation and `wasm32` Size Gate:** `cargo check --workspace --all-targets`, `cargo check -p srx-editor -p srx-kit -p srx-web --target wasm32-unknown-unknown --no-default-features`, and gzip size verification (`<= 2.0 MiB` core `wasm32`, `<8 MB` PWA).
* **Unit and Property Tests:** `cargo test -p srx-editor -p srx-kit -p srx-policy -p srx-proto -p srxd -p srx-ui -p srx-tui -p srx-web -p srx-mobile -p srx-site -p srx` covering LIFO multi-cursor `proptest`, `UndoTree` arena accounting and pre-image spill, linear-time regex multi-line windows and `UnsupportedSyntax`, `>=100 MiB` safe paging, `CompoundGotoQuery` edge cases, `PendingChord` 4-stroke resolution, hostile `.sublime-*` importers, hot-exit conflict banners, `Invariant 3c` gitfile/symlink traversal, `srx-web` CSP/zero-storage, and `srx-mobile` 8-symbol C-ABI.
* **Static Analysis and License Gates:** `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`, and `cargo fmt --check`.
* **E2E, Performance, and Site Gates:** `cargo test -p srx-drive` (`VER-SURF-69`–`78`) and `cargo run -p srx-site -- check`.
* **Documentation and Freeze Sync:** `cargo xtask docs sync && cargo xtask docs check && cargo xtask track check`.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | `adopt` | [editor](../research/editor.md) | Ropes ground `srx-editor` text buffers and `>=100 MiB` paged windows. |
| [`10.1145/3359061.3361085`](https://doi.org/10.1145/3359061.3361085) | `adopt` | [editor](../research/editor.md) | Incremental GLR parsing motivates viewport-windowed decorations and pull-on-viewport updates. |
| [`10.1017/s0956796820000088`](https://doi.org/10.1017/s0956796820000088) | `adopt` | [editor](../research/editor.md) | Dependency invalidation guides converged `EditorSession` incremental updates. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Response-time thresholds anchor `<100 ms` cold start and `<150 ms` `100k`-file Quick Open. |

---

*Drafted with EGM*

# Sharbh 0.1.0 Sublime Text Core Editing Parity

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Feature Freeze](../features/freeze.md) | [Editor Spec](../features/editor.md) | [Surfaces Spec](../specs/surfaces.md) | [Kernel Spec](../specs/kernel.md) | [Sandbox Spec](../specs/sandbox.md) | [Sublime Text Dossier](../dossiers/sublime-text/README.md)

---

## Overview

This design delivers core Sublime Text editing parity inside Sharbh's existing `34` `v0.1.0` crates (zero `35`th crate). It spans Desktop GUI (`srx-ui`), SSH TUI (`srx-tui`), and CLI (`srx edit`).

Developers who migrate from Sublime Text expect fast multi-cursor edits, compound `Goto Anything`, regex capture find/replace, and a direct `GIT_EDITOR` CLI command. They expect those workflows without a closed-source binary or leaving an SSH session. Fixing six live codebase blockers enables these workflows atop Checkpoint `0G` (`FF-145`–`FF-154`, `FF-165`) without expanding the `v0.1.0` crate count.

## The Problem

Four verified gaps in the current repository block Sublime-class editing in `v0.1.0`:

* **Unwired Desktop and TUI editors:** `SharbhDesktopView` (`crates/srx-ui/src/gpui_app.rs`) bypasses `IdeWorkbenchController` (`crates/srx-ui/src/shell.rs`) and renders single-document `WorkspaceWorkbenchState`. `srx-tui` (`crates/srx-tui/src/app.rs`) exposes five panes (`Sessions`, `ChatPty`, `DagPlan`, `DiffReview`, `McpApp`) and zero editable text buffer pane.
* **File-size and memory bottlenecks:** Desktop caps files at `512 KiB` (`crates/srx-ui/src/workspace.rs`) and stores a duplicate `original_bytes: Vec<u8>`. TUI caps files at `256 KiB` (`crates/srx-tui/src/workspace.rs`) and collects all lines into memory. `find_in_buffer` (`crates/srx-editor/src/editing.rs`) flattens the buffer and allocates roughly 20 bytes per byte in case-insensitive mode. `IdeBufferSession::after_buffer_change` (`crates/srx-ui/src/ide.rs`) runs full-file folds, line diff, and `FenwickHeightIndex` rebuilds on each keystroke. `UndoRedoStack` (`crates/srx-editor/src/history.rs`) omits cursor bytes and keeps single oversized transactions pinned past `MAX_UNDO_BYTES`.
* **Missing core editing ergonomics:** `MultiCursorState` (`crates/srx-editor/src/buffer.rs`) lacks add-next, skip-next, select-all, split-lines, pop-last-cursor, and aligned paste. It also drops cursors silently above `1_024`. Buffer search lacks linear-time regex and capture substitution, and silently truncates Replace-All at `50_000` matches. `GotoQuery` and `parse_quick_access_query` accept only a single leading prefix, while `WorkspaceExplorer::scan_dir` caps scans at `2_048` files. `KeybindingResolver` (`crates/srx-kit/src/overlay.rs`) matches only single flat key strings with no `PendingChord` state.
* **Missing `GIT_EDITOR` / `$EDITOR` workflow:** `srx` has no `edit` subcommand (`--wait`, `--diff`, `file:line:col`) extending `FF-165`. `srx-proto` defines no wait-handle opcodes for crash-safe wakeups. `is_protected_write_path` and `is_sensitive_segment` block human writes to `.git/COMMIT_EDITMSG` and `Cargo.toml`.

## Goals

All goals below stay strictly inside the existing `34` `v0.1.0` crates:

1. Add core multi-cursor operations (`add_next_match`, `skip_next_match`, `select_all_matches`, `split_selection_into_lines`, `pop_last_cursor`, aligned per-cursor copy/paste, and explicit `CursorLimitExceeded` errors) in `srx-editor`, wired into `srx-ui` and `srx-tui`.
2. Add compound `Goto Anything` parsing (`file@symbol`, `file:line[:col]`, `file#word`, `##word`) with exact-path probing before operator splitting. Keep bare `#` as `WorkspaceSymbol` in default `Cua` (`FF-149`). Replace the `2_048`-file explorer scan limit for Quick Open to meet the `FF-067` `<150 ms` `100k`-file gate.
3. Add pure-Rust linear-time `regex` (`MIT OR Apache-2.0`, zero `onig`, `wasm32`-clean) with `$0`, `$1`, and `${name}` capture substitution plus `preserve_case_replace`. Emit inline diagnostics for lookarounds and backreferences. Remove the `find_in_buffer` full-buffer `Vec<char>` spike, decouple the `50_000` highlight cap from Replace-All, and include cursor bytes and single-entry eviction bounds in `UndoRedoStack`.
4. Add `srx edit <file[:line[:col]]> --wait (-w) --diff <left> <right>` (composing cleanly with `FF-165` Zed CLI parity) with authenticated `srx-proto` `WaitHandleId` opcodes that wake `-w` with a non-zero exit if `srx-ui` crashes. Fall back inline to `srx-tui` on headless SSH. Grant explicit `Principal = Srx::User` human file leases for transient Git message files and interactive saves while keeping `client.sock` absent from `SandboxTier 1/2`.
5. Wire `IdeWorkbenchController` into `SharbhDesktopView` and add an editable `srx-editor`-backed pane to `srx-tui`. Negotiate Kitty `CSI u` in `srx-tui` with `<leader>` and `Alt+` fallbacks; never bind raw `0x09` to `FF-139`. Remove `EditorDocument::original_bytes` in favor of `base_blake3`, and raise the desktop editable file cap from `512 KiB` to `20 MiB` with viewport-guarded folds, brackets, and quick-diff above `2–4 MiB`.
6. Ship a thin opt-in declarative `Sublime` keymap preset with stateful `PendingChord` (`Cmd+K` prefix). Preserve `FF-139` `Cmd+I` Inline Command in default `Cua` and document the companion chord in the Sublime preset.

## Non-Goals

### Deferred to `v0.2.0`

* Hot-exit unsaved session snapshots (`0600` per-profile delta journals excluding sensitive paths).
* Declarative command macros (unified with Vim register recording).
* Persistent bookmarks and full cursor-navigation soft-undo history.
* Passive one-way importers for `.sublime-keymap`, `.sublime-snippet`, `.sublime-color-scheme`, and `.sublime-project` (non-`wasm32` or `srx-wasm` plugin).
* `<100 ms` local-first cold-start tuning (cached shaders, deferred font hashing, async `srxd` attach).
* `>=100 MB` safe paged file streaming (`adr/0004-buffer.md` Future Enhancements).

### Cut Permanently

* Multi-select split tabs (use `EditorGrid`, `FF-148`).
* Virtual `Find-in-Files` buffer (use a keyboard-navigable Search Results panel over `WorkspaceSearchReport`).
* Any `35`th `v0.1.0` crate.
* Embedded Python `3.8`, RustPython, Lua, or Package Control plugins.
* `onig` or `onig_sys` C regex dependencies.
* `memmap2` or `unsafe` buffer paging.
* `.sublime-build` import or shell execution (`FF-152` `.srx/tasks.toml` handles tasks).
* `.sublime-syntax` replacement of `tree-sitter` (`FF-042`).
* Bare top-level positional file arguments on `srx` (keep explicit `srx edit` subcommand distinct from `FF-165` flags).
* Schema changes to `ui-state.v1.json` (`1 MiB` cap) or `srx-kernel.db` (`KERNEL_SCHEMA_VERSION = 5`, `62` tables per `FF-168`).

## Open Questions

None. All architectural questions are resolved and recorded in the Technical Plan below.

## Critical User Journeys (CUJs)

### CUJ 1: Multi-Cursor Selection, Skip, Pop-Last, and Aligned Paste

* **Given:** A developer opens a source file in `srx-ui` or the `srx-tui` editor pane and selects a repeated identifier.
* **When:** The user presses `Cmd+D` / `Ctrl+D` to add matches, skips one occurrence with `Cmd+K Cmd+D`, removes the last added cursor with `Cmd+U`, splits a multiline block with `Cmd+Shift+L`, or pastes `N` clipboard lines across `N` cursors.
* **Then:** Each cursor updates in one atomic undo group. Aligned `N`-to-`N` paste inserts line `i` at cursor `i`; mismatched counts duplicate the full clipboard at each cursor. Requests exceeding the cursor limit return `CursorLimitExceeded` with zero silent truncation.

### CUJ 2: Compound `Goto Anything` Across a `100k`-File Repository

* **Given:** A workspace contains `100,000` files, including `@scope/pkg/index.ts` and Windows path `C:\src\a.rs`.
* **When:** The user enters `editor.rs@expand`, `main.rs:42:8`, `notes.md#cursor`, `##word`, bare `#Symbol`, or `@scope/pkg/index.ts` in Quick Open.
* **Then:** Exact path matches resolve before operator splitting so special characters stay reachable. Compound queries jump directly to the target symbol, line/column, or word within `150 ms` (`FF-067`). Bare `#` stays `WorkspaceSymbol` in default `Cua` (`FF-149`).

### CUJ 3: Linear-Time Regex Capture Replace-All on a Multi-Megabyte File

* **Given:** A user opens a `12 MiB` log file in `srx-ui` (above the `2–4 MiB` decoration guard threshold).
* **When:** The user runs regex Find/Replace with pattern `user=(\w+)` and replacement `account=${1}`, or types a lookbehind expression `(?<=user=)\w+`.
* **Then:** Whole-file folds, brackets, and quick-diff remain disabled above the threshold to protect frame times. Linear-time `regex` expands captures and `preserve_case_replace` across all matches without `50_000` truncation and without flattening the buffer into `Vec<char>`. `UndoRedoStack` counts cursor bytes and stays within `MAX_UNDO_BYTES`. Unsupported lookarounds and backreferences display an inline diagnostic without stalling the editor.

### CUJ 4: `GIT_EDITOR="srx edit -w"` on Desktop GUI and Headless SSH

* **Given:** A human developer sets `GIT_EDITOR="srx edit -w"` and runs `git commit` locally or over headless SSH.
* **When:** Git invokes `srx edit -w .git/COMMIT_EDITMSG` (or `srx edit --diff left.rs right.rs`), and the user saves and closes the tab, or `srx-ui` crashes before close.
* **Then:** Under `Principal = Srx::User`, Sharbh allows interactive edits to `.git/COMMIT_EDITMSG` and `Cargo.toml`. Saving and closing wakes `-w` with exit code `0`. A `srx-ui` crash wakes `-w` immediately with a non-zero exit code via `srxd` `WaitHandleId` monitoring. On headless SSH, `-w` opens `srx-tui` inline. Sandboxed agents (`SandboxTier 1/2`) lack `client.sock` access and remain blocked by Invariant 3c.

### CUJ 5: Opt-In Sublime Keymap Preset and SSH Terminal Fallbacks

* **Given:** A developer switches between default `Cua` and the opt-in `Sublime` keymap preset across `srx-ui` and `srx-tui`.
* **When:** The user presses `Cmd+I` in default `Cua`, presses `Cmd+K` followed by `Cmd+D` in the `Sublime` preset, or attaches over a legacy SSH terminal without Kitty `CSI u`.
* **Then:** `Cmd+I` invokes `FF-139` Inline Command in default `Cua`. In the `Sublime` preset, `PendingChord` tracks `Cmd+K` chords cleanly and documents the companion chord for `FF-139`. Legacy SSH terminals preserve `Tab` (`0x09`), never bind raw `0x09` to `FF-139`, and expose `<leader>` / `Alt+` fallbacks for all core editing actions.

## Technical Plan (Architecture)

### Resolved Decisions

* **TUI file-size ceiling:** `srx-ui` and `srx-tui` share a uniform `20 MiB` editable cap. The `<30 MB` TUI RSS limit remains the base idle gate.
* **Freeze ledger placement:** `features/freeze.md` adds `FF-175` through `FF-178` (following `FF-174` on `origin/main`) and cross-references `FF-062`, `FF-146`, `FF-148`, `FF-149`, `FF-150`, and `FF-165`. The `v0.1.0` crate count stays at `34`.
* **Core license baseline:** Sharbh core crates use sole `Apache-2.0` per `ADR-0019`. The new `regex` dependency is `MIT OR Apache-2.0`.
* **Keymap preset config:** `keymap_preset = "sublime"` layers over `KeymapMode::Cua`. `KeymapMode` keeps its three existing variants (`Cua`, `Vim`, `Helix`).

### System Topology

```mermaid
flowchart LR
    Cli["srx edit CLI (-w, --diff, file:line:col)"] --> Daemon["srxd (WaitHandleId IPC Broker)"]
    Cli -->|"Headless SSH fallback"| Tui["srx-tui (TuiPane::Editor)"]
    Daemon <-->|"SO_PEERCRED / Named Pipe"| Ui["srx-ui (GPUI IdeWorkbenchController + EditorGrid)"]
    Daemon <-->|"SO_PEERCRED / Named Pipe"| Tui
    Ui --> Kit["srx-kit (KeybindingResolver, PendingChord, CompoundQuickAccessQuery)"]
    Tui --> Kit
    Ui --> Ed["srx-editor (MultiCursorState, Linear Regex, UndoRedoStack)"]
    Tui --> Ed
    Kit --> Ed
```

All shared editing logic stays inside `wasm32`-clean `srx-editor` and `srx-kit`. `srx-ui` and `srx-tui` act as thin surface shells over those headless models.

### 1. Multi-Cursor Reducer Core (`srx-editor::buffer`, `FF-175`)

* **Selection origin tracking:** Add `last_added_index: usize` to `MultiCursorState`. Update `normalize()` to preserve this index across sorting and merging so `skip_next_match` and `pop_last_cursor` always target the newest selection.
* **Explicit cursor limits:** Replace silent truncation in `MultiCursorState::normalize()` with `Result<_, BufferError::CursorLimitExceeded { requested, limit }>`. Default `limit` is `1_024` and users can raise it up to `4_096`.
* **Pure batch reducers:**
  * `add_next_match(buf, state)` — finds the next match after the newest selection and appends it (wraps once around buffer end).
  * `skip_next_match(buf, state)` — moves the newest selection forward to the next match without changing earlier selections.
  * `select_all_matches(buf, state)` — collects all matches in one scan; returns `CursorLimitExceeded` before mutation if the match count exceeds `limit`.
  * `split_selection_into_lines(buf, state)` — splits each non-empty selection into per-line sub-selections and rejects counts above `limit`.
  * `pop_last_cursor(state)` — drops the selection at `last_added_index` when more than one selection exists.
  * `apply_multi_cursor_paste(buf, state, segments)` — inserts `segments[i]` at cursor `i` when `segments.len() == state.selections.len()`, or inserts the joined payload at every cursor otherwise.
* **Atomicity:** Every reducer executes as one monotonic batch edit pass over `RopeBuffer` and records one `UndoTransaction`.

### 2. Compound `Goto Anything` and `100k`-File Quick Open (`srx-editor::modal`, `srx-kit::workbench`, `srx-ui::workspace`, `FF-176`)

* **Query AST:** Add `CompoundQuickAccessQuery { file_query: Option<String>, suffix: Option<QuickAccessSuffix> }`, where `QuickAccessSuffix` is `DocSymbol(String)`, `LineCol { line: u64, col: Option<u64> }`, or `FileWord(String)`.
* **Deterministic parse order:**
  1. Check exact workspace path existence and preserve quoted literals plus Windows drive prefixes (`^[A-Za-z]:[/\\]`) before any delimiter split.
  2. Preserve existing `FF-149` leading prefixes (`>`, `@`, `:`, `#` as `WorkspaceSymbol` in default `Cua`, `term `, `view `, `debug `, and `ext `).
  3. Parse `##word` as active-buffer `FileWord`.
  4. Split non-empty `file@symbol`, `file:line[:col]`, and `file#word` at the rightmost valid operator. Reject ambiguous chained operators with an inline syntax hint.
* **Path arena for `100k` files:** Replace `WorkspaceExplorer`'s `MAX_WORKSPACE_FILES = 2_048` cap on Quick Open with an incremental background path arena driven by `EventCoalescer` (`FF-044`). Hold up to `100_000` relative path slices in one arena and rank matches with a bounded top-K heap over `score_fuzzy` (`O(N log K)`, zero per-keystroke entry cloning). Target `<150 ms` per query (`FF-067`).

### 3. Linear-Time `regex`, Search Memory Fix, and `UndoRedoStack` Bounds (`srx-editor::editing`, `srx-editor::history`, `FF-177`)

* **Dependency:** Add `regex` (`version = "1"`, `default-features = false`, features `["std", "perf", "unicode-perl", "unicode-case"]`) to `[workspace.dependencies]` and `crates/srx-editor/Cargo.toml`. This crate is `MIT OR Apache-2.0`, `wasm32`-clean, and linear-time with zero `onig` code. Set `size_limit = 10 MiB` and `dfa_size_limit = 10 MiB`.
* **Regex API contract:** Add `use_regex: bool` to `BufferFindOptions`. Return `Result<Vec<BufferFindMatch>, FindError>`. Map lookarounds and backreferences to `FindError::UnsupportedSyntax` with a clear inline message.
* **Windowed search without full-buffer copies:** Replace `find_in_buffer`'s `slice_utf8` call and `lower_chars`/`start_bytes`/`end_bytes` vectors with line- and chunk-windowed scanning over `Rope` slices. Use `aho-corasick` for literal queries (case-sensitive and case-insensitive) and `regex` for regex queries.
* **Un-truncated Replace-All:** Keep `MAX_BUFFER_FIND_MATCHES = 50_000` solely for visual match highlighting. Run `replace_all_in_buffer` as a single streaming pass over `Rope` chunks with `$0`, `$1`, and `${name}` capture expansion plus `preserve_case_replace` so large files never drop matches silently.
* **Accurate undo accounting:** Update `UndoRedoStack::byte_footprint` to sum text edit bytes plus `cursors_before` and `cursors_after` vector capacities. Enforce `MAX_UNDO_BYTES = 16 MiB` even when `self.undo.len() == 1`. Return `BufferError::UndoBudgetExceeded` when a single transaction exceeds the cap so the caller can prompt for a non-undoable replace instead of pinning memory.

### 4. `srx edit` CLI, `WaitHandleId` IPC, and `Principal = Srx::User` Lease (`srx`, `srx-proto`, `srxd`, `srx-ui`, `srx-tui`, `FF-178`)

* **CLI shape:** Add `srx edit [--wait | -w] [--diff <left> <right>] [--tui] <targets...>` in `crates/srx/src/main.rs`. This avoids collisions with existing `srx` subcommands while reusing `FF-165` typed `argv` validation.
* **Target resolution:** Probe exact path existence with `O_NOFOLLOW` before peeling optional trailing `:` and `:line[:col]`. Preserve Windows `[A-Za-z]:` drive letters. Reject `--wait` on directories and reject non-regular files in `--diff`.
* **Reserved `srx-proto` opcodes (`crates/srx-proto/src/daemon_rpc.rs`, following `0x0077` `CMD_DIAG_BUNDLE`):**

| Opcode | Name | Payload Summary |
| :--- | :--- | :--- |
| `0x0080` | `CMD_EDITOR_OPEN` | `OpenEditorReq { wait_id: Option<WaitHandleId>, targets: Vec<OpenTarget>, diff: Option<DiffPair> }` |
| `0x0081` | `CMD_EDITOR_WAIT_EVENT` | `WaitEvent { wait_id: WaitHandleId, outcome: WaitOutcome }` (`ClosedClean`, `Aborted`, `SurfaceDisconnected`) |
| `0x0082` | `CMD_EDITOR_WAIT_CANCEL` | `WaitCancelReq { wait_id: WaitHandleId }` |
| `0x0083` | `CMD_EDITOR_SURFACE_READY` | `SurfaceReadyReq { wait_id: WaitHandleId }` |

* **Wait lifetime and crash safety:** `WaitHandleId` is `[u8; 16]`. `srxd` creates the handle over authenticated UDS (`SO_PEERCRED`) or Windows Named Pipe before surface handoff. If `srx-ui` crashes or disconnects, `srxd` emits `WaitOutcome::SurfaceDisconnected` so `srx edit -w` exits non-zero immediately. On `SIGINT`, `srx edit -w` sends `CMD_EDITOR_WAIT_CANCEL` and exits `130`. When `DISPLAY` and `WAYLAND_DISPLAY` are absent (or `--tui` is set), `srx edit -w` runs `srx-tui` inline with zero daemon wait race.
* **Invariant 3c principal separation (`specs/sandbox.md`):** Never mount `client.sock` inside `SandboxTier 1/2`. Split write checks between `ActorPrincipal::HumanExplicitCli` (`Srx::User`) and `ActorPrincipal::AgentOrScan`. Human explicit opens permit interactive saves to allowlisted transient Git files (`.git/COMMIT_EDITMSG`, `.git/MERGE_MSG`, `.git/TAG_EDITMSG`, `.git/SQUASH_MSG`, `.git/rebase-merge/git-rebase-todo`, `.git/addp-hunk-edit.diff`) and workspace files such as `Cargo.toml` or `deny.toml` (showing a protected-path notice). `.git/hooks/**`, `.git/config`, workspace scanners, indexing, and agent `Cedar` `WriteFile` policies remain blocked.

### 5. Desktop and TUI Editor Wiring with Uniform `20 MiB` Cap (`srx-ui`, `srx-tui`, `FF-178`)

* **GPUI workbench wiring:** Wire `IdeWorkbenchController` (`crates/srx-ui/src/shell.rs`) into `SharbhDesktopView` (`crates/srx-ui/src/gpui_app.rs`). Retire single-document `WorkspaceWorkbenchState` (`open_tabs: Vec<String>`) in favor of `EditorGrid` (`FF-148`) and a keyboard-navigable Search Results panel backed by `WorkspaceSearchReport` (`FF-043`).
* **TUI editor pane:** Add `TuiPane::Editor` to `crates/srx-tui/src/app.rs`. Drive it from `srx-editor` (`RopeBuffer`, `MultiCursorState`, `UndoRedoStack`, `BufferFindOptions`) and `srx-kit` (`CompoundQuickAccessQuery`, `KeybindingResolver`). Render the primary cursor with the terminal hardware cursor and secondary cursors with high-contrast cell styling.
* **Uniform `20 MiB` cap and decoration guard:**
  * Remove `EditorDocument::original_bytes: Vec<u8>` and replace it with `expected_blake3: [u8; 32]` checked via `detect_save_conflict`. Stream saves from `Rope::chunks()`.
  * Set `MAX_EDITOR_FILE_BYTES = 20 * 1024 * 1024` in both `srx-ui` and `srx-tui`. Remove `text.lines().collect()` from `srx-tui/src/workspace.rs`.
  * Define `LARGE_DECORATION_THRESHOLD_BYTES = 4 * 1024 * 1024` and `LARGE_DECORATION_THRESHOLD_LINES = 50_000`. Above either limit, `IdeBufferSession::after_buffer_change` skips full-file `compute_indent_folds`, full-file `compute_line_diff`, full-file `bracket_spans`, and full `FenwickHeightIndex` rebuilds, and displays a `Large File` status badge.

### 6. Layered `keymap_preset = "sublime"` and `PendingChord` (`srx-kit::overlay`, `srx-tui`, `FF-178`)

* **Preset layer:** Add `KeymapPreset { Default, Sublime }` in `srx-kit::overlay` and optional `keymap_preset = "sublime"` in `.srx/config.toml` (`UserGlobal` / `TrustedRepoHead`). Apply precedence `Base CUA < Preset (Sublime) < User Overrides` strictly while `KeymapMode::Cua` is active.
* **Stateful chord resolver:** Extend `KeybindingResolver` with `PendingChord { prefix: Option<String> }`. A matching prefix sets `pending` and returns `ResolveOutcome::PendingPrefix`. The next stroke matches `prefix + " " + stroke`, resets `pending`, and runs the command or cancels cleanly on `Esc` or mismatch.
* **Default conflict rules:** Keep `Cmd+I` / `Ctrl+I` bound to `FF-139` Inline Command in default `Cua` and keep `Ctrl+K` bound to `palette.open` in default `Cua`. In `KeymapPreset::Sublime`, bind `Cmd+K` as the two-stroke prefix (`Cmd+K Cmd+D` skip-next, `Cmd+K Cmd+B` toggle sidebar, `Cmd+K Cmd+U`/`L` case change, `Cmd+K Cmd+I` companion chord for `FF-139`).
* **SSH terminal capabilities:** Probe Kitty keyboard protocol (`CSI ? u`) when `srx-tui` attaches. When KKP is unavailable, never bind raw `0x09` (`Tab`) to `FF-139`, show active TUI chords in palette hints, and expose `<leader>` / `Alt+` fallbacks (`Alt+d` add-next, `Alt+k d` skip-next, `Alt+u` pop-last-cursor, `Alt+l` split-lines).

## Alternatives Considered

### Alternative A: Full Sublime Parity Track (or Hybrid) in `v0.1.0`

* **Pros:** Delivers hot-exit, macros, bookmarks, `.sublime-*` importers, `<100 ms` cold start, and `>=100 MB` streaming immediately.
* **Cons:** Expands the `v0.1.0` critical path across a `34`-crate freeze before `0.1.0-alpha.1` ships.
* **Reason for Rejection:** Rejected by author: `v0.1.0` already freezes `34` crates at `0.0.1`; deferring those six items protects the `0.1.0-alpha.1` critical path.

### Alternative B: Multi-Select Split Tabs Inside `EditorGroup`

* **Pros:** Matches Sublime's tab-bar multi-selection gesture for temporary side-by-side views.
* **Cons:** Duplicates `EditorGrid` (`FF-148`) and introduces a second split-pane model across `PartViewHost`, `RovingTabIndex`, `AccessKit`, and `80x24` `srx-tui`.
* **Reason for Rejection:** Rejected by author: duplicates `EditorGrid` (`FF-148`) and adds a second split-pane model across desktop and terminal surfaces.

### Alternative C: Virtual `Find-in-Files` Result Buffer (Read-Only or Writable)

* **Pros:** Lets users treat cross-file search output as a text buffer with folding and selection.
* **Cons:** Duplicates a keyboard-navigable Search Results panel over `WorkspaceSearchReport` (`FF-043` / `FF-148`). A writable multibuffer creates multi-file partial-write races against Git worktrees and `FileTurnCheckpoint`.
* **Reason for Rejection:** Rejected by author: duplicates the Search Results panel over `WorkspaceSearchReport`, and writable multibuffers introduce partial-write races with Git worktrees and `FileTurnCheckpoint`.

### Alternative D: Dedicated 35th Crate (`srx-sublime` or `srx-macros`)

* **Pros:** Isolates Sublime-specific code inside one package boundary.
* **Cons:** Violates the `34`-crate `v0.1.0` (`44`-crate total) freeze and fragments shared editor state.
* **Reason for Rejection:** Rejected by author: violates the `34`-crate `v0.1.0` (`44`-crate total) freeze in `features/freeze.md` and `design/roadmap.md`.

### Alternative E: `onig` / `onig_sys` or Backtracking Regex (`fancy-regex`)

* **Pros:** Supports lookarounds and backreferences found in legacy Sublime regex expressions.
* **Cons:** Pulls C Oniguruma (`onig` / `onig_sys`) or risks catastrophic ReDoS stalls on multi-megabyte buffers.
* **Reason for Rejection:** Rejected by author: `deny.toml:84-85` bans `onig` and `onig_sys`, and backtracking regex risks catastrophic ReDoS stalls on multi-megabyte buffers.

### Alternative F: `memmap2` Memory-Mapped Large Files

* **Pros:** Avoids upfront heap reads when opening large files.
* **Cons:** Requires `unsafe` code and causes `SIGBUS` crashes when an external process truncates a mapped file.
* **Reason for Rejection:** Rejected by author: violates `#![forbid(unsafe_code)]` in `srx-editor` and introduces `SIGBUS` crash risk on external file truncation.

### Alternative G: Embedded Python `3.8` / RustPython / Lua and `.sublime-build` Execution

* **Pros:** Increases compatibility with legacy Package Control extensions and `.sublime-build` files.
* **Cons:** Introduces unsandboxed scripting, GIL or runtime bloat, and arbitrary shell execution from untrusted repositories.
* **Reason for Rejection:** Rejected by author: unsandboxed scripting and arbitrary repo shell execution violate Sharbh's fail-closed security posture (`features/freeze.md` Section 12, `FF-152`).

### Alternative H: Bare Positional File Arguments on Top-Level `srx`

* **Pros:** Saves one word compared with `srx edit <file>`.
* **Cons:** Collides with `srx`'s 30+ subcommands and turns CLI typos into silent empty buffers.
* **Reason for Rejection:** Rejected by author: collides with `srx`'s 30+ subcommands and turns CLI typos into silent empty buffers; `srx edit` stays unambiguous.

### Alternative I: Fourth `KeymapMode::Sublime` Variant or Replacing `Cmd+I` in Default `Cua`

* **Pros:** Uses one `keymap = "sublime"` setting or matches Sublime's default `Cmd+I` Incremental Find binding.
* **Cons:** A fourth enum variant forces exhaustive match churn and duplicates `Cua` bindings. Overriding `Cmd+I` in default `Cua` breaks `FF-139` Inline Command.
* **Reason for Rejection:** Rejected by author: adding a fourth enum variant forces exhaustive match churn and `Cua` binding duplication, while overriding `Cmd+I` in default `Cua` breaks `FF-139` Inline Command.

### Alternative J: Cap `srx-tui` at `8 MiB` or Proxy Buffers Through `srxd`

* **Pros:** Keeps `srx-tui` RSS lower while large files remain open.
* **Cons:** An `8 MiB` cap breaks Desktop-to-TUI edit parity. Proxying buffers through `srxd` breaches `srxd`'s `<50 MiB` budget and adds IPC latency to every TUI keystroke.
* **Reason for Rejection:** Rejected by author: an `8 MiB` cap breaks Desktop-to-TUI edit parity, while proxying buffers through `srxd` breaches `srxd`'s `<50 MiB` budget and adds IPC latency to every TUI keystroke.

### Alternative K: Fold Items into Existing `FF-*` Rows Without Dedicated IDs

* **Pros:** Keeps `features/freeze.md` at `FF-174` with fewer cross-doc count edits.
* **Cons:** Mixes Sublime core delta acceptance checks into broad RSCode and Zed parity rows.
* **Reason for Rejection:** Rejected by author: obscures per-capability acceptance and `VER-SURF-*` traceability for the Sublime core delta.

### Alternative L: Store Future Hot-Exit Buffers in `ui-state.v1.json` or `srx-kernel.db`

* **Pros:** Reuses existing persistence files without introducing a new directory.
* **Cons:** Exceeds `ui-state.v1.json`'s `1 MiB` geometry cap and `deny_unknown_fields`, and bloats `srxd`'s SQLite WAL with dirty text blobs.
* **Reason for Rejection:** Rejected by author: violates `ui-state.v1.json`'s `1 MiB` geometry cap and `deny_unknown_fields`, and bloats `srxd`'s WAL; reserved for `0600` per-profile delta journals in `v0.2.0`.

---

## Non-Functional Requirements

* **Security and Privacy:** Keep `client.sock` absent from `SandboxTier 1/2`. Enforce `ActorPrincipal::HumanExplicitCli` versus `ActorPrincipal::AgentOrScan` separation under `specs/sandbox.md` Invariant 3c. Probe file targets with `O_NOFOLLOW`. Preserve `LinearSecretMatcher` checks on saves. Centralize `is_sensitive_search_path` inside `srx-editor::search` so `srx-ui` and `srx-tui` share one fail-closed filter.
* **Performance and Latency:** Meet `FF-067` gates (`<8 ms` scroll, `<16 ms` `50k`-line type/echo, `<150 ms` `100k`-file quick-open, and `0` extra `PartView` redraws). Maintain `<250 MB` GPU base RSS and `<30 MB` base idle TUI RSS. Enforce `4 MiB` and `50_000`-line decoration guards, `10 MiB` `regex` compile and DFA limits, and `MAX_UNDO_BYTES = 16 MiB` accounting that includes cursor vectors.
* **Rollout and Rollback:** Default `keymap_preset` to `Default` (`Cua`) so zero existing user bindings shift without opt-in. Fall back to `Default` when a config holds an unknown preset value. Keep `srx-proto` opcodes `0x0080`–`0x0083` additive and `N-1` compatible. Fall back inline to `srx-tui` when GUI display or `srxd` is unavailable for `srx edit -w`.

---

### Additional Resources

* [Feature Freeze](../features/freeze.md)
* [Editor Spec](../features/editor.md)
* [Surfaces Spec](../specs/surfaces.md)
* [Kernel Spec](../specs/kernel.md)
* [Sandbox Spec](../specs/sandbox.md)
* [Buffer ADR](../adr/0004-buffer.md)
* [Release Roadmap](./roadmap.md)
* [Sublime Text Dossier](../dossiers/sublime-text/README.md)

### Future Improvements

* **Hot-exit unsaved session snapshots (`v0.2.0`):** Store `0600` per-profile delta journals under `$XDG_STATE_HOME/srx/hot-exit/<profile_hash>/` with `base_blake3` conflict banners, excluding sensitive paths.
* **Declarative command macros (`v0.2.0`):** Add a closed pure-edit macro format unified with Vim register recording.
* **Persistent bookmarks and full soft undo (`v0.2.0`):** Track edit-shifting bookmark anchors and interleaved cursor-navigation history beyond `pop_last_cursor`.
* **Passive `.sublime-*` importers (`v0.2.0`):** Add user-triggered one-way importers for `.sublime-keymap`, `.sublime-snippet`, `.sublime-color-scheme`, and `.sublime-project` outside `wasm32` core (or inside a `srx-wasm` plugin).
* **`<100 ms` local-first cold start (`v0.2.0`):** Paint the first local frame before `srxd` attach using cached GPU shaders and deferred font hashing.
* **`>=100 MB` safe paged streaming (`v0.2.0`):** Implement `#![forbid(unsafe_code)]` positional page windows behind `TextBuffer` per `adr/0004-buffer.md`.

## Detailed Implementation Plan

### Target Files to Create/Modify

#### 1. `Cargo.toml` (Modify)

* **Type / Scope:** Workspace Manifest
* **Proposed Changes:** Add `regex = { version = "1", default-features = false, features = ["std", "perf", "unicode-perl", "unicode-case"] }` (`MIT OR Apache-2.0`, linear-time, `wasm32`-clean) under `[workspace.dependencies]` so `srx-editor` gains linear-time regex support without `onig`.

#### 2. `crates/srx-editor/Cargo.toml` (Modify)

* **Type / Scope:** Crate Manifest
* **Proposed Changes:** Add `aho-corasick.workspace = true` and `regex.workspace = true` under `[dependencies]` (keeping `srx-editor` `wasm32`-clean and zero `unsafe`) for windowed literal and regex search.

#### 3. `crates/srx-editor/src/buffer.rs` (Modify)

* **Type / Scope:** Editor Core (`FF-175`)
* **Proposed Changes:** Add `last_added_index: usize` to `MultiCursorState` and preserve it across `normalize()`. Add `BufferError::CursorLimitExceeded { requested: usize, limit: usize }` to replace silent truncation above `DEFAULT_MULTI_CURSOR_LIMIT` (configurable up to `4_096`). Add pure batch reducers `add_next_match`, `skip_next_match`, `select_all_matches`, `split_selection_into_lines`, `pop_last_cursor`, and `apply_multi_cursor_paste(segments: &[String])`. Add unit tests and `proptest` invariants.

#### 4. `crates/srx-editor/src/editing.rs` (Modify)

* **Type / Scope:** Search and Replace (`FF-177`)
* **Proposed Changes:** Add `use_regex: bool` to `BufferFindOptions` and introduce `FindError { InvalidRegex, UnsupportedSyntax, CompileLimitExceeded }`. Replace `find_in_buffer`'s full-buffer `slice_utf8` and `Vec<char>` allocation with line- and chunk-windowed `aho-corasick` and `regex` scanning (`size_limit = 10 MiB`, `dfa_size_limit = 10 MiB`). Add `replace_all_in_buffer` supporting `$0`, `$1`, and `${name}` capture expansion plus `preserve_case_replace` without truncating at `MAX_BUFFER_FIND_MATCHES = 50_000`.

#### 5. `crates/srx-editor/src/history.rs` (Modify)

* **Type / Scope:** Undo Accounting (`FF-177`)
* **Proposed Changes:** Update `UndoRedoStack::byte_footprint` to sum `cursors_before` and `cursors_after` vector bytes alongside edit bytes. Add `BufferError::UndoBudgetExceeded` and enforce `MAX_UNDO_BYTES = 16 MiB` even when `undo.len() == 1` so oversized Replace-All transactions never pin RAM.

#### 6. `crates/srx-editor/src/search.rs` (Modify)

* **Type / Scope:** Shared Search Security Filter (`FF-176`, `FF-177`)
* **Proposed Changes:** Centralize `is_sensitive_search_path` and BiDi/control-character path checks inside `srx-editor::search` so `srx-ui`, `srx-tui`, and `WorkspaceSearch` enforce one fail-closed filter. Replace `search_buffer`'s full-buffer `slice_utf8` with chunked scanning.

#### 7. `crates/srx-editor/src/modal.rs` (Modify)

* **Type / Scope:** Compound Query Types (`FF-176`)
* **Proposed Changes:** Add `CompoundGotoQuery { file_query: Option<String>, suffix: Option<GotoSuffix> }` with `GotoSuffix { Symbol(String), LineCol { line: u64, col: Option<u64> }, Word(String) }`. Keep `GotoQuery` backward-compatible by delegating to the compound parser.

#### 8. `crates/srx-editor/src/lib.rs` (Modify)

* **Type / Scope:** Crate Re-Exports
* **Proposed Changes:** Re-export the new multi-cursor reducers, `FindError`, `replace_all_in_buffer`, `CompoundGotoQuery`, `GotoSuffix`, and `is_sensitive_search_path`.

#### 9. `crates/srx-kit/src/overlay.rs` (Modify)

* **Type / Scope:** Keymap Preset and Chords (`FF-178`)
* **Proposed Changes:** Add `KeymapPreset { Default, Sublime }`, `PendingChord { prefix: Option<String> }`, and `ResolveOutcome { Command(&str), PendingPrefix(&str), Unmatched }` in `KeybindingResolver`. Enforce precedence `Base CUA < Preset (Sublime) < User Overrides` scoped strictly to `KeymapMode::Cua`, preserving `FF-139` `Cmd+I` in default `Cua` and binding `Cmd+K` prefix chords in `Sublime`.

#### 10. `crates/srx-kit/src/workbench.rs` (Modify)

* **Type / Scope:** Compound Quick Open (`FF-176`)
* **Proposed Changes:** Add `CompoundQuickAccessQuery` and `QuickAccessSuffix { DocSymbol(String), LineCol { line: u64, col: Option<u64> }, FileWord(String) }`. Implement exact-path probing, Windows `[A-Za-z]:` drive protection, `##word` active-file word search, bare `#` preserved as `WorkspaceSymbol` in default `Cua`, and `file@symbol` / `file:line[:col]` / `file#word` parsing.

#### 11. `crates/srx-kit/src/lib.rs` (Modify)

* **Type / Scope:** Crate Re-Exports
* **Proposed Changes:** Re-export `KeymapPreset`, `PendingChord`, `ResolveOutcome`, `CompoundQuickAccessQuery`, and `QuickAccessSuffix`.

#### 12. `crates/srx-proto/src/ids.rs` (Modify)

* **Type / Scope:** Protocol Identifiers (`FF-178`)
* **Proposed Changes:** Add fixed-width `WaitHandleId([u8; 16])` with `serde` and display formatting.

#### 13. `crates/srx-proto/src/daemon_rpc.rs` (Modify)

* **Type / Scope:** Wait-Handle RPC Contract (`FF-178`)
* **Proposed Changes:** Reserve opcodes `0x0080` (`CMD_EDITOR_OPEN`), `0x0081` (`CMD_EDITOR_WAIT_EVENT`), `0x0082` (`CMD_EDITOR_WAIT_CANCEL`), and `0x0083` (`CMD_EDITOR_SURFACE_READY`). Add `#[serde(deny_unknown_fields)]` payloads `OpenTarget`, `DiffPair`, `OpenEditorReq`, `WaitOutcome`, `WaitEvent`, `WaitCancelReq`, and `SurfaceReadyReq`.

#### 14. `crates/srx-proto/src/lib.rs` (Modify)

* **Type / Scope:** Crate Re-Exports
* **Proposed Changes:** Re-export `WaitHandleId` and the `0x0080`–`0x0083` RPC constants and payload structs.

#### 15. `crates/srx-policy/src/paths.rs` (Modify)

* **Type / Scope:** Invariant 3c Principal Separation (`FF-178`)
* **Proposed Changes:** Add `ActorPrincipal { HumanExplicitCli, AgentOrScan }` and `is_allowlisted_human_git_edit_path` covering transient Git message files (`.git/COMMIT_EDITMSG`, `.git/MERGE_MSG`, `.git/TAG_EDITMSG`, `.git/SQUASH_MSG`, `.git/rebase-merge/git-rebase-todo`, `.git/addp-hunk-edit.diff`). Keep `.git/hooks/**`, `.git/config`, and all `AgentOrScan` writes denied.

#### 16. `crates/srxd/src/server.rs` (Modify)

* **Type / Scope:** Daemon Wait-Handle Broker (`FF-178`)
* **Proposed Changes:** Dispatch `CMD_EDITOR_OPEN`, `CMD_EDITOR_WAIT_EVENT`, `CMD_EDITOR_WAIT_CANCEL`, and `CMD_EDITOR_SURFACE_READY`. Track active wait handles keyed by `WaitHandleId` and owning surface socket. Emit `WaitOutcome::SurfaceDisconnected` immediately on surface EOF or crash. Confirm `client.sock` stays excluded from `SandboxTier 1/2`.

#### 17. `crates/srx-ui/src/workspace.rs` (Modify)

* **Type / Scope:** `20 MiB` Cap, `100k` Quick Open Arena, and Human Write Lease (`FF-176`, `FF-177`, `FF-178`)
* **Proposed Changes:** Raise `MAX_EDITOR_FILE_BYTES` from `512 KiB` to `20 MiB`. Remove `EditorDocument::original_bytes` in favor of `expected_blake3: [u8; 32]` checked via `detect_save_conflict` with chunked saves. Add an incremental `100_000`-path Quick Open arena backed by `EventCoalescer` and bounded top-K `score_fuzzy` ranking. Wire `srx_editor::is_sensitive_search_path` and `srx_policy::paths::ActorPrincipal::HumanExplicitCli` for interactive human saves.

#### 18. `crates/srx-ui/src/ide.rs` (Modify)

* **Type / Scope:** Large-File Decoration Guard and Multi-Cursor Actions (`FF-175`, `FF-177`)
* **Proposed Changes:** Add `LARGE_DECORATION_THRESHOLD_BYTES = 4 MiB` and `LARGE_DECORATION_THRESHOLD_LINES = 50_000` guarding `after_buffer_change` (skipping whole-file folds, line diff, bracket scans, and full `FenwickHeightIndex` rebuilds above either threshold). Wire multi-cursor reducers, regex `find`/`replace_all`, and `UndoBudgetExceeded` / `CursorLimitExceeded` surfaces into `IdeBufferSession`.

#### 19. `crates/srx-ui/src/shell.rs` (Modify)

* **Type / Scope:** Workbench Controller Exposure (`FF-178`)
* **Proposed Changes:** Expose `IdeWorkbenchController` methods plus active `KeymapPreset` and `PendingChord` state to `SharbhDesktopView` and `daemon.rs` open/diff/wait handlers.

#### 20. `crates/srx-ui/src/gpui_app.rs` (Modify)

* **Type / Scope:** GPUI Multi-Buffer Wiring (`FF-175`, `FF-176`, `FF-178`)
* **Proposed Changes:** Wire `SharbhDesktopView` to render `IdeWorkbenchController` (`EditorGrid` tabs, multi-cursor carets, inline regex diagnostic, `Large File` status pill, navigable Search Results panel over `WorkspaceSearchReport`, and compound Quick Open) instead of single-document `WorkspaceWorkbenchState`.

#### 21. `crates/srx-ui/src/daemon.rs` and `crates/srx-ui/src/main.rs` (Modify)

* **Type / Scope:** UI Open/Wait Handshake (`FF-178`)
* **Proposed Changes:** Accept `--wait-id`, `--diff`, and target paths on `srx-ui` startup. Handle `CMD_EDITOR_OPEN` push events from `srxd` and emit `CMD_EDITOR_SURFACE_READY` and `CMD_EDITOR_WAIT_EVENT` (`ClosedClean` / `Aborted`) when waited tabs close.

#### 22. `crates/srx-tui/src/editor.rs` (Create)

* **Type / Scope:** Editable TUI Editor Module (`FF-175`, `FF-177`, `FF-178`)
* **Proposed Changes:** Implement `TuiEditorState` backed by `srx-editor` (`RopeBuffer`, `MultiCursorState`, `UndoRedoStack`, `BufferFindOptions`, `20 MiB` cap, `4 MiB` decoration guard) and `srx-kit` (`CompoundQuickAccessQuery`, `KeybindingResolver` with `PendingChord`).

#### 23. `crates/srx-tui/src/app.rs`, `crates/srx-tui/src/render.rs`, `crates/srx-tui/src/runtime.rs`, `crates/srx-tui/src/workspace.rs`, and `crates/srx-tui/src/lib.rs` (Modify)

* **Type / Scope:** TUI Pane Integration and KKP Fallbacks (`FF-175`, `FF-176`, `FF-178`)
* **Proposed Changes:** Add `TuiPane::Editor`. Render the primary hardware cursor, styled secondary cursors, and inline regex or cursor-limit notices. Negotiate Kitty `CSI ? u` in `runtime.rs` with `<leader>` and `Alt+` fallbacks (never binding raw `0x09` to `FF-139`). Raise `MAX_TUI_FILE_BYTES` to `20 MiB` and remove `text.lines().collect()` in `workspace.rs`.

#### 24. `crates/srx/src/edit.rs` (Create), `crates/srx/src/main.rs`, and `crates/srx/src/client.rs` (Modify)

* **Type / Scope:** `srx edit` CLI (`FF-178`)
* **Proposed Changes:** Add `Commands::Edit` (`--wait` / `-w`, `--diff <left> <right>`, `--tui`, `targets`), composing cleanly with `FF-165`. Implement exact-path-first `file[:line[:col]]` parsing preserving Windows `[A-Za-z]:` drive letters. Reject `--wait` on directories and reject non-regular `--diff` paths. Implement the `srxd` `CMD_EDITOR_OPEN` + `WaitHandleId` blocking loop with `SIGINT` sending `CMD_EDITOR_WAIT_CANCEL` (exit `130`), and inline `srx-tui` fallback on headless SSH.

#### 25. `crates/srx-drive/src/gates.rs` and `crates/srx-drive/src/workloads.rs` (Modify)

* **Type / Scope:** Verification and Benchmark Gates (`FF-067`, `FF-175`–`FF-178`)
* **Proposed Changes:** Add `VER-SURF-69` through `VER-SURF-74` verifying `100k`-file compound Quick Open (`<150 ms`), `20 MiB` file edit and regex Replace-All latency and memory bounds, `srx edit -w` crash wakeup, legacy-terminal `0x09`/`Tab` isolation, and Invariant 3c confused-deputy denial.

#### 26. Documentation and Specifications (Modify)

* **Type / Scope:** Freeze Ledger, Feature Specs, Normative Specs, Roadmap, and Dossier
* **Proposed Changes:**
  * `features/freeze.md` — Add `FF-175`–`FF-178` following `FF-174` and extend Section `12` with explicit bans (Python `3.8`, `.sublime-build`, multi-select split tabs, virtual Find-in-Files buffer).
  * `features/README.md` — Update freeze ID range summary to `FF-001`–`FF-178`.
  * `features/editor.md` — Document core multi-cursor operations, compound `Goto Anything`, linear-time regex, `keymap_preset = "sublime"`, `srx edit`, and the uniform `20 MiB` cap.
  * `specs/surfaces.md` — Add normative contracts for `FF-175`–`FF-178`, `KeymapPreset`, `PendingChord`, `CompoundQuickAccessQuery`, `TuiPane::Editor`, `INV-SURF-26+`, and `VER-SURF-69+`.
  * `specs/kernel.md` — Document opcodes `0x0080`–`0x0083` and wait-handle crash-wakeup lifecycle (plus a `v0.2.0` note reserving `$XDG_STATE_HOME/srx/hot-exit/`).
  * `specs/sandbox.md` — Document Invariant 3c `ActorPrincipal::HumanExplicitCli` separation and `client.sock` exclusion from `SandboxTier 1/2`.
  * `design/roadmap.md` — Update Checkpoint `0G` bullets with `FF-175`–`FF-178`.
  * `dossiers/sublime-text/README.md` — Replace stale `FF-EDT-001` with `FF-041` and `FF-175`–`FF-178`.

### Verification Plan

* **Compilation and `wasm32` Purity:** `cargo check --workspace --all-targets` and `cargo check -p srx-editor -p srx-kit --target wasm32-unknown-unknown --no-default-features`
* **Unit and Property Tests:** `cargo test -p srx-editor -p srx-kit -p srx-proto -p srx-policy -p srxd -p srx-ui -p srx-tui -p srx` covering multi-cursor `proptest` invariants, `CursorLimitExceeded`, linear-time regex capture replacement and lookaround diagnostics, `UndoRedoStack` cursor bytes and `UndoBudgetExceeded`, compound `Goto Anything` edge cases (`C:\...`, `@scope/pkg`), `PendingChord` and `FF-139` CUA preservation, legacy TUI `0x09` isolation, and Invariant 3c human versus agent enforcement.
* **Static Analysis and License Gates:** `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check` (confirming zero `onig`/`onig_sys` and allowlisted `regex`), and `cargo fmt --check`
* **E2E, Performance, and Fault Gates (`srx-drive`):** `cargo test -p srx-drive` running `VER-SURF-69` through `VER-SURF-74` (`100k`-file Quick Open `<150 ms`, `20 MiB` open/edit/regex Replace-All without stalls or RSS blowout, `srx edit -w` crash-wakeup exit code != `0`, and headless SSH inline `srx-tui` open).
* **Documentation and Freeze Sync:** `cargo xtask docs sync && cargo xtask docs check`

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | `adopt` | [editor](../research/editor.md) | Ropes ground `srx-editor` text buffers and chunked search up to `20 MiB`. |
| [`10.1145/3359061.3361085`](https://doi.org/10.1145/3359061.3361085) | `adopt` | [editor](../research/editor.md) | Incremental GLR parsing motivates viewport-guarded decoration thresholds. |
| [`10.1017/s0956796820000088`](https://doi.org/10.1017/s0956796820000088) | `adopt` | [editor](../research/editor.md) | Dependency invalidation guides `IdeBufferSession` incremental updates. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Response-time thresholds anchor `FF-067` `<150 ms` `100k`-file Quick Open. |

---

*Drafted with EGM*

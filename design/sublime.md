# Sharbh v0.1.0 Sublime Text Full Multi-Surface Parity

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Feature Freeze](../features/freeze.md) | [Editor Spec](../features/editor.md) | [Settings Design](./settings.md) | [Surfaces Spec](../specs/surfaces.md) | [Kernel Spec](../specs/kernel.md) | [Protocol Spec](../specs/proto.md) | [Sandbox Spec](../specs/sandbox.md) | [Buffer ADR](../adr/0004-buffer.md) | [License ADR](../adr/0019-licensing.md) | [Release Roadmap](./roadmap.md) | [Portal Design](./portal.md) | [Editor Research](../research/editor.md) | [Sublime Text Dossier](../dossiers/sublime-text/README.md)

---

## Overview

This document specifies Sublime Text parity for Sharbh `v0.1.0`. The repository version stays at `0.0.1` until release readiness passes.

Sharbh ships six native surfaces: Desktop GUI (`srx-ui`), SSH TUI (`srx-tui`), Web (`srx-web`), Mobile (`srx-mobile`), CLI (`srx`), and TV (`srx-kit::tv`, `--kiosk-tv`). It also ships the standalone static Website (`srx-site`). All runtime changes stay inside the `38` `v0.1.0` crates across Checkpoints `0A`–`0J` (`44` runtime crates total through `v0.4.0`: `38 + 3 + 0 + 3`). `srx-site` is an excluded standalone tooling crate outside the `44`-crate runtime count.

Rank 1 (hard security and license) boundaries stay active. Core code uses sole `Apache-2.0` (`ADR-0019`). Sharbh excludes embedded Python `3.8`, `onig` regex, `unsafe` memory maps, and `.sublime-build` execution. `srx-web` forbids browser storage (`FF-185`). `srx-mobile` keeps the frozen 8-symbol C-ABI in `srx_mobile.h` (`FF-186`).

---

## The Problem

1. **Split editor state:** Desktop splits edits across two incompatible models. `WorkspaceWorkbenchState` stores `EditorDocument` (branching `UndoTree`, Vim/Helix `DefaultModalEngine`, and `tree-sitter` `TokenStore`). `IdeBufferSession` stores a linear undo stack without modal keys or syntax tokens.
2. **Duplicate copies and low file limits:** Current buffers cap files low and duplicate text for search, conflict checks, secret scans, and modal commands. Decorations recompute across the whole file on each keystroke.
3. **Missing workflows and views:** Sharbh lacks multi-select split tabs, `Distraction-Free Mode`, `Minimap`, live `Goto Anything` preview, declarative macros, bookmarks, read-only large-file inspection, and passive JSON/JSONC Sublime importers.
4. **CLI, chord, and path-policy gaps:** The existing open CLI lacks exact-path probes, wait-mode pipes, and cross-OS surface selection. Protected-path rules lack a closed transient Git leaf list, linked-worktree back-pointer checks, and unified surface delegation.
5. **Website gaps:** The static site lacks a dedicated Sublime parity page and migration guide. Existing `/downloads/`, `/benchmarks/`, and `/docs/` routes need editor parity content.

---

## Goals

* **`FF-175` — Core editing, regex, and safe large-file view (`srx-editor`):**
  * Converge `EditorDocument` and `IdeBufferSession` into one `wasm32`-clean `EditorSession`.
  * Keep mutable `TextBuffer` on `ropey` (`ADR-0004`) and remove duplicate full-file copies.
  * Add a read-only positional window pager for `>= 100 MiB` files with staleness checks.
  * Add linear-time regex search and replace with Unicode case fold and capture transforms.
  * Add bounded `UndoTree`, soft undo, bookmarks, declarative macros, and multi-cursor operations.
  * Expose `CompoundGotoQuery` and navigable `Find in Files` with preview-and-confirm Replace in Files.
* **`FF-176` — Views, settings, hot-exit, cold start, and JSON importers (`srx-kit`, `srx-ui`, `srx-tui`):**
  * Reuse `MultiBuffer`, `SettingsSearchModel`, and `workspace_layout` for split tabs, settings, and keybindings.
  * Add `Distraction-Free Mode`, `Minimap`, live `Goto Anything` preview, and `KeymapPreset::Sublime`.
  * Add single-writer, profile-scoped delta hot-exit with secret scans across all dirty buffers.
  * Target `< 100 ms` warm-shader native-GPU cold start with `system-native` first paint.
  * Add passive one-way JSON/JSONC importers for `.sublime-keymap`, `.sublime-project`, and `.sublime-macro`.
* **`FF-177` — CLI, policy, daemon broker, Web, and Mobile (`srx`, `srx-policy`, `srx-proto`, `srxd`, `srx-web`, `srx-mobile`):**
  * Unify `srx edit` and top-level open targets with a passed OS wait pipe through `srxd`.
  * Keep `srxd` strictly as a stateless wait-handle broker (`specs/kernel.md`).
  * Centralize protected-path policy and closed Git leaf allowlists in `srx-policy`.
  * Separate `srx-web` static `0 B JS` chrome from the `wasm32` interactive editor island.
  * Keep `srx-mobile` as a thin `srx-proto` frame client behind the frozen 8-symbol C-ABI.
* **`FF-178` — Public website content (`srx-site`, offline receipts from `srx-drive`):**
  * Publish static `0 B JS` `/editor/` and `/migrate/sublime/` routes.
  * Extend existing `/downloads/` (`SHA256SUMS` and `SSHSIG`), `/benchmarks/` (`Unmeasured` default), `/docs/features/editor/`, and `/docs/guides/sublime/`.
  * Ship `/learn/play/editor/` as a zero-JS HTML/CSS drill on both website targets.

---

## Non-Goals

* **No Python or Package Control:** Exclude embedded Python `3.8`, plugin hosts, and Package Control registries.
* **No `onig` or lookaround regex:** Reject backtracking engines, lookarounds, and backreferences with explicit errors.
* **No `unsafe` memory maps:** Never map user files with `memmap2` or `unsafe` pointers.
* **No mutable `>= 100 MiB` piece table in `v0.1.0`:** Defer mutable streaming edits above the editable cap to a `v0.2.0` `ADR-0004` amendment.
* **No XML or CSS Sublime importers in `v0.1.0`:** Defer `.sublime-snippet` and `.sublime-color-scheme` parsers to `v0.2.0` (`FF-171`).
* **No `.sublime-build` execution:** Never translate or execute external build commands automatically.
* **No browser storage in `srx-web`:** Forbid `localStorage`, `sessionStorage`, `IndexedDB`, `ServiceWorker`, and cookies (`FF-185`).
* **No C-ABI expansion in `srx-mobile`:** Keep exactly eight exported C symbols (`FF-186`).
* **No `srx-site` editor WASM bundle:** Link live browser editing from `/editor/` to `app.sharbh.dev` (`srx-web`).
* **No mobile macro recording:** Support macro playback only on `srx-mobile` in `v0.1.0`.
* **No `srx-kernel.db` or `ui-state.v1.json` schema changes:** Store hot-exit journals outside both files.
* **No license key or telemetry nag (`FF-042`):** Ship core parity free under `Apache-2.0`.

---

## Critical User Journeys

* **CUJ 1 — Multi-cursor refactor (Desktop and TUI):**
  1. The user opens a file under default `Cua` keybindings.
  2. The user presses `Primary+D` repeatedly, skips one match with `Primary+K Primary+D`, and undoes the last selection with `Primary+U`.
  3. The user edits all selections, runs `split_selection_into_lines`, and reindents.
  4. When cursor count exceeds the limit, the editor rejects the expansion with a clear error.
* **CUJ 2 — Compound `Goto Anything` and `Find in Files` (Desktop and TUI):**
  1. The user opens `Goto Anything` and enters `file@symbol`, `file:line:col`, `@symbol`, `:line`, `file#word`, or `##word`.
  2. The viewport shows a live ephemeral preview without a dirty mark. `Esc` restores the prior view.
  3. The user runs `Find in Files` with per-file folds, navigates hits with `F4`, sees stale-line badges after disk edits, and previews before Replace in Files.
* **CUJ 3 — Safe `>= 100 MiB` inspection (Desktop and TUI):**
  1. The user opens a `120 MiB` log file.
  2. Sharbh enters read-only `LargeFileMode` under a bounded page cache without a full-file copy.
  3. The user runs a linear-time regex search across the file with streaming results.
  4. If an external process truncates the file, the next page fault shows a conflict banner and halts stale reads.
* **CUJ 4 — `GIT_EDITOR` wait workflow (CLI and Desktop):**
  1. Git runs `srx edit -w` on a linked-worktree `COMMIT_EDITMSG`.
  2. The CLI validates the regular leaf file and worktree `gitdir:` back-pointer, then passes an OS wait pipe through `srxd`.
  3. Auto-save, format-on-save, and hot-exit stay off on transient Git buffers.
  4. Explicit user save writes the file and records an audit event. Close returns exit code `0`; crash returns non-zero.
* **CUJ 5 — Sublime switcher setup (Desktop and TUI):**
  1. The user enables `KeymapPreset::Sublime` in `UserGlobal` settings (`TrustedRepoHead` cannot override it).
  2. The user runs the passive importer on `.sublime-keymap`, `.sublime-project`, and `.sublime-macro`.
  3. Unsupported commands and unsafe overrides stay quarantined in an import report.
  4. The user presses `Primary+I` for Incremental Find (`FF-139` moves to `Primary+Shift+I`).
  5. After a crash, restart recovers clean dirty drafts from single-writer hot-exit journals without secret leaks.
* **CUJ 6 — Web, Mobile, TV, and Website surfaces:**
  1. On `srx-web`, static chrome serves `0 B JS` while `/editor` mounts the `wasm32` editor island against the native `WebServer`.
  2. The user reconnects after tab reload and recovers host-side hot-exit drafts without browser storage.
  3. On `srx-mobile`, the thin client sends typed editor requests over the frozen 8-symbol C-ABI. Drafts above `64 KiB` fail closed.
  4. TV (`--kiosk-tv`) stays strictly read-only.
  5. `srx-site` serves static `0 B JS` `/editor/`, `/migrate/sublime/`, extended `/downloads/` and `/benchmarks/`, and the zero-JS `/learn/play/editor/` drill.

---

## Technical Plan (Architecture)

### Frozen `FF-175`–`FF-178` Partition

`FF-175`–`FF-178` stay inside the `38` `v0.1.0` runtime crates (`44` runtime crates total through `v0.4.0`), plus excluded standalone `srx-site`.

| Freeze ID | Scope | Primary Crates | Extends Existing Freeze IDs |
| :--- | :--- | :--- | :--- |
| `FF-175` | Converged `EditorSession`, `ropey` cleanup, read-only `>= 100 MiB` pager, regex, macros, bookmarks, `MultiBuffer` search/replace | `srx-editor` | `FF-075`, `FF-145`, `FF-155`, `FF-156`, `FF-159` |
| `FF-176` | Views, split tabs, settings/keybinding editors, `KeymapPreset::Sublime`, single-writer hot-exit, cold start, JSON/JSONC Sublime importers | `srx-kit`, `srx-ui`, `srx-tui` | `FF-075`, `FF-139`, `FF-146`–`FF-150` |
| `FF-177` | Passed OS wait pipe, `srx edit`, `srx-policy` consolidation, `srx-web` island split, thin `srx-mobile` frames | `srx`, `srx-policy`, `srx-proto`, `srxd`, `srx-web`, `srx-mobile` | `FF-106`, `FF-165`, `FF-185`, `FF-186`, `FF-187` |
| `FF-178` | Static `/editor/`, `/migrate/sublime/`, extended `/downloads/` and `/benchmarks/`, zero-JS `/learn/play/editor/` drill | `srx-site` (excluded standalone), `srx-drive` (offline CI receipts) | `FF-067` |

### System Topology

```mermaid
flowchart LR
    Cli["srx CLI (open_cli, edit)"] <-->|"OS wait pipe (OwnedIpcHandle)"| Daemon["srxd (Wait Broker Only)"]
    Daemon <-->|"IPC Dispatch"| Ui["srx-ui (Desktop, Single-Writer Hot-Exit)"]
    Ui --> Kit["srx-kit (Views, Settings, Layout, Importers)"]
    Tui["srx-tui (SSH TUI, Single-Writer Hot-Exit)"] --> Kit
    Kit --> Ed["srx-editor (wasm32-clean Core)"]
    WebSrv["srx-web WebServer (Host Hot-Exit)"] --> Kit
    WebSrv <-->|"WebTransport / WebSocket"| Web["srx-web Browser Island (wasm32, FF-185)"]
    Web --> Ed
    Idx["srx-index (100k Search)"] --> Ed
    Ui --> Idx
    Tui --> Idx
    WebSrv --> Idx
    WebSrv <-->|"srx-relay (iroh E2EE / blind-TLS)"| Mob["srx-mobile (Thin C-ABI Client, FF-186)"]
    Policy["srx-policy (Paths, Allowlist, Secrets)"] --> Cli
    Policy --> Daemon
    Policy --> Ui
    Policy --> Tui
    Policy --> WebSrv
    Site["srx-site (Standalone 0 B JS SSG)"] -.->|"Consumes static signed CI receipts"| Bench["srx-drive (VER-SURF)"]
    Site -.->|"Links live editor"| Web
```

### `FF-175`: Headless Core and Large-File Read-Only Pager

* `srx-editor` defines one `wasm32`-clean `EditorSession` used by Desktop, TUI, and Web.
* Mutable `TextBuffer` stays on `ropey` (`ADR-0004`) up to each surface's editable limit. Duplicate full-file snapshots are removed.
* Files above the editable limit (including `>= 100 MiB` logs) open in read-only `LargeFileMode` behind an injected positional page reader. Every page fault checks file identity and size, and halts on external change.
* Above the large-file threshold, syntax tokens (`TokenStore`, incremental `tree-sitter` cache), modal full-text clones (`DefaultModalEngine`), global Quick Diff, and full fold outlines fall back to viewport-only mode.
* A single linear-time `regex` profile with Unicode case fold powers search, replace, and capture transforms everywhere without transitive `aho-corasick`. Backreferences and lookarounds return explicit errors.
* `UndoTree` in `undo_tree` enforces a simple per-surface byte budget with oldest-branch eviction. No custom text arena or CAS spill is added.
* `MultiBuffer` backs navigable `Find in Files` (per-file folds, context lines, stale-line badges) and preview-and-confirm Replace in Files.
* Declarative macros use a closed enum with bounded step and time limits. Bookmarks track edit-shifted anchors.

### `FF-176`: Views, Keymaps, Single-Writer Hot-Exit, Cold Start, and Importers

* Desktop and TUI reuse `MultiBuffer`, `SettingsSearchModel` (split Default/User panes), `KeybindingEditorModel`, and `workspace_layout` (`SplitNode` trees and `DockState`).
* `EditorGrid` supports multi-select split tabs (up to `4` on Desktop, `2` on TUI at `>= 100` columns). `srx-tui` uses quick-switch at `80x24` (`srx mini`) and keeps `LayoutMode { Full, Mini }`. TV mode (`--kiosk-tv`) stays read-only on `srx-kit::tv`.
* **Default `Cua` vs `KeymapPreset::Sublime`:** `Primary+D`, `Primary+K Primary+D`, and `Primary+U` ship in default `Cua` alongside the `Primary+K` HUD. Under `KeymapPreset::Sublime` (`UserGlobal` or `Cli` only), bare `#` searches active-buffer words and `Primary+I` runs Incremental Find while `FF-139` moves to `Primary+Shift+I`. An `Unbind` tombstone resolves Linux/Windows `Primary+K` collisions. Sublime preset is mutually exclusive with Vim/Helix modal keys unless explicitly toggled.
* `PendingChord` and `ChordCaptureState` stay at 2 strokes. Vim/Helix `SPC` leader sequences remain inside `DefaultModalEngine`.
* `srx-tui` probes Kitty keyboard protocol (`KKP`) at attach and terminal reattach. When `KKP` is absent, a static configurable `esc_timeout_ms` disambiguates `Alt+` chords (`0 ms` when no `Alt+` binding applies). Tab (`0x09`) stays isolated from `FF-139`.
* **Single-writer hot-exit:** Each surface host with a live `EditorSession` (`srx-ui`, `srx-tui`, `srx-web` `WebServer`) writes its own profile-scoped delta journal under an OS file lock. `LinearSecretMatcher` (`K-INV-12` secret detector) scans all dirty buffers (file-backed and scratch) before every periodic and on-close write. If a delta exceeds the cap, quit prompts save or discard instead of dropping edits.
* **Cold start:** Desktop targets `< 100 ms` warm-shader native-GPU cold start (first-boot shader compile and `lavapipe` excluded). Paint first with `system-native` fonts until sidecar font SHA-256 verification finishes. Measure OS driver shader caches before considering any `vendor/gpui*` patch.
* **Passive JSON/JSONC importers:** `v0.1.0` imports `.sublime-keymap`, `.sublime-project`, and `.sublime-macro` via `JsoncDocument` with regular-file symlink-free checks and size/depth/entry caps. Security settings follow tighten-only precedence; editor preferences apply as imported defaults below `UserGlobal`. Project folders outside the project root need explicit user confirmation and reject sensitive paths. `SafetyCapsuleLock` blocks overrides of `ApprovalCard` `Esc`, `Alt+A`, and `Shift+Esc`.

### `FF-177`: CLI Broker, Policy Consolidation, Web Island, and Thin Mobile Client

* **Stateless `srxd` broker:** `srxd` keeps zero `srx-editor`, `srx-kit`, `ropey`, `regex`, or hot-exit linkage (`specs/kernel.md` `< 50 MiB` idle RSS). CLI wait mode passes an OS wait pipe write-end over `OwnedIpcHandle`, holding zero `MAX_CONCURRENT_CONNS` socket slots.
* **Unified CLI:** `srx edit` aliases into `open_cli` via one shared execution helper. Wait mode returns exit code `0` on normal close and non-zero on GUI crash, signal cancel, or quit without save. Zero-window warm attach opens a new window.
* **Centralized `Invariant 3c` policy:** `srx-policy` owns one closed leaf allowlist of transient Git commit/rebase files (`COMMIT_EDITMSG`, `MERGE_MSG`, `SQUASH_MSG`, `TAG_EDITMSG`, `git-rebase-todo`, `addp-hunk-edit.diff`). Linked-worktree `.git` gitfiles require symlink-free traversal, current-UID ownership of worktree and common dirs, a matching back-pointer, and a regular leaf target. All CLI targets verify regular non-blocking files. Transient Git and wait-mode buffers disable auto-save, format-on-save, and hot-exit. Protected human saves require an explicit UI gesture and write an audit entry. All surfaces delegate sensitive-path checks to `srx-policy`.
* **`srx-web` boundary (`FF-185`, `FF-187`):** Static chrome routes (`?mode=tv`, read-only fallback) serve `0 B JS`. The interactive `/editor` route mounts a `wasm32` island under a strict same-origin CSP allowing `'wasm-unsafe-eval'`, with an installable manifest-only PWA shell (no `ServiceWorker`, no browser storage, live connection required). `srx-web`'s native `WebServer` hosts remote workspace search and single-writer hot-exit.
* **`srx-mobile` boundary (`FF-186`):** `srx-mobile` stays a thin `srx-proto` frame client with zero `srx-kit`/`srx-editor` linkage, keeping the iOS notification extension within `12 MiB`. Typed request, response, and event frames travel over the frozen 8-symbol C-ABI. Offline drafts above `64 KiB` fail closed with a clear message.

### `FF-178`: Standalone Public Website Content

* `srx-site` adds static `0 B JS` `/editor/` and `/migrate/sublime/` pages on both `--target website` (`sharbh.dev`) and `--target gh-pages` (`sharbhdev.github.io/sharbh`).
* Extend canonical `/downloads/` (`SHA256SUMS` and `SSHSIG`), `/benchmarks/` (`Unmeasured` default until signed `ADEMark` receipts arrive), `/docs/features/editor/`, and `/docs/guides/sublime/`. Keep `/rss.xml` for changelog entries.
* Add `/learn/play/editor/` as a zero-JS HTML/CSS drill under `scenarios/`, keeping the existing `srx_arcade.wasm` allowlist and size cap unchanged.
* `/editor/` links live browser editing directly to `app.sharbh.dev` (`srx-web`).

### Per-Surface Memory Budget

| Surface | Idle / Base Budget | Active Budget | Buffer & Undo Caps | Notes |
| :--- | :--- | :--- | :--- | :--- |
| Desktop (`srx-ui`) | `<= 180 MiB` PSS (`<= 250 MiB` VmRSS GPU) | `<= 320 MiB` PSS | `16 MiB` editable / `16 MiB` undo / `8 MiB` pager LRU | `100,000`-file search in `srx-index`; evicts clean tabs above cap |
| SSH TUI (`srx-tui`) | `< 30 MiB` RSS | `< 30 MiB` RSS | `4 MiB` editable / `2 MiB` undo / `2 MiB` pager LRU | `default-features = false` fallback highlight; search in `srx-index` |
| Web (`srx-web`, `FF-106`) | `<= 2.0 MiB` core `wasm32` gzip | `< 8.0 MiB` total gzip | `4 MiB` editable / `4 MiB` undo | Zero browser storage; host `WebServer` owns hot-exit |
| Mobile (`srx-mobile`, `FF-186`) | `<= 12 MiB` iOS NSE | Thin client only | `64 KiB` offline draft cap | Zero `srx-kit`/`srx-editor` linkage |
| TV (`srx-kit::tv`, `--kiosk-tv`) | Read-only shell | Read-only shell | `0` mutable buffers | Non-interactive kiosk |

---

## Alternatives Considered

| Alternative | Decision | Reason |
| :--- | :--- | :--- |
| **A. Defer full parity beyond `v0.1.0`** | Rejected | Splitting `EditorSession` convergence, hot-exit, and Sublime keymaps across releases forces post-GA state migrations, keeps two editor models alive, and breaks switcher adoption on launch. |
| **B. Mutable `>= 100 MiB` piece-table spill in `v0.1.0`** | Rejected | Adds a second mutable storage engine, temp-file rollback, and approximate offsets without amending `ADR-0004`. Read-only `LargeFileMode` pager covers `>= 100 MiB` inspection safely in `v0.1.0`. |
| **C. Route editor sync, regex, and hot-exit through `srxd`** | Rejected | Breaches `specs/kernel.md` compile-time dependency walls and `< 50 MiB` idle RSS. Stateless wait-pipe broker keeps `srxd` minimal. |
| **D. Store hot-exit journals in `srx-kernel.db` or `ui-state.v1.json`** | Rejected | Forces schema migrations on `KERNEL_SCHEMA_VERSION = 5` and `ui-state.v1.json`, mixes transient dirty text with durable metadata, and slows cold start. |
| **E. Embed Python `3.8`, `onig`, or `memmap2`** | Rejected | Violates Rank 1 license, ReDoS, and `SIGBUS` memory-safety boundaries. |
| **F. Build a second `wasm32` editor bundle inside `srx-site`** | Rejected | Duplicates `srx-web`, breaks `verify.rs`'s `500 KiB` arcade cap, and lacks an owning workspace crate. |
| **G. Use `aho-corasick` directly for case-folded regex** | Rejected | Lacks capture transforms and general Unicode case-fold regex semantics. Single `regex` profile (without `perf-literal`) avoids transitive `aho-corasick`. |

---

## Risks and Mitigations

| Risk | Mitigation |
| :--- | :--- |
| **Same-UID forged wait-mode RPC write** | `srxd` passes only a pipe handle; protected writes require an interactive UI save gesture, `O_NOFOLLOW` traversal, and audit logging. |
| **External truncation during `>= 100 MiB` paged reads** | Verify `(dev, ino, size, mtime_ns)` on every page fault and fail closed to a conflict banner. |
| **Secret leakage in hot-exit journals** | Run `LinearSecretMatcher` on all dirty buffers (file-backed and scratch) before every periodic and on-close journal write. |
| **Hot-exit delta exceeds `16 MiB` / `128 MiB` cap** | Prompt explicit save or discard on quit; never drop dirty text silently. |
| **Lookaround/backref regex migration errors** | Reject cleanly with `UnsupportedSyntax` and show rewrite hints in `/migrate/sublime/` and diagnostics. |
| **Untrusted `.sublime-*` JSON/JSONC abuse** | Enforce `O_NOFOLLOW`, `<= 1 MiB`, nesting depth `<= 16`, entry cap `<= 2,048`, `srx-policy` folder checks, confirmation for external roots, and `SafetyCapsuleLock`. |
| **`srx-web` `wasm32` bundle or CSP drift** | Decouple `srx-policy` from `wasm32` `srx-kit` first, measure single `regex` profile gzip size, and verify CSP headers in CI. |
| **Non-`KKP` SSH `ESC` / `Alt+` ambiguity** | Static configurable `esc_timeout_ms` (`50 ms` default, `0 ms` bypass without `Alt+` bindings) and `<leader>` fallbacks. |
| **Cold-start miss on software renderers** | Gate `< 100 ms` strictly on warm-shader native GPU tiers (not `lavapipe`); paint `system-native` fonts first. |
| **Wait-pipe FD exhaustion** | Cap wait FDs separately from `MAX_CONCURRENT_CONNS = 64` and close RPC socket right after pipe handoff. |

### Rollout and Rollback

* Gate `KeymapPreset::Sublime` as opt-in (`Cua` remains default).
* Stage `EditorSession` cutover across Wave 2 before removing `IdeBufferSession`'s linear undo path.
* Keep `srx-web` static `0 B JS` fallback route active if the `wasm32` island is disabled.
* Keep `/learn/play/editor/` zero-JS across both `srx-site` targets.
* All new `srx-proto` opcodes stay additive (`0x00B0`–`0x00B1`) with `N-1` client compatibility.

---

## Non-Functional Requirements

* **Security:** `#![forbid(unsafe_code)]` on new editor, pager, policy, hot-exit, and importer modules. Strict `Invariant 3c` closed Git leaf allowlist, `gitdir:` back-pointer checks, `O_NOFOLLOW | O_NONBLOCK` regular-file opens, owner-only permissions/DACLs, zero browser storage (`FF-185`), and frozen 8-symbol `srx_mobile.h` (`FF-186`).
* **Performance and Latency:** Meet `FF-067` gates (`< 8 ms` scroll, `< 16 ms` `50,000`-line echo, `< 150 ms` `100,000`-file Quick Open, `0` extra `PartView` redraws). `PartView` is an isolated workbench render region (`FF-058`). Meet `< 100 ms` warm-shader native-GPU cold start (excluding first-boot shader compile and `lavapipe`), `< 30 ms` warm open, and `< 16 ms` viewport input latency on `>= 100 MiB` read-only paged files.
* **Memory:** Meet every row in the Per-Surface Memory Budget table (`specs/surfaces.md` §1.1 `INV-SURF-14`).
* **Compatibility:** Preserve `ui-state.v1.json`, `KERNEL_SCHEMA_VERSION = 5`, `srx-proto` `N-1`, and `srx_mobile.h` ABI version.
* **Accessibility and Localization:** Maintain keyboard-only navigation, screen-reader labels, high-contrast themes, and ASD-STE100 Issue 9 copy.

---

## Glossary and ID Reference

* **Rank 1:** Highest-precedence hard security and license boundary (`principles/README.md`).
* **`SandboxTier 1 / 2`:** Isolated execution tiers that must never mount `client.sock` (`specs/sandbox.md`).
* **`UserGlobal` / `TrustedRepoHead`:** Configuration precedence layers where user settings outrank trusted repo files (`design/settings.md`).
* **`Cedar WriteFile`:** Policy action guarding automated writes (`srx-policy`).
* **`ApprovalCard`:** Protected overlay prompt for sensitive actions (`Esc` / `Alt+A` locked).
* **`LinearSecretMatcher`:** Linear-time secret scanner (`K-INV-12`, `srx-policy`).
* **`OfflineDraftQueue`:** Bounded `64 KiB` mobile draft queue (`srx-mobile`).
* **`ADEMark` / `VER-SURF`:** Signed benchmark receipts and surface verification suite (`srx-drive`). `VER-SURF-27` verifies keybinding conflict protection.
* **`srx mini` / `--kiosk-tv`:** Compact `80x24` TUI layout and read-only TV kiosk surface (`specs/surfaces.md`).
* **`FenwickHeightIndex`:** Logarithmic line-height prefix index for smooth scrolling (`srx-editor`).
* **`FF-042` / `FF-088` / `FF-106` / `FF-185` / `FF-186` / `FF-187`:** Frozen IDs for no-nag licensing, mobile app, web bundle cap, zero-storage web, 8-symbol mobile ABI, and web remote editing (`features/freeze.md`). `features/freeze.md` §12 lists refused anti-features. `FF-EDT-001` is a deprecated dossier ID replaced by `FF-175`–`FF-178`.

---

## Additional Resources

* [Design Index](./README.md), [Settings Design](./settings.md), [Release Roadmap](./roadmap.md), and [Portal Design](./portal.md)
* [Feature Freeze](../features/freeze.md) and [Editor Spec](../features/editor.md)
* [Surfaces Spec](../specs/surfaces.md), [Kernel Spec](../specs/kernel.md), [Protocol Spec](../specs/proto.md), and [Sandbox Spec](../specs/sandbox.md)
* [Buffer ADR](../adr/0004-buffer.md) and [License ADR](../adr/0019-licensing.md)
* [Editor Research](../research/editor.md) and [Sublime Text Dossier](../dossiers/sublime-text/README.md)

---

## Future Improvements (`v0.2.0+`)

* **Mutable `>= 100 MiB` piece-table engine:** Requires an ADR amending `ADR-0004`.
* **XML `.sublime-snippet` and CSS `.sublime-color-scheme` importers:** Deferred to `v0.2.0` (`FF-171`).
* **Step-budgeted lookaround regex:** Evaluate only if telemetry shows frequent `UnsupportedSyntax` migration failures.
* **Mobile macro recording:** Keep playback-only in `v0.1.0`.

---

## Detailed Implementation Plan

Implement this plan in four sequential waves across the `38` frozen `v0.1.0` runtime crates (`44` runtime crates total through `v0.4.0`), plus excluded standalone `srx-site`.

* **Wave 1:** Headless core (`srx-editor`, `srx-kit`), path policy (`srx-policy`), stateless broker (`srx-proto`, `srxd`), and CLI (`srx`).
* **Wave 2:** Desktop (`srx-ui`) and SSH TUI (`srx-tui`).
* **Wave 3:** Web (`srx-web`) and Mobile (`srx-mobile`).
* **Wave 4:** Website (`srx-site`), verification (`srx-drive`), and documentation.

### Concrete Contracts and Schemas

```rust
// crates/srx-editor/src/paged.rs (read-only LargeFileMode)
pub trait PagedReader: Send + Sync {
    fn fingerprint(&self) -> Result<FileFingerprint, PagedError>;
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize, PagedError>;
}
pub struct FileFingerprint { pub dev: u64, pub ino: u64, pub size: u64, pub mtime_ns: i128 }
pub const PAGER_PAGE_BYTES: usize = 65_536;
pub const PAGER_LRU_DESKTOP_BYTES: usize = 8 * 1024 * 1024;
pub const PAGER_LRU_TUI_BYTES: usize = 2 * 1024 * 1024;

// crates/srx-editor/src/macros.rs
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "op", deny_unknown_fields)]
pub enum EditorMacroOp {
    InsertText { text: String },
    DeleteRange { direction: DeleteDir, unit: MotionUnit },
    MoveCursor { unit: MotionUnit, extend: bool },
    AddNextMatch,
    SkipNextMatch,
    SelectAllMatches,
    ToggleBookmark,
    FindNext,
    FindPrev,
    Reindent,
}
pub const MAX_MACRO_STEPS: usize = 4_096;
pub const MAX_MACRO_FUEL_MS: u64 = 50; // injected MonotonicClock trait for wasm32
pub const MAX_SOFT_UNDO_ENTRIES: usize = 256;
pub const DEFAULT_MULTI_CURSOR_LIMIT: usize = 10_000;

// crates/srx-editor/src/modal.rs (CompoundGotoQuery)
pub struct CompoundGotoQuery {
    pub file_query: String,
    pub symbol: Option<String>,
    pub line: Option<u32>,
    pub col: Option<u32>,
    pub word: Option<String>,
    pub workspace_word: bool,
}
// Precedence: "##word" > "file#word" > "file@sym:line[:col]" > "@sym" > ":line[:col]" > "file"
// Caller injects path_exists: impl Fn(&str) -> bool so srx-editor stays wasm32-clean.

// crates/srx-editor/src/editing.rs (regex replace & error rules)
// Escape grammar: "$$" -> '$', "$0"/"${0}"/"$1"/"${1}" -> capture, "\U" "\L" "\u" "\l" "\E" case transforms.
// Editable regex replace expansion cap: MAX_REPLACE_EXPANDED_BYTES = 16 * 1024 * 1024 (Desktop), 4 * 1024 * 1024 (TUI/Web).
// Detect unescaped "(?=", "(?!", "(?<=", "(?<!", and "\1".."\9" outside "[...]" as FindError::UnsupportedSyntax.
// Overlapping 64 KiB windows deduplicate matches by canonical start byte offset (single-line > 64 KiB falls back to bounded line scan).

// crates/srx-policy/src/paths.rs (Invariant 3c closed allowlist)
pub const TRANSIENT_GIT_LEAF_ALLOWLIST: &[&str] = &[
    "COMMIT_EDITMSG", "MERGE_MSG", "SQUASH_MSG", "TAG_EDITMSG",
    "git-rebase-todo", "addp-hunk-edit.diff",
];
pub enum ActorPrincipal { HumanExplicitCli, HumanInteractiveUi, AgentOrScan }
pub trait PathCheckFs {
    fn open_nofollow_nonblock_regular(&self, path: &std::path::Path) -> Result<FileMeta, PathPolicyError>;
    fn read_small_regular(&self, path: &std::path::Path, max_bytes: usize) -> Result<Vec<u8>, PathPolicyError>;
    fn current_uid(&self) -> u32;
}

// crates/srx-proto/src/daemon_rpc.rs (stateless broker only; 0x00B2..0x00CF stay free)
pub const CMD_EDITOR_OPEN: u16 = 0x00B0;
pub const CMD_EDITOR_WAIT_EVENT: u16 = 0x00B1; // optional remote-caller fallback only
pub const MAX_ACTIVE_WAIT_FDS: usize = 64;     // disjoint from MAX_CONCURRENT_CONNS = 64
pub const WAIT_ATTACH_TIMEOUT_MS: u64 = 5_000;
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorOpenRequest {
    pub paths: Vec<String>,        // cap 64 entries, 4096 B each
    pub line: Option<u32>,
    pub col: Option<u32>,
    pub diff: bool,
    pub add_folder: bool,
    pub new_window: bool,
    pub wait: bool,
    pub actor_principal: u8,       // 0 = HumanExplicitCli, 1 = AgentOrScan
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorOpenResponse {
    pub wait_handle_id: Option<[u8; 16]>,
    pub error_code: u32,
}

// crates/srx-kit/src/sublime.rs (JSON/JSONC-only v0.1.0 passive importers)
pub const MAX_SUBLIME_IMPORT_BYTES: usize = 1024 * 1024;
pub const MAX_SUBLIME_JSON_DEPTH: usize = 16;
pub const MAX_SUBLIME_ENTRIES: usize = 2_048;
pub struct ImportReport {
    pub imported_count: u32,
    pub skipped_commands: Vec<String>,
    pub rejected_paths: Vec<String>,
    pub blocked_safety_chords: Vec<String>,
}
// Writes imported layer to <config_dir>/imported-sublime.toml (loaded below UserGlobal).

// crates/srx-ui/src/hotexit.rs (single-writer host journal; mirrored in srx-tui & srx-web WebServer)
// Unix: $XDG_STATE_HOME/srx/hot-exit/<profile_hash_8hex>/ (mode 0600, O_NOFOLLOW, flock)
// Windows: %LOCALAPPDATA%\srx\state\hot-exit\<profile_hash_8hex>\ (owner DACL, FILE_FLAG_OPEN_REPARSE_POINT, LockFileEx)
pub const HOT_EXIT_SCHEMA_VERSION: u32 = 1;
pub const HOT_EXIT_MAX_BUFFER_BYTES: usize = 16 * 1024 * 1024;
pub const HOT_EXIT_MAX_TOTAL_BYTES: usize = 128 * 1024 * 1024;
pub const HOT_EXIT_MAX_QUARANTINE_FILES: usize = 16;
// Corrupt manifests move to corrupt/<unix_secs>/ (FIFO cap 16).
// Atomic write sequence: write tmp -> fsync tmp -> rename over journal -> fsync dir.
```

### Target Files to Create or Modify

#### Wave 1 — Headless Core, Policy, Protocol, Daemon Broker, and CLI

1. **`Cargo.toml` and `Cargo.lock` (Modify):**
   * Add `regex = { version = "1", default-features = false, features = ["std", "perf-cache", "perf-dfa", "perf-onepass", "perf-inline", "unicode-perl", "unicode-case"] }`.
   * Keep `perf-literal` disabled to avoid transitive `aho-corasick`.
2. **`crates/srx-editor/Cargo.toml` (Modify):**
   * Add `regex.workspace = true`.
   * Keep `default = ["native-ts"]`; `default-features = false` disables C `tree-sitter` for `wasm32` and `srx-tui`.
3. **`crates/srx-editor/src/paged.rs` (Create):**
   * Implement `#![forbid(unsafe_code)]` read-only `LargeFileMode` pager behind `PagedReader`.
   * Enforce `FileFingerprint` checks on every page fault and split UTF-8 boundary handling.
4. **`crates/srx-editor/src/session.rs` (Create):**
   * Define `wasm32`-clean `EditorSession` over `ropey` `TextBuffer`, `MultiCursorState`, `UndoTree`, `BookmarkSet`, `DeclarativeMacro`, `DefaultModalEngine`, and optional `#[cfg(feature = "native-ts")] TokenStore`.
   * Gate `TokenStore`, `DefaultModalEngine` full-text clones, Quick Diff, and full fold outlines to viewport-only above `4 MiB` or `50,000` lines.
   * Maintain `FenwickHeightIndex` updates and viewport-only bracket and BiDi scans.
5. **`crates/srx-editor/src/buffer.rs` (Modify):**
   * Add `CursorLimitExceeded { limit: usize }` while keeping `BufferError: Copy`.
   * Implement `pop_last_cursor`, `add_next_match`, `skip_next_match` (with wrap-around), `select_all_matches`, `split_selection_into_lines`, `column box select` (tab/short-line rules), `wrap_paragraph`, `permute_lines`, and `reindent`.
   * Handle `M != N` multi-cursor paste by inserting full clipboard at each cursor.
6. **`crates/srx-editor/src/undo_tree.rs` (Modify) and `crates/srx-editor/src/history.rs` (Modify):**
   * Bound `UndoTree` and `EditTransaction` in `undo_tree.rs` with `MAX_UNDO_BYTES` oldest-branch eviction.
   * Keep `UndoRedoStack` in `history.rs` until Wave 2 migrates `IdeBufferSession`.
7. **`crates/srx-editor/src/editing.rs` (Modify):**
   * Integrate linear-time `regex` with capture transforms, `UnsupportedSyntax` vs `InvalidRegex` detection, and `64 KiB` overlap deduplication.
   * Enforce `MAX_REPLACE_EXPANDED_BYTES` on Replace-All.
8. **`crates/srx-editor/src/macros.rs` (Create):**
   * Implement `EditorMacroOp`, `MAX_MACRO_STEPS`, injected `MonotonicClock` `MAX_MACRO_FUEL_MS`, `SoftUndoStack` (`MAX_SOFT_UNDO_ENTRIES`), and edit-shifted `BookmarkSet` (line/byte anchor clamped on deletion).
9. **`crates/srx-editor/src/modal.rs` (Modify):**
   * Add `CompoundGotoQuery` parser with injected `path_exists` predicate.
10. **`crates/srx-editor/src/search.rs` and `crates/srx-editor/src/multibuffer.rs` (Modify):**
    * Add `QuickOpenPathArena` fed by host `srx-index` or `FsWorkspaceSource` (zero `std::fs` inside `srx-editor`).
    * Extend `MultiBuffer` with per-file folds, stale-line badges, and preview-and-confirm Replace in Files.
11. **`crates/srx-editor/src/lib.rs` (Modify):**
    * Declare and export `paged`, `session`, and `macros`.
12. **`crates/srx-kit/Cargo.toml` and `crates/srx-kit/src/lib.rs` (Modify):**
    * Gate `srx-policy` (`cedar-policy`) behind `#[cfg(not(target_arch = "wasm32"))]`.
    * Declare `#[cfg(not(target_arch = "wasm32"))] pub mod sublime;` and export updated layout/settings symbols.
13. **`crates/srx-kit/src/overlay.rs`, `workbench.rs`, `vscode_import.rs`, `workspace_layout.rs` (Modify):**
    * Add `KeymapPreset::Sublime` layered over `Cua` (`UserGlobal`/`Cli` only), `Unbind` tombstones, `SafetyCapsuleLock`, and 2-stroke `PendingChord`.
    * Keep `ChordCaptureState` at 2 strokes in `vscode_import.rs` and extend `SettingsSearchModel` for split Default/User panes.
    * Merge `EditorGrid` cleanly with `SplitNode` and `DockState` in `workspace_layout.rs`.
    * List workbench prefixes (`>`, `:`, `@`, `#`, `?`).
14. **`crates/srx-kit/src/sublime.rs` (Create):**
    * Implement JSON/JSONC-only passive importers (`.sublime-keymap`, `.sublime-project`, `.sublime-macro`) via `JsoncDocument` and `ImportReport`.
    * Enforce `O_NOFOLLOW`, caps, `srx-policy` folder checks, external-root confirmation, and `SafetyCapsuleLock`.
15. **`crates/srx-policy/src/paths.rs` and `crates/srx-policy/src/lib.rs` (Modify):**
    * Retain `is_protected_path`. Export `is_sensitive_search_path`, `is_protected_write_path`, `ActorPrincipal`, `PathCheckFs`, and `TRANSIENT_GIT_LEAF_ALLOWLIST`.
    * Enforce linked-worktree `gitdir:` back-pointer and current-UID validation.
16. **`crates/srx-proto/src/daemon_rpc.rs`, `version.rs`, `ids.rs` (Modify):**
    * Add `CMD_EDITOR_OPEN` (`0x00B0`), `CMD_EDITOR_WAIT_EVENT` (`0x00B1`), `EditorOpenRequest`, `EditorOpenResponse`, and `WaitHandleId([u8; 16])`.
    * Update opcode partition comments in `version.rs`.
17. **`crates/srxd/src/server.rs` and `crates/srxd/src/lib.rs` (Modify):**
    * Add stateless wait-pipe pass-through via `OwnedIpcHandle` (`MAX_ACTIVE_WAIT_FDS = 64`, `WAIT_ATTACH_TIMEOUT_MS = 5_000`).
    * Add Windows Named Pipe server using `FILE_FLAG_FIRST_PIPE_INSTANCE`, owner-only SDDL DACL, `REJECT_REMOTE_CLIENTS`, and `WindowsPipeTransport`.
    * Keep zero `srx-editor`/`regex`/hot-exit linkage in `srxd`.
18. **`crates/srx/src/open_cli.rs` and `crates/srx/src/main.rs` (Modify):**
    * Extract `execute_open_plan` in `open_cli.rs`. Alias `srx edit` into it (`--wait`, `--diff`, `--add`, `--new`, `-`, `ssh://`).
    * Open targets with `O_NOFOLLOW | O_NONBLOCK` and `fstat` regular-file checks.
    * Exit `0` on normal close; exit non-zero on crash, `SIGINT`/`SIGTERM`, or quit without save (`--wait`).
    * Wire `srx import sublime <path>` CLI trigger.

* **Wave 1 Checkpoint:** Run `cargo check --workspace --all-targets` and `cargo test -p srx-editor -p srx-kit -p srx-policy -p srx-proto -p srxd -p srx`.

#### Wave 2 — Desktop GUI (`srx-ui`) and SSH TUI (`srx-tui`)

19. **`crates/srx-ui/src/hotexit.rs` (Create) and `crates/srx-ui/src/lib.rs`, `Cargo.toml` (Modify):**
    * Implement single-writer delta hot-exit with OS file locks, `LinearSecretMatcher` scan across all dirty buffers, atomic fsync/rename, and `corrupt/` FIFO cap.
    * Add `blake3.workspace = true` to `srx-ui/Cargo.toml` if streaming BLAKE3 directly in `srx-ui`.
20. **`crates/srx-ui/src/{workspace,ide,shell,gpui_app,daemon,main}.rs` (Modify):**
    * Refactor `EditorDocument` and `IdeBufferSession` onto `srx_editor::EditorSession`, then remove `UndoRedoStack` from `history.rs`.
    * Wire `EditorGrid`, `Distraction-Free Mode`, `Minimap`, live `Goto Anything` preview, `MultiBuffer` Find/Replace in Files, `SettingsSearchModel`, `KeybindingEditorModel`, bookmarks, macro badge, `LargeFileMode` pill, and Sublime import dialog.
    * On protected paths, disable auto-save, require explicit save gesture, and log `AuditCategory::ProtectedHumanSave` (JCS payload) to `srx-audit.db`.
    * Paint first with `system-native` fonts before sidecar font SHA-256 verification.
    * Defer workspace scans and asynchronous `srxd` attach until after first viewport frame.
    * Wire `CMD_EDITOR_OPEN` wait-pipe handoff and quit-with-`--wait` prompt.
21. **`crates/srx-tui/src/editor.rs` (Create) and `crates/srx-tui/src/{app,render,runtime,workspace,lib}.rs` (Modify):**
    * Add `TuiPane::Editor` over `srx_editor::EditorSession` keeping `srx-editor` `default-features = false` (`<= 2 MiB` undo, `<= 2 MiB` pager LRU).
    * Keep `LayoutMode { Full, Mini }`; delegate TV read-only mode to `srx-kit::tv`.
    * Support 2 split panes at `>= 100` columns and quick-switch at `80x24`.
    * Use `crossterm` `PushKeyboardEnhancementFlags` for `KKP` at attach and reattach; set static `esc_timeout_ms` (`50 ms` default, `0 ms` bypass).
    * Isolate `0x09` Tab from `FF-139`. Delegate sensitive-path checks to `srx-policy`. Add single-writer hot-exit and Sublime import command.

* **Wave 2 Checkpoint:** Run `cargo test -p srx-ui -p srx-tui -p srx-editor`.

#### Wave 3 — Web (`srx-web`) and Mobile (`srx-mobile`)

22. **`crates/srx-web/Cargo.toml`, `index.html`, `src/{lib,security,server,ui,wasm_client,workspace}.rs` (Modify):**
    * Add `srx-editor = { workspace = true, default-features = false }` and gate `server`/`daemon` plus `srx-proto` `std` IPC with `#[cfg(not(target_arch = "wasm32"))]`.
    * Serve `0 B JS` static chrome on non-editor and `?mode=tv` routes.
    * Mount the `wasm32` interactive editor island on `/editor` with aligned `DOCUMENT_CSP` (`script-src 'self' 'wasm-unsafe-eval'`).
    * Enforce zero browser storage (`FF-185`). Document installable manifest-only PWA shell without `ServiceWorker`.
    * Host single-writer hot-exit and workspace search on `srx-web`'s native `WebServer`.
    * Delegate sensitive-path checks in `crates/srx-web/src/workspace.rs` to `srx-policy`.
23. **`crates/srx-mobile/src/frames.rs` (Create) and `crates/srx-mobile/src/{types,ffi,companion,lib}.rs` (Modify):**
    * Keep `srx-mobile` a thin `srx-proto` frame client with zero `srx-kit`/`srx-editor` dependency.
    * Add typed `MobileRequest`, `MobileResponse`, and `MobileEvent` variants in `types.rs` and exhaustive match arms in `ffi.rs` (keeping `FF-125` `ext_bytes` TLV compatibility).
    * Fail closed with an explicit error when offline drafts exceed `64 KiB` in `OfflineDraftQueue`.
    * Leave `crates/srx-mobile/include/srx_mobile.h` frozen at 8 symbols.

* **Wave 3 Checkpoint:** Run `cargo check -p srx-editor -p srx-kit -p srx-web --target wasm32-unknown-unknown --no-default-features` and `cargo test -p srx-web -p srx-mobile`.

#### Wave 4 — Website (`srx-site`), Verification (`srx-drive`), and Documentation

24. **`crates/srx-site/src/pages.rs` (Create), `crates/srx-site/scenarios/editor.md` (Create), and `crates/srx-site/src/{routes,learn,theme,verify,lib}.rs` (Modify):**
    * Add static `0 B JS` `/editor/` (linking live editing to `app.sharbh.dev`) and `/migrate/sublime/` routes.
    * Extend existing `/downloads/` (`SHA256SUMS` and `SSHSIG`, plus `301` `/download` -> `/downloads/`), `/benchmarks/` (`Unmeasured` default until `--bench-receipt`), `/docs/features/editor/`, and `/docs/guides/sublime/`.
    * Add `/learn/play/editor/` as a zero-JS HTML/CSS drill under `scenarios/`, keeping `srx_arcade.wasm` (`512_000` B cap) and `gh-pages` (`0 B JS / 0 B WASM`) unchanged.
25. **`crates/srx-drive/src/{gates,workloads,lib}.rs` (Modify):**
    * Export `VerSurf69Report` through `VerSurf78Report` in `lib.rs` and implement the table below.
26. **Documentation and Specifications (Modify):**
    * `features/freeze.md` (define `FF-175`–`FF-178`, extend §12), `features/README.md`, `features/editor.md`.
    * `specs/surfaces.md` (§1.1 memory table, §1.3 TV kiosk, §2.1 pager), `specs/kernel.md` (§1.1 stateless broker), `specs/proto.md` (`0x00B0`–`0x00B1` table), `specs/sandbox.md` (`Invariant 3c` closed Git leaf list and `gitdir:` back-pointer).
    * `design/roadmap.md`, `design/portal.md`, `design/README.md`, and `dossiers/sublime-text/README.md` (replace deprecated `FF-EDT-001`).

### `VER-SURF-69`–`78` Verification Matrix

| Gate ID | Crate | Fixture | Assertion & Threshold |
| :--- | :--- | :--- | :--- |
| `VER-SURF-69` | `srx-drive` | `100,000`-file workspace | Compound `Goto Anything` returns top-`100` in `< 150 ms` |
| `VER-SURF-70` | `srx-drive` | `120 MiB` log file | Read-only pager stays `<= 8 MiB` LRU; external truncate triggers conflict banner |
| `VER-SURF-71` | `srx-drive` | Native GPU warm-shader host | Desktop cold start `< 100 ms`; warm open `< 30 ms`; `system-native` first paint |
| `VER-SURF-72` | `srx-drive` | Killed dirty `srx-ui` session | Hot-exit recovers dirty text; `LinearSecretMatcher` skips flagged file-backed buffer |
| `VER-SURF-73` | `srx-drive` | Untrusted `.sublime-*` inputs | Rejects symlink, oversized, deep, external-root, and `SafetyCapsuleLock` overrides |
| `VER-SURF-74` | `srx-drive` | `srx edit -w` + killed GUI | OS wait pipe wakes CLI immediately with non-zero exit; `0` RPC slots held |
| `VER-SURF-75` | `srx-drive` | Linked-worktree `.git` gitfile | Accepts valid `COMMIT_EDITMSG`; rejects spoofed `gitdir:` and FIFO targets |
| `VER-SURF-76` | `srx-drive` | `srx-tui` (`80x24` and `120x40`) | `< 30 MiB` RSS; `KKP` active; `0x09` Tab isolated; static `50 ms` `esc_timeout_ms` |
| `VER-SURF-77` | `srx-drive` | `srx-web` release `wasm32` | Zero browser storage tokens; aligned CSP; core `<= 2.0 MiB` / total `< 8.0 MiB` gzip |
| `VER-SURF-78` | `srx-drive` | `srx-mobile` exported symbols | Exactly 8 C-ABI symbols in `srx_mobile.h`; `> 64 KiB` draft fails closed |

### Verification Plan

* **Workspace Compilation:** Run `cargo check --workspace --all-targets`.
* **`wasm32` Compilation and Size Gate:** Run `cargo check -p srx-editor -p srx-kit -p srx-web --target wasm32-unknown-unknown --no-default-features`. Build `cargo build -p srx-web --target wasm32-unknown-unknown --release --no-default-features`. Verify via `gzip -c target/wasm32-unknown-unknown/release/srx_web.wasm | wc -c` that core gzip is `<= 2,097,152` bytes (`<= 2.0 MiB`) and total bundle is `< 8,388,608` bytes (`< 8.0 MiB`).
* **Unit and Property Tests:** Run `cargo test -p srx-editor -p srx-kit -p srx-policy -p srx-proto -p srxd -p srx-ui -p srx-tui -p srx-web -p srx-mobile -p srx`. Run `cargo test --manifest-path crates/srx-site/Cargo.toml`.
* **Static Analysis and License Gates:** Run `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`, and `cargo fmt --check`.
* **E2E, Performance, and Site Gates:** Run `cargo test --release -p srx-drive -- ver_surf_69` through `ver_surf_78` (native GPU enabled for `VER-SURF-71`). Run `cargo xtask site check --verify-target gh-pages --verify-target website`.
* **Documentation, Research, Dossier, and Freeze Gates:** Run `cargo xtask docs sync` after doc edits. Verify zero drift with `cargo xtask docs check`, `cargo xtask research check`, `cargo xtask design check --strict`, and `cargo xtask track check` (checks roadmap and checkpoint tracker consistency).

---

## Research Evidence Base

| Paper | Authors / Year / Title | Relation | Domain | Application in This Document |
| :--- | :--- | :--- | :--- | :--- |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | Boehm, Atkinson, Plass (1995), *Ropes: An alternative to strings* | `adopt` | [editor](../research/editor.md) | Rope structures back mutable `srx-editor` text buffers under `ADR-0004`. |
| [`10.1145/3359061.3361085`](https://doi.org/10.1145/3359061.3361085) | Sijm (2019), *Incremental scannerless generalized LR parsing* | `adopt` | [editor](../research/editor.md) | Incremental parse algorithms guide viewport-only token updates on large files. |
| [`10.1017/s0956796820000088`](https://doi.org/10.1017/s0956796820000088) | Mokhov, Mitchell, Peyton Jones (2020), *Build systems à la carte* | `adopt` | [editor](../research/editor.md) | Dependency invalidation guides incremental updates inside `EditorSession`. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | Miller (1968), *Response time in man-computer conversational transactions* | `adopt` | [editor](../research/editor.md) | Human response limits set `< 100 ms` cold-start and `< 150 ms` Quick Open budgets. |

---

*Drafted with EGM (Elephant & Goldfish Model)*

# Trinity TDD and Real-Surface UI Testing

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

--------------------------------------------------------------------------------

## Overview

This document defines a unified test-driven development (TDD) and real-surface UI testing standard across `sharbh` (Track A ADE), `prangri` (Track B GUI toolkit), and `shulni` (Track B language compiler and runtime). It pairs a stateless CI differential Red-First gate with real-surface test oracles and an always-on structural frame auditor so UI, terminal, web, arcade, and compiler bugs fail before merge.

The standard spans three repositories without adding a shared runtime crate dependency. `sharbh` (`MIT`) owns the cross-repo TDD and gate contract. `prangri` (`Apache-2.0`) and `shulni` (`MIT`) own thin local adoption ADRs and domain-specific test oracles.

### Glossary

* **`.agents/doors/*`:** Short Markdown workflow commands (such as `fix.md`, `ship.md`, `land.md`) projected across 6 agent runtimes. `srx-flow/src/doors.rs` caps each file at `3,500` bytes.
* **`CiTier 1`:** Fast, deterministic pull-request gate (`< 5 min` p95) using path-scoped parallel jobs. Named to avoid collision with `SandboxTier`, `VerifyLane`, `Research Trust Tier`, and `Backend Tier`.
* **`CiTier 2`:** Live OS window, GPU swapchain, multi-DPI, and hardware verification split between hosted nightly software-GPU runners and signed maintainer pre-release hardware runs.
* **`Structural Frame Auditor`:** An `O(N)` post-layout and post-display-list verifier enabled in debug and test builds that rejects blank frames, accidental overlaps, occluded safety dialogs, dead click targets, dropped focus, and low contrast.
* **`real-PTY TUI grids`:** Parsed virtual terminal cell matrices produced by feeding live PTY bytes into `AlacrittyVtBackend`, rather than matching raw ANSI byte streams.
* **`Shulni differential tests`:** Running the same `.sn` program on the typed SSA IR reference interpreter and on emitted strict ISO C11 (`-std=c11 -pedantic-errors -Werror`), then asserting equal outputs and diagnostics.

## The Problem

Current builds across `sharbh`, `prangri`, and `shulni` ship broken real UI behavior even though existing automated tests pass. Audits across all three repositories identified four concrete root causes:

1. **Desktop tests run against a flat rectangle stub, not the real GPUI view.** `HeadlessDesktopBackend::render_frame` (`crates/srx-ui/src/backend.rs:212-357`) draws 4 solid `160x96` color bands and 1 moving pixel. `GpuiSurfaceBackend::render_frame` (`backend.rs:396-409`) delegates to that stub. As a result, `srx-drive smoke`, `srx-drive workloads`, and `srx-ui --smoke-render` never execute `SharbhDesktopView::render` (`crates/srx-ui/src/gpui_app.rs`, `10,434` lines). Existing tests call struct methods directly without a `gpui::TestAppContext` or `gpui::Window`.
2. **Real UI bugs already exist in `crates/srx-ui` and pass every current test.**
   * `SharbhDesktopView` implements `gpui::EntityInputHandler` (`crates/srx-ui/src/gpui/input.rs:116-288`), but `SharbhDesktopView::render` (`gpui_app.rs:8998-9291`) never calls `window.handle_input(...)`. In `input.rs`, `active_text_slice` and `active_text_slice_mut` omit 7 of 13 `InputTarget` variants (`WorkspaceSearch`, `EditorCanvas`, `SessionCommand`, `TerminalLive`, `BrowserUrl`, `SchedulePrompt`, `ScheduleCron`). `bounds_for_range` ignores `_range_utf16`, and `character_index_for_point` ignores `_point`.
   * `palette-card` (`crates/srx-ui/src/gpui/palette.rs:77-94`) attaches `.on_click(|_, _, _| {})` without `cx.stop_propagation()` inside `palette-scrim`, so clicks bubble and close the modal.
   * `code-tab-close-{rel}` (`crates/srx-ui/src/gpui/code.rs:86-96`) attaches `.on_click(close_editor_tab)` without `cx.stop_propagation()` inside `code-tab-{rel}`, so a close click bubbles and reopens the tab.
3. **Terminal, web, arcade, and Prangri surfaces skip real execution.**
   * `crates/srx-tui/src/render.rs:647-672` renders into `ratatui::backend::TestBackend` and returns `"srx-tui smoke render OK"` without checking cell contents, clipping, or live PTY startup.
   * `crates/srx-web/tests/e2e_live_daemon.rs` checks raw `TcpStream` HTTP strings without a browser engine. `srx-arcade`, `pn-arcade`, and `sn-arcade` only verify `.wasm` compilation and byte budgets; WebGL2 shaders and `boot.js` never run in a browser.
   * `prangri/crates/pn-shell/src/workbench.rs` checks key chords on 4 fixed panes without pointer hit-test integration across `OverlayDispatcher` or native OS window checks.
4. **TDD is prose only, and existing verification primitives are unwired.** `.agents/doors/fix.md` asks agents to write a failing test first, but nothing enforces it. `srx-verify::evaluate_bug_refutation` (`crates/srx-verify/src/lanes.rs:842`) and `srx-verify::evaluate_assertion_balance` (`crates/srx-verify/src/gates.rs:180`) exist as unused library functions. Local hash-only receipt files are easy to spoof and break under `git rebase`, `cargo fmt`, `srx-docgen sync`, and parallel Refinery worktrees.

The solution removes the stub-only illusion, makes Red-First verification stateless in CI, runs real-surface oracles in path-scoped `CiTier 1` jobs, and separates honest software-GPU nightlies from hardware pre-release sign-off in `CiTier 2`.

## Goals

* **Eliminate silent real-UI defects before merge:** Catch blank frames, accidental overlaps, occluded safety dialogs, dead click targets, click-propagation bugs, focus traps, and broken IME via real view/layout/input execution and the `Structural Frame Auditor`.
* **Enforce unspoofable Red-First TDD mechanically:** Run stateless CI differential replay (`BASE_SHA + ΔT` fails with a runtime assertion error or explicit compile-fail marker; `HEAD` passes; `srx-verify::evaluate_assertion_balance` blocks assertion drops). Provide a fast (`< 10 s`) worktree-local `cargo xtask tdd` DX helper. Isolate unverified visual exploration on `spike/*` branches and draft PRs.
* **Cover all Trinity surfaces with sharp native oracles:**
  * `srx-ui`: Execute real `SharbhDesktopView::render` layout, hit-tests, click propagation, focus, and IME via headless `VisualTestContext`.
  * `srx-tui`: Assert cell grids, clipping, and focus via `TestBackend` (95%) plus 2–3 Unix real-PTY `AlacrittyVtBackend` smoke tests.
  * `srx-web` and 3 arcades (`srx-arcade`, `pn-arcade`, `sn-arcade`): Execute in path-filtered headless Chromium via a pure-Rust loopback CDP client that preserves `srx-web`'s `0 B` JS and `script-src 'none'` CSP.
  * `prangri`: Test pointer hit-tests across `OverlayDispatcher`, scroll viewports, focus, and IME on pure-Rust `pn-*` crates.
  * `shulni`: Normalize failure identities, run toolchain-tagged differential C11 vs. SSA IR interpreter checks, and verify `sn-arcade` via CDP.
* **Keep PR CI fast and policy-compliant:** Hold `CiTier 1` wall-clock runtime under `5 min` p95 via path-scoped Linux-first parallel jobs. Keep `srx-xtask`, `pn-xtask`, and `sn-xtask` strictly zero-dependency (`std`-only). Preserve `K-INV-15` walls, `deny.toml` license rules, and existing `.srx/gates.yaml` counts (`prangri` `20 + 8`, `shulni` `18 + 7`, `tasks.yaml` `30`).
* **Produce fast, actionable failure output:** Emit stable `[T1:*]`/`[T2:*]` prefixes, `< 20`-line causal counterexamples, self-contained `target/ui-artifacts/<surface>/<test-id>/` bundles, and one copy-pasteable repro command.
* **Establish honest `CiTier 2` and safe rollout:** Run hosted nightly software-GPU checks with automated `git bisect`, require signed maintainer hardware pre-release attestation (`cargo xtask gui verify-live --hardware`), store visual baselines outside Git, and roll out in 4 grandfathered phases with a 1-line `mode: warn` rollback.

## Non-Goals

* Committing whole-app golden screenshot PNG files into Git history.
* Adding Node.js, Playwright, `chromiumoxide`, `tokio`, `reqwest`, `hyper`, or shell scripts to `xtask` crates or `K-INV-15` surface crates.
* Allowing unattended agents to self-exempt UI bugs onto `main` with a `--visual-spike` flag.
* Running full 3-OS + Chromium + GPUI matrices unconditionally on every pull request.
* Attaching self-hosted GPU GUI runners to untrusted public pull requests.
* Changing existing hardcoded `.srx/gates.yaml` adoption-gate counts or `tasks.yaml` counts.
* Adding a shared cross-repo Rust crate dependency between `sharbh`, `prangri`, and `shulni`.

## Open Questions

* **Question 1:** Does `gpui` with `test-support` compile cleanly on `ubuntu-latest` without `gpui_platform` (Wayland/X11/Metal dependencies), and do all transitive crates pass `cargo deny check --config deny.toml`?
* **Question 2:** Verified: `crates/srx-ui/Cargo.toml` gates `gpui` and `gpui_platform` behind optional `gpui-native`, and `crates/srx-xtask/src/gui.rs` checks `cargo tree --no-default-features -p srx-ui`. Adding a non-default feature `gpui-headless = ["dep:gpui", "gpui/test-support"]` (not in `[dev-dependencies]`) preserves `K-INV-15`; the remaining check is Question 1 (`cargo deny check --config deny.toml --features srx-ui/gpui-headless` and Linux headless build without `gpui_platform`, with an excluded `crates/srx-ui-harness` crate as fallback).
* **Question 3:** Which off-Git content-addressed store should hold `CiTier 2` visual baseline PNGs keyed by SHA-256 manifest (GitHub Release assets or Cloudflare R2)?
* **Question 4:** For cross-submodule PRs (`sharbh` bumping `prangri` or `shulni`), should CI replay the test against the old submodule SHA automatically or require a companion commit trailer?

## Critical User Journeys (CUJs)

### CUJ 1: Fix a Real Desktop UI Bug with Red-First TDD

* **Given:** A developer or agent fixes the `code-tab-close-{rel}` click-bubbling bug or the unwired IME handler in `crates/srx-ui`.
* **When:** They write a `VisualTestContext` test, run `cargo xtask tdd red --crate srx-ui --test <name>`, observe a structured `[T1:HITTEST]` or `[T1:IME]` failure, apply the fix, run `cargo xtask tdd green`, and open a PR.
* **Then:** CI checks out `BASE_SHA`, applies only the test patch `ΔT`, confirms the test fails with a runtime assertion error, runs `HEAD`, confirms it passes with no assertion drops, and merges green within `5 min`.

### CUJ 2: Block a Tautological or Mock-Only UI Fix

* **Given:** An autonomous agent writes a production UI change `ΔP` and adds a test `ΔT` that either passes on `BASE_SHA`, only asserts a stub band, or drops existing assertions.
* **When:** The PR triggers `CiTier 1` differential replay.
* **Then:** CI rejects the PR with a `< 20`-line diagnostic stating that `B + ΔT` already passed (or that assertion count dropped) and blocks merge until a real failing-on-base invariant test exists.

### CUJ 3: Graduate an Exploratory Visual Spike to `main`

* **Given:** A developer experiments with layout spacing, theme tokens, or WGSL shaders on a `spike/*` branch or draft PR.
* **When:** They iterate freely without a Red-First failure receipt, then prepare to merge the final design into `main`.
* **Then:** `main` rejects unverified visual-spike flags; the PR merges only after at least one deterministic `CiTier 1` structural, layout, accessibility, or CDP invariant test covers the change.

### CUJ 4: Triage a Web, Arcade, or TUI Regression Under 2 Minutes

* **Given:** A PR modifies `srx-web`, `srx-arcade`, or `srx-tui` and breaks CSP compliance, WebGL2 shader compilation, or terminal alternate-screen cleanup.
* **When:** Only the matching path-scoped `CiTier 1` shard (`ui-web-cdp` or `ui-tui-pty`) runs on Linux.
* **Then:** The job fails with `[T1:CDP]` or `[T1:PTY]`, prints a `< 20`-line counterexample plus one copy-pasteable repro command, and writes a self-contained bundle under `target/ui-artifacts/<surface>/<test-id>/` (DOM + console/CSP JSONL + PNG, or raw `.ansi` + parsed cell grid).

### CUJ 5: Catch Live Window and GPU Swapchain Regressions Before Release (`CiTier 2`)

* **Given:** A change triggers a Metal/Vulkan/DX12 swapchain defect or mixed-DPI scaling glitch that headless `CiTier 1` tests cannot observe.
* **When:** The hosted nightly software-GPU suite (Lavapipe/Wayland, WARP, macOS offscreen) executes, or a maintainer runs `cargo xtask gui verify-live --hardware` before a release.
* **Then:** Nightly failure automatically opens a blocking issue with `git bisect` culprit output and off-Git diff images, and `cargo xtask release readiness` requires a signed hardware attestation before release promotion.

## Technical Plan (Architecture)

### 1. System Architecture Overview (Three Planes)

The architecture separates three orthogonal planes so CI scheduling changes never alter TDD semantics or test oracles:

* **Plane A (TDD Process and Verdict Envelope):** `cargo xtask tdd` contracts, stateless CI differential replay, and a versioned 6-field Verdict Envelope.
* **Plane B (Surface Oracles):** Real view, layout, hit-test, focus, IME, terminal grid, browser CDP, and compiler differential verifiers.
* **Plane C (Execution Cadence):** Path-scoped `CiTier 1` PR shards (`< 5 min` p95) and split `CiTier 2` nightly/hardware verification.

```mermaid
flowchart LR
    A["Developer or Agent"] --> B["xtask tdd DX Helper"]
    B --> C["Pull Request"]
    C --> D["CI Differential Replay"]
    D --> E["Path-Scoped CiTier 1 Shards"]
    E --> F["Merge to main"]
    F --> G["CiTier 2 Nightly Software-GPU"]
    F --> H["Maintainer Hardware Sign-Off"]
```

All three repositories emit the same **6-field Verdict Envelope (`schema_version = 1`)** in YAML/JSONL so `.agents/doors/*` and `srx-flow` stay decoupled from per-repo runners:

| Field | Type | Meaning |
| :--- | :--- | :--- |
| `lane` | string | Gate lane identifier (`ci_tier_1`, `ci_tier_2`, or `verify_lane_2`). |
| `red_proof_status` | enum | `verified`, `compile_fail_opt_in`, `not_required_refactor`, `not_required_test_only`, `exempt_docs`, or `failed`. |
| `green_proof_status` | enum | `pass`, `fail`, or `blocked_missing_prereq`. |
| `invariants_passed` | array | Passed auditor and oracle rule IDs (for example `no_blank_frame`, `hit_test_a11y_parity`). |
| `budget_delta` | map | Wall-clock milliseconds per surface and memory or binary-size deltas where applicable. |
| `counterexamples` | array | Compact (`< 20`-line) causal failures with artifact bundle paths and repro commands. |

### 2. Red-First TDD Engine: Stateless CI Replay and Local DX Helper

#### Authoritative CI Differential Replay (`cargo xtask tdd verify-range --base <sha>`)

CI acts as the sole authoritative Red-First boundary. It does not trust mutable local receipt files.

* Partition `BASE_SHA..HEAD` into production paths (`ΔP`) and test paths (`ΔT`). Auto-exempt doc, `plan/`, `CHANGELOG.d/`, and dossier-only diffs.
* When `ΔP != ∅` and `ΔT != ∅`: create an ephemeral Git worktree at `BASE_SHA` with an isolated `CARGO_TARGET_DIR`, apply only `ΔT`, and execute only affected crate test targets. Require `red_kind` to be a runtime assertion failure (`test_fail`), or an explicit missing-symbol compile failure when the PR declares `--red-compile` for net-new public APIs.
* Run the same targets on `HEAD` (`B + ΔT + ΔP`) and require exit `0`. Call `srx-verify::evaluate_bug_refutation` (`crates/srx-verify/src/lanes.rs:842`) and `srx-verify::evaluate_assertion_balance` (`crates/srx-verify/src/gates.rs:180`) to block assertion drops and newly ignored tests.
* If `ΔP != ∅` and `BASE_SHA + ΔT` passes, fail with: `"New tests pass without production diff ΔP — either ΔP is untested or ΔT is tautological."`
* When `ΔT == ∅` (pure refactor), allow with zero Red ceremony if existing tests pass at both `BASE_SHA` and `HEAD`.
* When `ΔP == ∅` (test-only cleanup), allow if `BASE_SHA + ΔT` passes.
* For cross-submodule PRs (`sharbh` updating a `prangri` or `shulni` pointer), replay the new `sharbh` test against the previous submodule SHA (red) and the updated submodule SHA (green).

#### Worktree-Local DX Helper (`cargo xtask tdd <red|green|status|amend>`)

* Provide fast inner-loop feedback (`< 10 s`) with `--crate <name> --test <filter>`.
* Store session state at `git rev-parse --git-path srx-tdd/session.yaml` so linked worktrees and submodules never collide or dirty `git status`.
* Hash normalized structured failure identity (`crate`, `test_binary`, `test_name`, `failure_kind`, normalized message or diagnostic code with paths, addresses, and line numbers stripped) plus sorted code/test blob hashes (excluding auto-synced docs, `plan/`, and `CHANGELOG.d/`).
* Stamp compact `Srx-Tdd-Receipt: v1:<red_hash>:<green_hash>:<tier>` or `Srx-Tdd-Test: <crate>::<test>` trailers on commits. Do not block intermediate local WIP commits in `pre-commit`; validate in `pre-push`, `xtask flow enqueue`, and CI.
* Recover from flawed red-first tests with `cargo xtask tdd red --amend --reason "<cause>"`, which re-runs the revised test against the pre-fix baseline. On hash mismatch, `tdd green` prints the changed symbol and recovery command.
* **Branch-boundary cushioning:** Allow unverified visual exploration on `spike/*` branches and draft PRs. Reject visual-spike exemptions on merge into `main` until at least one deterministic `CiTier 1` structural, layout, accessibility, or CDP invariant covers the change.

### 3. Desktop (`srx-ui`) `gpui-headless` Split and Always-On Structural Frame Auditor

* **Feature split preserving `K-INV-15`:**
  * Add `gpui-headless = ["dep:gpui", "gpui/test-support"]` to `crates/srx-ui/Cargo.toml` without `gpui_platform` (no Wayland, X11, or Metal dependencies).
  * Change `gpui-native` to `["gpui-headless", "dep:gpui_platform"]`.
  * Keep `srx-ui --no-default-features` free of `gpui` so `crates/srx-xtask/src/gui.rs` (`K-INV-15`) stays green. If `cargo deny check --config deny.toml --features srx-ui/gpui-headless` flags any transitive crate in `gpui/test-support`, fall back to an excluded `crates/srx-ui-harness` crate.
* **Explicit pixel boundary:**
  * GPUI `VisualTestContext` runs a stub renderer (no RGBA pixels). Use it strictly for real `SharbhDesktopView::render` layout, hitboxes, click propagation, focus, and IME.
  * Use `HeadlessDesktopBackend` (`srx-drive`) for Track A software-pixel swatches and workloads.
  * Use `prangri` (`pn-render::SoftwareCompositor` + `pn-diff`) for Track B software-pixel, layout, and widget invariants.

```mermaid
flowchart TD
    A["Real View or Widget Render"] --> B["Scene, Layout, and Hitbox Tree"]
    B --> C["Structural Frame Auditor"]
    C --> D["Five-Law Check"]
    D -->|Pass| E["Verdict Envelope pass"]
    D -->|Fail| F["Compact Counterexample and Artifact Bundle"]
```

* **Always-On Structural Frame Auditor (`O(N)` debug/test hook):**
  Enabled on every test frame across `srx-ui`, `pn-core`/`pn-render`/`pn-widgets`, `srx-tui`, and `srx-web`:
  1. *No Blank Frame:* Non-empty viewport emits visible draw primitives with non-zero foreground/background contrast delta.
  2. *No Accidental Overlap or Clip:* Non-overlay sibling layout rects have zero intersection area; interactive controls stay inside viewport or scroll bounds. Intentional overlaps (tooltips, badges, shadows) declare `Overlay` or `Decorative` roles.
  3. *Safety Capsule Non-Occlusion:* `SafetyCapsuleCard` and security modals occupy the top z-band with zero overlap from lower bands.
  4. *Zero Dead Controls (Hit-Test and `AccessKit`/ARIA Parity):* Interactive nodes meet minimum target size, resolve to themselves at their center hit-test point, stop click propagation where nested, and stay reachable via keyboard focus without traps or loss to `None`.
  5. *Dynamic Contrast Law:* Verify WCAG/APCA contrast directly against resolved foreground and background tokens (reusing Prangri's 44-state WCAG/CVD math).
* **Property fuzzing:** Run `proptest` sweeps across viewports (`320x240` to `3840x2160`), DPI (`1x`, `1.5x`, `2x`, `3x`), font scales (`0.8x`–`2.0x`), 0/1/10k rows, and RTL/CJK/IME preedit strings. Ban whole-app screen golden PNGs from `CiTier 1`; restrict exact PPM goldens to deterministic low-level primitives (`pn-diff`, `srx-drive` swatches).
* **Phase 0 proof-of-concept fixes (Red-First):**
  * Wire `window.handle_input(...)` in `SharbhDesktopView::render` (`crates/srx-ui/src/gpui_app.rs`), cover the remaining 7 `InputTarget` variants in `crates/srx-ui/src/gpui/input.rs`, and implement real range/point math in `bounds_for_range` and `character_index_for_point`.
  * Add `cx.stop_propagation()` to `palette-card` (`crates/srx-ui/src/gpui/palette.rs:77-94`) and `code-tab-close-{rel}` (`crates/srx-ui/src/gpui/code.rs:86-96`).

### 4. Surface Oracles: TUI, Pure-Rust Loopback CDP, Prangri, and Shulni

* **TUI (`srx-tui`):** Use `ratatui::backend::TestBackend` for 95% of deterministic cell-grid, clipping, overlay, and keystroke assertions. Add 2–3 Unix real-PTY smoke tests reusing `srx-pty-sys` and `AlacrittyVtBackend` (`TERM=xterm-256color`, `80x24` and `120x40`, predicate waits with bounded timeouts, zero fixed `sleep`, strict process-group cleanup). Keep Windows ConPTY in `CiTier 2` until parity is proven.
* **Web and Arcades (`srx-web`, `srx-arcade`, `pn-arcade`, `sn-arcade`):**
  * Implement a ~350-LOC zero-dependency pure-Rust loopback CDP client inside `xtask` (`std::net::TcpStream`, HTTP `/json/version`, RFC 6455 loopback WebSocket with inline SHA-1/Base64, minimal JSON-RPC). No Node.js, Playwright, `tokio`, `reqwest`, or `hyper`.
  * Run checks via CDP `Runtime.evaluate` in an isolated inspector world so `srx-web`'s `0 B` JS and `script-src 'none'` CSP remain intact.
  * Pin a Chrome-for-Testing revision with SHA-256 verification. Launch WebGL2 arcades with `--headless=new --use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader`. Use ephemeral `127.0.0.1:0` ports, per-run temp profile directories, and RAII kill-on-drop process groups.
  * Resolve binary via `SRX_CHROMIUM_BIN` -> pinned cache -> system Chrome/Chromium. Fail closed in CI; report `Blocked_MissingPrereq` locally under `AirgapLocal`.
  * Verify zero console/page/CSP errors, non-null WebGL2 context, non-monochrome framebuffer sample, ARIA/bounds non-overlap, and 1 real input state transition.
* **Prangri (`pn-*`):** Add pointer hit-testing across `OverlayDispatcher`, scroll viewports, focus/IME invariants, and the `Structural Frame Auditor` on pure-Rust `pn-*` crates (`pn-render::SoftwareCompositor`, `pn-diff`, `pn-widgets`). Keep `pn-ffi --features link-wave2` parity in a separate CI job. Do not change hardcoded `.srx/gates.yaml` counts (`20 + 8`).
* **Shulni (`srx-sn`):** Run negative and diagnostic compiler tests through `cargo test` assertions (never raw `srx-sn` exit codes). Tag C11 differential receipts with target triple and compiler family (`gcc`/`clang`/`msvc`). Compare the SSA IR reference interpreter against strict ISO C11 (`-std=c11 -pedantic-errors -Werror -fsanitize=undefined,address`). Add `sn-arcade` CDP smoke. Do not change hardcoded `.srx/gates.yaml` (`18 + 7`) or `tasks.yaml` (`30`) counts.

### 5. Observability, Diagnostics, and Artifact Bundle Contract

* **Stable prefixes:** `[T1:LAYOUT]`, `[T1:HITTEST]`, `[T1:IME]`, `[T1:PTY]`, `[T1:CDP]`, `[T1:SHULNI]`, `[T2:GPU]`, and `[T2:VISUAL]`, explicitly naming PR-blocking (`CiTier 1`) vs. nightly/pre-release (`CiTier 2`) status.
* **Compact `< 20`-line causal counterexamples** for local `7B`–`14B` and cloud agent repair loops:
  * UI: `OVERLAP(node=#save_btn [120..180,40..64], node=#cancel_btn [170..230,40..64], viewport=800x600@2x)` or `DEAD_CONTROL(target=#submit, actual_hit=#toast_backdrop, point=150,52)`.
  * TUI: minimal `(row, col, expected_cell, actual_cell)` diff plus keystroke sequence.
  * Shulni: minimal shrunk `.sn` reproducer, IR-vs-C11 divergence, and source-map span.
* **Self-contained artifact bundle under `target/ui-artifacts/<surface>/<test-id>/`:**
  * GPUI/Prangri: layout bounds JSON, hitbox z-stack, focus/IME snapshot, `before.ppm`/`after.ppm`/`heatmap.ppm`.
  * TUI: raw `.ansi` capture, parsed `AlacrittyVtBackend` cell grid (`.txt`), dimensions.
  * Web/Arcade: DOM `outerHTML`, console/`pageerror`/CSP JSONL log, PNG screenshot.
  * Print one copy-pasteable repro command (`cargo xtask test ui --tier 1 --case <id> --artifacts <dir>`) and a `--json` per-surface wall-clock duration summary.
* **Triage states:** Emit `Pass`, `Fail`, or `Blocked_MissingPrereq` explicitly (never silently pass on missing prerequisites).

### 6. Trinity Governance, `CiTier 1` Shards, and `CiTier 2` Split

* **Normative routing (single owner, next free ADR slot on landing):**
  * `SharbhDev/sharbh`: `adr/0021-tdd.md` (targeting the next free ADR slot on landing; `design/morph.md` also proposes `adr/0021-morph.md`), `specs/verify.md`, `specs/surfaces.md`, update `principles/determinism.md` (`P-04`) and `principles/toolkit.md` (`P-12`) gate tables (no `P-16`).
  * `SharbhDev/prangri`: `adr/0008-testing.md` (next after `0007-airgap-proximity.md`), `specs/renderer.md`, port std-only `sha256.rs` into `pn-xtask` (`MIT OR Apache-2.0`).
  * `SharbhDev/shulni`: `adr/0006-testing.md` (next after `0005-trinity-authority.md`), `specs/sn.md`, port std-only `sha256.rs` into `sn-xtask`.
  * Keep `.agents/doors/{fix,ship,land}.md` updates under `MAX_DOOR_BYTES = 3500` (`crates/srx-flow/src/doors.rs`) and ASD-STE100 compliant; re-render and verify across all 3 repos (`docs check`, `agents check`).
* **Path-scoped parallel `CiTier 1` shards (`<= 4 min` p95 Linux-first fast path):**
  * `ui-headless-desktop`: `srx-ui`, `srx-kit`, `srx-drive`, `gpui` changes.
  * `ui-tui-pty`: `srx-tui`, `srx-pty`, `srx-pty-sys`, `srxd` changes.
  * `ui-web-cdp`: `srx-web`, `srx-webview`, `*-arcade*`, `*-site*` changes (warm pooled Chromium with disposable incognito contexts).
  * `sn-differential`: `shulni` compiler and runtime changes.
  * Run macOS and Windows matrices on merge-queue, release, and platform-specific paths (`vendor/gpui_platform_apple`, `pn-platform`, `srx-*-sys`, WGSL shaders).
* **Path-triggered `CiTier 2` escalation and honest infrastructure split:**
  * Run targeted `CiTier 2` smoke checks on PRs touching platform windowing, GPU swapchains, IME, or shaders.
  * Split `CiTier 2` into (a) hosted nightly software-GPU runners (Lavapipe + headless Wayland/Xvfb, Windows WARP, macOS offscreen) with automatic `git bisect` and blocking issue creation, and (b) signed maintainer hardware pre-release verification (`cargo xtask gui verify-live --hardware`) wired into `cargo xtask release readiness`.
  * Store `CiTier 2` visual baselines outside Git in content-addressed artifact storage keyed by SHA-256 manifest. Never attach self-hosted GPU runners to untrusted PRs.
* **Submodule CI hygiene:** Replace hardcoded `SHULNI_SHA` in `prangri/.github/workflows/ci.yml:62` with a checked-in lockfile, and remove `continue-on-error: true` on `track-b-sn` (`sharbh/.github/workflows/ci.yml:471`) once stabilized.

## Alternatives Considered

### Alternative A: Local Hash-Bound `xtask tdd red`/`green` Receipt as Sole Enforcement Authority

* **Pros:** Gives immediate local feedback without cloning a base worktree in CI.
* **Cons:** Autonomous agents can spoof local receipts with throwaway assertions, helper-file edits, or `git stash` backdating. Raw `stderr` hashes flake across paths, addresses, and compilers. Local receipts break on `git rebase`, `cargo fmt`, `srx-docgen sync`, and parallel Refinery worktrees.
* **Reason for Rejection:** Rejected by author: local receipts cannot serve as an unspoofable enforcement boundary. Demoted to a worktree-local DX helper; CI stateless differential replay holds enforcement authority.

### Alternative B: Prose-Only TDD Rules in `.agents/doors/*` Without Mechanical Gating

* **Pros:** Zero implementation cost and zero CI runtime overhead.
* **Cons:** `.agents/doors/fix.md` already instructs agents to write a failing test first, yet mocked desktop stubs and 3 live `srx-ui` bugs still pass every gate.
* **Reason for Rejection:** Rejected by author: prose rules without mechanical checks fail under autonomous agents and hurried edits.

### Alternative C: Mergeable `--visual-spike` Exemption Flag on `main`

* **Pros:** Allows quick iteration on layout and shader experiments directly in pull requests.
* **Cons:** Autonomous agents optimize for green checks and drain self-applied exemption flags whenever writing a failing UI test is hard.
* **Reason for Rejection:** Rejected by author: unverified UI spikes must not bypass `main` gates. Replaced by `spike/*` branch and draft PR isolation requiring at least one `CiTier 1` invariant before merge.

### Alternative D: Whole-Screen Golden PNG Diffs in `CiTier 1`

* **Pros:** Detects arbitrary visual changes across an entire rendered window.
* **Cons:** Font hinting, anti-aliasing, and GPU driver updates cause chronic false failures across OSes. Agents learn to update golden files blindly, and committed PNGs bloat Git history.
* **Reason for Rejection:** Rejected by author: high churn and low signal in PR gates. Replaced by the always-on `Structural Frame Auditor` and primitive-only deterministic PPM goldens.

### Alternative E: Playwright, Node.js, or `chromiumoxide` Inside `xtask` or Workspace

* **Pros:** Reuses mature third-party browser automation libraries.
* **Cons:** Violates zero-dependency pure-Rust `xtask` rules, breaks `K-INV-15` bans on `tokio`, `hyper`, `reqwest`, and `native-tls`, and adds a Node.js runtime dependency.
* **Reason for Rejection:** Rejected by author: violates clean-room pure-Rust and `K-INV-15` constraints. Replaced by a ~350-LOC zero-dependency pure-Rust loopback CDP client.

### Alternative F: Broad Real-PTY Suite for All TUI Tests and Windows ConPTY in `CiTier 1`

* **Pros:** Exercises OS PTY behavior on every terminal test case.
* **Cons:** Slow under CI contention and flaky under Windows ConPTY escape normalization and EOF races.
* **Reason for Rejection:** Rejected by author: high latency and flake risk for grid logic that `TestBackend` tests in microseconds. Replaced by `TestBackend` for 95% of tests plus 2–3 Unix real-PTY `AlacrittyVtBackend` smoke tests in `CiTier 1`, with Windows ConPTY in `CiTier 2`.

### Alternative G: Unconditional 3-OS + Chromium + GPUI Matrix on Every Pull Request

* **Pros:** Runs every surface check on every OS before every merge.
* **Cons:** Exceeds the `< 5 min` PR budget and multiplies macOS runner costs (`10x` Linux minutes). `sharbh/.github/workflows/ci.yml:27` already limits private PRs to `ubuntu-latest`.
* **Reason for Rejection:** Rejected by author: breaks PR latency and runner budget limits. Replaced by path-scoped Linux-first `CiTier 1` shards plus path-triggered `CiTier 2` escalation.

### Alternative H: Shared Cross-Repo Rust Crate for the Trinity TDD Runner

* **Pros:** Keeps TDD receipt logic in a single Rust crate.
* **Cons:** `sharbh`, `prangri`, and `shulni` are separate Git repositories with `MIT` vs. `Apache-2.0` licensing and zero-dependency `std`-only `xtask` crates.
* **Reason for Rejection:** Rejected by author: breaks independent submodule builds and zero-dependency `xtask` invariants. Replaced by a versioned 6-field Verdict Envelope with golden conformance vectors.

### Alternative I: Defer All `CiTier 2` Live-Window Verification Until Post-`0.1.0`

* **Pros:** Defers GPU runner setup and maintenance until native windows ship broadly.
* **Cons:** Leaves real swapchain, OS IME, and mixed-DPI defects silent until release candidates.
* **Reason for Rejection:** Rejected by author: swapchain and IME regressions must surface before release. Scoped down to hosted nightly software-GPU runners plus signed maintainer hardware pre-release sign-off.

--------------------------------------------------------------------------------

## Non-Functional Requirements

* **Security and Privacy:**
  * Do not attach self-hosted GPU GUI runners to untrusted public pull requests.
  * Bind headless Chromium CDP strictly to `127.0.0.1:0` with per-run temporary profile directories and RAII kill-on-drop cleanup.
  * Keep `srx-web` at `0 B` JavaScript and `script-src 'none'` CSP; execute CDP checks in an isolated inspector world.
  * Preserve `K-INV-15` walls, `deny.toml` license allowlists, zero-dependency `xtask` crates, and `MIT`/`Apache-2.0` boundaries.
  * Fail closed in CI when Chromium or a required oracle is absent; emit `Blocked_MissingPrereq` locally under `AirgapLocal`.
* **Performance and Latency:**
  * Local `cargo xtask tdd` inner loop completes in `< 10 s` for targeted crate and test filters.
  * Each path-scoped `CiTier 1` shard completes in `<= 4 min` p95 (`< 5 min` total PR wall-clock budget).
  * Keep the `O(N)` `Structural Frame Auditor` within `1–3 ms` per test frame and compile it out of release and frame-pacing benchmarks.
  * Cap inline causal counterexamples at `< 20` lines so local `7B`–`14B` models fix defects without blowing context budgets.
  * Store `CiTier 2` visual baseline PNGs outside Git, keyed by SHA-256 manifest, to prevent repository clone bloat.
* **Rollout and Rollback:**
  * Execute a 4-phase grandfathered rollout:
    1. **Phase 0:** Freeze ADRs/specs and land `srx-ui` `gpui-headless` PoC fixing `input.rs`, `palette.rs`, and `code.rs`.
    2. **Phase 1:** Add `sn-xtask tdd` / `shulni` differential checks and `pn-xtask tdd` / `prangri` hit-test invariants in `mode: warn`.
    3. **Phase 2:** Add `srx-xtask tdd`, `srx-tui` PTY smoke, loopback CDP, CI replay job, and concise `.agents/doors/*` updates in `mode: warn`.
    4. **Phase 3:** Drain active worktrees and set `enforce_since: <cutover-sha>` and `mode: enforce` (`shulni` -> `prangri` -> `sharbh`).
    5. **Phase 4:** Promote `CiTier 2` into `cargo xtask release readiness` after 7 consecutive clean nightly runs.
  * Rollback is a 1-line config revert (`mode: warn`) in `.srx/tdd.yaml` with zero schema or code rollback.

--------------------------------------------------------------------------------

### Additional Resources

* [Design Index](./README.md) — Sharbh technical design document index.
* [Parallel Workflows](./workflows.md) — Worktree and Refinery parallel execution rules.
* [Verification Specification](../specs/verify.md) — Risk-tiered verification lanes and anti-cheat gates.
* [Surfaces Specification](../specs/surfaces.md) — Surface contracts across desktop, TUI, web, and mobile.
* [Research Index](../research/README.md) — Verified academic literature catalog and 12 domain briefs.
* `crates/srx-ui/src/backend.rs` (`HeadlessDesktopBackend` flat-band stub) and `crates/srx-ui/src/gpui_app.rs` (`SharbhDesktopView::render`).
* `crates/srx-ui/src/gpui/input.rs`, `crates/srx-ui/src/gpui/palette.rs`, and `crates/srx-ui/src/gpui/code.rs` (Phase 0 live bug targets).
* `crates/srx-verify/src/lanes.rs:842` (`evaluate_bug_refutation`), `crates/srx-verify/src/gates.rs:180` (`evaluate_assertion_balance`), and `crates/srx-xtask/src/gui.rs` (`K-INV-15` wall).
* `prangri/crates/pn-shell/src/workbench.rs`, `prangri/crates/pn-render/src/compositor.rs`, and `prangri/crates/pn-diff/src/lib.rs`.
* `shulni/crates/srx-sn/tests/conformance.rs` and `crates/srx-xtask/src/sn.rs`.

### Future Improvements

* **Nightly Mutation Audits:** Wire `srx-verify::DeterministicMutationRunner` (`crates/srx-verify/src/lanes.rs:949`) into periodic nightly runs to detect surviving tautological UI assertions.
* **Windows ConPTY Promotion:** Move Windows ConPTY real-PTY smoke tests from `CiTier 2` into `CiTier 1` after ConPTY sequence parity stabilizes.
* **Prangri Live OS-Leaf Suite:** Add live OS window and swapchain tests for `prangri/probes/os-leaf` once `pn-platform` graduates from Objective-C prototype spikes.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

### Target Files to Create/Modify

#### Phase 0 — Spec Freeze and `srx-ui` Headless Proof of Concept (`sharbh`)

##### 1. `adr/0021-tdd.md` (Create)

* **Type / Scope:** Architecture Decision Record (ASD-STE100 Issue 9)
* **Proposed Changes:** Freeze the `schema_version = 1` 6-field Verdict Envelope, stateless CI differential replay (`BASE_SHA + ΔT` red, `HEAD` green), `spike/*` branch isolation, `CiTier 1`/`CiTier 2` definitions, and `Interop` CDP boundaries. Targets the next free ADR slot on landing (`design/morph.md` also proposes `adr/0021-morph.md`).

##### 2. `specs/verify.md` (Modify)

* **Type / Scope:** Normative Specification
* **Proposed Changes:** Add the TDD Red-First replay contract, `srx-verify::evaluate_bug_refutation` and `evaluate_assertion_balance` integration rules, normalized failure identity format, and `CiTier 1`/`CiTier 2` runtime budgets.

##### 3. `specs/surfaces.md` (Modify)

* **Type / Scope:** Normative Specification
* **Proposed Changes:** Specify the 5-law `Structural Frame Auditor`, the `gpui-headless` vs. `HeadlessDesktopBackend` boundary, the `srx-tui` `TestBackend`/Unix-PTY oracle, and the isolated-world CDP oracle preserving `0 B` JS and `script-src 'none'`.

##### 4. `principles/determinism.md` and `principles/toolkit.md` (Modify)

* **Type / Scope:** Core Principles (`P-04`, `P-12`)
* **Proposed Changes:** Update gate tables to reference `adr/0021-tdd.md` and the `Structural Frame Auditor`. Do not create `P-16`.

##### 5. `.srx/ste-glossary.toml` (Modify)

* **Type / Scope:** Controlled Vocabulary Configuration
* **Proposed Changes:** Register Technical Names `TddReceipt`, `CdpOracle`, `CiTier`, and `StructuralFrameAuditor` so `srx-docgen` accepts them cleanly.

##### 6. `.srx/tdd.yaml` (Create)

* **Type / Scope:** Repository TDD Policy Config
* **Proposed Changes:** Declare `schema_version: 1`, `mode: warn`, `enforce_since: null`, auto-exempt path globs (`plan/**`, `CHANGELOG.d/**`, `dossiers/**`, `*.md`), and the pinned Chrome-for-Testing revision with SHA-256 checksum.

##### 7. `crates/srx-ui/Cargo.toml` (Modify)

* **Type / Scope:** Crate Manifest
* **Proposed Changes:** Add `gpui-headless = ["dep:gpui", "gpui/test-support"]` without `gpui_platform`, and update `gpui-native` to `["gpui-headless", "dep:gpui_platform"]`. Keep `srx-ui --no-default-features` free of `gpui` to preserve `K-INV-15`. Fallback: create an excluded `crates/srx-ui-harness` crate if `deny.toml` flags any transitive crate under `gpui/test-support`.

##### 8. `crates/srx-ui/src/gpui/auditor.rs` (Create) and `crates/srx-ui/src/gpui/mod.rs` (Modify)

* **Type / Scope:** Rust Debug/Test UI Auditor Module
* **Proposed Changes:** Define `StructuralFrameAuditor` (`O(N)` pass over scene, layout, hitbox, focus, and `AccessKit` nodes), `RoleTag` (`Overlay`, `Decorative`), and the 5 law checks. Emit `< 20`-line counterexamples prefixed `[T1:LAYOUT]`, `[T1:HITTEST]`, or `[T1:IME]` and write failure bundles to `target/ui-artifacts/gpui/<test-id>/`. Compile out of release and frame-pacing benchmark builds.

##### 9. `crates/srx-ui/src/gpui_app.rs` (Modify)

* **Type / Scope:** Desktop View Root
* **Proposed Changes:** Register `window.handle_input(...)` inside `SharbhDesktopView::render` so OS and headless IME events reach `EntityInputHandler`.

##### 10. `crates/srx-ui/src/gpui/input.rs` (Modify)

* **Type / Scope:** GPUI IME Input Handler
* **Proposed Changes:** Complete `active_text_slice` and `active_text_slice_mut` for all 13 `InputTarget` variants (adding `WorkspaceSearch`, `EditorCanvas`, `SessionCommand`, `TerminalLive`, `BrowserUrl`, `SchedulePrompt`, `ScheduleCron`). Implement UTF-16 range and point coordinate math in `bounds_for_range` and `character_index_for_point`.

##### 11. `crates/srx-ui/src/gpui/palette.rs` and `crates/srx-ui/src/gpui/code.rs` (Modify)

* **Type / Scope:** GPUI Modal and Tab Presenters
* **Proposed Changes:** Call `cx.stop_propagation()` inside `palette-card` and `code-tab-close-{rel}` click handlers so clicks do not bubble to `palette-scrim` or `code-tab-{rel}`.

##### 12. `crates/srx-ui/tests/gpui_headless_e2e.rs` (Create)

* **Type / Scope:** Integration and Property Test Suite
* **Proposed Changes:** Add Red-First `VisualTestContext` tests verifying IME delivery, `palette-card` and `code-tab-close` click isolation, `SafetyCapsuleCard` top-band non-occlusion, keyboard focus reachability, and `proptest` sweeps across viewports (`320x240` to `3840x2160`), DPI (`1x`–`3x`), font scales (`0.8x`–`2.0x`), 0/1/10k rows, and RTL/CJK/IME strings.

#### Phase 1 — Leaf Repos (`shulni` and `prangri`, Advisory `mode: warn`)

##### 13. `shulni/adr/0006-testing.md` (Create), `shulni/specs/sn.md` (Modify), `shulni/.srx/tdd.yaml` (Create), `shulni/.srx/ste-glossary.toml` (Modify)

* **Type / Scope:** Submodule Governance and Config (`SharbhDev/shulni`)
* **Proposed Changes:** Add thin adoption ADR linking `sharbh/adr/0021-tdd.md`, specify normalized failure identity and toolchain-tagged differential C11 rules, add advisory `tdd.yaml`, and register glossary terms. Do not modify `shulni/.srx/gates.yaml` (`18 + 7`) or `tasks.yaml` (`30`).

##### 14. `shulni/crates/sn-xtask/src/{sha256.rs,tdd.rs,cdp.rs}` (Create) and `main.rs`, `hook.rs` (Modify)

* **Type / Scope:** Zero-Dependency Automation Runner (`std`-only)
* **Proposed Changes:** Port `std`-only SHA-256, implement `cargo xtask tdd <red|green|status|amend|verify-range>` emitting the 6-field Verdict Envelope with golden conformance unit tests, add the ~350-LOC loopback CDP driver for `sn-arcade`, and replace the no-op `hook pre-tool` stub with `pre-push` validation.

##### 15. `shulni/crates/srx-sn/tests/differential.rs` (Create) and `shulni/crates/sn-arcade/tests/smoke.rs` (Create)

* **Type / Scope:** Compiler Differential and Arcade Smoke Tests
* **Proposed Changes:** Compare the SSA IR reference interpreter against strict ISO C11 (`-std=c11 -pedantic-errors -Werror -fsanitize=undefined,address`) with target-triple/compiler tags and minimal shrunk `.sn` counterexamples (`[T1:SHULNI]`). Add `sn-arcade` shader and WASM instantiation smoke tests.

##### 16. `shulni/.agents/doors/{fix.md,ship.md,land.md}` (Modify) and `shulni/.github/workflows/ci.yml` (Modify)

* **Type / Scope:** Agent Doors and CI Workflow
* **Proposed Changes:** Add concise `cargo xtask tdd` steps (re-render with `cargo xtask agents render`). Add `tdd-replay`, `sn-differential`, and path-filtered `sn-arcade` CDP jobs.

##### 17. `prangri/adr/0008-testing.md` (Create), `prangri/specs/renderer.md` (Modify), `prangri/.srx/{tdd.yaml,shulni.lock}` (Create), `prangri/.srx/ste-glossary.toml` (Modify)

* **Type / Scope:** Submodule Governance and Config (`SharbhDev/prangri`)
* **Proposed Changes:** Add thin adoption ADR linking `sharbh/adr/0021-tdd.md`, specify `OverlayDispatcher` hit-test and auditor invariants, add advisory `tdd.yaml`, register glossary terms, and replace hardcoded `SHULNI_SHA` with `shulni.lock`. Do not modify `prangri/.srx/gates.yaml` (`20 + 8`).

##### 18. `prangri/crates/pn-xtask/src/{sha256.rs,tdd.rs,cdp.rs}` (Create) and `main.rs`, `hook.rs` (Modify)

* **Type / Scope:** Zero-Dependency Automation Runner (`std`-only, `MIT OR Apache-2.0`)
* **Proposed Changes:** Port `std`-only SHA-256, implement `cargo xtask tdd` with golden conformance unit tests, add the ~350-LOC loopback CDP driver for `pn-arcade`, and wire active hook checks.

##### 19. `prangri/crates/pn-core/src/auditor.rs` (Create) and `prangri/crates/pn-shell/tests/hittest_and_overlay.rs` (Create)

* **Type / Scope:** Toolkit Auditor and Integration Test Suite
* **Proposed Changes:** Implement the 5-law `StructuralFrameAuditor` over `SrxDisplayList` and `AccessKit`. Add pointer hit-testing across `OverlayDispatcher`, scroll viewports, focus traversal, and IME invariants on pure-Rust `pn-*` crates.

##### 20. `prangri/.agents/doors/{fix.md,ship.md,land.md}` (Modify) and `prangri/.github/workflows/ci.yml` (Modify)

* **Type / Scope:** Agent Doors and CI Workflow
* **Proposed Changes:** Add concise `cargo xtask tdd` pointers (re-render with `cargo xtask agents render`), read `prangri/.srx/shulni.lock`, and add `tdd-replay` plus path-filtered `pn-arcade` CDP jobs.

#### Phase 2 — `sharbh` TDD Engine, TUI/CDP Harnesses, Doors, and Parallel `CiTier 1` (Advisory `mode: warn`)

##### 21. `crates/srx-xtask/src/tdd.rs` (Create)

* **Type / Scope:** Zero-Dependency Automation Runner (`std`-only)
* **Proposed Changes:** Implement `cargo xtask tdd <red|green|status|amend|verify-range>`: store worktree-local state via `git rev-parse --git-path srx-tdd/session.yaml`, hash normalized failure identity and code-only blob hashes using `sha256.rs`, emit `Srx-Tdd-*` trailers, execute ephemeral `BASE_SHA + ΔT` and cross-submodule replay with isolated `CARGO_TARGET_DIR`, call `srx-verify::evaluate_bug_refutation` and `evaluate_assertion_balance`, and output the 6-field Verdict Envelope with golden conformance unit tests.

##### 22. `crates/srx-xtask/src/cdp.rs` (Create)

* **Type / Scope:** Zero-Dependency Pure-Rust Loopback CDP Client (~350 LOC)
* **Proposed Changes:** Implement `std::net::TcpStream` HTTP `/json/version` discovery, RFC 6455 loopback WebSocket framing with inline SHA-1/Base64, minimal JSON-RPC, isolated `Runtime.evaluate`, SwiftShader WebGL2 flags, ephemeral `127.0.0.1:0` ports, per-run temp profiles, RAII kill-on-drop, `Blocked_MissingPrereq` offline reporting, and `target/ui-artifacts/cdp/` bundle export.

##### 23. `crates/srx-xtask/src/{gui.rs,hook.rs,dispatch.rs,lib.rs}` (Modify) and `.githooks/pre-push` (Modify)

* **Type / Scope:** CLI Dispatch, Hooks, and Dependency Wall
* **Proposed Changes:** Extend `gui wall` to verify `gpui-headless` against `K-INV-15`, wire `tdd` and `test ui --tier 1|2 --json` subcommands, validate receipts in `pre-push` without blocking WIP commits in `pre-commit`, and add `gui verify-live --hardware` signed attestation output.

##### 24. `crates/srx-tui/tests/grid_and_pty.rs` (Create)

* **Type / Scope:** TUI Integration Test Suite
* **Proposed Changes:** Add deterministic `TestBackend` cell-grid, clipping, overlay, and keystroke assertions (95%) plus 2–3 Unix real-PTY smoke tests reusing `srx-pty-sys` and `AlacrittyVtBackend` (predicate waits, zero fixed `sleep`, process-group cleanup, `.ansi` and `.txt` grid artifact bundle).

##### 25. `crates/srx-web/tests/cdp_smoke.rs` (Create)

* **Type / Scope:** Web and Arcade Loopback CDP Test Suite
* **Proposed Changes:** Test `srx-web` (CSS `:has(#mode-day:checked)`, zero CSP violations under `script-src 'none'`, SVG icons) and `srx-arcade` (WASM boot, non-null WebGL2 context, non-monochrome framebuffer sample, 1 real input state transition) via `srx-xtask/src/cdp.rs`.

##### 26. `.agents/doors/{fix.md,ship.md,land.md}` (Modify)

* **Type / Scope:** Canonical Agent Doors
* **Proposed Changes:** Add concise imperative `cargo xtask tdd` instructions staying strictly below `MAX_DOOR_BYTES = 3500` and passing ASD-STE100 lint. Re-render across all 6 runtimes with `cargo xtask flow agents render`.

##### 27. `.github/workflows/ci.yml` (Modify)

* **Type / Scope:** CI Workflow
* **Proposed Changes:** Add path-scoped parallel `CiTier 1` jobs (`tdd-replay`, `ui-headless-desktop`, `ui-tui-pty`, `ui-web-cdp`, `sn-differential`) targeting `<= 4 min` p95 on Linux PRs, macOS/Windows on platform paths and merge queues, and path-triggered `CiTier 2` smoke escalation. Remove `continue-on-error: true` from `track-b-sn` once stabilized.

#### Phase 3 — Grandfathered Enforcement Cutover (`shulni` -> `prangri` -> `sharbh`)

##### 28. `shulni/.srx/tdd.yaml`, `prangri/.srx/tdd.yaml`, and `.srx/tdd.yaml` (Modify)

* **Type / Scope:** Policy Cutover Config
* **Proposed Changes:** After draining active worktrees and observing clean advisory runs, switch `mode: enforce` and set `enforce_since: <cutover-sha>` in order (`shulni`, then `prangri`, then `sharbh` plus submodule pin updates). Rollback changes `mode` back to `warn`.

#### Phase 4 — `CiTier 2` Nightly Software-GPU and Release Readiness Promotion

##### 29. `.github/workflows/ui-nightly.yml` (Create)

* **Type / Scope:** Scheduled Nightly CI Workflow
* **Proposed Changes:** Run hosted software-GPU checks on `schedule` and `workflow_dispatch` (Linux Lavapipe + headless Wayland/Xvfb, Windows WARP, macOS offscreen), compare against off-Git SHA-256 baseline manifests, and run automated `git bisect` plus blocking issue creation on failure.

##### 30. `crates/srx-xtask/src/release.rs` (Modify)

* **Type / Scope:** Release Readiness Gate
* **Proposed Changes:** Require 7 consecutive clean `ui-nightly.yml` runs and a valid signed maintainer `cargo xtask gui verify-live --hardware` attestation inside `cargo xtask release readiness`.

### Verification Plan

* **Compilation and Build:** Run `cargo check --workspace --offline`, `cargo check -p srx-ui --features gpui-headless --offline`, `cargo build --manifest-path prangri/Cargo.toml --offline`, and `cargo build --manifest-path shulni/Cargo.toml --offline`.
* **Unit, Property, and Conformance Tests:** Run `cargo test -p srx-ui --features gpui-headless --offline`, `cargo test -p srx-tui -p srx-web -p srx-verify -p srx-xtask --offline`, plus `cargo test` in `prangri` (`pn-core`, `pn-render`, `pn-shell`, `pn-xtask`) and `shulni` (`srx-sn`, `sn-arcade`, `sn-xtask`). Confirm golden 6-field Verdict Envelope conformance tests pass in all three `xtask` crates.
* **Static Analysis, Linting, and Dependency Walls:** Run `cargo fmt --check`, `cargo clippy --all-targets --offline -- -D warnings`, `cargo deny check --config deny.toml --features srx-ui/gpui-headless`, `cargo xtask gui wall` (`K-INV-15`), `cargo xtask docs check`, and `cargo xtask flow agents check`. Run `cargo xtask docs check`, `agents check`, and `gates check` inside `prangri` and `shulni`, verifying zero changes to `.srx/gates.yaml` counts.
* **E2E, Differential, and Performance Gates:**
  * Run `cargo xtask tdd verify-range --base origin/main` against one intentionally tautological PR (must fail) and one real Red-First fix from Phase 0 (must pass).
  * Run `cargo xtask test ui --tier 1 --json` and verify `< 5 min` p95 total wall-clock runtime across all shards with `0%` flake.
  * Verify `target/ui-artifacts/` bundles and `< 20`-line `[T1:*]` counterexamples on an induced failure.
  * Require 7 consecutive clean `ui-nightly.yml` runs and one signed `cargo xtask gui verify-live --hardware` attestation before enabling Phase 4 release blocking.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test overfitting motivates stateless CI differential replay and assertion-balance checks. |
| [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) | `threat` | [verification](../research/verification.md) | Hardened oracle testing highlights why test harnesses need checks against false greens. |
| [`10.1145/1538788.1538814`](https://doi.org/10.1145/1538788.1538814) | `adopt` | [verification](../research/verification.md) | Compiler verification grounds Shulni differential SSA IR vs. strict ISO C11 testing. |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | UI toolkit survey informs the `gpui-headless` and `prangri` structural-auditor split. |
| [`2612.11350v1`](https://arxiv.org/abs/2612.11350v1) | `baseline` | [fuzzing](../research/fuzzing.md) | Autonomous fuzzing informs `proptest` sweeps across viewports, DPI, font scales, and IME inputs. |
| [`2412.06090v1`](https://arxiv.org/abs/2412.06090v1) | `threat` | [terminal](../research/terminal.md) | Terminal injection risks motivate real-PTY `AlacrittyVtBackend` grid smoke tests. |

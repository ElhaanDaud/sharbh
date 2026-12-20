# Sharbh Rust GUI Architecture and `srx-gui` Evolution Design

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Draft (Ready for `/egm-review`)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [GUI Audit](./gui.md) | [ADR-0001 UI Framework](../adr/ui.md) | [Master Architecture](./architecture.md) | [Release Roadmap](./roadmap.md) | [Design Index](./INDEX.md) | [Surfaces Spec](../specs/surfaces.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

Sharbh needs a clear, clean-room Rust GUI strategy for three visual surfaces: Desktop (`macOS` Metal, `Linux` Vulkan and CPU fallback, `Windows` DirectX), Web (`wasm32`), and TV Kiosk (`10-foot UI`). Native mobile and tablet shells (`srx-mobile`) and the terminal client (`srx-tui`, `ratatui 0.30.x`) stay separate.

Existing [adr/ui.md](../adr/ui.md) (`ADR-0001`) evaluates only four crates (`gpui`, `rune`, `iced`, `floem`). The brainstorm audit in [gui.md](./gui.md) expands that evaluation to 29 Rust GUI libraries and foundation stacks. This design document turns those aligned findings into an actionable, benchmark-gated architecture using a two-stage `StranglerSeam`: keep patched `gpui 0.3.x` as the interim host through Checkpoint `0D`, decouple all headless UI state into `srx-kit`, split `srx-web` into a thin DOM plus `Canvas2D` core and lazy `WebGPU` island, and govern any move to clean-room `srx-gui` with objective `W1`–`W5` and `VER-SURF-36` gates.

## The Problem

Six concrete problems block a durable GUI decision under the current repository state:

1. **Narrow framework audit and hidden license traps:** `ADR-0001` compares only four crates. It omits 25+ Rust GUI libraries (`xilem`/`masonry`, `slint`, `dioxus`/`blitz`, `egui`, `makepad`, `freya`, `vizia`, `kas`, `ribir`, and others) and does not catalog transitive license traps (`MPL-2.0` `stylo`, `LGPL` `WebKitGTK`/`GTK4`/`FLTK`, `OFL-1.1` fonts, `zlib-rs`, ICU4X `Unicode-3.0`, and `option-ext`).
2. **Engine coupling inside normative specifications:** [specs/surfaces.md](../specs/surfaces.md) binds view scheduling and tests directly to `gpui::Entity<T>`, `cx.spawn`, and `TestAppContext`. That coupling blocks a clean backend swap or rollback without rewriting feature panes and tests.
3. **Web core bundle contradiction:** Production `gpui_web` compiles to roughly `23 MB` compressed WASM. Linking `wgpu`, `naga`, `vello`, and `parley` into a single `srx-web` binary also exceeds the `<= 2.0 MiB` gzip core cap and loses native browser `Cmd+F`, IME, clipboard, and ARIA accessibility.
4. **Software fallback and compute-shader mismatch:** `ADR-0001` relies on Mesa Vulkan `Lavapipe` for GPU-less Linux hosts, which raises frame latency and memory use. Classic compute-shader `vello` optimizes for complex Bézier paths while an Agentic Development Environment (`ADE`) renders roughly 95% rectangles and text.
5. **Upfront rewrite schedule risk:** Building a clean-room GUI engine from `winit`, `wgpu`, `taffy`, `parley`, and `accesskit` before Checkpoint `0D` adds 2–4 person-years of OS plumbing risk across CJK IME `preedit`, `1x`-DPI subpixel legibility, mixed-DPI drag handling, clipboard quarantine, and 3-OS `AccessKit` multi-line text synchronization.
6. **Pre-existing specification and configuration drift:** Repository documents disagree on crate names (`sharbh-gpu` versus `srx-gui`), text stacks (`parley` versus `gpui` OS shapers), `srx-web` size limits (`< 10 MB` versus `2.5 MiB` warning versus `<= 2.0 MiB` core), `GpuBackend` variants (no `Cpu`, `WebGpu`, or `Canvas2d`), `deny.toml` `CDLA-Permissive-2.0` scoping, and missing `wasm-opt -Oz` in `scripts/tv.sh`.

## Goals

* **Tier-0 license and link hygiene:** Pass `cargo deny check licenses bans sources` with zero banned licenses and Linux `ldd` with zero `libgtk*`, `libwebkit*`, or `libssl*` (`GLIBC <= 2.35`).
* **Desktop memory and frame budgets:** Stay at `<= 180 MiB` PSS idle (`<= 250 MiB` `VmRSS` at `1440p`; `+60 MiB` at `4K`), `<= 320 MiB` active PSS, `120 Hz` interactive pacing (`p99 <= 12 ms` typing under PTY flood), and `0 Hz` dormant wakeups (`< 0.5%` idle CPU).
* **Web thin-client budget and failover:** Keep `srx-web-core.wasm` plus JS/CSS at `<= 2.0 MiB` gzip (`< 8.0 MiB` total CI cap with lazy `WebGPU` shards) and fall back from `GPUDevice.lost` twice to `Canvas2D` in `<= 1.5 s` without dropping PTY sessions.
* **TV kiosk safety and reachability:** Enforce `<= 2 Hz` redraws, `5%` overscan inset, OLED pixel shift, Tarjan SCC D-pad reachability, and `72 h` soak stability.
* **Accessibility and text fidelity:** Deliver `AccessKit` updates at `0 ms` on interactive input and `10–15 Hz` on streaming output, plus CJK IME `preedit` without `BufferRev` mutation, Vim Normal IME suspension, BiDi, ZWJ, and crisp `1x`-DPI code legibility.
* **Build and roadmap discipline:** Keep incremental debug UI edits `<= 5 s`, release LTO `< 10 min` (`< 6 GB` peak RAM), and preserve the `30 + 4 + 2 + 8 = 44` crate partition in [roadmap.md](./roadmap.md) until an `ADR-0001` revision promotes standalone `srx-gui` crates.
* **Objective backend gate:** Provide an isolated, reproducible `W1`–`W5` benchmark harness and explicit `ADR-0001` migration deltas covering every repository drift.

## Non-Goals

* Replacing native mobile and tablet shells (`srx-mobile`) or the `Ratatui` terminal client (`srx-tui`).
* Writing or modifying production Rust source files, `Cargo.toml` dependencies, or `benches/gui/*` code during this design workflow.
* Dropping patched `gpui 0.3.x` before Checkpoint `0D` empirical tests fail a hard gate.
* Bundling `wgpu`, `naga`, or `vello` inside `srx-web-core.wasm`, or projecting one low-level GPU display list directly into semantic browser DOM.
* Adding all 29 audited GUI crates to the root workspace `Cargo.toml`.
* Editing frozen normative documents (`adr/ui.md`, `specs/surfaces.md`, `deny.toml`, `design/roadmap.md`, `scripts/*`) before `/egm-review` approval.

## Open Questions

* **Question 1 (IME parity on `winit`):** Do `winit` Wayland `zwp_text_input_v3` and macOS `NSTextInputClient` satisfy `VER-SURF-36` (CJK `preedit`, dead keys, emoji picker, and Vim Normal IME suspension) at parity with `gpui`'s direct platform layer?
* **Question 2 (`1x`-DPI subpixel text legibility):** Does a pure-Rust glyph atlas (`swash` with `parley` and `fontique`) match CoreText and DirectWrite legibility on non-Retina `1080p`/`1440p` displays when `OFL-1.1` fonts are banned?
* **Question 3 (`deny.toml` transitive policy):** Should Sharbh force `miniz_oxide` to avoid `zlib-rs` and reject `0BSD`/`MIT-0`/`BSL-1.0`-only crates, or add narrowly scoped allowlist entries alongside the ICU4X `Unicode-3.0` exceptions?
* **Question 4 (Standalone crate packaging after a flip):** If `ADR-0001` later switches to clean-room `srx-gui`, should its crates live inside `srx-ui` (keeping `44` workspace crates) or become standalone workspace members (updating [roadmap.md](./roadmap.md) atomically via `./scripts/docs.sh sync`)?

## Critical User Journeys (CUJs)

### CUJ 1: High-Refresh Desktop Editing Under Concurrent PTY Flood

* **Given:** A developer runs `srx-ui` on macOS (Metal), Linux (Vulkan), or Windows (DirectX) with four panes open: a `120 MB` Rust file in `srx-editor`, an active `srx-pty` pane, a 50-file stacked diff, and the subagent tree. `AccessKit` is active.
* **When:** A background build streams `100,000` ANSI and `OSC 133`/`7501` lines into the PTY while the developer types at `10 Hz` and composes CJK IME `preedit` text.
* **Then:** Keystroke input-to-present latency stays at `p99 <= 12 ms`. `RenderGuard` confirms zero repaints on untouched panes. `BufferRev` does not mutate until IME commit. `AccessKit` flushes typing at `0 ms` and coalesces PTY streams to `10–15 Hz`. Active memory stays `<= 320 MiB` PSS.

### CUJ 2: Headless Linux VM Fallback and GPU Device-Lost Recovery

* **Given:** A developer or CI job runs `srx-ui` on a Linux host without a hardware GPU, or experiences repeated GPU driver resets on a desktop host.
* **When:** No usable hardware adapter exists at launch, or `device_lost_events` hits `3` events within `60 s`.
* **Then:** The host emits a structured `srx-telemetry` event with backend and adapter details, switches automatically to pure-CPU `cpu-boot` (or safe mode, directing SSH users to `srx-tui`), sustains `<= 5 MiB` memory leak slope per `1,000` frames, and avoids silent crashes or blank windows.

### CUJ 3: Thin Browser Client Boot and `WebGPU`-to-`Canvas2D` Failover

* **Given:** A user opens `srx web serve` in Chromium, Firefox, or Safari on a machine that initially exposes `WebGPU`.
* **When:** The initial page loads, and later `GPUDevice.lost` fires twice during an active PTY session.
* **Then:** `srx-web-core.wasm` plus JS/CSS loads at `<= 2.0 MiB` gzip with zero `wgpu`/`naga`/`vello` bytes, native browser `Cmd+F`, IME, clipboard, and ARIA work on DOM chrome, and the PTY viewport fails over to `Canvas2D` in `<= 1.5 s` with the `WebSessionAuth` and `SessionManifest` intact. Diagnostics record `web_gpu_fallback_reason`.

### CUJ 4: Read-Only 10-Foot TV Kiosk Wallboard and Backend Swap Verification

* **Given:** An operator displays `srx-ui --kiosk-tv` or `srx-web?mode=tv` on a `1080p`/`4K` office TV, and an engineer later evaluates swapping `SrxHostBackend` from `gpui` to a clean-room `srx-gui` vertical slice.
* **When:** The TV runs for `72 h` with D-pad navigation, or CI executes `srx-drive` (`0600` UDS) and `W1`–`W5` against both `gpui` and `srx-gui` backends.
* **Then:** The TV enforces `<= 2 Hz` redraws, `5%` overscan inset, OLED shift, and Tarjan SCC focus reachability with zero destructive actions permitted from the remote. Both backends consume identical `srx-kit` view-models, `ui-state.v1.json`, and `TransferManifest` schemas with zero feature-pane rewrites.

## Technical Plan (Architecture)

This technical plan defines the two-stage `StranglerSeam`, the clean-room `srx-gui` target architecture, the two-module `srx-web` split, the `AccessKit` coalescer, and the SRE telemetry schema. All core crates enforce Edition 2024 `#![forbid(unsafe_code)]`; OS glue lives inside one isolated `#![deny(unsafe_code)]` platform leaf.

### 1. Layered Topology and Two-Stage `StranglerSeam`

Sharbh keeps all durable UI logic inside `#![forbid(unsafe_code)]`, `wasm32`-clean `srx-kit` (models, `OverlayDispatcher`, `KeybindingResolver`, `RenderGuard`, `UiStateStore`, `breakpoints`, `tv`). The OS and GPU runner sits behind a coarse-grained `SrxHostBackend` trait so Sharbh ships Checkpoint `0D` on patched `gpui 0.3.x` and swaps only if the `W1`–`W5` benchmark gate flips `ADR-0001`.

```mermaid
flowchart TD
    Daemon["srxd Daemon (srx-proto RPC, loro CRDT, Cedar)"]
    Kit["srx-kit (forbid unsafe, wasm32-clean, models, RenderGuard, tv)"]
    Editor["srx-editor (ropey, HeightIndex, TokenStore, diff)"]
    Icons["srx-icons (Lucide ISC SVGs, tokens, a11y names)"]
    IR["srx-gui-ir (SrxDisplayList, closed primitives, logical rects)"]
    Host["SrxHostBackend Trait (Strangler Seam)"]

    Daemon -->|"UDS or Named Pipe + SHM"| Kit
    Editor --> Kit
    Icons --> Kit
    Kit --> IR
    IR --> Host

    Host --> DeskGpu["Desktop GPU (wgpu, srx-grid, vello_hybrid cached tiles)"]
    Host --> DeskCpu["Pure-CPU cpu-boot (vello_cpu, CPU glyph blitter, softbuffer)"]
    Host --> Interim["Interim Host (patched gpui 0.3.x during 0D)"]
    Host --> TvKiosk["TV Kiosk (max 2 Hz, 5 pct overscan, OLED shift)"]

    Kit -->|"Semantic View Patch"| WebCore["srx-web-core.wasm (DOM + Canvas2D, max 2 MB gzip)"]
    WebCore -.->|"Async lazy load on WebGPU probe"| WebGpu["srx-web-gpu.wasm (Instanced GlyphGrid island)"]
```

* **Stage 1 (`v0.1.0` Checkpoint `0D`):** Route `srx-ui` through patched `gpui 0.3.x` (checked-in `scene.h` replacing `MPL-2.0` `cbindgen`; zero `gpui-fast` `OFL-1.1` fonts). Forbid direct `gpui::Entity<T>` and `cx.spawn` imports inside `srx-kit` and feature view-models.
* **Stage 2 (`ADR-0001` Gate):** Compile the Candidate B `srx-gui` vertical slice behind the identical `SrxHostBackend` trait (`--backend=gpui|srx-gui` in benchmark fixtures). Keep `ui-state.v1.json` and `TransferManifest` strictly logical (`PaneId`, `f32` split ratios, `WorkspaceMode`, `BufferRev`, line and column offsets) with `schema_ver` tolerance and `.bak` rotation on decode failure.

### 2. Closed `SrxDisplayList` and API Surface (Illustrative Schema)

Instead of streaming arbitrary Bézier paths to a compute-shader renderer every frame, `srx-gui-ir` defines a closed set of 10 flat ADE primitives (within the 8–12 primitive ceiling). Complex vector art (`srx-icons`, Mermaid diagrams, sparklines) rasterizes out of band into cached atlas tiles.

```text
enum DisplayPrim {
    FillRect { rect: LogicalRect, color: Rgba8, radii: [f32; 4], border: Option<BorderSpec> },
    ShadowRect { rect: LogicalRect, color: Rgba8, radius: f32, spread: f32 },
    HairlineRule { start: LogicalPoint, end: LogicalPoint, color: Rgba8, width_px: f32 },
    ClipPush { rect: LogicalRect },
    ClipPop,
    GlyphSlab { origin: LogicalPoint, cell: CellMetrics, source: GridSliceHandle },
    ShapedRun { origin: LogicalPoint, run_id: RunCacheKey, color: Rgba8 },
    ImeUnderline { start: LogicalPoint, width: f32, style: PreeditStyle, color: Rgba8 },
    AtlasQuad { dst: LogicalRect, src_uv: UvRect, page: u16, tint: Rgba8 },
    CachedVectorTile { dst: LogicalRect, tile_id: VectorTileKey },
}

enum GpuBackend {
    Metal,
    DirectX,
    Vulkan,
    VulkanLavapipe,
    Cpu,
    WebGpu,
    Canvas2d,
}

trait SrxHostBackend {
    fn submit_frame(list: &SrxDisplayList, damage: &[DamageRect]) -> Result<(), HostError>;
    fn flush_a11y(update: A11yTreeDelta, interactive: bool);
    fn set_ime_cursor_area(rect: LogicalRect);
    fn drain_intents(out: &mut Vec<UiIntent>);
}
```

### 3. Dual-Pipeline 3-Band Compositor and Text Fast Path

Desktop GPU (`srx-gui-gpu`) executes all passes inside one `wgpu` command encoder with three strict Z-bands to eliminate offscreen texture bloat and clip-rect tearing:

* **Band 0 (Background and Chrome):** Tile-cached `vello_hybrid` (`SparseStrips` GPU) or `vello_cpu` (`SparseStrips` CPU) chrome, pane borders, and pre-rasterized `srx-icons` quads.
* **Band 1 (Scissored Content Grids):** Single-draw-call instanced `GlyphGrid` pulling only visible rows from `PROT_READ` `PackedViewportFrameV1` SHM (staged as compact ~100 KB cell buffers to avoid unsafe `wgpu-hal` `IOSurface`/`DMABUF` imports) or `ropey` visible slices.
* **Band 2 (Overlays and Focus):** `OverlayDispatcher` modals, `ApprovalCard`, `Zeta2` ghost chips, IME `preedit` underline box, tooltips, and high-contrast focus rings.

```mermaid
flowchart LR
    Input["Input, SHM PTY, and Signals"] --> Split["Scope-Owned Chrome vs Pull Viewport"]
    Split --> Layout["taffy Layout and HeightIndex"]
    Layout --> LayerA["Layer A: GlyphGrid (ASCII fast path)"]
    Layout --> Shape["Per-Line parley Cache (BiDi, CJK, ligatures)"]
    Shape --> Atlas["Hinted 1x-DPI and Subpixel Glyph Atlas"]
    Atlas --> LayerA
    Layout --> LayerB["Layer B: Cached vello_hybrid or vello_cpu Tiles"]
    LayerA --> Bands["3-Band Swapchain (Chrome, Grids, Overlays)"]
    LayerB --> Bands
    Split --> A11y["AccessKit Coalescer (0 ms input, 10-15 Hz stream)"]
    Bands --> Guard["RenderGuard and srxcap Telemetry"]
```

* **Selective complex-script promotion:** Pure ASCII/BMP monospace lines take the `O(visible cells)` instanced `GlyphGrid` path. Any line containing RTL BiDi (`UAX #9`), CJK double-width glyphs, ZWJ emoji clusters, combining marks, or programming ligatures drops per-line into a memoized `parley` run cache keyed by `(line_hash, font_id, style)` using `fontique`, `harfrust`, and `swash`.
* **Coordinate lock:** Scroll, soft-wrap, and `HeightIndex` updates apply atomically to Layer A glyphs, Layer B anchored reactive islands (`OSC 133` headers, inline diff hunks, `Cmd+I` bars), and OS IME cursor rects within one frame.
* **Three-tier desktop fallback ladder:** (1) Native GPU (`Metal`, `DirectX`, `Vulkan`), (2) Pure-CPU `cpu-boot` (`vello_cpu` + CPU glyph blitter via `softbuffer` or headless PNG), and (3) automatic safe-mode banner directing SSH or failed-GPU hosts to `srx-tui`.

### 4. Shallow Crate Split and Owner-Scoped Reactive Signals

If `ADR-0001` flips to clean-room `srx-gui`, split compilation into seven shallow units to stay `<= 5 s` on 1-line incremental debug edits:

| Unit | Safety Attribute | Wrapped Foundations | Responsibility |
| :--- | :--- | :--- | :--- |
| `srx-gui-ir` | `#![forbid(unsafe_code)]` | None (`srx-kit` types only) | `SrxDisplayList`, Z-bands, `DamageRect`, `UiIntent`, logical rects. |
| `srx-gui-signals` | `#![forbid(unsafe_code)]` | None | Owner-scoped signals, deterministic teardown, cycle breaker, observer counters. |
| `srx-gui-layout` | `#![forbid(unsafe_code)]` | `taffy` (`MIT`) | `LayoutEngine` trait with dirty-subtree memoization (`< 10,000` chrome nodes). |
| `srx-gui-text` | `#![forbid(unsafe_code)]` | `parley`, `harfrust`, `fontique`, `swash` | `TextShaper` trait, BiDi/CJK fallback, pure-Rust `fontconfig-parser`, `1x`-DPI atlas. |
| `srx-gui-gpu` | `#![forbid(unsafe_code)]` | `wgpu`, `vello_hybrid` | `RenderBackend` for 3-band compositor, `srx-grid` shader, cached vector tiles. |
| `srx-gui-cpu` | `#![forbid(unsafe_code)]` | `vello_cpu`, `softbuffer` | `RenderBackend` for pure-CPU `cpu-boot` and headless CI PNG capture. |
| `srx-gui-platform` | `#![deny(unsafe_code)]` | `winit`, `raw-window-handle`, `accesskit_winit`, `rfd` (`xdg-portal`) | Window loop, IME, quarantined clipboard/DnD, `PROT_READ` SHM mapping. |

* **Two-tier state rule:** Signals own coarse chrome only (`< 10,000` nodes). Editor buffers and PTY streams remain pull-based versioned slices.
* **Leak and cycle guards:** Every pane morph disposes its owner `Scope` synchronously (`0` leaked observers across 50 `ThreadFirst <-> IdeFull` morphs). A max-depth cycle breaker logs offending signal IDs instead of hanging the UI thread.
* **Compile-time accessibility:** Public widget constructors require an `A11yNodeSpec` (`role`, `label`) trait bound.

### 5. Two-Module `srx-web` Split (`<= 2.0 MiB` Gzip Core)

Desktop and Web share headless `srx-kit` state, `KeybindingResolver`, `OverlayDispatcher`, `breakpoints`, and semantic view patches—not a low-level GPU draw-list projected into DOM.

* **`srx-web-core.wasm` (`<= 2.0 MiB` gzip including JS/CSS):** Zero `wgpu`, zero `naga`, zero `vello`, zero `icu_*` bloat. Renders semantic chrome in browser DOM (`leptos` `MIT` or minimal `web-sys` reconciler) for native `Cmd+F`, IME, clipboard, and ARIA, and renders PTY/editor viewports on a `< 200 KiB` `Canvas2D` island.
* **`srx-web-gpu.wasm` (async lazy chunk, total CI cap `< 8.0 MiB` gzip):** Loads dynamically only after `navigator.gpu` and compute/adapter checks pass. Emits SRI hashes in `scripts/web.sh`.
* **Failover contract:** On `GPUDevice.lost` twice (or adapter init failure), drop the GPU island, swap the viewport cleanly to `Canvas2D` in `<= 1.5 s`, preserve `WebSessionAuth` and PTY `SessionManifest`, and record `web_gpu_fallback_reason` (`NoNavigatorGpu` | `NoComputeShaders` | `DeviceLostTwice` | `UserForced`).

### 6. Adaptive Demand Scheduler and TV Kiosk Engine

Invert continuous VSync polling into an event-driven `ControlFlow::Wait` clock that wakes only on dirty `DamageRect` marks or coalesced timers:

* **Interactive Desktop:** Up to `120 Hz` (`<= 8.33 ms`).
* **Background Streaming:** Coalesced `15 Hz` updates while unfocused or streaming logs.
* **TV Kiosk (`srx-kit::tv`):** Hard cap `<= 2 Hz`, `5%` overscan safe-area inset, periodic OLED pixel shift, `MutedAsh STALE` after `60 s` offline, and read-only `Cedar` wallboard identity (phone QR step-up for destructive approvals).
* **Dormant / Minimized:** `0 Hz` redraws and `< 0.5%` CPU.
* **Geometry-derived D-pad focus:** Build the TV spatial focus graph automatically from `taffy` bounding rects and verify single-component reachability with Tarjan SCC (`VER-SURF-50`).

### 7. `AccessKit` Coalescer and SRE Telemetry Contract

* **Dual-rate `AccessKit` emission:** Route focus, typing, caret moves, selection, and alerts directly at `0 ms` (`INV-SURF-12`). Coalesce streaming PTY and build-log deltas into `10–15 Hz` `OSC 133` semantic blocks, stripping ANSI box-drawing noise.
* **Structured telemetry (`srx-telemetry` JSONL + `.srxcap` `4 MiB` metadata ring, `K-INV-12` scrubbed):**
  * Startup/fallback event: `GpuBackend`, adapter `vendor_id`/`device_id`/driver, `is_software_fallback`.
  * Driver tripwire: `device_lost_events` counter switching to safe/CPU mode at `3` events in `60 s` (`VER-SURF-31`).
  * Frame histograms: `signal_propagate_us`, `taffy_layout_us`, `parley_shape_us`, `scene_encode_us`, `glyph_grid_upload_us`, `gpu_submit_us`, `present_wait_us`.
  * Atlas and damage counters: `atlas_pages`, `atlas_occupancy_pct`, `atlas_evictions_total`, `vram_estimated_bytes`, `damaged_rects`, `damaged_area_pct`, `full_repaint_reason`.
  * Signal and watchdog health: `active_signal_count`, `active_observer_count`, `a11y_commits_per_sec`, `a11y_dropped_stream_deltas`, `a11y_interactive_flush_latency_us`, and `3.5 s` UI watchdog phase attribution (`VER-SURF-33`).

## Alternatives Considered

This section records architectural paths and GUI candidates evaluated against [AGENTS.md](../AGENTS.md) Section 1 and [gui.md](./gui.md) Section 3.

### Alternative A: Immediate Clean-Room `srx-gui` Engine for `v0.1.0`

* **Pros:** Total ownership of `SrxDisplayList`, signals, `parley` text, `vello_cpu` fallback, and zero `gpui` patching.
* **Cons:** Adds 2–4 person-years of OS plumbing risk across CJK IME (`NSTextInputClient`, `TSF`, `zwp_text_input_v3`), `1x`-DPI subpixel hinting, mixed-DPI dragging, clipboard quarantine, and 3-OS `AccessKit` multi-line text sync. Delays core ADE milestones (`srxd`, `srx-pty`, `srx-agent`, `srx-vcs`).
* **Reason for Rejection:** Rejected by author: adopt the two-stage `StranglerSeam` first and flip `ADR-0001` only when `W1`–`W5` and `VER-SURF-36` prove an empirical need.

### Alternative B: Single Unified GPU `wasm32` Engine Across Desktop, Web, and TV

* **Pros:** One renderer codebase for Desktop, browser, and TV kiosk.
* **Cons:** Production `gpui_web` compiles to roughly `23 MB` compressed WASM. Minimal `wgpu` + `naga` + `vello` + `parley` also exceeds `<= 2.0 MiB` gzip core. Canvas-only web UIs break native browser `Cmd+F`, IME, clipboard, and ARIA screen readers.
* **Reason for Rejection:** Rejected by author: split `srx-web` into `srx-web-core.wasm` (DOM + `Canvas2D`, zero `wgpu`) and an async lazy `srx-web-gpu.wasm` island.

### Alternative C: Compute-Shader Legacy `vello` on the Hot Frame Loop

* **Pros:** High throughput for complex animated Bézier vector paths and SVG scenes.
* **Cons:** Large intermediate storage buffers strain unified memory (`<= 180 MiB` PSS) and `Lavapipe` software Vulkan emulation. Fails on WebGL2 and older GPUs without compute shaders.
* **Reason for Rejection:** Rejected by author: an ADE renders mostly rectangles and text. Use closed `SrxDisplayList`, instanced `GlyphGrid`, and cached `SparseStrips` (`vello_hybrid` / `vello_cpu`) tiles instead.

### Alternative D: Direct Adoption of `xilem` + `masonry` (`0.5.0`, `Apache-2.0`)

* **Pros:** Matches Linebender's permissive stack (`parley` + `accesskit` + `vello`/`vello_cpu`) with zero `MPL-2.0` `cbindgen` patch.
* **Cons:** Pre-1.0 API churn, no battle-tested instanced PTY `GlyphGrid`, and unverified `120 Hz` editor load parity compared with Zed/RSCode.
* **Reason for Rejection:** Deferred by author: keep as Candidate C inside the `W1`–`W5` benchmark shootout rather than replacing `gpui` blindly.

### Alternative E: `iced` (`0.14+`, `MIT`), `floem` (`MIT`), or `rune` (`MIT`)

* **Pros:** Permissive licenses. `iced` ships `tiny-skia` CPU fallback and powers COSMIC. `floem` offers clean reactive signals. `rune` includes `cpu-boot`, partial damage, and `rune-drive`.
* **Cons:** `iced` carries Elm message cloning cost and `wgpu 27` vs `31` version skew. `floem` has a small maintainer pool and Lapce sits in maintenance mode. `rune` uses git-`rev` pinning (fails `unknown-git = "deny"`) and takes 25–60 min / 10 GB RAM for fat-LTO release builds.
* **Reason for Rejection:** Rejected by author for `v0.1.0` default: keep `iced` and `floem` as clean-room references, and re-evaluate `rune` only if it publishes `crates.io` semver with `< 10 min` fat-LTO.

### Alternative F: Copyleft, Commercial, WebView, or Transitive-Hazard Stacks (22 Audited Libraries)

* **Pros:** Mature widget sets (`slint`, `gtk4-rs`/`relm4`, `cxx-qt`), fast web iteration (`tauri`/`wry`, `dioxus`+`blitz`), or Skia vector fidelity (`freya`).
* **Cons:** Fail [AGENTS.md](../AGENTS.md) Section 1 license, dynamic-link, font, or maintenance gates:
  * **License / link disqualifiers:** `slint` (`GPL-3.0`/attribution/paid kiosk), `dioxus`+`blitz` (`stylo` `MPL-2.0` and WebView ban), `tauri`/`wry`/`tao` (`LGPL` `WebKitGTK` in `srx-ui`), `gtk4-rs`/`relm4` (`LGPL`), `fltk-rs` (`LGPL`), `cxx-qt` (`LGPL`/`GPL`), `azul`/`webrender` (`MPL-2.0`), `warpui` (`AGPL-3.0` repo proximity).
  * **C++ / font / immediate-mode / archived disqualifiers:** `freya`/`skia-safe` (C++ Skia prebuilts + `FreeType`/`IJG`/`Zlib` codec audit), `egui` (default `Ubuntu`/`OFL-1.1` fonts, weak CJK IME and BiDi), `makepad` (`OFL-1.1` fonts, weak `AccessKit`/IME), `bevy_ui` (3D engine idle/RSS overhead), `imgui-rs` (C++, zero `AccessKit`), `ribir`, `vizia`, `kas`, `cushy`, `waterui`, `yew`, and archived `druid`, `orbtk`, `conrod`.
* **Reason for Rejection:** Rejected by author: direct violations of clean-room license allowlist, `ldd` hygiene, pure-Rust posture, or ADE text/a11y gates. (`ratatui 0.30.x` remains `Foundation` strictly for `srx-tui`; `leptos` remains the top `Foundation` candidate for `srx-web-core.wasm` DOM chrome.)

## Non-Functional Requirements

### Security and Privacy

* **License and supply-chain isolation:** Run `cargo deny check licenses bans sources` and Linux `ldd` on every candidate workspace. Enforce `unknown-git = "deny"`, zero `libgtk*`/`libwebkit*`/`libssl*`, `GLIBC <= 2.35`, and checked-in `scene.h` for `gpui_platform_apple`.
* **Memory safety:** Keep `srx-kit`, `srx-gui-ir`, `srx-gui-signals`, `srx-gui-layout`, `srx-gui-text`, `srx-gui-gpu`, and `srx-gui-cpu` under `#![forbid(unsafe_code)]`. Confine `raw-window-handle`, `accesskit_winit`, clipboard quarantine, and `PROT_READ` SHM mapping inside `#![deny(unsafe_code)]` `srx-gui-platform`.
* **UI and IPC isolation:** Run `srx-drive` only over ephemeral `0600` UDS / Named Pipe (`0x0E00..0x0EFF`, never TCP/WebSocket). Scrub secrets from `.srxcap` (`K-INV-12`), store zero tokens in browser storage, and require companion phone biometric confirmation for destructive approvals on read-only TV kiosks.
* **Clipboard and WebView safety:** Quarantine untrusted clipboard HTML/images and drag-and-drop payloads (`INV-GUI-01`, `INV-GUI-02`). Occlude out-of-process `srx-webview` behind `OverlayDispatcher` modals (`INV-GUI-08`).

### Performance, Latency, and Resource Budgets

* **Desktop memory:** `<= 180 MiB` PSS idle (`<= 250 MiB` `VmRSS` at `1440p`; `+60 MiB` at `4K`), `<= 320 MiB` active PSS under `W3` load, `<= 1 MiB / 1k` GPU frame leak slope (`<= 5 MiB / 1k` CPU fallback).
* **Latency and pacing:** Warm `ready_ms <= 1,000 ms` (`> 1,500 ms` fail), `120 Hz` interactive, `p50 <= 8 ms` and `p99 <= 12 ms` typing under `100k`-line PTY flood, `<= 2` panes painted per keystroke (`RenderGuard`), `0 Hz` dormant redraws and `< 0.5%` idle CPU.
* **Web and build budgets:** `srx-web-core.wasm` plus JS/CSS `<= 2.0 MiB` gzip (`< 8.0 MiB` total CI cap), `<= 1.5 s` `GPUDevice.lost` x2 failover, `<= 5 s` incremental debug UI edit, `< 10 min` release LTO (`<= 6 GB` peak RAM).
* **Accessibility rate:** `0 ms` flush on focus, typing, caret, and alerts; `10–15 Hz` coalesced streaming PTY updates.

### Rollout, Compatibility, and Rollback

* **Feature-flag dual backend:** Gate Candidate B behind `--backend=gpui|srx-gui` in isolated benchmark builds while Checkpoint `0D` ships on patched `gpui 0.3.x`.
* **State compatibility:** Keep `ui-state.v1.json` and `TransferManifest` strictly logical (`PaneId`, split ratios, `WorkspaceMode`, `BufferRev`, line/col offsets) with `schema_ver` forward tolerance and `.bak` rotation on decode failure.
* **Instant rollback:** Because `srx-kit` and `srx-proto` contain zero engine-specific types, rolling back from `srx-gui` to `gpui` (or failing closed to `srx-tui` after `3` device-lost events in `60 s`) requires zero daemon or session-file migration.

### Additional Resources

* [gui.md](./gui.md) — 29-library Rust GUI matrix, 5 transitive license traps, TRIZ resolutions, and `W1`–`W5` benchmark spec.
* [adr/ui.md](../adr/ui.md) and [specs/surfaces.md](../specs/surfaces.md) — Current `ADR-0001` baseline and normative surface contracts.
* [roadmap.md](./roadmap.md) — Frozen `30 + 4 + 2 + 8 = 44` crate partition.

### Future Improvements

* **Automated `1x`-DPI perceptual legibility oracle:** Extend `rscode/pixeldiff` in `srx-drive` to score subpixel stem contrast across macOS CoreText, Windows DirectWrite, and `swash` on `1080p` non-Retina fixtures.
* **Native Linux KMS/DRM kiosk path:** Evaluate running `srx-ui --kiosk-tv` directly on headless KMS/DRM without a Wayland compositor for dedicated office TV appliances.
* **Vector ink tile layer (`v0.4.0`):** Cache tablet Scribble vector ink strokes into `CachedVectorTile` surfaces without adding compute shaders to the hot frame loop.

## Detailed Implementation Plan

This unified implementation plan executes in two gated phases: **Phase A (Normative Spec and Tooling Reconciliation)** cleans up existing drift while keeping `gpui 0.3.x` active for Checkpoint `0D`; **Phase B (Isolated Benchmark Shootout)** builds and measures Candidate A (`gpui`), Candidate B (`srx-gui` slice), and Candidate C (`masonry`) outside the root workspace `Cargo.toml`. No production code changes occur until this design passes `/egm-review` and leaves design-only mode.

### Target Files to Create or Modify

#### Phase A — Normative Spec, License, and Packaging Reconciliation

##### 1. [adr/ui.md](../adr/ui.md) (Modify)
* **Type / Scope:** Architecture Decision Record (`ADR-0001`).
* **Proposed Changes:** Replace legacy `sharbh-gpu` with `srx-gui`. Link [gui.md](./gui.md) for the 29-library audit. Expand the Exit Trigger to cite `W1`–`W5`, `VER-SURF-36` (3-OS CJK IME, `1x`-DPI legibility, `AccessKit`), and pure-CPU `vello_cpu`/`cpu-boot` fallback. Keep `Status: Accepted` on patched `gpui 0.3.x` until Phase B completes.

##### 2. [adr/README.md](../adr/README.md) (Modify)
* **Type / Scope:** ADR Index.
* **Proposed Changes:** Update the `ADR-0001` summary row to replace `sharbh-gpu` with `srx-gui` and reference the two-stage `StranglerSeam` gate.

##### 3. [specs/surfaces.md](../specs/surfaces.md) (Modify)
* **Type / Scope:** Normative Multi-Surface Crate Specification.
* **Proposed Changes:**
  * Expand `GpuBackend` (`L411-417`) with `Cpu`, `WebGpu`, and `Canvas2d` variants.
  * Decouple §3.7 (`L959`) and `VER-SURF-26`/`28` (`L1064-1066`) from direct `gpui::Entity<T>`, `cx.spawn`, and `TestAppContext` types by routing through `SrxHostBackend` and `srx-drive`.
  * Reconcile text-stack wording (`L116`) to state clearly that `gpui` uses CoreText, DirectWrite, and `CosmicTextSystem`+`swash`, whereas `srx-gui-text` uses `parley`, `harfrust`, `fontique`, and `swash`.
  * Align stale Web cap wording (`L112`, `<10 MB`) to `<= 2.0 MiB` gzip core / `< 8.0 MiB` total CI ceiling, and reconcile crate/binary counts (`L10, L14, L941-949, L1055`) with [roadmap.md](./roadmap.md).
  * Codify logical-only `ui-state.v1.json` and `TransferManifest` fields (`PaneId`, `f32` split ratios, `WorkspaceMode`, `BufferRev`, line/col offsets, `schema_ver`, `.bak` rotation).
  * Add structured telemetry fields (`GpuBackend`, adapter IDs, `device_lost_events`, per-stage microsecond histograms, atlas counters, `active_observer_count`, `web_gpu_fallback_reason`).

##### 4. [landscape.md](./landscape.md) (Modify)
* **Type / Scope:** Landscape Matrix and STE-100 Glossary Mirror.
* **Proposed Changes:** Fix line `564` (`gpui` does not use `parley`). Mirror declared GUI `TN`s from [gui.md](./gui.md) Section 1.2 (`SrxDisplayList`, `GlyphGrid`, `RenderBackend`, `SrxHostBackend`, `DamageRect`, `SparseStrips`, `StranglerSeam`) into Section 20.

##### 5. `.srx/ste-glossary.toml` (Modify)
* **Type / Scope:** Project STE-100 Glossary Configuration.
* **Proposed Changes:** Declare the same GUI `TN`s from [gui.md](./gui.md) Section 1.2 so future `srx-docgen` checks accept them uniformly.

##### 6. `deny.toml` (Modify)
* **Type / Scope:** Cargo License, Ban, and Source Policy.
* **Proposed Changes:** Move `CDLA-Permissive-2.0` from global `[licenses].allow` (`L16`) to crate-scoped `[[licenses.exceptions]]` for `webpki-roots >= 0.26.11` under `iroh` and `rustls-platform-verifier`. Add verified ICU4X `Unicode-3.0` data-table exceptions (`L28-55`) required by `parley`/`cosmic-text`. Document the final decision from Open Question 3 for `zlib-rs` (force `miniz_oxide`), `0BSD`, `MIT-0`, and Boost `BSL-1.0`.

##### 7. `NOTICE` (Modify)
* **Type / Scope:** Third-Party Attribution Ledger.
* **Proposed Changes:** Add `Unicode-3.0` attribution entries matching every ICU4X data-table crate added to `deny.toml`, keeping clean-room `MIT` core compliance.

##### 8. [scripts/web.sh](../scripts/web.sh) (Modify)
* **Type / Scope:** Web (`wasm32`) Build and Packaging Script.
* **Proposed Changes:** Update bundle checks (`L65-71`) to enforce the two-module split: fail if `srx-web-core.wasm` plus JS/CSS exceeds `2.0 MiB` gzip (replacing the single `2.5 MiB` warning), verify zero `wgpu`/`naga`/`vello` imports in core, emit SRI hashes for lazy `srx-web-gpu.wasm`, and keep the `< 8.0 MiB` total CI cap.

##### 9. [scripts/tv.sh](../scripts/tv.sh) (Modify)
* **Type / Scope:** TV Kiosk Packaging Script.
* **Proposed Changes:** Add `wasm-opt -Oz` optimization (`L77-84`) to the `srx-web` TV kiosk bundle build so TV shares the exact compressed artifact budgets with `scripts/web.sh`.

##### 10. [roadmap.md](./roadmap.md) (Conditional — Unchanged in Phase A)
* **Type / Scope:** Release Roadmap and Crate Partition Ledger.
* **Proposed Changes:** Zero edits during Phase A (preserve `30 + 4 + 2 + 8 = 44` crates). Update only after Phase B if Open Question 4 promotes standalone `srx-gui` workspace crates, followed immediately by `./scripts/docs.sh sync`.

#### Phase B — Isolated Benchmark Harness and Candidate B Vertical Slice

Keep every benchmark crate outside root `Cargo.toml` to prevent `multiple-versions` feature unification collisions with `srx-kernel`.

##### 11. `benches/gui/bench-proto/Cargo.toml` and `src/lib.rs` (Create)
* **Type / Scope:** Shared Minimal Benchmark Protocol Crate (`#![forbid(unsafe_code)]`).
* **Proposed Changes:** Define shared `W1`–`W5` fixture constants, virtual-clock interface, `srx-drive` UDS opcode bindings (`0x0E00..0x0EFF`, `0600`, never TCP/WebSocket), and the machine-readable JSON result schema (`git_rev`, `rustc -vV`, driver info, `cargo-deny` status, `ldd` output, compile times, peak RAM, WASM sizes, `p50`/`p95`/`p99`/`IQR`, boolean gate verdicts).

##### 12. `benches/gui/fixtures/` (Create)
* **Type / Scope:** Reproducible Benchmark Inputs and Permissive Fonts.
* **Proposed Changes:** Store a deterministic `120 MB` Rust syntax fixture, `100,000`-line ANSI + `OSC 133`/`7501` PTY trace, 50-file stacked diff fixture, mixed ASCII/CJK/ZWJ/box-drawing scroll corpus, and pinned `MIT`/`Apache-2.0`/`CC0-1.0` test fonts (zero `OFL-1.1` fonts) for cross-OS `rscode/pixeldiff` checks.

##### 13. `benches/gui/gpui/Cargo.toml` and `src/main.rs` (Create)
* **Type / Scope:** Candidate A Benchmark Workspace (Patched `gpui 0.3.x`).
* **Proposed Changes:** Wire patched `gpui 0.3.x` (checked-in `scene.h`, zero `MPL-2.0` `cbindgen`, zero `gpui-fast` `OFL-1.1` fonts) plus a custom `GlyphGrid` paint element to run `W1`–`W4`, `Lavapipe` CPU fallback, and `VER-SURF-36` IME/a11y checks.

##### 14. `benches/gui/srx-gui/Cargo.toml` and Seven Shallow Sub-Crates (Create)
* **Type / Scope:** Candidate B Vertical-Slice Workspace (Clean-Room `srx-gui` Prototype).
* **Proposed Changes:** Implement the minimal vertical slice across the seven shallow units defined in Technical Plan §4 (`srx-gui-ir`, `srx-gui-signals`, `srx-gui-layout`, `srx-gui-text`, `srx-gui-gpu`, `srx-gui-cpu`, and `#![deny(unsafe_code)]` `srx-gui-platform`), implementing `SrxHostBackend`, closed `SrxDisplayList`, 3-band compositor, `vello_hybrid`/`vello_cpu`, `taffy`, `parley`+`swash`, `accesskit`, and `srx-telemetry` counters. Do not wire into root `Cargo.toml` until Phase B passes every gate.

##### 15. `benches/gui/masonry/Cargo.toml` and `src/main.rs` (Create)
* **Type / Scope:** Candidate C Benchmark Workspace (`xilem`/`masonry 0.5.0`).
* **Proposed Changes:** Minimal `W1`–`W4` and `vello_cpu` harness for apples-to-apples comparison against Candidates A and B.

##### 16. `benches/gui/web/Cargo.toml` and `src/` (Create)
* **Type / Scope:** `W5` Browser Benchmark Harness (`srx-web-core.wasm` + lazy `srx-web-gpu.wasm`).
* **Proposed Changes:** Compile the two-module `wasm32-unknown-unknown` split (`leptos` `MIT` DOM chrome + `Canvas2D` PTY island vs async lazy `WebGPU` shard), execute `wasm-opt -Oz` and `gzip -9`, and test `GPUDevice.lost` x2 failover in Chromium, Firefox, and Safari.

##### 17. `benches/gui/run.sh` (Create)
* **Type / Scope:** Single-Command Reproducible Harness Runner.
* **Proposed Changes:** Run Tier-0 `cargo-deny` and `ldd`/`otool -L` checks first, compile each isolated candidate while recording clean debug, incremental 1-line UI edit, and release LTO times plus peak RAM, execute `W1`–`W5` (`N >= 5` launches cold/warm, `N >= 1,000` frames steady, `10,000` frames soak), capture OS-native memory (`phys_footprint`, Linux `PSS`/`VmRSS`, Windows `PrivateWorkingSet`, `wgpu::Device::generate_report()`), discard runs with idle CV `> 10%`, and emit JSON gate verdicts.

##### 18. [INDEX.md](./INDEX.md) (Modify — on Finalization)
* **Type / Scope:** Master Design Index.
* **Proposed Changes:** Register [renderer.md](./renderer.md) under `## Master Architecture & Brainstorm Artifacts`.

### Verification Plan

* **Documentation Sync and Style:** Run `./scripts/docs.sh sync` and `./scripts/docs.sh check` after Phase A edits; both must exit `0` with zero broken links, header mismatches, or invalid Mermaid syntax.
* **Tier-0 License and Dynamic-Link Gates:** Run `cargo deny check licenses bans sources` inside each `benches/gui/*/Cargo.toml` workspace (`0` violations) and verify `ldd` reports zero `libgtk*`, `libwebkit*`, `libssl*`, and `GLIBC <= 2.35` on Linux binaries (`otool -L` audit on macOS).
* **Unit and Static Analysis Tests:** Enforce `#![forbid(unsafe_code)]` on all core crates, `#![deny(unsafe_code)]` on `srx-gui-platform`, `cargo clippy --all-targets -- -D warnings` (`unwrap_used`, `expect_used`, `undocumented_unsafe_blocks`), and unit tests verifying:
  * `SrxDisplayList` clip/Z-band ordering and `DamageRect` coalescing.
  * `srx-gui-signals` cycle breaker and `0` leaked observers after `50` `ThreadFirst <-> IdeFull` morphs (`VER-SURF-26`).
  * `ui-state.v1.json` `schema_ver` tolerance and `.bak` rotation (`VER-SURF-29`).
  * Tarjan SCC single-component TV D-pad focus reachability (`VER-SURF-50`) and `5%` overscan clamping.
* **Coverage Target:** `>= 85%` line/branch coverage on `srx-gui-ir`, `srx-gui-signals`, `srx-gui-layout`, and `srx-kit::tv`.
* **End-to-End `W1`–`W5` and `VER-SURF-36` Gates:** Execute `benches/gui/run.sh` across macOS arm64 (Metal), Linux x86_64 (Vulkan + headless `cpu-boot`), Windows x86_64 (DX12 + `WARP`), and Chromium/Firefox/Safari (`WebGPU` + forced `Canvas2D`). Require manual/CI verification of CJK IME `preedit`, Vim Normal IME suspension, `1x`-DPI subpixel legibility, and VoiceOver/NVDA/Orca `AccessKit` trees (`0 ms` interactive flush, `10–15 Hz` stream rate).
* **ADR-0001 Flip Gate:** Flip [adr/ui.md](../adr/ui.md) to clean-room `srx-gui` only if Candidate A fails a Tier-0 or hard gate **and** Candidate B passes all `W1`–`W5` JSON gates (`<= 180 MiB` PSS, `p99 <= 12 ms` typing under flood, `<= 5 MiB / 1k` CPU fallback slope, `<= 2.0 MiB` Web core, `<= 5 s` incremental debug, `< 10 min` LTO, `<= 6 GB` peak RAM).

---

*Drafted with EGM*

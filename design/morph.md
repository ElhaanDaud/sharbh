# Core Auto-Detected Morphing UI for Sharbh

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Target Release:** `v0.1.0` (Core `F0`–`F4`, uncapped VRR, native `gpui` `F4`, dual leases) / `v0.2.0+` (audited `ShaderPass` catalog and Track B `Prangri`)
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Surfaces Spec](../specs/surfaces.md) | [Kernel Spec](../specs/kernel.md) | [Workbench Design](./workbench.md) | [Settings Design](./settings.md) | [Portal Design](./portal.md) | [Arcade Design](./arcade.md) | [Local Inference Design](./inference.md) | [Mesh Design](./mesh.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0011](../adr/0011-inference.md) | [ADR-0013](../adr/0013-arcade.md) | [P-07](../principles/frugality.md) | [P-12](../principles/toolkit.md) | [P-13](../principles/inference.md) | [P-14](../principles/ergonomics.md) | [Brand Design](../brand/DESIGN.md)

---

## Overview

Developers run Sharbh on varied hardware. One session runs over SSH inside an `80x24` terminal or on a `512 MiB` single-board computer (SBC). Another runs on a `16 GiB` laptop competing with local LLM inference. A third runs on a `480 Hz` OLED gaming workstation. One static visual configuration cannot serve all three machines without hurting latency, memory budgets, battery life, or visual craft.

This design places an auto-detected, five-step `FidelityProfile` (`F0`–`F4`: `Terminal`, `Embedded`, `Flat`, `Balanced`, `Full`) inside `srx-kit`'s pure-data `StranglerSeam`. It is orthogonal to existing `WorkspaceMode` (`ThreadFirst <-> IdeFull`) layout switching, which stays named **"Workspace Morph"**. The architecture separates into two explicit layers:

1. **Boot-Time Surface and Target Selection (`SurfaceSelector` + `TransferManifest`):** Selects the right binary and target backend at launch (`F0` `srx`/`srx-tui`, `F1` Track B `prangri` `srx-sbc`, desktop `srx-ui`, `srx-web`, `srx-mobile`, and `2 Hz` `srx-kit::tv`). Cross-process failover transfers state through `srxd`.
2. **Live In-Process Desktop Fidelity Stepping (`FidelityProfile` inside `srx-ui`):** Steps continuously between `F2-Flat`, `F3-Balanced`, and `F4-Full` with zero layout geometry shift, zero font metric shift, and zero scroll offset shift. Active rendering paces at the monitor's native VRR rate (`60`, `120`, `144`, `240`, `360`, `480`, `540+ Hz`) and drops to `0 Hz` when idle or unfocused.

Delivery is split across two stages:

* **`v0.1.0` (Track A Core):** Ship the `F0`–`F4` taxonomy, uncapped display-native VRR pacing, stock-`gpui 0.3.0` `F4` visuals with `BackdropMode::{Auto, Vibrancy, Opaque}`, Three-Zone `SafetyCapsule`/WCAG scrim isolation, finite-horizon `0 Hz` motion, dual `UiCore`/`UiGlamour` broker leases, `client.sock` pressure push, cross-OS probes (vendored `gpui_platform` + safe `srx-sys`), interactive `MorphSliderState`, `INV-SURF-02` config lockdown, and Layer A pure-CSS Morphing + stepped slider on `sharbh.dev` plus opt-in `/showcase/*` CSP airlock.
* **`v0.2.0+` (Track A, Track B `Prangri`, and `Shulni`):** Ship a closed catalog of audited, loop-free `Apache-2.0` `ShaderPass` effects behind a 1-strike shader breaker, quarter-resolution Dual Kawase modal blur with dynamic luminance clamping, matching Layer A/B morphing across `shulni.dev` and `prangri.dev`, and — once `ADR-0009` `G14` and `ADR-0020` `M4` proof gates pass — migrate the reusable morphing engine from `srx-kit::morph` into `SharbhDev/prangri` while Sharbh retains ADE-specific broker, config, and `SafetyCapsule` bindings.

---

## The Problem

Six verified codebase, hardware, and policy gaps block Sharbh from scaling cleanly across extreme hardware ranges today:

1. **Hardcoded `60 Hz` / `120 Hz` ceilings and monolithic rendering break `240–540+ Hz` displays:**
   * `PacingTier::Interactive120Hz` hardcodes `8_333 µs` ([crates/srx-kit/src/overlay.rs](../crates/srx-kit/src/overlay.rs)); `ACTIVE_TICK_HZ` hardcodes `60` ([crates/srx-ui/src/backend.rs](../crates/srx-ui/src/backend.rs)); `stream_interval_ms()` hardcodes `50 ms` (`20 Hz` polling, [crates/srx-ui/src/gpui_app.rs](../crates/srx-ui/src/gpui_app.rs)); `MAX_TYPING_P99_US` hardcodes `16_670 µs` ([crates/srx-drive/src/gates.rs](../crates/srx-drive/src/gates.rs)).
   * `SharbhDesktopView::render()` rebuilds the workbench as one entity ([gpui_app.rs](../crates/srx-ui/src/gpui_app.rs)), `gpui/pty.rs` reallocates `StyledText` per row on every render, and `daemon.rs` opens a new UDS connection per RPC.
   * `vendor/gpui_platform_apple/src/metal_renderer.rs` sets `layer.setOpaque(!transparent)` (disabling Direct-to-Display scanout under vibrancy) and prefers integrated GPUs (`!d.isLowPower()`); `display_link.rs` never sets `preferredFrameRateRange`.
   * `A11Y_MAX_INTERACTIVE_FLUSH_US = 1_000 µs` consumes `54%` of a `540 Hz` (`1,852 µs`) frame budget if coupled to the render tick.

2. **Cross-process boundaries prevent a single in-process `F0`–`F4` state machine:**
   * `srx-tui` (`F0`), excluded Track B `prangri/wave2/sbc` (`F1`, Shulni/C11 per [ADR-0009](../adr/0009-shulini.md)), and `srx-ui` (`F2`–`F4`, `gpui 0.3.0`) are separate binaries. `srx-kit` requires `std` and cannot compile for bare-metal `RP2350`.
   * `srx-ui` initializes its GPU backend once at startup (`gpui_app.rs:9344-9415`) and quits on error instead of retrying `lavapipe`/`WARP` or handing off to `srx-tui`. Bare `srx` startup ([crates/srx/src/main.rs](../crates/srx/src/main.rs)) launches `srx-tui` unconditionally without calling `SurfaceSelector`.

3. **`ResourceLeaseBroker` creates a priority inversion and lacks a UI push channel:**
   * `broker.rs` ranks `BackgroundIo (0) < Batch (1) < Foreground (2) < Interactive (3)`. `KernelStore::update_pressure` ([crates/srx-store/src/kernel_db.rs](../crates/srx-store/src/kernel_db.rs)) never revokes `Interactive (3)`. Sharing `Interactive (3)` causes `F4` visual effects to outrank and evict `P-13` local LLMs (`Foreground (2)`).
   * `srxd/src/sup.rs` pushes `CMD_PRESSURE_UPDATE` only to `llm_serve_tx`. `srx-ui`, `srx-tui`, and `srx-kit` receive zero live pressure or LLM-residency events.

4. **Rank-3 principles veto `F4` headroom and idle motion contradicts `0 Hz` dormant gates:**
   * Under `M-01` ([principles/README.md](../principles/README.md)), Rank 3 (`P-07`, `P-13`) strictly vetoes Rank 4 (`P-14`). `P-07` enforces `<= 180 MiB` PSS / `<= 250 MiB` `VmRSS` unconditionally across all hosts. `P-14` mandates motionless status glyphs, and `VER-SURF-28` / `W1` hard-fail any `> 0 Hz` idle redraw.

5. **Backdrop blur breaks static WCAG proofs and exposes `SafetyCapsule` beacons:**
   * `crates/srx-docgen/tests/brand_tokens.rs` proves contrast (`>= 4.5:1`, `>= 7.0:1` `hc-*`) and Machado CVD `ΔE_OK >= 0.12` assuming opaque `alpha = 255`. Over a `#FFFFFF` window, a `#0A0C10` pane at `alpha = 0.75` drops white text to `3.5:1` and muted text to `1.37:1`.
   * `gpui/chrome.rs` renders approval beacons inside the titlebar and status bar, the exact zones affected by window-wide `WindowBackgroundAppearance::Blurred`.

6. **OS probes are incomplete, repo config lockdown has gaps, and schemas reject unknown fields:**
   * `crates/srx-sys/src/memory.rs` returns `SysError::Unsupported` on macOS and Windows. `srx-ui/src/backend.rs` guesses the GPU backend from OS name rather than inspecting Vulkan/DXGI adapters (`llvmpipe`/`lavapipe`/`WARP`), hybrid Optimus/PRIME laptops, WSLg, RDP `GlassSessionId`, or Parsec/Moonlight VDD streams.
   * `crates/srx-kernel/src/config.rs` lacks `INV-SURF-02` blocks for `[surface]`/`[ui]` fidelity, refresh, blur, and shader keys. Four JSON schemas (`ui-state.v1.json`, `workbench-layout.v1.json`, `PartialConfig`, `HardwareTierMetadata`) enforce `#[serde(deny_unknown_fields)]`, so mutating `ui-state.v1.json` breaks rollback.

---

## Goals

### `v0.1.0` Core Goals (Track A)

* **Canonical `F0`–`F4` taxonomy (`FF-200`):** Introduce pure-data `FidelityProfile` (`Terminal`, `Embedded`, `Flat`, `Balanced`, `Full`), `TierRange`, `BackdropMode`, `HostCapabilitySnapshot`, and `MorphPolicyEngine` inside `srx-kit` (`#![forbid(unsafe_code)]`, `wasm32`-clean), orthogonal to `WorkspaceMode`. Register all Technical Names in `.srx/ste-glossary.toml`.
* **Uncapped display-native VRR pacing (`FF-201`):** Replace `PacingTier::Interactive120Hz` with `PacingTier::InteractiveNative { refresh_mhz: u32 }`. Decouple display-link pacing from daemon/PTY polling and `AccessKit` (`10–15 Hz`). Keep active animation cadence steady above OLED LFC floors (`40–48 Hz`) and drop strictly to `Dormant0Hz` once finite timelines (`<= 300 ms`) settle or the window unfocuses.
* **Dual `ResourceLeaseBroker` leases and `client.sock` push (`FF-202`):** Split UI into `UiCore` (`Interactive = 3`) and preemptible `UiGlamour` (`Batch = 1`, strictly below `P-13` `Foreground = 2` LLM). Allocate `CapFlags::MORPH_FIDELITY_V1 = 1 << 23` and opcodes `CMD_UI_PRESSURE_SUBSCRIBE = 0x0329`, `CMD_UI_PRESSURE_PUSH = 0x032A`, `CMD_UI_GLAMOUR_YIELD = 0x032B`, and `CMD_SURFACE_TRANSFER = 0x032C`. Implement predictive self-load hysteresis (`30 s` cooldown, exponential backoff `30 s -> 120 s -> 600 s -> session-latched`) with standalone local-probe fallback.
* **Three-Zone Optical Render Graph and `BackdropMode` (`FF-203`):** Keep Zone 0 (`SafetyCapsule`, approval beacons, `UndoToast`) rendered last, opaque (`alpha = 1.0`), unblurred, and post-process-exempt. Enforce build-time worst-case `#000000`/`#FFFFFF` scrim proofs (`α_min`) in `srx-docgen` for Zone 1. Gate Zone 2 translucency on `supports_verified_backdrop_blur` and `BackdropMode::{Auto, Vibrancy, Opaque}` (default `Auto`, latched at window creation). Decouple `shunya-dark`, `hc-*`, and OS `reduced_motion` effect clamps from native refresh rate.
* **Safe cross-OS probes and `INV-SURF-02` lockdown:** Extract `HardwareProfile`/`detect_hardware()` from `srx-llm/src/fit.rs` into `srx-proto`/`srx-sys`. Reuse `gpui_platform_apple/src/process_info.rs`. Preserve workspace `#![forbid(unsafe_code)]` and the `44`-crate freeze. Reject all repo `.srx/config.toml` `[surface]`/`[ui]` fidelity/blur/refresh/shader keys (`ConfigWeakenDenied`) and persist user settings strictly in additive `~/.config/srx/config.toml` `[surface]` (`#[serde(default)]`).
* **Constitutional and ADR alignment:** Claim `adr/0021-morph.md` and `FF-200..=FF-204`; atomically bump deferred `v0.4.0+` [mesh.md](./mesh.md) references to `adr/0022-mesh.md`. Amend `P-07`, `P-12`, `P-13`, `P-14`, and `principles/README.md` together. Add verification gates `VER-SURF-70..=VER-SURF-74`.
* **Actionable observability:** Add a quiet `StatusBar` provenance chip (`UI: Balanced · LLM`), pin the startup probe verdict plus last 10 transitions in `SrxCapRing`, expose full provenance in `srx doctor --json` and `srx config show --defaults`, and reconcile `UiTelemetryEvent` to 8 fields.
* **Interactive Morph Level Slider and Two-Tier Trinity Web Morph (`VER-SURF-75`):** Expose `MorphSliderState` inside `srx-ui` (`Settings`, `StatusBar` popover, `Cmd+K`, `AccessKit` `Role::Slider`) and `srx-tui` (stepped keyboard slider). On `sharbh.dev`, `shulni.dev`, and `prangri.dev`, deliver Layer A `0 B JS` pure-CSS auto-morphing (`p3`, `HDR`, `animation-timeline`, `backdrop-filter`, `prefers-reduced-*`) plus a stepped radio Morph Slider (`Auto | F0 | F1 | F2 | F3 | F4`) preserving `script-src 'none'`, and Layer B opt-in `/showcase/*` CSP-airlocked WebGPU/WebGL2 + SRI routes with a continuous `<input type="range" min="0" max="100">` Morph Slider and normal-DOM fallback.

### `v0.2.0+` and Track B `Prangri` Goals (`FF-204`)

* **Closed audited `ShaderPass` catalog:** Ship loop-free, `O(1)`-tap first-party `Apache-2.0` effects (including scissor-clipped `1/4`-res Dual Kawase modal blur with lowest-mip APCA $L_c \ge 75$ luminance clamping) behind a declarative `ShaderPassId` catalog and a dedicated 1-strike shader circuit breaker that demotes `F4 -> F3` before tripping `GpuCircuitBreaker`.
* **Low-level `240–540+ Hz` VRR swap-chain control:** Add explicit `DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING` / waitable swap chains, Wayland `wp_presentation` + `wp_tearing_control_v1`, and GPU timestamp queries feeding active-frame P95+EWMA hysteresis.
* **Synchronized Track B `Prangri` alignment:** Mirror `FidelityProfile` (`F1` `srx-sbc`), display-native `FramePacer`, and Zone 0 `SafetyCapsule` isolation in `prangri/`.

---

## Non-Goals

* **No single binary** that morphs in-process across `srx-tui`, Track B `srx-sbc`, and `srx-ui`.
* **No `RP2350` bare-metal support** inside `std`-dependent `srx-kit`.
* **No 45th workspace crate** and no relaxation of workspace `#![forbid(unsafe_code)]`.
* **No arbitrary user-supplied or repository-supplied GPU shaders.**
* **No continuous ambient idle loops** that violate `Dormant0Hz` (`W1` / `VER-SURF-28`) or cause OLED VRR flicker.
* **No unverified raw alpha transparency** without compositor blur verification and worst-case WCAG scrim clamping.
* **No mid-session `CAMetalLayer.setOpaque()` toggling** that triggers WindowServer surface recreation flashes.
* **No modification of `ui-state.v1.json` or `workbench-layout.v1.json`** (`#[serde(deny_unknown_fields)]`).
* **No renaming of `WorkspaceMode`** (`ThreadFirst <-> IdeFull` remains `"Workspace Morph"`).
* **No silent fallback to broken `F4` visuals** when probes report `Unsupported` or `Unknown` (fail closed to `<= F3`).
* **No JavaScript on standard website routes** of `sharbh.dev`, `shulni.dev`, `prangri.dev`, or their GitHub Pages mirrors (`script-src 'none'` stays intact outside `/showcase/*` and existing `ADR-0013` arcade routes).
* **No cross-repo Cargo dependencies** among `srx-site`, `sn-site`, and `pn-site` (`ADR-0009`).

---

## Glossary of Key Terms

* **`BackdropMode`:** Window-creation-latched backdrop setting (`Auto`, `Vibrancy`, `Opaque`). Default `Auto` uses opaque Direct-to-Display on `>= 240 Hz` displays and verified OS vibrancy on `<= 144 Hz` `F4` panels.
* **`FidelityProfile`:** Five-step capability ladder (`F0` `Terminal`, `F1` `Embedded`, `F2` `Flat`, `F3` `Balanced`, `F4` `Full`). Replaces colliding bare `T0`–`T4` labels.
* **`Finite-Horizon Scheduler`:** Animation rule requiring every transition or effect to declare a bounded settle time (`<= 300 ms`), returning presentation strictly to `0 Hz` once settled.
* **`GlamourYield`:** Pre-allocation `srxd` signal (`CMD_UI_GLAMOUR_YIELD`) instructing `srx-ui` to fade and release `UiGlamour` VRAM targets before a `P-13` Tier-B local LLM loads.
* **`HostCapabilitySnapshot`:** Pure-data struct in `srx-kit` summarizing display Hz, VRR, GPU class, VRAM, RAM, power/battery, thermal state, memory pressure, remote-session flags, OS accessibility clamps, and per-signal `ProbeHealth`.
* **`MorphPolicyEngine`:** Pure, deterministic `srx-kit` state machine that computes the active `FidelityProfile` and scalar effect weights from `HostCapabilitySnapshot`, `TierRange`, `ConfigLayer`, and hysteresis timers.
* **`MorphSliderState`:** Pure-data slider model holding `auto`, `level_pct` (`0..=100`), `active_profile`, `clamped_ceiling`, and `clamp_reason` across desktop, TUI, and website controls.
* **`Three-Zone Optical Render Graph`:** Strict layering separating Zone 0 (`SafetyCapsule`, beacons, `UndoToast`: drawn last, opaque, unblurred), Zone 1 (text/code/PTY/diff: opaque or worst-case scrim-locked), and Zone 2 (peripheral chrome vibrancy).
* **`TierRange`:** Immutable `{ min, max }` `FidelityProfile` span declared by each host binary to `MorphPolicyEngine`.
* **`TransferManifest`:** Bounded session handover payload routed via `srxd` (`CMD_SURFACE_TRANSFER`) when failing over across separate processes (e.g., `srx-ui -> srx-tui`).
* **`UiCore` / `UiGlamour`:** Split `ResourceLeaseBroker` leases: `UiCore` (`Interactive = 3`, non-preemptible) vs. `UiGlamour` (`Batch = 1`, preemptible by `P-13` `Foreground = 2` LLM).
* **`WorkspaceMode`:** Existing orthogonal layout toggle (`ThreadFirst <-> IdeFull`), referred to strictly as `"Workspace Morph"`.

---

## Open Questions

All ten architectural decisions from the EGM brainstorm are locked. Three Phase-0 empirical calibration checks remain open before `v0.1.0` GA tuning:

* **Question 1 — Per-OS `ΔVRAM_tier` cost table (Phase 0):** What exact measured VRAM and RSS delta separates `F3` and `F4` across macOS Metal, Windows DX11, and Linux `wgpu`/Vulkan at `1440p` and `4K`?
* **Question 2 — Windows `DWM` `Mica` vs. `ALLOW_TEARING` threshold (Phase 0):** At what exact refresh rate (`144 Hz` vs `240 Hz`) does Windows 11 `Mica` backdrop composition add measurable frame-pacing drag relative to opaque `DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING`?
* **Question 3 — `v0.2.0` `ShaderPass` graduation criteria:** Should quarter-resolution Dual Kawase modal blur land inside Track A `gpui` (requiring a small cross-backend patch) or first inside Track B `prangri` while Track A retains native OS backdrops?

---

## Critical User Journeys (CUJs)

### CUJ 1: SSH Session or `TERM=dumb` Auto-Selects `F0` Terminal

* **Given:** A developer runs bare `srx` over SSH with `SSH_CONNECTION` set or `TERM=dumb` and `NO_COLOR=1`.
* **When:** `srx` evaluates `SurfaceSelector::select` using `HostCapabilitySnapshot`.
* **Then:** `srx` selects `FidelityProfile::Terminal` (`F0`), launches `srx-tui` with ASCII icons (`--ascii-icons`), stays `< 30 MB` RSS, avoids waking any GPU or display server, and prints provenance under `srx doctor --json`.

### CUJ 2: `512 MiB` SBC Targets Track B `F1` Embedded

* **Given:** Sharbh runs on a `512 MiB` Linux SBC or selects `SRX_GUI_BACKEND=srx-sbc` inside Track B `prangri`.
* **When:** The host declares `TierRange { min: F1, max: F1 }` to the C ABI bridge.
* **Then:** Track B `srx-sbc` renders `C8`/`RGB565` indexed palettes within `<= 32 MiB` `VmRSS` using flat zero-effect output, with zero Track A Cargo dependency on `prangri`.

### CUJ 3: `480 Hz` OLED Workstation Runs `F4` with `0 Hz` Idle

* **Given:** A developer opens `srx-ui` on an AC-powered `32 GiB` workstation connected to a `480 Hz` OLED VRR monitor, with OS `reduced_motion` off and default `BackdropMode::Auto`.
* **When:** The developer types, scrolls, and switches panes, then pauses for `2 s`.
* **Then:** `srx-ui` selects `FidelityProfile::Full` (`F4`) with opaque Direct-to-Display scanout (latched at window creation to avoid `+1–2` frame vibrancy lag). Active typing and semantic transitions (`<= 300 ms`) pace cleanly at native `480 Hz` (`2.08 ms` budget, steady above OLED LFC floor). Within `2 s` of quiescence, frame submission drops strictly to `Dormant0Hz`.

### CUJ 4: `16 GiB` Laptop Launches Local `8B` LLM (`P-13`)

* **Given:** A laptop runs `srx-ui` in `F4` (or `F3` with user pin `--fidelity-profile full`) on AC power with `srxd` active.
* **When:** The user starts a Tier-B local `8B` coding model (`Foreground = 2` lease).
* **Then:** `ResourceLeaseBroker` emits `CMD_UI_GLAMOUR_YIELD` (`0x032B`) on `client.sock` *before* allocating model weights. `srx-ui` cross-fades `UiGlamour` effect scalars to `0.0` over `200–350 ms` with `0 px` layout shift, releases effect targets, updates the `StatusBar` chip to `UI: Balanced · LLM`, and logs the transition in `SrxCapRing`. After the LLM releases its lease and `30 s` cooldown + predictive self-load margin pass, `srx-ui` steps back up automatically.

### CUJ 5: Untrusted Repo Override, Pending Approval, and GPU Hang

* **Given:** A user opens a cloned repo containing `[surface] profile = "full"` and `[surface] shader = "custom"` in `.srx/config.toml`. A `Cedar` approval card is open in the titlebar beacon while a `v0.2.0` shader pass hangs on the GPU.
* **When:** `srx` parses config layers and the shader trips a timeout.
* **Then:** `ConfigResolver` rejects every repo `[surface]`/`[ui]` override with `ConfigWeakenDenied` (`INV-SURF-02`) and records scrubbed keys in `rejected_repo_style_keys`. Zone 0 `SafetyCapsule` remains opaque (`alpha = 1.0`), unblurred, `Esc`-blocked, and pixel-invariant over `#FFFFFF`/`#FF00FF` backdrops. The 1-strike shader breaker demotes `F4 -> F3` before tripping the permanent `3`-in-`60 s` `GpuCircuitBreaker`.

### CUJ 6: Trinity Web Portals and Morph Level Slider Across Low-Spec and High-End Devices

* **Given:** A visitor opens `https://sharbh.dev/`, `https://shulni.dev/` (`shulni.sharbh.dev`), or `https://prangri.dev/` (`prangri.sharbh.dev`) on either a constrained browser (no JS, `prefers-reduced-motion: reduce`, narrow viewport) or a desktop Display-P3/HDR WebGPU browser (`144–540+ Hz`).
* **When:** The visitor browses standard documentation pages, adjusts the Morph Slider (`Auto | F0 | F1 | F2 | F3 | F4`), and optionally opens `/showcase/`.
* **Then:**
  * On all standard routes and GitHub Pages mirrors, `0 B` JS and `0 B` WASM execute (`script-src 'none'`). Pure CSS auto-selects `F2-Flat` on reduced/slow devices and `F4-WebFull` (P3 `oklch()`, scroll-driven cinema, WCAG-scrim `backdrop-filter`) on capable displays. The `:checked` radio Morph Slider shifts preview fidelity immediately with keyboard arrow support.
  * On `/showcase/*`, Cloudflare `_headers` scopes a strict CSP airlock with `sha384` SRI. Normal-DOM pure CSS renders first; capable hardware browsers mount the live WebGPU/WebGL2 shader showcase, expose a continuous `<input type="range" min="0" max="100">` Morph Slider, track `rAF` native cadence (`60–540+ Hz`) with P95 step-down hysteresis, clamp under `prefers-reduced-motion`, and offer a `Classic Pure-CSS View` toggle.

---

## Technical Plan (Architecture)

### 1. Two-Layer Architecture and Six-Surface `TierRange` Mapping

Sharbh replaces the monolithic `T0`–`T4` assumption with a two-layer architecture separated from existing `WorkspaceMode` (`ThreadFirst <-> IdeFull`):

```mermaid
flowchart LR
    subgraph L1["Layer 1: Boot and Handoff Selection"]
        Probe["HostCapabilitySnapshot (Display, GPU, VRAM, Power, Thermal, PSI)"]
        Sel["SurfaceSelector + TierRange"]
        Probe --> Sel
        Sel --> F0["srx / srx-tui (F0..=F0, below 30 MB)"]
        Sel --> F1["prangri srx-sbc (F1..=F1, Track B C ABI)"]
        Sel --> Web["srx-web (F2..=F3, WebGPU / Canvas2D)"]
        Sel --> Mob["srx-mobile (F2..=F3) / tv (F2-Flat @ 2 Hz)"]
        Sel --> DeskSW["srx-ui SW (F2..=F2, lavapipe / WARP latch)"]
        Sel --> DeskGPU["srx-ui GPU (F2..=F4, live stepping)"]
    end

    subgraph L2["Layer 2: Live In-Process Desktop Stepping (srx-ui)"]
        Policy["MorphPolicyEngine + MorphSliderState"]
        DeskGPU --> Policy
        Policy --> Z2["Zone 2: Chrome Atmosphere (1/4-res cached, 15-30 Hz)"]
        Policy --> Z1["Zone 1: Content Plane (Opaque or WCAG scrim, native VRR)"]
        Policy --> Z0["Zone 0: SafetyCapsule + UndoToast (last, alpha 1.0)"]
    end
```

| Surface / Binary | Declared `TierRange` | Transition Boundary | Runtime Density |
| :--- | :--- | :--- | :--- |
| `srx` / `srx-tui` | `F0..=F0` (`Terminal`) | Boot selection (`SurfaceSelector`); receives `TransferManifest` on `srx-ui` GPU fail. | `Compact` |
| Track B `prangri` `srx-sbc` | `F1..=F1` (`Embedded`) | Boot selection via `SRX_GUI_BACKEND=srx-sbc` C ABI only (`<= 32 MiB` `VmRSS`). | `Compact` |
| `srx-ui` (Software Raster) | `F2..=F2` (`Flat`) | Boot / `GpuCircuitBreaker` session latch (`lavapipe` / `WARP`). | `Spacious` / `Compact` |
| `srx-ui` (Hardware GPU) | `F2..=F4` (`Flat..=Full`) | Live in-process stepping (`0 px` geometry/font/scroll shift). | `Spacious` / `Compact` |
| `srx-web` (`app.sharbh.dev`) | `F2..=F3` (`Flat..=Balanced`) | WebGPU vs `Canvas2D` failover (`WEB_GPU_REINIT_BUDGET_MS`). | `Spacious` / `Compact` |
| `srx-mobile` (Phone/Tablet) | `F2..=F3` (`Flat..=Balanced`) | Mobile OS thermal/power clamp (`SRX_MOBILE_ABI_VERSION = 1`). | `Spacious` |
| `srx-kit::tv` (`--kiosk-tv`) | `F2..=F2` (`Flat @ 2 Hz`) | Read-only wallboard (`5%` overscan, OLED shift, zero mutations). | `Spacious` |

`DensityProfile` (`Spacious` / `Compact`) moves from `crates/srx-ui/src/gpui/tokens.rs` into `srx-kit` so all six surfaces share one density enum. `HardwareTier` from `crates/srx-drive/src/gates.rs` aligns with `FidelityProfile` without breaking `HardwareTierMetadata` (`#[serde(deny_unknown_fields)]`).

### 2. Pure-Data Headless Contract in `srx-kit`

`srx-kit` stays `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero-GPU. It owns only pure-data types and deterministic state transitions (no OS FFI, no WGSL/Metal handles):

```rust
pub enum FidelityProfile { Terminal = 0, Embedded = 1, Flat = 2, Balanced = 3, Full = 4 }
pub struct TierRange { pub min: FidelityProfile, pub max: FidelityProfile }
pub enum BackdropMode { Auto, Vibrancy, Opaque } // default: Auto; latched at window creation
pub enum ProbeHealth { Live, Degraded, Unsupported }
pub enum ClampReason {
    MemoryCritical, ThermalSerious, BatterySaver, LlmYield,
    FrameDeadlineMiss, SoftwareRasterizer, RemoteSession,
    ReducedMotion, ReducedTransparency, HighContrast, TrueBlackOled,
    UnverifiedCompositor, OrgMdmCap, UserPin,
}

pub struct HostCapabilitySnapshot {
    pub display_refresh_mhz: u32,     // e.g., 60_000, 144_000, 480_000, 540_000
    pub vrr_capable: Option<bool>,
    pub oled_panel_hint: Option<bool>,
    pub gpu_kind: GpuAdapterKind,     // Discrete | Integrated | Unified | Virtual | Software | Unknown
    pub supports_verified_backdrop_blur: bool,
    pub total_ram_bytes: Option<u64>,
    pub available_ram_bytes: Option<u64>,
    pub vram_budget_bytes: Option<u64>,
    pub vram_usage_bytes: Option<u64>,
    pub power_source: PowerSource,    // Ac | Battery | LowPower | Unknown
    pub thermal_state: ThermalLevel,  // Nominal | Fair | Serious | Critical | Unknown
    pub psi_some_avg10_bps: u32,
    pub remote_session: RemoteKind,   // Local | Ssh | Rdp | VirtualDisplay | Unknown
    pub os_reduced_motion: bool,
    pub os_reduced_transparency: bool,
    pub health: ProbeHealthMap,       // per-signal ProbeHealth::{Live, Degraded, Unsupported}
}

pub struct MorphSliderState {
    pub auto: bool,
    pub level_pct: u8,                // 0..=100 (detents: F2=0, F3=50, F4=100)
    pub active_profile: FidelityProfile,
    pub clamped_ceiling: Option<FidelityProfile>,
    pub clamp_reason: Option<ClampReason>,
}

pub struct EffectIntent {
    pub profile: FidelityProfile,
    pub effect_mix: f32,              // 0.0..=1.0 scalar cross-fade
    pub blur_enabled: bool,
    pub shadow_enabled: bool,
    pub motion_horizon_ms: u16,       // 0 when reduced_motion; <= 300 otherwise
    pub shader_pass: Option<ShaderPassId>, // closed enum, None in v0.1.0 default
}
```

**Uncapped Pacing Extension (`AdaptiveFramePacer`):**

* Replace `PacingTier::Interactive120Hz` (`8_333 µs`) with `PacingTier::InteractiveNative { refresh_mhz: u32 }` (microsecond frame interval computed from `1_000_000_000 / refresh_mhz`).
* Preserve `BackgroundStream15Hz` (`66_667 µs`), `TvWallboard2Hz` (`500_000 µs`), and `Dormant0Hz` (`None`).
* Remove `ACTIVE_TICK_HZ = 60` (`backend.rs`) and decouple OS display-link presentation from daemon/PTY IPC polling (`stream_interval_ms`) and `AccessKit` streaming flushes (`66..=100 ms`).

### 3. Cross-OS Hardware, Power, Thermal, and Display Probing

To preserve workspace-wide `#![forbid(unsafe_code)]` and the `44`-crate freeze, OS probing splits cleanly between **safe `srx-sys` probes** (extracted from `crates/srx-llm/src/fit.rs`) and **vendored `gpui_platform` window/display adapters**:

| Signal | macOS (`gpui_platform_apple` + safe CLI) | Windows (`gpui_platform` + safe CLI) | Linux (`srx-sys` `/proc`, `/sys`, `wgpu`) |
| :--- | :--- | :--- | :--- |
| **Display Hz / VRR** | `NSScreen.maximumFramesPerSecond`, `CAMetalDisplayLink` + `CAFrameRateRange` | `IDXGIOutput6`, `DXGI_FEATURE_PRESENT_ALLOW_TEARING` | Wayland `wp_presentation`, `wp_tearing_control_v1`, DRM `VRR_ENABLED` |
| **SW vs HW GPU** | `MTLDevice` (`isLowPower`, `isRemovable`) | `DeviceType::Cpu`, `DXGI_ADAPTER_FLAG3_SOFTWARE` (`warp`, `basic render driver`) | `DeviceType::Cpu` + denylist (`llvmpipe`, `lavapipe`, `lvp`, `softpipe`, `swiftshader`) |
| **GPU Class / VRAM** | `MTLDevice.hasUnifiedMemory`, `recommendedMaxWorkingSetSize`, `currentAllocatedSize` | `EnumAdapterByGpuPreference`, `DXGI_ADAPTER_DESC3`, `QueryVideoMemoryInfo` | `VkPhysicalDeviceType`, `VK_EXT_memory_budget` (`heapBudget`, `heapUsage`) |
| **Power / Thermal** | Reuse `process_info.rs` (`ThermalState`, `PowerMode`) + `IOPSCopyPowerSourcesInfo` | `GetSystemPowerStatus` (`ACLineStatus`, `SystemStatusFlag`) + thermal throttle | `/sys/class/power_supply/*`, `/sys/class/thermal/thermal_zone*/temp` |
| **Memory Pressure** | `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE` | `GlobalMemoryStatusEx`, `QueryMemoryResourceNotification` | `/proc/pressure/memory` (`some avg10`, `full avg10`) |
| **Remote / Headless** | `kCGSSessionOnConsoleKey == false`, `SSH_CONNECTION` | `SM_REMOTESESSION`, `GlassSessionId` | `SSH_*`, non-local `$DISPLAY`, missing `/dev/dri/renderD*` |
| **OS A11y Flags** | `accessibilityDisplayShouldReduce{Motion,Transparency}` | `SPI_GETCLIENTAREAANIMATION`, `EnableTransparency` | XDG Portal `org.freedesktop.appearance` (`reduced-motion`, `contrast`) |

**Detection Guards and Fail-Closed Rules:**

* **Hybrid Optimus/PRIME laptops:** Never export `NvOptimusEnablement = 1` or `AmdPowerXpressRequestHighPerformance = 1`. Request `PowerPreference::LowPower` on battery and `F0`–`F3`; wake discrete GPUs only on AC + `F4` + explicit opt-in.
* **WSLg and `virtio-gpu`:** Apply the static software-adapter denylist to boot directly into `F2-SoftwareRaster` when `/dev/dri/renderD128` falls back to `llvmpipe`. Boot `VirtualGpu` at `F2` until active-frame timing passes budget.
* **RDP and Virtual Streaming Displays:** Detect `GlassSessionId` (RemoteFX/vGPU RDP) and virtual display drivers (`Parsec Virtual Display`, `IddSampleDriver`). Cap remote sessions at `F2-Flat` (no blur/grain) with a one-click stream-friendly preset.
* **Unknown Sensors:** In containers, VMs, or headless CI, mark unavailable signals `ProbeHealth::Unsupported` and fail closed to `<= F3` (never auto-promote to `F4` on unknown RAM/VRAM/compositor state).

### 4. Multi-Rate Dual-Plane Compositor, `240–540+ Hz` VRR, and Three-Zone Optical Graph

Full-screen 4K Dual Kawase blur (`3–4` dynamic passes) costs `1.0–2.5 ms` on a high-end dGPU, `3.5–6.0 ms` on a mid-range laptop dGPU, and `8.0–15.0+ ms` on an iGPU. That exceeds the entire `4.17 ms` (`240 Hz`) or `2.08 ms` (`480 Hz`) frame budget. Sharbh resolves this with **Multi-Rate Dual-Plane Compositing** (gated on Wave 2's 6 long-lived `PartRegion` entities and batched `gpui/pty.rs` rendering):

* **Interaction Plane (Display-Native VRR):** Caret, selection, smooth scroll, dirty PTY cells, and semantic transition quads submit in `< 0.3 ms` with zero dependency on blur passes. `AccessKit` streaming (`10–15 Hz`) and background panes (`<= 15 Hz`) run off the fast interaction path.
* **Atmosphere Plane (Dirty-Cached `1/4`-Res Blur):** In `v0.2.0+`, scissor-clipped floating modal backdrops downsample to `1/4` resolution (`1–2` Dual Kawase passes, `~1.4 MiB` @ `1440p`, `< 0.3 ms` dGPU) and refresh strictly when background damage intersects the modal (`<= 15–30 Hz`). In `v0.1.0`, `srx-ui` uses stock `gpui 0.3.0` native whole-window `WindowBackgroundAppearance::Blurred` where allowed.
* **OLED LFC Anti-Flicker and Finite-Horizon `0 Hz` Scheduler:** Erratic `25–90 Hz` animations trigger OLED LFC (`40–48 Hz`) dark-mode gamma pulsing. Every transition registers a finite settle horizon (`<= 300 ms`), paces steadily above `60 Hz` (or native panel Hz) while active, and drops immediately to `Dormant0Hz` once settled (`|v| < 0.25 px`) or unfocused. Zero idle ambient loops are permitted.
* **Three-Zone Optical Render Graph:**
  * **Zone 0 (Post-Process-Exempt Authority):** `SafetyCapsule`, titlebar/status approval beacons, and `UndoToast`. Always drawn last, opaque (`alpha = 1.0`), zero blur, zero shader readback, `Esc`-blocked (`Alt+A` minimize).
  * **Zone 1 (Readable Content Plane):** Code, terminal, diff, and Markdown text. Static build-time solver in `srx-docgen` computes `α_min` against worst-case `#000000` and `#FFFFFF` backdrops to mathematically guarantee WCAG `>= 4.5:1` (`>= 7.0:1` `hc-*`). Naturally solves to `α_min = 1.0` on `hc-*` and `shunya-dark` (zero shadows).
  * **Zone 2 (Peripheral Chrome Atmosphere):** Titlebar, rail, and overlay chrome vibrancy gated strictly on `supports_verified_backdrop_blur == true`. Never fall back to raw unblurred alpha transparency.
* **`BackdropMode` Window-Creation Latch:** Expose `BackdropMode::{Auto, Vibrancy, Opaque}` (default `Auto`). `Auto` selects opaque Direct-to-Display on `>= 240 Hz` displays and verified OS vibrancy on `<= 144 Hz` `F4` panels. Latch the OS layer flag (`CAMetalLayer.setOpaque`) strictly at window creation/reopen so live transitions never flash via surface recreation. Display the `+1–2` frame compositor latency note in Settings when `Vibrancy` is chosen on `>= 240 Hz`.
* **Decoupled Accessibility/OLED Clamps:** `shunya-dark`, `hc-*`, OS `reduced_motion`, and OS `reduced_transparency` clamp blur, shadows, shaders, and animations (`0 ms`) **without** capping native `144–540+ Hz` typing/scroll refresh rates.

### 5. Dual `ResourceLeaseBroker` Leases, Wire Protocol, and Closed-Loop Hysteresis

```mermaid
flowchart TD
    Sup["srxd::sup (500 ms mem/PSI poll)"] --> Broker["ResourceLeaseBroker (KernelStore)"]
    LLM["P-13 Local LLM Request (Foreground = 2)"] --> Broker
    Broker -->|"Pre-alloc CMD_UI_GLAMOUR_YIELD (0x032B)"| UI["srx-ui (client.sock)"]
    Broker -->|"CMD_UI_PRESSURE_PUSH (0x032A)"| UI
    UI -->|"UiCore (Interactive = 3, non-preemptible)"| Core["Text, PTY, Input, Zone 0"]
    UI -->|"UiGlamour (Batch = 1, preemptible)"| Glam["Blur targets, ShaderPass, F4 delta"]
    Standalone["Local OS probe fallback (no srxd)"] --> UI
```

* **Priority Split (Eliminates Inversion):** `UiCore` holds `Interactive (3)` (never revoked). `UiGlamour` holds `Batch (1)` (strictly below `P-13` local LLM `Foreground (2)`). `ResourceLeaseBroker` emits `CMD_UI_GLAMOUR_YIELD` (`0x032B`) on `client.sock` *before* allocating Tier-B LLM weights/KV cache. On `<= 16 GiB` UMA hosts during `8B` decode, `srx-ui` stays in `F3` (`<= 180 MiB` PSS).
* **Wire Protocol Allocations (`crates/srx-proto/src/version.rs`):**
  * `CapFlags::MORPH_FIDELITY_V1 = 1 << 23` (negotiated via `DaemonRuntime::handshake` intersection).
  * `CMD_UI_PRESSURE_SUBSCRIBE = 0x0329`: client subscribes to monotonic pressure/yield events (`client.sock`).
  * `CMD_UI_PRESSURE_PUSH = 0x032A`: `srxd` pushes `{ seq: u64, pressure: PressureLevel, psi_some_avg10_bps: u32, available_bytes: u64, llm_active: bool }`.
  * `CMD_UI_GLAMOUR_YIELD = 0x032B`: pre-allocation release notice `{ seq: u64, deadline_ms: u32, target_ceiling: FidelityProfile }`.
  * `CMD_SURFACE_TRANSFER = 0x032C`: carries bounded `TransferManifest` on cross-process failover (`srx-ui -> srx-tui`).
  * Standalone mode (no `srxd`): `srx-ui` runs the same `MorphPolicyEngine` over local `srx-sys` / `gpui_platform` probes.
* **Asymmetric Hysteresis Control Law:**
  * Track active rendered frames only (ignore idle gaps) in a ring buffer (`N = 45`), compute **P95** frame time, and smooth with **EWMA** (`alpha = 0.25`): `mu_t = 0.25 * P95_t + 0.75 * mu_{t-1}`.
  * Define the **VRR smoothness floor** (`target_budget_ms`), not raw `1 / max_display_hz`, to avoid `F4 <-> F3` hunting on variable panels.
  * **Immediate `0 ms` step-down:** `Critical` RAM (`< 1,536 MiB` or PSI `>= 25%`), `Serious`/`Critical` thermal, OS `reduced_motion`, `GpuCircuitBreaker`, or 1-strike shader breaker.
  * **Soft `200–350 ms` scalar cross-fade step-down:** `Elevated` RAM, `GlamourYield`, AC unplug / Battery Saver, or `mu_t > 0.90 * target_budget_ms` for `3–5` consecutive active frames. `0 px` layout shift; VRAM targets release after fade completes.
  * **Predictive automatic step-up:** Require **all** invariants across `>= 300` active frames and `>= 30 s` cooldown: `mu_t < 0.55 * target_budget_ms`, `current + ΔVRAM_tier + ΔWatts_tier` below watermark, `Nominal` thermal, `Normal` memory, `AC` power (for `F4`), and no active `GlamourYield`.
  * **Exponential backoff and latch:** Repeated frame-miss demotions escalate cooldown `30 s -> 120 s -> 600 s -> session-latched` (reset only on display/power topology change or explicit user slider interaction).

### 6. Interactive Morph Level Slider (`srx-ui` and `srx-tui`)

* **`srx-ui` Surfaces:**
  1. `Settings` (`Cmd+,` -> `Appearance` section) — full-width track with `Auto` toggle, `F2 Flat (0%)`, `F3 Balanced (50%)`, and `F4 Full (100%)` snap detents, live readout (`active_profile`, `hz`, `VRAM delta`), and `BackdropMode` selector (`Auto | Vibrancy | Opaque`).
  2. `StatusBar` provenance chip popover — clicking `UI: Balanced · LLM` opens a compact `OverlayDispatcher`-managed slider popover (`Esc` closes popover without touching `SafetyCapsule`).
  3. `Cmd+K` Command Palette — `Set Morph Level` action with detent shortcuts (`Auto`, `Flat`, `Balanced`, `Full`).
* **Accessibility and Soft-Ceiling Semantics:** Expose `AccessKit` `Role::Slider` with `Left`/`Right`/`Home`/`End` steps and live `clamp_reason` announcement. User slider settings act as a **soft ceiling**: when a hard clamp (e.g., `LlmYield`, `ThermalSerious`, `ReducedMotion`, `OrgMdmCap`) caps active fidelity below the user thumb, the track displays a visible capped tick mark and keeps the thumb at the user's preferred ceiling for automatic recovery once the clamp clears.
* **`srx-tui` (`F0`):** Settings shows a keyboard-accessible ASCII/Unicode stepped slider (`[Auto | F0 | F1 | F2 | F3 | F4]`) that writes `UserGlobal` `[surface]` defaults for desktop launches while clearly displaying `F0 Terminal (active)` as the terminal binary bound.

### 7. Configuration Precedence, Staged `ShaderPass` (`v0.2.0+`), and Observability

* **Additive Persistence (Zero Rollback Hazard):** Keep `ui-state.v1.json` and `workbench-layout.v1.json` untouched (`#[serde(deny_unknown_fields)]`). Add `#[serde(default)]` `[surface]` keys in `~/.config/srx/config.toml`: `profile` (`"auto" | "flat" | "balanced" | "full"`), `level_pct` (`Option<u8>`), `backdrop_mode` (`"auto" | "vibrancy" | "opaque"`), and `max_refresh_hz` (`Option<u32>`). Support `--safe-mode`, `--fidelity-profile`, and `SRX_RENDER_PROFILE=flat` kill-switches.
* **`INV-SURF-02` Repo Lockdown:** Reject every `[surface]` and `[ui]` fidelity, motion, refresh, blur, and shader key in repo-local `.srx/config.toml` with `KernelError::ConfigWeakenDenied`. Log scrubbed rejections to `rejected_repo_style_keys`. Add `OrgMdm` `max_fidelity` tighten-only cap.
* **Staged `ShaderPass` Catalog (`v0.2.0+`):** Restrict shaders to a closed enum (`ShaderPassId`) of audited, loop-free, `O(1)`-tap first-party `Apache-2.0` passes. Guard with a dedicated 1-strike shader breaker that demotes `F4 -> F3` on first timeout/fault *before* tripping the permanent `3`-in-`60 s` `GpuCircuitBreaker`.
* **SRE and User Observability:** Reconcile `UiTelemetryEvent` to the 8-field spec in `specs/surfaces.md`. Pin the startup probe verdict plus the last 10 transitions (`from`, `to`, `reason`, `cooldown_ms`, `reported_display_hz`, `active_pacing_hz`, `p99_frame_us`, `frames_missed_deadline`) inside `SrxCapRing`. Expose full per-signal `ProbeHealth` in `srx doctor --json` and effective layer provenance in `srx config show --defaults`.

### 8. Trinity Web Portal Morphing and Slider (`sharbh.dev`, `shulni.dev`, `prangri.dev`)

All three static portals keep zero cross-repo Cargo dependencies (`ADR-0009`) and retain their strict `0 B JS` / `script-src 'none'` contract on every standard route and GitHub Pages mirror:

```mermaid
flowchart LR
    subgraph Standard["Layer A: Standard Routes + GH Pages (0 B JS, script-src 'none')"]
        Media["CSS @media + @supports (p3, HDR, animation-timeline, backdrop-filter, reduced-*)"]
        Radio["Zero-JS Stepped Radio Slider (Auto | F0 | F1 | F2 | F3 | F4)"]
        Media --> Styles["WCAG Scrim Tokens + Scroll Cinema + Wide-Gamut oklch()"]
        Radio --> Styles
    end

    subgraph Airlock["Layer B: Opt-In /showcase/* (Cloudflare CSP Airlock + sha384 SRI)"]
        ProbeW["WebGPU / WebGL2 Hardware Probe + deviceMemory + rAF 60-540+ Hz"]
        Range["Continuous range slider (0..100) + Simulated Pressure Presets"]
        Fallback["Normal-DOM Pure-CSS Fallback (Classic Pure-CSS View toggle)"]
        ProbeW --> Canvas["Live 1/4-res Dual Kawase + Telemetry HUD + P95 Hysteresis"]
        Range --> Canvas
        Fallback -.-> Canvas
    end
```

* **Layer A (`0 B JS` Pure-CSS Adaptive Morph + Stepped Radio Slider):**
  * **Auto-detection:**
    * `F2-Flat`: `prefers-reduced-motion: reduce`, `prefers-reduced-transparency: reduce`, `prefers-contrast: more`, `forced-colors: active`, `update: slow`, `prefers-reduced-data: reduce`, narrow viewport, or missing `@supports(backdrop-filter: blur(12px))`.
    * `F3-Balanced`: `update: fast` + `prefers-reduced-motion: no-preference`.
    * `F4-WebFull`: `update: fast` + `prefers-reduced-motion: no-preference` + `prefers-reduced-transparency: no-preference` + `((color-gamut: p3) or (dynamic-range: high))` + `@supports (animation-timeline: view()) and (backdrop-filter: blur(12px))` + desktop pointer (`min-width: 1024px`, `hover: hover`, `pointer: fine`). Enables Display-P3/HDR `oklch()` accents, pure-CSS scroll-driven cinema (`animation-timeline: scroll()/view()`), WCAG-scrim-locked frosted `backdrop-filter` chrome, and specular border masks.
  * **Zero-JS Stepped Morph Slider:** Emits accessible native `<input type="radio" name="morph-level">` stops (`Auto | F0 | F1 | F2 | F3 | F4`) styled as a horizontal slider rail with a CSS-positioned thumb (`:checked ~ .morph-thumb`), tick labels, and native arrow-key navigation. Selecting any stop morphs the page immediately (`F0` monospace terminal, `F1` quantized `C8`/`RGB565` SBC preview, `F2` flat high-contrast, `F3` balanced, `F4` P3/HDR + blur + scroll-cinema).
* **Layer B (`/showcase/*` CSP Airlock + Continuous Range Slider):**
  * Deployed strictly on the apex/Cloudflare Pages targets of `sharbh.dev` (`crates/srx-site`), `shulni.dev` (`shulni/crates/sn-site`, pre-apex `shulni.sharbh.dev`), and `prangri.dev` (`prangri/crates/pn-site`, pre-apex `prangri.sharbh.dev`), mirroring [ADR-0013](../adr/0013-arcade.md). GitHub Pages mirrors stay `0 B JS` and link to `/showcase/`.
  * Cloudflare `_headers` detaches CSP strictly on `/showcase/*`: `default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'`, with `sha384` Subresource Integrity (SRI).
  * Normal-DOM pure-CSS fallback renders first. Capable browsers (`navigator.gpu` WebGPU or WebGL2 hardware adapter excluding `SwiftShader`/`llvmpipe`/`Basic Render Driver`) activate the GPU canvas, measure live `rAF` native cadence (`60–540+ Hz`), run active-frame P95 step-down hysteresis, clamp under `prefers-reduced-motion`, and expose a continuous `<input type="range" min="0" max="100">` Morph Slider (plus `Auto` toggle, `F0`–`F4` snap detents, simulated `512 MiB SBC` / `16 GiB + 8B LLM` / `480 Hz OLED` pressure buttons, and `Classic Pure-CSS View`).

### 9. Sharbh-First Ownership and Act-2 Migration Path to Prangri

In Act 1, Sharbh Track A owns and ships the entire Morphing UI implementation with zero build or runtime dependency on `./prangri/` (`ADR-0009`, `K-INV-15`). In Act 2 — after `SharbhDev/prangri` passes its `ADR-0009` `G14` and `ADR-0020` `M4` proof gates — the reusable UI morphing engine migrates into `Prangri` so any Prangri application reuses it.

```mermaid
flowchart LR
    subgraph Act1["Act 1: Sharbh Track A (Now, zero ./prangri/ dep)"]
        Morph["srx-kit::morph (domain-free, repr(C)-mirrorable)"]
        Vec["Golden Conformance Vectors (YAML/JSON)"]
        Host["srx-ui + srx-sys + srxd + srx-site"]
        Morph --> Host
        Morph --> Vec
    end

    subgraph Act2["Act 2: Prangri Reuse (Post G14 / M4 proof gates)"]
        PN["SharbhDev/prangri (pn-core, pn-render, pn-widgets, pn-shell, .sn)"]
        ADE["Sharbh ADE Bindings (srxd, broker, INV-SURF-02, SafetyCapsule)"]
        Vec -->|"bit-exact parity gate"| PN
        PN -->|"StranglerSeam"| ADE
    end
```

Three seam invariants keep the later migration mechanical:

1. **Zero ADE-domain coupling:** `crates/srx-kit/src/morph.rs` accepts generic `HostCapabilitySnapshot` and generic `ExternalPressureEvent` / `YieldSignal` inputs. It never imports `srx-llm`, `srx-policy`, `Cedar`, or `srxd` types.
2. **Flat scalar, `#[repr(C)]`-mirrorable state:** `MorphPolicyEngine`, `MorphSliderState`, and `AdaptiveFramePacer` align with `prangri/wave2/runtime/abi/runtime.h` (`32 B` `SrxFramePacerState` layout discipline) for 1:1 porting into Shulni (`.sn`) and `pn-core`/`pn-render`.
3. **Golden conformance vectors:** `srx-kit::morph` exports deterministic `(snapshot, pressure, slider) -> (profile, effect_mix, pacing_us, clamp_reason)` test vectors. `Prangri` must pass bit-exact vector parity before cutover; after cutover, Sharbh keeps strictly ADE-specific bindings (`ResourceLeaseBroker` `UiCore`/`UiGlamour` leases, `srxd` `CMD_UI_GLAMOUR_YIELD`, `INV-SURF-02` `ConfigLayer` lockdown, and Zone 0 `SafetyCapsule` authority).

---

## Alternatives Considered

### Alternative A: Single In-Process `T0`–`T4` Morphing State Machine
* **Pros:** One runtime loop conceptually covers SSH terminals to GPU workstations.
* **Cons:** `srx-tui` (`F0`), Track B `prangri` `srx-sbc` (`F1`, Shulni/C11), and `srx-ui` (`F2`–`F4`, `gpui 0.3.0`) are separate binaries; `srx-kit` requires `std` (cannot target bare-metal `RP2350`); `gpui 0.3.0` cannot swap `Metal/Vulkan <-> Lavapipe/WARP` in-process; a mapped GUI binary can never shrink below `< 30 MB` RSS.
* **Reason for Rejection:** Replaced by the two-layer model: boot/handoff `SurfaceSelector` (`F0`/`F1`/Desktop/Web/Mobile/TV) plus live in-process `F2-Flat <-> F3-Balanced <-> F4-Full` inside `srx-ui`.

### Alternative B: Bare `T0`–`T4` Prefix and `"Morphing UI"` Naming
* **Pros:** Matches initial brainstorm phrasing.
* **Cons:** `T0` is banned under `P-06` Research Trust Tiers; `"Tier"` collides six ways across the repo; `"Morphing UI"` already names `WorkspaceMode` (`ThreadFirst <-> IdeFull`).
* **Reason for Rejection:** Rejected by author: adopt `FidelityProfile` (`F0`–`F4`: `Terminal`, `Embedded`, `Flat`, `Balanced`, `Full`) and reserve `"Workspace Morph"` strictly for `WorkspaceMode`.

### Alternative C: Minimalist `v0.1.0` Two-State `Flat | Standard` Scope (`egm-zoom-out`)
* **Pros:** Smaller initial diff; defers vibrancy, transitions, and `P-14` amendments to `v0.2.0+`.
* **Cons:** Leaves high-resource workstations and `sharbh.dev`/`shulni.dev`/`prangri.dev` without visual differentiation or live `F0`–`F4` parity at launch.
* **Reason for Rejection:** Rejected by author: ship the Staged Full Ladder (`F0`–`F4`, uncapped VRR, stock-`gpui` `F4`, Three-Zone `SafetyCapsule`/WCAG scrims, finite `0 Hz` motion, dual broker leases) in `v0.1.0`, staging audited custom shaders in `v0.2.0+`.

### Alternative D: Low-Level GPU `ShaderPass` Trait Inside `srx-kit` (`v0.1.0`)
* **Pros:** Exposes arbitrary WGSL/Metal shader authoring directly inside the headless seam.
* **Cons:** Breaks `srx-kit`'s `#![forbid(unsafe_code)]`, `wasm32`-clean, zero-GPU contract; zero callers in `gpui 0.3.0`; forces maintaining forks across Apple Metal, Linux `wgpu`/Blade, and Windows DX11.
* **Reason for Rejection:** Replaced by declarative `EffectIntent` in `srx-kit`, stock `gpui 0.3.0` effects in `v0.1.0`, and a closed audited `ShaderPassId` catalog in `v0.2.0+` / Track B `prangri`.

### Alternative E: Keeping `F4` Inside `<= 180 MiB` PSS or Uncapped Brokerless Workstation VRAM
* **Pros:** Avoids amending `P-07` (`<= 180 MiB` PSS) or removes broker eviction code.
* **Cons:** Strict `180 MiB` caps choke `4K` offscreen caches; brokerless uncapped VRAM lets UI effects starve local LLM KV-cache (`P-13`).
* **Reason for Rejection:** Rejected by author: amend `P-07`, `P-12`, `P-13`, and `P-14` together so `F3` keeps `<= 180 MiB` PSS on `16 GiB` hosts while `F4` holds an evictable `Batch`-leased delta on `>= 24–32 GiB` RAM / `>= 8 GiB` VRAM hosts.

### Alternative F: Sharing `Interactive (3)` Broker Lease Between `UiCore` and `F4` Effects
* **Pros:** Reuses one existing grant row in `KernelStore`.
* **Cons:** `KernelStore::update_pressure` never revokes `Interactive (3)`, causing `F4` visuals to outrank and evict `P-13` local LLM `Foreground (2)` residency.
* **Reason for Rejection:** Replaced by dual leases (`UiCore` `Interactive = 3` vs. `UiGlamour` `Batch = 1` with proactive `CMD_UI_GLAMOUR_YIELD`).

### Alternative G: New `#![deny(unsafe_code)]` FFI Probe Crate or `srx-ui`-Only Probing
* **Pros:** Gives direct IOKit/DXGI/Vulkan FFI calls from one Rust module or avoids touching `srx-sys`.
* **Cons:** Breaks workspace `#![forbid(unsafe_code)]` and `44`-crate freeze, or leaves `srx`/`srxd` blind to host hardware capabilities.
* **Reason for Rejection:** Rejected by author: reuse vendored `gpui_platform` adapters (including `process_info.rs`) plus safe `sysfs`/CLI probes extracted from `srx-llm/src/fit.rs` into `srx-sys`/`srx-proto`.

### Alternative H: Single Fixed Backdrop Policy (`Vibrancy` Everywhere or `Opaque` Everywhere)
* **Pros:** Eliminates one settings enum.
* **Cons:** `Vibrancy` everywhere adds `+1–2` frames WindowServer latency on `>= 240 Hz` panels; `Opaque` everywhere removes macOS/Windows vibrancy for users on `<= 144 Hz` panels who prefer it.
* **Reason for Rejection:** Rejected by author: expose `BackdropMode::{Auto, Vibrancy, Opaque}` (default `Auto`, latched at window creation to avoid `CAMetalLayer.setOpaque()` flashes).

### Alternative I: Blind Timer Step-Up, Quiescent-Only Step-Up, or Hard-Locked User Pins
* **Pros:** Simpler timer code or fewer mid-session transitions.
* **Cons:** Blind timer step-up causes `F4 <-> F3` ping-pong on VRR panels; quiescent-only leaves users stuck in `F3` while coding after pressure clears; hard-locked pins risk OOM/thermal throttling.
* **Reason for Rejection:** Rejected by author: user pins act as a soft ceiling, and automatic step-up uses `30 s` cooldown + predictive self-load margin (`current + ΔVRAM + ΔWatts`) with exponential backoff (`30 s -> 120 s -> 600 s -> session-latched`).

### Alternative J: Unverified Raw Alpha Translucency or Continuous Ambient Idle Loops
* **Pros:** Easy to implement without scrim math or settle horizons.
* **Cons:** Collapses WCAG contrast to `1.37–3.5:1` over `#FFFFFF` windows, breaks `W1` / `VER-SURF-28` (`0 Hz` dormant idle), wastes laptop battery (Ghostty `90%+` idle shader tax), and triggers OLED VRR gamma flicker.
* **Reason for Rejection:** Replaced by Three-Zone Optical Render Graph, build-time worst-case `#000000`/`#FFFFFF` scrim proofs (`α_min`), `supports_verified_backdrop_blur`, and Finite-Horizon `0 Hz` decay.

### Alternative K: Repo `.srx/config.toml` Shader/Tier Overrides or Mutating `ui-state.v1.json`
* **Pros:** Lets repos customize visual tone or reuses an existing JSON file.
* **Cons:** Violates `INV-SURF-02` (GPU TDR DoS attack vector) and breaks `ui-state.v1.json` (`#[serde(deny_unknown_fields)]`, `schema_ver == 1`) rollback.
* **Reason for Rejection:** Reject all repo `[surface]`/`[ui]` overrides (`ConfigWeakenDenied`); persist user preferences in additive `~/.config/srx/config.toml` `[surface]` (`#[serde(default)]`).

### Alternative L: Leaving `adr/0021-mesh.md` Reserved and Numbering Morphing UI `adr/0022-morph.md`
* **Pros:** Avoids editing `design/mesh.md`.
* **Cons:** Contradicts release order (`v0.1.0`/`v0.2.0` Morphing UI lands before `v0.4.0+` mesh) and `srx-docgen` contiguous ADR checks.
* **Reason for Rejection:** Rejected by author: claim `adr/0021-morph.md` and `FF-200..=FF-204`, bumping deferred `design/mesh.md` to `adr/0022-mesh.md`.

### Alternative M: Global Micro-Probe JS or CSS-Only Without `/showcase/*` on Trinity Websites
* **Pros:** Global JS detects GPU on every route; CSS-only avoids adding any CSP exception.
* **Cons:** Global JS breaks the Trinity `0 B JS` / `script-src 'none'` contract on documentation routes. CSS-only cannot probe WebGPU/WebGL2 hardware, `deviceMemory`, or live `540+ Hz` `rAF` cadence.
* **Reason for Rejection:** Rejected by author: deploy Layer A `0 B JS` pure-CSS morphing + stepped radio slider on all standard routes and Layer B opt-in `/showcase/*` CSP-airlocked WebGPU/WebGL2 + SRI continuous slider on all three sites.

### Alternative N: JS-Dependent `<input type="range">` on `0 B JS` Website Routes
* **Pros:** Native range thumb appearance.
* **Cons:** `<input type="range">` cannot drive CSS custom properties without JavaScript, violating `script-src 'none'`.
* **Reason for Rejection:** Layer A uses native `<input type="radio" name="morph-level">` stops styled as a slider rail with `:checked ~ .morph-thumb`; Layer B `/showcase/*` upgrades to `<input type="range" min="0" max="100">`.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :---: | :--- |
| Wave 2 `PartRegion` isolation lags behind `F4` pacing rollout | High | Gate `> 120 Hz` `F4` certification strictly on Wave 2's 6 sub-entities + batched `gpui/pty.rs` element + persistent daemon IPC. |
| Hybrid Optimus/PRIME laptops wake dGPU on battery | High | Default to `PowerPreference::LowPower` on battery and `F0`–`F3`; never export forced-dGPU symbols. |
| `CAMetalLayer.setOpaque()` flashes or violates `<= 3 Hz` | High | Latch `BackdropMode` strictly at window creation/reopen; forbid mid-session flips. |
| OLED VRR / LFC (`40–48 Hz`) dark-mode gamma pulsing | Medium | Pace active animations steadily above `60 Hz` (or native Hz); halt strictly to `Dormant0Hz` within `<= 2 s`. |
| Virtual streaming displays (Parsec/Moonlight VDD) misclassified as `4K 240 Hz` local monitors | Medium | Inspect driver strings for VDD adapters; offer one-click opaque stream-safe preset. |
| Cross-repo drift across `srx-site`, `sn-site`, `pn-site` | Medium | Share canonical CSS token names, radio-slider markup contract, and `/showcase/*` CSP test fixtures without adding Cargo deps. |

---

## Strategic Frameworks (`AGENTS.md` §3)

### 1. SWOT Analysis

* **Strengths:** One pure-data `srx-kit` contract spans `F0` SSH terminals (`< 30 MB`), `F1` `512 MiB` SBCs (`<= 32 MiB`), `16 GiB` laptops with local LLMs, and `540+ Hz` OLED workstations. Strict `0 Hz` idle, WCAG scrim proofs, and `0 B JS` standard web routes distinguish Sharbh from Electron ADEs and unbounded GPU shader terminals.
* **Weaknesses:** Adds cross-OS probe upkeep (`macOS`, `Windows`, `Linux`), dual-lease broker state, and synchronized updates across `sharbh`, `prangri`, and `shulni`. `gpui 0.3.0` single-pass rendering defers custom multi-pass shaders to `v0.2.0+`.
* **Opportunities:** Demonstrates Sharbh's Trinity engineering directly on `sharbh.dev`, `shulni.dev`, and `prangri.dev` via the live Morph Slider and `/showcase/*` GPU benchmark HUD. Attracts latency-sensitive systems, gaming-hardware, and embedded developers underserved by Electron IDEs.
* **Threats:** Driver bugs (`lavapipe`, Windows TDR), macOS/Windows compositor policy changes (`Liquid Glass`, `DWM` `Acrylic` drag), and user backlash if automatic transitions ever flicker or obscure text.

### 2. STRIDE Threat Model

| Threat | Example Attack | Sharbh Control |
| :--- | :--- | :--- |
| **Spoofing** | Repo `.srx/config.toml` impersonates operator config to enable shaders or disable `reduced_motion`. | `INV-SURF-02` rejects all repo `[surface]`/`[ui]` keys with `ConfigWeakenDenied`; `OrgMdm` locks `max_fidelity`. |
| **Tampering** | Malicious backdrop or shader obscures `Cedar` approval prompts or lowers contrast below WCAG AA. | Zone 0 `SafetyCapsule` renders last, opaque (`alpha = 1.0`), unblurred, post-process-exempt; Zone 1 enforces `α_min` scrim proof. |
| **Repudiation** | Unlogged auto-downgrade hides why an operator saw altered visuals during triage. | `SrxCapRing` pins startup probe verdict + last 10 transitions; 8-field `UiTelemetryEvent` records reason and cooldown. |
| **Information Disclosure** | `UiGlamour` telemetry or `/showcase/*` leaks host GPU/RAM fingerprints externally. | Zero external telemetry on desktop or web (`connect-src 'none'` standard; `connect-src 'self'` inside `/showcase/*`). |
| **Denial of Service** | Crafted shader or `F4` oscillation triggers OS TDR, permanent software fallback, or OOM against local LLM. | Closed audited `ShaderPassId` catalog (`v0.2.0+`), 1-strike shader breaker, `UiGlamour` `Batch (1)` preemption via `GlamourYield`, exponential backoff latch. |
| **Elevation of Privilege** | Compromised `/showcase/*` script escapes into `sharbh.dev` docs or `app.sharbh.dev` sessions. | Route-scoped Cloudflare `_headers` CSP airlock (`sha384` SRI, `worker-src 'none'`, `frame-ancestors 'none'`); separate `app.sharbh.dev` origin (`INV-SURF-06`). |

### 3. Competitive Positioning and TCO

| Tool | Low-End (`SSH` / `512 MiB`) | High-Hz (`240–540+ Hz`) | Local LLM GPU Arbitration | `0 Hz` Idle & Battery | Web Morph Showcase |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **VS Code / Cursor (Electron)** | Poor (`250–1,500+ MiB`) | Capped / compositor drag | None | Poor (Chromium loops) | Heavy JS |
| **Zed (`gpui`)** | Desktop only | Strong (`120 Hz+` Metal) | None | Strong (pauses display link) | Separate web |
| **Ghostty / Kitty / WezTerm** | Terminal only (no IDE) | Strong (WezTerm `60` default) | None | Ghostty shaders can pin GPU | None |
| **Neovide** | Separate Neovim core | Smooth cursor springs | None | Users disable trails on battery | None |
| **Sharbh (`F0`–`F4`)** | **`F0 < 30 MB` / `F1 <= 32 MiB`** | **Uncapped VRR (`540+ Hz` + OLED LFC rule)** | **`UiGlamour` yields to `P-13` LLM** | **Finite-horizon `0 Hz` idle** | **`0 B JS` + `/showcase/*` slider** |

* **TCO advantage:** Eliminates maintaining separate lightweight vs. workstation distributions and avoids Electron's memory tax when developers add local LLM inference on `16 GiB` laptops.

### 4. Jobs-to-be-Done, Personas, and Switching Costs

* **SSH / Embedded Systems Engineer (`F0`/`F1`):** *"Keep one keyboard workflow across a `512 MiB` SBC, remote SSH host, and laptop without eating RAM."* Switching cost: low (drop-in `srx` binary, `NO_COLOR`/`TERM=dumb` auto-detection).
* **Laptop Developer Running Local LLMs (`F3 <-> F4`):** *"Run `8B` local inference without my editor stalling, spinning fans, or looking broken."* Switching cost: low (zero-config `Auto` defaults, `GlamourYield` protects tokens/sec).
* **Workstation / High-Hz Display Engineer (`F4`):** *"Use my `240–540 Hz` OLED display for instant typing and crisp visual polish without sacrificing contrast or battery."* Switching cost: zero penalty (`BackdropMode::Auto` delivers opaque Direct-to-Display immediately; Morph Slider tunes preference live).
* **Web Evaluator (`sharbh.dev`, `shulni.dev`, `prangri.dev`):** *"Inspect proof quality on any browser, then test the adaptive engine interactively."* Zero install cost; `0 B JS` standard load with opt-in `/showcase/*`.

### 5. Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity (1–10) | Likelihood (1–10) | Detection (1–10) | RPN | Mitigation |
| :--- | :---: | :---: | :---: | :---: | :--- |
| `F4` effects evict `P-13` local LLM | 9 | 7 | 4 | 252 | Dual broker lease (`UiGlamour` `Batch = 1`) + pre-alloc `GlamourYield`. |
| Blur drops text contrast `< 4.5:1` | 9 | 8 | 2 | 144 | Zone 1 build-time `#000000`/`#FFFFFF` scrim proof (`α_min`) + Zone 0 `SafetyCapsule` isolation. |
| `F4 <-> F3` oscillation on VRR panel | 6 | 7 | 3 | 126 | VRR smoothness-floor miss criterion + `30 s -> 120 s -> 600 s -> latched` backoff. |
| Silent `llvmpipe` / WSLg lag | 7 | 6 | 3 | 126 | Chromium-style SW denylist boots straight to `F2-SoftwareRaster`. |
| `v0.2.0` shader TDR blanks desktop | 9 | 3 | 4 | 108 | Closed audited catalog + 1-strike shader breaker before `GpuCircuitBreaker`. |
| `CAMetalLayer.setOpaque()` flash | 7 | 4 | 3 | 84 | Window-creation-latched `BackdropMode`. |
| `ui-state.v1.json` rollback wipe | 8 | 3 | 2 | 48 | Additive `~/.config/srx/config.toml` `[surface]`; zero mutations to `ui-state.v1.json`. |

### 6. Go-to-Market (GTM) Strategy

* **Interactive Proof Funnel:** Placing the Morph Slider directly on `sharbh.dev`, `shulni.dev`, and `prangri.dev` lets visitors experience `F0` (terminal) through `F4` (P3/HDR/WebGPU) in seconds — contrasting Sharbh's `0 B JS` engineering discipline against bloated developer landing pages.
* **Credible High-Hz Framing:** Report actual `reported_display_hz`, `active_pacing_hz`, `p99_frame_us`, and `frames_missed_deadline` inside `/showcase/*` and `srx doctor --json` — never unverified "marketing Hz" claims.
* **Enterprise Wedge:** `OrgMdm` `max_fidelity` lock, `INV-SURF-02` repo lockdown, and `Zone 0` unblurred `SafetyCapsule` give security teams deterministic UI guarantees alongside visual craft for engineers.

---

## Non-Functional Requirements

* **Security and Privacy:** Zero external network calls or telemetry from probes. All repo `.srx/config.toml` `[surface]`/`[ui]` overrides fail closed (`INV-SURF-02`). Standard web routes enforce `script-src 'none'`; `/showcase/*` isolates WebGPU/WASM under route-scoped Cloudflare `_headers` (`sha384` SRI, `worker-src 'none'`, `frame-ancestors 'none'`).
* **Performance, Memory, and Battery:**
  * `F0` (`srx-tui`): `< 30 MB` RSS; eliminate unconditional `100 ms` idle redraw loop.
  * `F1` (`prangri` `srx-sbc`): `<= 32 MiB` `VmRSS`.
  * `F3` (`srx-ui`, `16 GiB` baseline): `<= 180 MiB` PSS / `<= 250 MiB` `VmRSS` @ `1440p` (`+60 MiB` `4K`, `<= 320 MiB` active PSS).
  * `F4` (`srx-ui`, `>= 24–32 GiB` RAM / `>= 8 GiB` VRAM): evictable `Batch`-leased delta above `F3`; active Interaction Plane `< 0.3 ms` glyph/quad submit; `Dormant0Hz` (`< 0.5%` CPU) within `<= 2 s` of quiescence.
  * Websites: `<= 60 KB` gzip per standard HTML page (`<= 150 KB` cap on `/tools/`), `0 B JS` / `0 B WASM` outside `/showcase/*` and `ADR-0013` arcade routes.
* **Accessibility:** WCAG `>= 4.5:1` (`>= 7.0:1` `hc-*`), Machado CVD `ΔE_OK >= 0.12`, `<= 3 Hz` flash limit, `AccessKit` `Role::Slider` + `0 ms` focus flush / `10–15 Hz` streaming, OS `reduced_motion` (`0 ms`) and `reduced_transparency` overrides decoupled from native refresh rate.
* **Rollout and Rollback:** Feature-flagged behind `CapFlags::MORPH_FIDELITY_V1` (`1 << 23`). Kill-switches: `--safe-mode`, `--fidelity-profile flat`, and `SRX_RENDER_PROFILE=flat`. Zero breaking changes to `ui-state.v1.json` or `workbench-layout.v1.json`.

---

## Research Evidence Base

### Cataloged Papers (`research/catalog.yaml`)

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Response-time thresholds ground sub-10 ms interaction budgets and pacing tiers. |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Loop-Blinn curve rendering supports crisp GPU glyphs and vector chrome. |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | UI toolkit survey grounds keeping `srx-kit::morph` domain-free and staging shaders. |
| [`10.1109/TVCG.2009.113`](https://doi.org/10.1109/TVCG.2009.113) | `adopt` | [editor](../research/editor.md) | Machado CVD simulation validates `ΔE_OK >= 0.12` across scrim-locked themes. |
| [`10.1518/001872097778543886`](https://doi.org/10.1518/001872097778543886) | `threat` | [agents](../research/agents.md) | Automation complacency justifies static, opaque Zone 0 `SafetyCapsule` gates. |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Microkernel minimality justifies keeping `srxd` small and `UiGlamour` preemptible. |

### Candidate Literature Pending `srx-research` PRISMA-S Ingest

The following 22 peer-reviewed works and 1 graphics course reference informed this design and await Phase-0 `srx-research` sweep ingestion into `research/catalog.yaml` (plain titles listed here to keep `audit-citations` strictly scoped to cataloged records):

* **High Refresh Rates (`120–500 Hz`) and Latency:** Ng et al. (UIST 2012, low-latency direct touch); Jota et al. (CHI 2013, pointing latency); Ng et al. (CHI 2014, `1–2 ms` drag JND); Deber et al. (CHI 2015, direct/indirect latency JND); Spjut et al. (SIGGRAPH Asia 2019, latency vs Hz); Denes et al. (ACM TOG 2020, adaptive refresh/resolution motion model); Schmid et al. (MUM 2023, text-input latency `p < 0.001`); Tokey et al. (PACMCGIT 2026, stutter vs fidelity); Tokey et al. (ACM TOMM 2026, subjective smoothness up to `500 Hz`).
* **Adaptive Fidelity, Energy Proportionality, and Hysteresis:** Funkhouser and Séquin (SIGGRAPH 1993, predictive adaptive display); Barroso and Hölzle (IEEE Computer 2007, energy-proportional computing); Dong and Zhong (IEEE TMC 2011, OLED power model); Grizan et al. (ACM SoCC 2015, `dJay` hysteresis GPU balancing); Hwang et al. (ACM MobiCom 2017, `RAVEN` dynamic frame-rate scaling); Dash and Hu (ACM MobiSys 2021, OLED dark-mode `3–9%` indoor savings vs GPU wakeups); Bjørge (ARM SIGGRAPH 2015 course, Dual Kawase pyramid blur).
* **Aesthetics, Translucency, Motion, and Complacency:** Harrison et al. (CHI 1995, `5–50%` transparency attention drop); Tractinsky et al. (Interact. Comput. 2000, aesthetic-usability halo); Tversky et al. (IJHCS 2002, Congruence and Apprehension); Scharff and Ahumada (Journal of Vision 2002, spatial-frequency masking of transparent text); Bartram et al. (IJHCS 2003, peripheral motion distraction); Parasuraman and Manzey (Human Factors 2010, automation complacency); Tuch et al. (CHB 2012, usability reversing the beauty halo).

---

## Additional Resources

* [Workbench Design](./workbench.md) | [Portal Design](./portal.md) | [Arcade Design](./arcade.md) | [Local Inference Design](./inference.md)
* [Prangri Renderer Design (`SharbhDev/prangri`)](https://github.com/SharbhDev/prangri/blob/main/design/renderer.md)
* [Prangri Portal Design](https://github.com/SharbhDev/prangri/blob/main/design/portal.md) | [Shulni Portal Design](https://github.com/SharbhDev/shulni/blob/main/design/portal.md)

## Future Improvements

* **Dynamic per-tile luminance scrim (in-shader APCA $L_c \ge 75$):** Unlock higher glass translucency safely inside `v0.2.0+` Dual Kawase modals without losing worst-case WCAG guarantees.
* **Cross-machine preference sync:** Sync user `MorphSliderState` defaults across paired `PersonalFleet` devices via CRDT settings once `srx-collab` lands (`v0.3.0+`).
* **User-verified HDR tone mapping:** Extend `F4` Display-P3/HDR accents on calibrated OLED monitors using OS EDR headroom APIs (`NSScreen.maximumExtendedDynamicRangeColorComponentValue`, DXGI HDR10).

---

## Detailed Implementation Plan

All changes stay inside the frozen `44`-crate Track A workspace (`Cargo.toml:3-48`), preserve workspace `#![forbid(unsafe_code)]` (`Cargo.toml:76`), and keep zero build/runtime dependency from `sharbh` onto `./prangri/` (`ADR-0009`, `K-INV-15`). Zero implementation code is included below; exact APIs, types, and verification gates govern execution.

### Target Files to Create / Modify

#### Phase 0 — Constitution, ADR, Glossary, and Documentation Sync (`sharbh`)

1. **`design/morph.md` (Create)** — Finalized canonical design document exported from this draft; linked from `design/README.md`.
2. **`adr/0021-morph.md` (Create)** — Accepted ADR locking `FidelityProfile` (`F0`–`F4`), `BackdropMode::{Auto, Vibrancy, Opaque}`, dual `UiCore`/`UiGlamour` leases, `srx-kit::morph` domain-free seam, staged `ShaderPass` (`v0.2.0+`), and Act-2 migration to `SharbhDev/prangri`.
3. **`adr/0001-ui.md` (Modify)** & **`adr/README.md` (Modify)** — Reference `ADR-0021`, update Decision Summary/Trade-offs/Mermaid DAG, and sync accepted ADR count (`21`).
4. **`design/README.md` (Modify)** & **`design/mesh.md` (Modify)** — Register `./morph.md`; atomically bump deferred `v0.4.0+` `mesh.md` references from `adr/0021-mesh.md` to `adr/0022-mesh.md`.
5. **`principles/frugality.md` (`P-07`) (Modify)** — Scope `<= 180 MiB` PSS / `<= 250 MiB` `VmRSS` @ `1440p` to `F3` (`16 GiB` baseline), authorize evictable `Batch`-leased `F4` delta on `>= 24–32 GiB` RAM / `>= 8 GiB` VRAM hosts, and replace hardcoded `120 Hz` references with uncapped display-native pacing.
6. **`principles/toolkit.md` (`P-12`) (Modify)** — Assign `F0`–`F4` headless capability ladder ownership to `srx-kit::morph`, record the staged `EffectIntent` / `ShaderPass` boundary, and document Act-2 `Prangri` migration readiness.
7. **`principles/inference.md` (`P-13`) (Modify)** — Codify `UiCore (3) > P-13 Local LLM (2) > UiGlamour (1)` arbitration and pre-allocation `GlamourYield`.
8. **`principles/ergonomics.md` (`P-14`) (Modify)** — Permit finite semantic `F4` transitions (`<= 300 ms`) and active-stream cues (`<= 3 Hz`, halting to `Dormant0Hz`), while keeping `SafetyCapsule`, `shunya-dark`, `hc-*`, and `reduced_motion` clamps decoupled from native refresh rate.
9. **`principles/README.md` (Modify)** — Update Conflict Resolution Matrix, Glossary (`FidelityProfile`, `Workspace Morph`), and refresh stale `ADR-0001–0011` note to `ADR-0001–0021`.
10. **`specs/surfaces.md` (Modify)** — Specify `F0`–`F4` `TierRange` table, `BackdropMode`, `MorphSliderState`, Three-Zone Optical Graph, `VER-SURF-70..=VER-SURF-75`, and reconcile 8-field `UiTelemetryEvent`. Do **not** create `specs/kit.md`.
11. **`specs/kernel.md` (Modify)** — Document `UiGlamour` lease class, `CMD_UI_PRESSURE_SUBSCRIBE/PUSH`, `CMD_UI_GLAMOUR_YIELD`, `CMD_SURFACE_TRANSFER`, and `INV-SURF-02` `[surface]`/`[ui]` repo-config lockdown.
12. **`design/workbench.md`, `design/settings.md`, `design/portal.md` (Modify)** — Align `AdaptiveFramePacer` phrasing to display-native VRR, document Settings `Appearance` Morph Slider + `BackdropMode`, and document Layer A/B Trinity Web Morph + `/showcase/*` CSP airlock.
13. **`features/freeze.md`, `features/defaults.md`, `features/surfaces.md`, `features/editor.md` (Modify)** — Register `FF-200..=FF-204`, default `[surface]` values, `"Workspace Morph"` disambiguation, and `MorphSliderState` UX flow.
14. **`.srx/ste-glossary.toml` (Modify)** — Declare Technical Names: `FidelityProfile`, `TierRange`, `BackdropMode`, `MorphSliderState`, `HostCapabilitySnapshot`, `MorphPolicyEngine`, `EffectIntent`, `GlamourYield`, `TransferManifest`, `UiCore`, `UiGlamour`, and `Workspace Morph`.

#### Phase 1 — Domain-Free Core & Extraction (`srx-proto`, `srx-sys`, `srx-kit`)

15. **`crates/srx-proto/src/version.rs` (Modify)** — Allocate `CapFlags::MORPH_FIDELITY_V1 = 1 << 23` and `rpc_kind` opcodes `CMD_UI_PRESSURE_SUBSCRIBE = 0x0329`, `CMD_UI_PRESSURE_PUSH = 0x032A`, `CMD_UI_GLAMOUR_YIELD = 0x032B`, `CMD_SURFACE_TRANSFER = 0x032C`.
16. **`crates/srx-proto/src/llm.rs` (Modify)** & **`crates/srx-proto/src/surfaces.rs` (Modify)** — Move `HardwareProfile` DTO from `srx-llm`; define wire DTOs for `UiPressurePush`, `GlamourYieldRequest`, `SurfaceTransferManifest`, and `FidelityProfile`.
17. **`crates/srx-sys/src/hardware.rs` (Create)**, **`crates/srx-sys/src/memory.rs` (Modify)**, **`crates/srx-sys/src/lib.rs` (Modify)** — Extract `detect_hardware()` from `srx-llm/src/fit.rs`; add safe `/proc/pressure/memory`, `/sys/class/power_supply/*`, `/sys/class/thermal/*`, and remote-session checks (`SSH_*`, `DISPLAY`, `GlassSessionId`/VDD strings); report explicit `ProbeHealth::{Live, Degraded, Unsupported}` on macOS/Windows gaps (zero `unsafe`).
18. **`crates/srx-kit/src/morph.rs` (Create)** & **`crates/srx-kit/src/lib.rs` (Modify)** — Domain-free, `wasm32`-clean, `#![forbid(unsafe_code)]`, `#[repr(C)]`-mirrorable core: `FidelityProfile`, `TierRange`, `BackdropMode`, `ProbeHealth`, `ClampReason`, `HostCapabilitySnapshot`, `MorphSliderState`, `ExternalPressureEvent`, `YieldSignal`, `EffectIntent`, `ShaderPassId`, and `MorphPolicyEngine` (active-frame `N = 45` P95 + EWMA `alpha = 0.25`, VRR smoothness-floor miss window, predictive self-load margin, `30 s -> 120 s -> 600 s -> session-latched` backoff, zero ADE-domain imports). Include deterministic golden conformance vector serializer/tests for Act-2 `Prangri` parity.
19. **`crates/srx-kit/src/overlay.rs` (Modify)** — Replace `PacingTier::Interactive120Hz` with `PacingTier::InteractiveNative { refresh_mhz: u32 }` (`1_000_000_000 / refresh_mhz` µs), keeping `BackgroundStream15Hz`, `TvWallboard2Hz`, and `Dormant0Hz`; hoist `DensityProfile` from `srx-ui`.
20. **`crates/srx-kit/src/types.rs` (Modify)** & **`crates/srx-kit/src/mcp_host.rs` (Modify)** — Keep `UiStateStore` (`ui-state.v1.json`) untouched; extend `SurfaceSelector` inputs with `TERM=dumb` and `is_tv_os`; reconcile `UiTelemetryEvent` to the 8-field `specs/surfaces.md` schema; add pinned startup verdict + last 10 transitions to `SrxCapRing`.

#### Phase 2 — Broker Leases, Pressure Push & `INV-SURF-02` (`srx-kernel`, `srx-store`, `srxd`, `srx-llm`)

21. **`crates/srx-kernel/src/broker.rs` (Modify)** — Introduce cosmetic lease tag (`UiCore [Interactive = 3]` vs. `UiGlamour [Batch = 1]`) and `YieldTarget` ceiling helper.
22. **`crates/srx-store/src/kernel_db.rs` (Modify)** — Emit `GlamourYield` before `Foreground (2)` Tier-B LLM allocation; guarantee `UiGlamour` never blocks or evicts `P-13` local inference.
23. **`crates/srx-kernel/src/config.rs` (Modify)** — Add `#[serde(default)]` `[surface]` (`profile`, `level_pct`, `backdrop_mode`, `max_refresh_hz`) for `UserGlobal`/`Cli`/`OrgMdm` only; reject all repo `.srx/config.toml` `[surface]`/`[ui]` fidelity, blur, refresh, motion, and shader keys (`KernelError::ConfigWeakenDenied`, `INV-SURF-02`, logged in `rejected_repo_style_keys`); add `OrgMdm` `max_fidelity` lock.
24. **`crates/srxd/src/sup.rs` (Modify)** & **`crates/srxd/src/lib.rs` (Modify)** — Intersect `CapFlags::MORPH_FIDELITY_V1` in `DaemonRuntime::handshake`; handle `CMD_UI_PRESSURE_SUBSCRIBE` on `client.sock` (fanning out `CMD_UI_PRESSURE_PUSH` and `CMD_UI_GLAMOUR_YIELD` alongside `llm_serve_tx`); add `CMD_SURFACE_TRANSFER` bounded handover route.
25. **`crates/srx-llm/src/fit.rs` (Modify)** — Replace local `HardwareProfile`/`detect_hardware()` definitions with imports from `srx-proto` and `srx-sys`.

#### Phase 3 — CLI/TUI, Brand Scrim Proofs & Tokens (`srx`, `srx-tui`, `brand/`, `srx-docgen`, `srx-icons`)

26. **`crates/srx/src/main.rs` (Modify)** — Route bare `srx` launch and `srx surface` through `srx_kit::SurfaceSelector::select`; add `--fidelity-profile`, `--backdrop-mode`, `--safe-mode`, and `SRX_RENDER_PROFILE` handling; extend `srx doctor --json` and `srx config show --defaults` with per-signal `ProbeHealth` and active provenance.
27. **`crates/srx-tui/src/runtime.rs` (Modify)** & **`crates/srx-tui/src/theme.rs` (Modify)** — Replace unconditional `100 ms` idle redraw loop with event-driven dirty wakeups; add keyboard-accessible stepped `[Auto | F0 | F1 | F2 | F3 | F4]` slider in Settings writing `UserGlobal` `[surface]` defaults.
28. **`brand/tokens.toml` (Modify)**, **`brand/DESIGN.md` (Modify)**, **`crates/srx-docgen/src/brand.rs` & `tests/brand_tokens.rs` (Modify)** — Compute and validate worst-case `#000000`/`#FFFFFF` scrim opacity floor (`α_min`) per theme (asserting `1.0` for `hc-*` and `shunya-dark`); add `os_reduced_motion` to `ResolveInput`; regenerate `brand/generated/tokens.rs` via `cargo xtask docs sync`.
29. **`crates/srx-icons/src/theme.rs` (Modify)** — Expose `scrim_alpha_min` and `os_reduced_motion` fields from generated tokens while keeping `SafetyCapsuleSet` sealed.

#### Phase 4 — Desktop Presenter & Probes (`srx-ui`, `vendor/gpui_platform_apple`)

30. **`vendor/gpui_platform_apple/src/display_link.rs` (Modify)** — Set `CADisplayLink.preferredFrameRateRange` from active display refresh (`NSScreen.maximumFramesPerSecond`) with idle pause (`0 Hz`).
31. **`vendor/gpui_platform_apple/src/metal_renderer.rs` (Modify)** — Honor window-creation-latched `BackdropMode` (`Opaque` preserves Direct-to-Display scanout; `Vibrancy` sets transparent only at creation); expose adapter class (`isLowPower`, `hasUnifiedMemory`, `recommendedMaxWorkingSetSize`) without waking dGPU on battery.
32. **`crates/srx-ui/src/backend.rs` (Modify)** — Remove `ACTIVE_TICK_HZ = 60`; inspect real Vulkan/DXGI/Metal adapter against software denylist (`llvmpipe`/`lavapipe`/`WARP`) and VDD strings; wire `ProbeHealth` snapshot assembly (reusing `gpui_platform_apple/src/process_info.rs`).
33. **`crates/srx-ui/src/daemon.rs` (Modify)** — Subscribe to `CMD_UI_PRESSURE_SUBSCRIBE` on `client.sock` and handle `CMD_UI_PRESSURE_PUSH` / `CMD_UI_GLAMOUR_YIELD` with standalone local-probe fallback.
34. **`crates/srx-ui/src/shell.rs` (Modify)** — Embed `srx_kit::morph::MorphPolicyEngine` and `MorphSliderState`; decouple OS display-link ticks from daemon polling and `AccessKit` (`10–15 Hz`).
35. **`crates/srx-ui/src/gpui_app.rs` & `crates/srx-ui/src/gpui/{tokens,chrome,capsule,palette,settings}.rs` (Modify)** — Use hoisted `srx_kit::DensityProfile`; enforce Three-Zone Optical Render Graph (Zone 0 `capsule.rs` + titlebar beacons drawn last, opaque `alpha = 1.0`, zero blur); add `StatusBar` provenance chip (`UI: Balanced · LLM`) + click popover slider (`OverlayDispatcher`), Settings `Appearance` Morph Slider + `BackdropMode` selector (with `+1–2` frame `Vibrancy` note on `>= 240 Hz`), `Cmd+K` `Set Morph Level`, `AccessKit` `Role::Slider`, and CUJ-2 WAL flush + `srx-tui` `TransferManifest` handoff on startup GPU failure.

#### Phase 5 — `sharbh.dev` Web Morph, Tests & CI (`srx-site`, `srx-drive`, `srx-verify`, CI)

36. **`crates/srx-site/src/styles.rs` (Modify)** — Add Layer A pure-CSS `@media`/`@supports` auto-morph (`F2-Flat` -> `F3-Balanced` -> `F4-WebFull` Display-P3/HDR `oklch()`, scroll-driven cinema, WCAG-scrim `backdrop-filter`, specular masks) and CSS-positioned radio Morph Slider (`Auto | F0 | F1 | F2 | F3 | F4`).
37. **`crates/srx-site/src/routes.rs` (Modify)**, **`crates/srx-site/src/showcase.rs` (Create)**, **`crates/srx-site/src/verify.rs` (Modify)** — Mount stepped radio slider on standard routes (`0 B JS`, `script-src 'none'`); mount opt-in `/showcase/*` route on `--target website` with Cloudflare `_headers` CSP detach (`sha384` SRI, `worker-src 'none'`, `frame-ancestors 'none'`), normal-DOM pure-CSS fallback, WebGPU/WebGL2 + `deviceMemory` + `rAF` `60–540+ Hz` probe, continuous `<input type="range" min="0" max="100">` slider, and simulated pressure presets; enforce `0 B JS` on all non-airlocked routes and GH Pages mirror.
38. **`crates/srx-drive/src/gates.rs` (Modify)** & **`crates/srx-verify/src/bench.rs` (Modify)** — Align `HardwareTier` with `FidelityProfile`, replace single `16_670 µs` ceiling with display-relative `target_budget_ms`, and add Zone 0 `SafetyCapsule` pixel-invariance assertion over `#FFFFFF`/`#FF00FF` backdrops.
39. **`.github/workflows/ci.yml` & `.github/workflows/website.yml` (Modify)** — Gate CI on `cargo deny check --features srx-ui/gpui-native`, `cargo xtask site check --verify-target gh-pages --verify-target website`, and golden conformance vector verification.

#### Phase 6 — `v0.2.0+` Audited `ShaderPass`, Act-2 `Prangri` Migration & `Shulni` Web Parity

40. **`srx-ui` / `srx-kit` (`v0.2.0+` closed shader pass)** — Add audited, loop-free `O(1)`-tap `Apache-2.0` `ShaderPassId` catalog (including scissor-clipped `1/4`-res Dual Kawase modal blur with lowest-mip APCA $L_c \ge 75$ clamp) + 1-strike shader circuit breaker demoting `F4 -> F3` before `GpuCircuitBreaker`; add DXGI `ALLOW_TEARING` / waitable swap chains and Wayland `wp_presentation` + `wp_tearing_control_v1`.
41. **`shulni/design/portal.md` & `shulni/crates/sn-site` (Follow-Up)** — Mirror Layer A `0 B JS` CSS morph + stepped radio slider and Layer B `/showcase/*` CSP airlock on `shulni.dev` (`shulni.sharbh.dev`).
42. **`prangri/` (Act-2 Migration, Post `G14`/`M4` Gates)** — Add `prangri/adr/0008-morph.md`; sync `prangri/principles/{frugality,surfaces,ergonomics}.md`, `prangri/design/{renderer,portal}.md`, and `prangri/specs/renderer.md`; port domain-free `srx-kit::morph`, `AdaptiveFramePacer`, `MorphSlider`, Three-Zone Optical Graph, and Dual Kawase/shaders into `prangri/crates/{pn-core,pn-render,pn-widgets,pn-shell,pn-site}` passing bit-exact parity against exported golden conformance vectors; switch Sharbh `srx-ui` to delegate to Prangri behind `StranglerSeam` while retaining `srxd`, broker, `INV-SURF-02`, and `SafetyCapsule` policy authority.

### Verification Plan

| Gate ID | Scope | Check / Test | Pass Criteria |
| :--- | :--- | :--- | :--- |
| **`VER-SURF-70`** | `srx-kit::morph` | Unit + `proptest` anti-oscillation + golden vector export | Zero oscillation across synthetic bursty load; `0 px` layout shift; bit-exact golden vectors; `#![forbid(unsafe_code)]`, `wasm32`-clean, zero ADE imports. |
| **`VER-SURF-71`** | `srx-kit`, `srx-ui`, `srx-drive` | Virtual-clock pacing across `{60, 120, 144, 240, 360, 480, 540} Hz` + OLED LFC + idle | Active interval equals `1_000_000_000 / refresh_mhz` µs; active transitions stay `>= 60 Hz` (or native Hz); drops to `Dormant0Hz` (`< 0.5%` CPU) within `<= 2 s`; `AccessKit` decoupled at `10–15 Hz`. |
| **`VER-SURF-72`** | `srx-kernel`, `srx-store`, `srxd`, `srx-ui` | Broker preemption & `client.sock` push integration test | `P-13` `Foreground (2)` LLM triggers `CMD_UI_GLAMOUR_YIELD` (`0x032B`) *before* allocation; `UiGlamour` releases cleanly; `UiCore` stays alive; `30 s -> 120 s -> 600 s -> latch` backoff verified. |
| **`VER-SURF-73`** | `srx-docgen`, `srx-ui`, `srx-drive` | Scrim math proof + Zone 0 `SafetyCapsule` pixeldiff + `BackdropMode` latch | All 22 themes / 44 `cvd_safe` states pass worst-case `#000000`/`#FFFFFF` WCAG `>= 4.5:1` (`>= 7.0:1` `hc-*`); Zone 0 pixels invariant over `#FFFFFF`/`#FF00FF`; zero mid-session `setOpaque()` flips. |
| **`VER-SURF-74`** | `srx-kernel`, `srx-sys`, `srx`, `srx-ui` | `INV-SURF-02` repo lockdown + SW/VDD probe mocks + 1-strike shader breaker + `ui-state.v1.json` rollback | All repo `[surface]`/`[ui]` keys fail with `ConfigWeakenDenied`; `llvmpipe`/`WARP`/missing sensors fail closed `<= F3`; `ui-state.v1.json` untouched; `SrxCapRing` holds startup verdict + 10 transitions. |
| **`VER-SURF-75`** | `srx-site` (+ `sn-site`, `pn-site` follow-up) | Static verify + `_headers` CSP + SRI + Morph Slider HTML check | `0 B JS` / `0 B WASM` and `script-src 'none'` on 100% of standard routes and GH Pages; `/showcase/*` emits scoped CSP + `sha384` SRI + normal-DOM fallback; `<= 60 KB` gzip standard HTML (`<= 150 KB` `/tools/`). |

* **Standard Repo Commands:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` on all touched crates, `cargo deny check --features srx-ui/gpui-native`, `cargo xtask site check --verify-target gh-pages --verify-target website`, `cargo xtask docs sync`, `cargo xtask docs check`, `cargo xtask track check`, and `cargo xtask validate`.

---

*Drafted with EGM*

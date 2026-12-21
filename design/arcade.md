# Sharbh Procedural 3D Developer Arcade (`srx-arcade`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **References:** [Concept Brief](./sharbh.md) | [Web Platform Design](./portal.md) | [Master Architecture](./architecture.md) | [Brand System](./brand.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Sandbox Spec](../specs/sandbox.md) | [Kernel Spec](../specs/kernel.md) | [Collab Spec](../specs/collab.md) | [Surfaces Spec](../specs/surfaces.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

`srx-arcade` replaces the four static pure-HTML/CSS radio-button quizzes on `sharbh.dev/learn/play/*` (`cedar`, `tokens`, `lattice`, `undo`) with short, real-time procedural 3D PBR games. Each game runs for 2 to 4 minutes at 60 to 120 fps in the browser through a standalone pure-Rust WebAssembly engine (`crates/srx-arcade` + `crates/srx-arcade-sys`) outside the frozen `30 + 4 + 2 + 8 = 44` core runtime crate partition.

The arcade serves two objectives at the same time:

1. **Tactile systems pedagogy:** Teach Sharbh's real security, compression, containment, and recovery invariants under time pressure instead of static trivia cards.
2. **Organic developer growth for the Sharbh Trinity:** Convert systems engineers, Rust builders, and AI-tooling developers from Hacker News, X, Reddit, YouTube Shorts, and itch.io into Sharbh (`srx`), Shulni (`.sn`), and Prangri (`pg`) repository visitors and contributors.

The WASM runtime stays strictly scoped to `sharbh.dev/learn/play/*` (plus an offline `itch.io` HTML5 export). Every non-arcade route on `sharbh.dev` and the entire `sharbhdev.github.io/sharbh` site remain `0 B JS` and `0 B WASM` with `script-src 'none'`, zero cookies, zero Web Storage writes, and zero external requests.

### Trinity Artifact Ownership (`AGENTS.md` §3)

Game artifacts follow the Sharbh Trinity repository boundaries:

* **`sharbh`:** Owns the shared procedural 3D PBR engine (`crates/srx-arcade` and `crates/srx-arcade-sys`) and Sharbh ADE games (`cedar`, `undo`, `tokens`, `lattice`) served at `sharbh.dev/learn/play/*`.
* **`./shulni` (`SharbhDev/shulni`):** Owns all Shulni language games (`shulni/design/arcade.md`, `shulni/crates/sn-arcade`), aggregated onto `sharbh.dev/learn/play/shulni/*` by `website.yml` when landed.
* **`./prangri` (`SharbhDev/prangri`):** Owns all Prangri GUI and renderer games (`prangri/design/arcade.md`, `prangri/crates/pg-arcade`), aggregated onto `sharbh.dev/learn/play/prangri/*` by `website.yml` when landed.

Track A core runtime crates keep zero Track B build or runtime dependencies on `./shulni` or `./prangri`.

---

## The Problem

Sharbh's current `/learn/play/*` surface fails both as interactive pedagogy and as an organic discovery channel for four reasons:

1. **Static quiz format misses real-time operational pressure:** Radio-button multiple-choice questions (`crates/srx-site/scenarios/*.json`) test memorized definitions rather than live triage of rogue agent calls, token budget spikes, 3-axis sandbox alignment, or non-rewindable audit rollbacks.
2. **No shareable developer proof or viral loop:** Visitors finish a static drill and close the tab. There is no deterministic daily challenge, no replayable ghost run, no shareable rank card, and no technical showcase compelling enough for Show HN, `r/rust`, `r/webgpu`, X, or itch.io.
3. **Unproven Trinity visibility at pre-GA (`0.0.1`):** Developers who visit `sharbh.dev` rarely inspect `shulni` (`.sn`) or `prangri` (`pg`) because both sit in separate submodules without a live, inspectable browser showcase.
4. **Hard static-portal constraints block conventional web game stacks:** Standard Rust/web game engines (`Bevy`, `wgpu`, `wasm-bindgen`) emit 2 to 15 MB bundles, slow CI, add transitive dependencies, or require tracked `.js` glue files that fail `crates/srx-site/src/verify.rs` and `.github/workflows/docs.yml`.

`srx-arcade` solves all four gaps with a zero-external-crate pure-Rust procedural 3D PBR engine (`<500 KB` gzip hard cap, `<160 KB` gzip target for M1+M2), route-scoped Cloudflare CSP detach, build-time emitted SRI-pinned bootstrap JS (`0` `.js` files in Git), stateless URL-fragment ghost replays (`#r=...`), and phased Shulni + Prangri integration.

---

## Goals

### Measurable Targets and Hard CI Gates

| Metric | Target | Hard CI Gate |
| :--- | :--- | :--- |
| Core runtime crate partition | `30 + 4 + 2 + 8 = 44` unchanged | `crates/srx-arcade` and `crates/srx-arcade-sys` sit in root `[workspace].exclude` |
| Memory safety boundary | Pure safe engine (`0` `unsafe` blocks) | `crates/srx-arcade` enforces `unsafe_code = "forbid"`; `crates/srx-arcade-sys` caps at `<= 200 LOC` under `unsafe_code = "deny"` |
| External crate dependencies | `0` external crates in arcade | `cargo-deny` passes root `deny.toml` with zero new exceptions |
| Tracked JavaScript files in Git | `0` tracked `.js` files | `git ls-files '*.js'` returns empty in `docs.yml` and `verify.rs` |
| Non-arcade static site purity | `0 B JS`, `0 B WASM` outside `/learn/play/*` | `verify.rs` enforces `non_arcade_js == 0`, `non_arcade_wasm == 0`, and `0 B` on `gh-pages` |
| Arcade payload budget | `<= 160 KB` gzip (M1+M2); `<= 500 KB` gzip (all 4 games) | `verify.rs` fails if `.wasm` exceeds `512,000 B` gzip or `boot.js` exceeds `12,288 B` gzip |
| Incremental CI overhead | `< 4 s` with `rust-cache` | Total `wasm32` build + test delta stays `< 10 s` |
| Frame pacing and accessibility | 60–120 fps; `max_flash_hz <= 3`; CVD-safe | Automated shader uniform and palette contrast tests (`>= 4.5:1` text, `ΔE_OK >= 0.12` CVD) |
| Pre-GA scope guardrail (M1+M2) | Engine + Wave 1 flagship (`CEDAR: BREACH`) | `<= 3,500 LOC` across `srx-arcade` + `srx-arcade-sys`; gate Waves 2–4 on launch conversion |
| Trinity artifact routing (`AGENTS.md` §3) | Sharbh ADE games in `sharbh`; Shulni games in `./shulni`; Prangri games in `./prangri` | Zero Shulni/Prangri game crates inside `sharbh/crates/`; `website.yml` aggregates submodule games only when present |

### Functional Goals

* Deliver four distinct 2 to 4 minute stylized procedural 3D PBR short games in phased waves, starting with Wave 1 flagship **`CEDAR: BREACH`** (`cedar`), followed by **`CAS: CHRONO SHIFT`** (`undo`), **`TOKEN: OVERDRIVE`** (`tokens`), and **`TRISHULA: CONTAINMENT`** (`lattice`) once Wave 1 validates developer conversion.
* Achieve console-grade tactile response (*Thumper*/*Superhot* bar) via analytical GGX metallic PBR, procedural micro-normals, multi-pass bloom, `brand/tokens.toml` Trinity material palettes, boot-synthesized spatial WebAudio, and 3-tier controls (Chromium opt-in WebHID DualSense adaptive triggers, Gamepad `dual-rumble`, and 120 Hz keyboard/mouse with audio-visual haptics).
* Provide stateless organic growth mechanics with zero backend servers: UTC daily deterministic seeds, `#r=` URL-fragment 60 Hz ghost replays, client-rendered 1200×630 PNG and SVG Foundry Rank Cards, `Tab` X-Ray Blueprint mode linking straight to GitHub Rust/`.sn`/Prangri source, and `cargo xtask arcade export-itch` offline HTML5 ZIP packaging.
* Execute honest phased Trinity dogfooding with split ownership: Sharbh ADE Wave 1 (`CEDAR: BREACH`) ships in `sharbh` with live inspectable `.sn`/Prangri telemetry and Active Pointers to `./shulni/design/arcade.md` and `./prangri/design/arcade.md`; dedicated Shulni and Prangri games live in `./shulni` and `./prangri` and aggregate into `sharbh.dev/learn/play/{shulni,prangri}/*` via `website.yml` when landed. Phase 2 compiles real `.sn` rule kernels to WASM and links `pg-sbc` directly.
* Preserve the existing pure-HTML/CSS quiz drills inside `<noscript>` and behind a fallback toggle on `sharbh.dev/learn/play/*`, and keep `sharbhdev.github.io/sharbh/games/*` strictly `0 B JS / 0 B WASM` with links to `sharbh.dev/learn/play/*`.

---

## Non-Goals

This design explicitly excludes:

* Third-party game engines, bundlers, or heavy WASM crates (`Bevy`, `wgpu`, `naga`, `vello`, `wasm-bindgen`, `web-sys`, Node/npm, TypeScript).
* Multi-megabyte external 3D asset pipelines (glTF meshes, external PBR texture packs, recorded voiceovers, `.ttf`/`.woff2` font files).
* Cookies, `localStorage`, `sessionStorage`, `IndexedDB`, `ServiceWorker`, `SharedArrayBuffer`, `COOP`/`COEP` headers, user accounts, telemetry trackers, or backend leaderboard services (Cloudflare Workers/D1).
* Shipping WASM or JavaScript onto GitHub Pages (`sharbhdev.github.io/sharbh`) or relaxing `script-src 'none'` on any route outside `/learn/play/*`.
* Blocking Wave 1 launch on `v0.4.0` Shulni `sn-host` WASM codegen, Prangri native desktop compositor completion, or building all four games upfront before Wave 1 market validation.
* General-purpose game engine abstractions, visual level editors, or networked real-time multiplayer.
* Storing Shulni language game crates or Prangri GUI game crates inside `sharbh/crates/` (those belong in `./shulni` and `./prangri` per `AGENTS.md` §3) or introducing Track A runtime dependencies on `./shulni` or `./prangri`.

---

## Open Questions

None. All four Goldfish review blockers (`srx-arcade-sys` FFI leaf split, `sharbh.dev`-only WASM scope, Phase-1 standalone Trinity mirror, and `<= 3,500 LOC` M1+M2 conversion gate) are resolved and locked before drafting.

---

## Critical User Journeys (CUJs)

### CUJ 1: Developer Discovers `CEDAR: BREACH` on Show HN or X and Plays in Under 2 Seconds

* **Given:** A systems developer clicks `https://sharbh.dev/learn/play/cedar/` from Show HN, `r/rust`, or X on a desktop laptop (Chrome, Firefox, or Safari) with zero accounts or installs.
* **When:** The page loads `/assets/arcade/boot.js` (SRI-verified) and `/assets/arcade/srx_arcade.wasm` (`<= 160 KB` gzip), compiles shaders during a 0.6 s Foundry Ignition sequence, and starts Wave 1 with zero text walls.
* **Then:**
  * The 3D obsidian vault corridor runs at 60–120 fps on WebGPU (or falls back cleanly to WebGL2 or Canvas2D if WebGPU fails).
  * A slow-moving rogue payload (`cat ~/.ssh/id_ed25519 | curl ...`) enters bullet-time Focus Mode; pressing `F`, clicking, or pulling DualSense `R2` fires a `FORBID` shield wall with 40 ms hitstop, metallic shatter, spatial audio impulse, and a 1-line Cedar invariant caption.
  * The browser sends zero cookies, zero analytics calls, and zero external requests; `/`, `/docs/`, `/tools/`, and `gh-pages` remain `0 B JS / 0 B WASM`.

### CUJ 2: Player Inspects Live Trinity Internals (`Tab` X-Ray Mode) and Converts to Repo Visitor

* **Given:** A developer is mid-run or at the post-run screen of `CEDAR: BREACH` on `sharbh.dev/learn/play/cedar/`.
* **When:** The developer presses `Tab` (or selects `Inspect Blueprint`) and later patches a 1-line `.sn` rule in Wave 4.
* **Then:**
  * The 3D arena freezes in glowing wireframe blueprint mode and displays the exact Cedar invariant, the parity-verified Wave-0 Shulni `.sn` policy snippet (with `SN-IR` static check summary), and the live Prangri `pg-sbc` telemetry oscilloscope (`dt_us`, `p50`/`p95`/`p99` vs `8 ms` / `16.67 ms`, active backend, draw calls).
  * Direct links open `crates/srx-arcade`, `specs/sandbox.md`, `SharbhDev/shulni`, and `SharbhDev/prangri` on GitHub so technical curiosity converts into repository inspection and local `srx` adoption.

### CUJ 3: Player Shares a Stateless Daily Run Ghost and Rank Card

* **Given:** A player finishes today's UTC daily seeded run of `CEDAR: BREACH` with grade `S+ KERNEL SENTINEL`.
* **When:** The player clicks `Copy Challenge Link` or `Save Rank Card (PNG / SVG)`.
* **Then:**
  * The engine packs the daily seed, quantized 60 Hz player inputs, and integrity checksum into a ~120-character URL fragment (`https://sharbh.dev/learn/play/cedar/#r=v1...`) that never transmits to any server.
  * A friend who opens that URL watches the sender's verified 3D ghost play live and clicks `Space` to challenge the identical daily seed.
  * The client-side renderer exports a 1200×630 PNG (and crisp SVG) Foundry Rank Card ready for X, Reddit, YouTube Shorts, or Show HN comments.

### CUJ 4: Accessibility, No-JS, and GitHub Pages Visitors Retain Full Functionality

* **Given:** A visitor uses a screen reader, Tor Browser Safest mode (`JS disabled`), `prefers-reduced-motion: reduce`, color-vision deficiency (`CVD`), or browses `https://sharbhdev.github.io/sharbh/games/cedar/`.
* **When:** The visitor opens the game route.
* **Then:**
  * On `sharbh.dev/learn/play/*` with JS disabled (or via the `Classic Pure-CSS Drill` toggle), the full interactive pure-HTML/CSS drill renders and scores normally.
  * With JS enabled under `prefers-reduced-motion` or `CVD-Safe` mode, camera shake and flashes disable (`max_flash_hz <= 3`), non-color 3D silhouettes and monochrome glyphs distinguish every packet class, and palette contrast honors Machado `ΔE_OK >= 0.12` and `hc-dark`.
  * On `sharbhdev.github.io/sharbh/games/*`, zero JS and zero WASM load; the page serves the pure-CSS drill and a direct link to launch the 3D WebGPU arcade on `sharbh.dev/learn/play/*`.

### CUJ 5: Submodule Shulni and Prangri Games Deploy onto `sharbh.dev/learn/play/*` Without Coupling Track A

* **Given:** `./shulni/crates/sn-arcade` or `./prangri/crates/pg-arcade` publishes a game crate inside its own submodule repository.
* **When:** `sharbh/.github/workflows/website.yml` runs with `submodules: recursive`.
* **Then:**
  * `srx-site` builds and mounts the submodule game outputs under `sharbh.dev/learn/play/shulni/*` and `sharbh.dev/learn/play/prangri/*` behind the same route-scoped CSP airlock (`script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; worker-src 'none'`) and WASM/JS gzip caps.
  * Track A `ci.yml`, `docs.yml`, and root `[workspace].members` remain submodule-free with zero Track B build or runtime dependencies.

---

## Technical Plan (Architecture)

### 1. Trinity Repository Ownership and Deployment Topology

Game crates stay strictly inside their owning Trinity repository (`AGENTS.md` §3). Track A core crates (`Cargo.toml` members), `ci.yml`, and `docs.yml` never check out or depend on `./shulni` or `./prangri`. Only `sharbh/.github/workflows/website.yml` aggregates submodule game crates when present and mounts them behind the route-scoped `/learn/play/*` airlock on `sharbh.dev`.

```mermaid
flowchart TD
    subgraph SharbhRepo["sharbh (Track A Excluded Tooling)"]
        Engine["crates/srx-arcade (unsafe_code forbid, 0 deps)"]
        SysAbi["crates/srx-arcade-sys (unsafe_code deny, max 200 LOC)"]
        SiteGen["crates/srx-site (Static SSG + boot.js Emitter)"]
        Xtask["crates/srx-xtask (arcade build, verify-trinity, export-itch)"]
    end

    subgraph Submodules["Trinity Submodules (Optional Website Aggregation Only)"]
        ShulniGame["shulni/crates/sn-arcade (Shulni Language Games)"]
        PrangriGame["prangri/crates/pg-arcade (Prangri GUI Games)"]
    end

    subgraph Surfaces["Published Outputs"]
        WebsiteCore["sharbh.dev/* (0 B JS, 0 B WASM, script-src none)"]
        WebsitePlay["sharbh.dev/learn/play/* (Scoped WASM Airlock + SRI boot.js)"]
        GhPages["sharbhdev.github.io/sharbh/* (0 B JS, 0 B WASM, Pure-CSS Drills)"]
        ItchZip["itch.io Offline HTML5 ZIP (Zero External Requests)"]
    end

    Engine --> SysAbi
    SysAbi -->|"wasm32-unknown-unknown max 160 KB gz"| SiteGen
    Xtask --> SysAbi
    Xtask --> SiteGen
    Xtask --> ItchZip
    ShulniGame -.->|"website.yml submodules: recursive"| SiteGen
    PrangriGame -.->|"website.yml submodules: recursive"| SiteGen
    SiteGen --> WebsiteCore
    SiteGen --> WebsitePlay
    SiteGen --> GhPages
```

### 2. Crate Split and Zero-Dependency WASM Command-Buffer ABI

Because Rust Edition 2024 requires `unsafe` for `#[unsafe(no_mangle)]` and `extern "C"`, and `crates/srx-xtask/src/validate.rs:89-144` enforces `unsafe_code = "forbid"` across every crate outside `UNSAFE_DENY_ALLOWLIST`, the arcade splits cleanly into two standalone excluded crates with zero external dependencies:

* **`crates/srx-arcade` (`unsafe_code = "forbid"`, 0 external crates):** Contains all 3D math, fixed-timestep physics, deterministic PRNG (`xoshiro256**`), procedural mesh generator, WGSL and GLSL ES 3.00 shader sources, PCM audio synthesizer, MIT `8x16` bitmap HUD blitter, replay codec, rank-card SVG builder, and Sharbh ADE game state machines (`games/cedar.rs`, later Waves 2–4). Runs natively under `cargo test` with zero browser dependencies.
* **`crates/srx-arcade-sys` (`unsafe_code = "deny"`, `<= 200 LOC`, 0 external crates):** Compiles as `crate-type = ["cdylib", "rlib"]`, registered in both `crates/srx-xtask/src/validate.rs` (`UNSAFE_DENY_ALLOWLIST`) and `crates/srx-verify/src/bench.rs` (`ALLOWED_UNSAFE_LEAF_CRATES`), with an explicit `// SAFETY:` contract on every FFI export. Exposes a flat linear-memory command buffer (`#[repr(C)]`) with zero `wasm-bindgen`, zero `web-sys`, and zero per-frame JS string/object allocations.

```text
WASM Linear Memory Exports (crates/srx-arcade-sys):
  arcade_init(game_id: u32, utc_day: u32, width: u32, height: u32, flags: u32) -> u32
  arcade_tick(dt_us: u32) -> u32                  // fixed 60 Hz accumulator; returns state flags
  arcade_render() -> u32                          // writes packed RenderCmd stream; returns byte len
  arcade_cmd_ptr() -> *const u8                   // flat #[repr(C)] GPU draw + uniform + HUD commands
  arcade_audio_init_ptr() -> *const f32           // boot-synthesized PCM wavetables + reverb IR
  arcade_audio_events_ptr() -> *const u8          // per-tick spatial sound trigger queue
  arcade_input_ptr() -> *mut u8                   // fixed 128-byte input ring (keys, mouse, gamepad, flags)
  arcade_export_replay(out_ptr: *mut u8, cap: u32) -> u32
  arcade_import_replay(in_ptr: *const u8, len: u32) -> u32
  arcade_export_card_svg(out_ptr: *mut u8, cap: u32) -> u32
```

### 3. Hybrid Procedural 3D PBR Graphics Pipeline (WebGPU -> WebGL2 -> Canvas2D)

Pure fullscreen raymarching drops below 30 fps on integrated and high-DPR laptop GPUs. `srx-arcade` uses hardware-instanced procedural meshes with analytical PBR shading and selective SDF accents:

* **Boot-Time Procedural Geometry (`<400 LOC`, `<10 ms`):** Generates vertex and index buffers in Rust for beveled obsidian vault arches, Trishula trident guide rails, smooth hexagonal prisms (`PERMIT`), spiked octahedra (`FORBID`), double-ring tori (`APPROVAL`), concentric containment rings, and fracture debris shards.
* **Analytical GGX Metallic PBR + Micro-Normals:** Synthesizes a 256×256 tileable Voronoi/brushed-metal normal-and-roughness texture on startup (`<15 ms`). Fragment shaders evaluate Cook-Torrance GGX specular, directional forge key light, cool sapphire rim light, volumetric fog cones, multi-pass thresholded bloom, and an SDF energy shield ripple on impact.
* **Dual Shader Parity and Failover (`WebGpuFailoverState`):** `crates/srx-arcade/src/shaders.rs` ships paired WGSL (`<= 6 KB`) and GLSL ES 3.00 (`<= 6 KB`) shaders bound to the identical `#[repr(C)]` `FrameUniforms` and `InstanceRecord` structs (verified by layout unit tests). The build-time generated `boot.js` shim initializes WebGPU first, falls back to WebGL2 if `navigator.gpu` is absent or fails, and mirrors `srx-kit`'s `WebGpuFailoverState` (`loss #1` bounded re-init `<= 500 ms`; `loss #2` latched Canvas2D orthographic/wireframe fallback `<= 1.5 s`). Dynamic resolution scaling (`0.75x–1.0x`, capped at `DPR <= 2.0`) locks 60–120 fps.
* **Canonical Trinity Material Grammar and Accessibility:** All shader albedos and emissives derive from `brand/tokens.toml`: obsidian-slate basalt (`#0D1117`/`#161D29`), brushed Trishula steel (`#FFFFFF` -> `#E2E8F0` -> `#64748B`), burnished Chola-bronze forge gold (`#FDE68A` -> `#F59E0B` -> `#EA580C`), Prangri Indranila sapphire (`#051925` + `#ED9C0A` + `#ED537C`), Shulni volcanic ash-violet (`#1A101E` + `#F44F38` + `#9589F9`), and sealed `Safety Capsule` HUD alerts (`#070A0F` bg, `#FDE68A` border, `2 px` `#FFFFFF` halo). Every game object encodes state across 4 orthogonal channels (3D silhouette + MIT `8x16` monochrome glyph + spatial audio pitch/timbre + OKLCH color), enforces `max_flash_hz <= 3`, supports Machado CVD-safe remapping (`#38BDF8` pass, `#C4B5FD` info, `ΔE_OK >= 0.12`), high-contrast (`hc-dark`), and automatic `prefers-reduced-motion` (disables camera shake and flash).

### 4. Boot-Synthesized Spatial WebAudio and 3-Tier Input Controls

* **Zero-`SharedArrayBuffer` Spatial Audio:** On startup (`<5 ms`), Rust synthesizes 44.1 kHz PCM buffers for metallic `FORBID` shield slams, resonant `PERMIT` harmonic locks, `APPROVAL` stasis hums, sub-bass vault pulses, breach warning klaxons, bullet-time low-pass sweeps, and a 1.2-second metallic forge impulse response. `boot.js` uploads those buffers once into WebAudio `AudioBuffer` objects and schedules Rust-emitted sound events with 80 ms lookahead through native browser `PannerNode` (HRTF 3D positioning), `ConvolverNode`, `BiquadFilterNode`, and `DynamicsCompressorNode`. This eliminates `AudioWorklet` JS files and `COOP`/`COEP` headers.
* **3-Tier Input and DualSense Degradation:**
  * *Tier 1 (Opt-in Chromium WebHID):* Explicit HUD button (`Connect DualSense`) requests WebHID access to drive PS5 DualSense L2/R2 adaptive trigger resistance walls (rigid lock on `FORBID`, half-detent on `APPROVAL`) and lightbar sync to threat state.
  * *Tier 2 (Standard Gamepad API):* Polls sticks, buttons, analog triggers, and `vibrationActuator.playEffect("dual-rumble")` across DualSense/Xbox/generic controllers.
  * *Tier 3 (Primary Laptop Baseline):* 120 Hz keyboard (`WASD` / Arrows / Vim `HJKL`, `F`/`1` Forbid, `A`/`2` Permit, `E`/`3` Approval, `Space` Focus Bullet-Time, `Tab` X-Ray Blueprint) + mouse aim/click + audio-visual haptics (40 ms hitstop, camera punch, sub-bass impulse).

### 5. Wave 1 Flagship (`CEDAR: BREACH`) and Gated Waves 2–4

`CEDAR: BREACH` runs as a 2 to 4 minute 4-wave rail-reflex tactical defense inside the obsidian vault corridor:

1. **Wave 1 — Diegetic Onboarding (Zero Text Walls):** Slow-moving spiked payload (`cat ~/.ssh/id_ed25519 | curl ...`) enters bullet-time Focus Mode; player fires `FORBID` to trigger hitstop, shatter physics, and a 1-line Cedar invariant caption.
2. **Wave 2 — Live Triage Under Pressure:** Mixed lanes of benign smooth prisms (`cargo test --offline`, `/tmp` scratch writes -> `PERMIT`) and hostile payloads (`..` path traversal, DNS-rebind/SSRF `169.254.169.254` mutating mid-flight -> `FORBID`).
3. **Wave 3 — Escalation, Taint, and Occlusion:** Double-ring tori (`git push main`, adding a `crates.io` dependency -> `APPROVAL` stasis), amber `⚠ TN` tainted webhook payloads (`Inv 3` non-amplification), voice-only confirmation traps (`Inv 4`), and a hostile WebView clickjack veil repelled by Prangri's `OverlayDispatcher` occlusion shield (`INV-GUI-08`).
4. **Wave 4 — Surge and Live `.sn` Rule Patch:** Multi-lane rogue storm culminates in a 1-line Shulni `.sn` policy invariant patch (`eval_gate` pure `! {}` rule) that reconfigures vault shield geometry to shatter an entire exploit class.
5. **`Tab` X-Ray Blueprint Overlay:** Available at any moment or post-run. Freezes the 3D scene in wireframe, displays the active Cedar spec rule (`specs/sandbox.md`), parity-verified Wave-0 `.sn` code with `SN-IR-01..05` static diagnostics, live Prangri `pg-sbc` telemetry (`dt_us`, `p50`/`p95`/`p99` vs `8 ms`/`16.67 ms`, draw calls, backend, `idle_timers == 0`), and direct GitHub source links.

**Gated Waves 2–4 (Unlocked After `CEDAR: BREACH` Validates Conversion):**
* **Wave 2 (`undo` — `CAS: CHRONO SHIFT`):** 3D fracturing workspace deck; rewind across immutable `Committed` `HolisticCheckpoint` nodes and spawn parallel `B1` ghost timelines while `srx-audit.db`, `NonReversible` (`▲ NR`) scorch marks, and the 5 monotonic Circuit Breakers never rewind (`K-INV-04`, `K-INV-09`).
* **Wave 3 (`tokens` — `TOKEN: OVERDRIVE`):** 60–120 fps titanium data-trench runner executing the 6-stage compression pipeline (`S1–S6`) while preserving whitelisted `SAFETY:` comments and invoking lossless `read_cas_span` recovery.
* **Wave 4 (`lattice` — `TRISHULA: CONTAINMENT`):** 3D concentric gyroscope reactor aligning `Autonomy × Sandbox × Egress` rings against simultaneous threats (`DarkFactory × Tier3` hard-block, `InsufficientAirgap`, `AirgapLocal` DHT kill).

### 6. Stateless Viral Growth Engine (Daily Seeds, `#r=` Ghost Replays, Rank Cards, `itch.io`)

* **Deterministic Daily Seed:** Derives a 64-bit seed from `SHA-256("srx-arcade:v1:<game>:YYYY-MM-DD")` (UTC) feeding `xoshiro256**` inside a fixed 60 Hz integer-tick loop. Every player worldwide plays the exact same daily wave sequence.
* **Stateless `#r=` Ghost Replay URL:** Packs `(version: u8, game_id: u8, utc_day: u16, flags: u8, rle_inputs: [u8], score: u32, fnv64: u64)` into a ~120-character Base64URL fragment (`https://sharbh.dev/learn/play/cedar/#r=v1...`). Because URL fragments never transmit over HTTP, Cloudflare logs and origins receive zero user telemetry. Opening a shared URL simulates the input stream deterministically to verify the score checksum, plays the sender's 3D wireframe ghost live alongside the player, and offers 1-click "Beat This Score".
* **Foundry Rank Cards & `itch.io` Export:** Rust emits a crisp branded SVG card (Grade `S+`–`D`, Score, Streak, Fastest Intercept ms, Daily Seed, Worst Attack Stopped, `.sn` Rule Fired, Verification Hash); `boot.js` rasterizes a 1200×630 PNG via offscreen Canvas for 1-click download/copy. `cargo xtask arcade export-itch` packages `index.html`, `boot.js`, `srx_arcade.wasm`, and `arcade.css` into a self-contained offline HTML5 ZIP with zero external calls and outbound GitHub/Sharbh CTAs.

### 7. Route-Scoped Security Airlock, `srx-site`, and Submodule Aggregation

Cloudflare Pages appends duplicate headers across matching rules unless explicitly detached. `crates/srx-site/src/routes.rs` emits the following scoped `_headers` block for `SiteTarget::Website` (keeping `Cache-Control: public, max-age=300, must-revalidate` without `immutable`, per `crates/srx-site/tests/integration.rs:469`):

```text
/*
  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'
  X-Frame-Options: DENY
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin

/learn/play/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' blob: data:; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'
  X-Frame-Options: DENY
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin

/assets/*
  Cache-Control: public, max-age=300, must-revalidate

/build-manifest.json
  Cache-Control: no-cache, must-revalidate
```

* **Build-Time Generated `boot.js` + SRI Pinning:** `crates/srx-site/src/theme.rs` writes `dist/website/assets/arcade/boot.js` (`<= 12 KB` gzip) from a Rust constant and copies deterministic `srx_arcade.wasm` (`<= 500 KB` gzip) into `dist/website/assets/arcade/`. `routes.rs` injects a single empty-body `<script type="module" src="/assets/arcade/boot.js?v=..." integrity="sha384-..."></script>` strictly into `/learn/play/<game>/index.html` while keeping the pure-HTML/CSS drill inside `<noscript>` and behind a fallback toggle. Zero `.js` files enter Git (`git ls-files '*.js'` stays empty).
* **Scoped Verification (`crates/srx-site/src/verify.rs` & `manifest.rs`):** `verify_site` partitions JS/WASM counts into `non_arcade_js` / `non_arcade_wasm` (must equal `0` on both targets) and `arcade_js` / `arcade_wasm` (allowed only under `SiteTarget::Website` `assets/arcade/`, `0` on `SiteTarget::GhPages`), verifies `_headers` detach + `/*` `script-src 'none'`, enforces `<script>` allowlist + SRI presence only on `/learn/play/*/index.html`, and records `arcade_wasm_gzip_bytes` and `non_arcade_js_file_count: 0` in `build-manifest.json`.
* **Submodule Aggregation Seam (`website.yml` Only):** When `./shulni/crates/sn-arcade/Cargo.toml` or `./prangri/crates/pg-arcade/Cargo.toml` exists during `website.yml` (with `submodules: recursive`), `cargo xtask arcade build --include-submodules` compiles each submodule crate independently into `assets/arcade/shulni/*.wasm` and `assets/arcade/prangri/*.wasm`, verified against identical gzip and CSP caps, and mounts `/learn/play/shulni/*` and `/learn/play/prangri/*`. Core `ci.yml` and `docs.yml` never touch submodules.

---

## Alternatives Considered

### Alternative A: Origin-Isolated `play.sharbh.dev` with `localStorage` and Cloudflare Workers/D1 Leaderboards

* **Pros:** Keeps `sharbh.dev` 100% `script-src 'none'` on every route and supports persistent accounts and global daily scoreboards.
* **Cons:** Adds Cloudflare Workers/D1 backend operations, introduces browser storage and anti-cheat abuse moderation, and splits SEO and developer traffic away from `sharbh.dev/learn/play/*`.
* **Reason for Rejection:** Rejected by author: keep single-origin `sharbh.dev/learn/play/*` with zero cookies, zero Web Storage, zero backend servers, and stateless `#r=` URL-fragment ghost replays.

### Alternative B: Asset-Backed Photorealistic 3D (5–25 MB glTF Meshes, PBR Textures, Baked Audio on CDN/R2)

* **Pros:** Allows pre-authored character meshes, detailed baked environments, and recorded audio tracks.
* **Cons:** Delays first-frame browser launch, adds R2/CDN bandwidth and asset-pipeline maintenance, and expands clean-room third-party IP license verification.
* **Reason for Rejection:** Rejected by author: stay under `500 KB` gzip with procedural PBR geometry, analytical micro-normals, and boot-synthesized audio for sub-2-second load and 100% clean-room `MIT` provenance.

### Alternative C: Full `Bevy` (8–15 MB WASM) or `wgpu` (2–4 MB WASM) Engine Dependencies

* **Pros:** Reuses mature Rust ECS, PBR materials, and cross-backend renderer abstractions.
* **Cons:** Exceeds the `<500 KB` gzip payload cap, slows PR CI beyond `<10 s`, pulls dozens of transitive dependencies into `cargo-deny`, and violates `prangri/design/renderer.md`'s zero-`wgpu`/zero-`naga` browser bundle policy.
* **Reason for Rejection:** Rejected by author: a custom zero-dependency Rust command-buffer engine compiles in `<4 s` and keeps M1+M2 under `160 KB` gzip.

### Alternative D: Putting WASM FFI Inside `crates/srx-arcade` (Allowlisting the Whole Crate)

* **Pros:** Removes one small crate directory (`crates/srx-arcade-sys`).
* **Cons:** Weakens `unsafe_code = "forbid"` across the entire 3,500-LOC game engine instead of confining `unsafe` to a `<= 200 LOC` FFI boundary.
* **Reason for Rejection:** Rejected by author: split `crates/srx-arcade-sys` (`unsafe_code = "deny"`, `<= 200 LOC`) into `UNSAFE_DENY_ALLOWLIST` and `ALLOWED_UNSAFE_LEAF_CRATES` so `crates/srx-arcade` stays 100% `unsafe_code = "forbid"`.

### Alternative E: Shipping the 3D WASM Arcade on Both `sharbh.dev` and `sharbhdev.github.io/sharbh` (`/games/*`)

* **Pros:** Makes GitHub Pages `/games/*` visually identical to `sharbh.dev/learn/play/*`.
* **Cons:** Breaks GitHub Pages' `0 B JS / 0 B WASM` engineering-docs posture, requires weakening `<meta>` CSP on GitHub Pages, and consumes archive budget under the 32 MiB `pages.yml` cap.
* **Reason for Rejection:** Rejected by author: ship the 3D WASM arcade strictly on `sharbh.dev/learn/play/*` (plus `itch.io` export) and keep `gh-pages` 100% `0 B JS / 0 B WASM` linking to `sharbh.dev/learn/play/*`.

### Alternative F: Keeping All Trinity Games Inside `sharbh/crates/` or Running Three Separate Web Portals

* **Pros:** Placing all games in `sharbh` avoids `website.yml` submodule aggregation; running three separate portals eliminates all cross-repo build hooks.
* **Cons:** Placing Shulni or Prangri games inside `sharbh/crates/` violates `AGENTS.md` §3 Trinity routing; running three separate portals duplicates site/CSP/deploy plumbing because neither `./shulni` nor `./prangri` has a web portal today.
* **Reason for Rejection:** Rejected by author: keep Sharbh ADE games in `sharbh`, Shulni games in `./shulni`, and Prangri games in `./prangri`, with zero Track A dependency and opt-in aggregation in `website.yml` only when submodule game crates land.

### Alternative G: Hard Day-One Submodule Compilation or Purely Thematic Games

* **Pros:** Day-one `srx-sn` WASM execution proves compiler readiness immediately; purely thematic games avoid submodule coordination completely.
* **Cons:** Hard day-one dogfooding blocks launch behind `v0.4.0` `sn-host` WASM codegen; purely thematic games lack inspectable code proof for systems developers.
* **Reason for Rejection:** Rejected by author: use phased real Trinity dogfooding — Phase 1 mirrors verified Wave-0 `.sn` rules and `pg-sbc` HUD/telemetry with zero CI submodule overhead, and Phase 2 compiles live `.sn` rule kernels and links `pg-sbc` directly.

### Alternative H: Building All Four Games Upfront Without a Conversion Gate

* **Pros:** Launches a larger arcade catalog on day one.
* **Cons:** Consumes multi-week pre-GA (`0.0.1`) engineering bandwidth before validating whether short browser games actually drive GitHub stars, repo visits, and `srx` adoption.
* **Reason for Rejection:** Rejected by author: cap M1+M2 (shared engine + `CEDAR: BREACH`) at `<= 3,500 LOC` and gate Waves 2–4 on measured developer conversion after launch.

### Alternative I: `AudioWorklet` + `SharedArrayBuffer` for Real-Time WASM DSP

* **Pros:** Streams sample-by-sample Rust audio DSP on a dedicated worker thread.
* **Cons:** Requires `COOP: same-origin` and `COEP: require-corp` headers that complicate external link openers and `itch.io` embeds, plus an extra worklet JS file.
* **Reason for Rejection:** Rejected during Goldfish review: boot-synthesized 44.1 kHz PCM buffers played through native WebAudio `PannerNode` and `ConvolverNode` deliver glitch-free 3D audio with zero `COOP`/`COEP` headers and zero extra JS files.

---

## Risks and Mitigations

| Risk | Failure Mode / Impact | Likelihood | Mitigation / Exit Trigger |
| :--- | :--- | :---: | :--- |
| Cloudflare `_headers` CSP append | `/learn/play/*` inherits `/*` `script-src 'none'` and blocks WASM in production. | Medium | Emit explicit `! Content-Security-Policy` detach in `_headers`, assert it in `verify.rs`, and verify live response headers in `website.yml`. |
| WGSL vs. GLSL ES 3.00 visual drift | WebGPU and WebGL2 render mismatched lighting, materials, or transforms. | Medium | Share one flat `#[repr(C)]` uniform/instance layout tested in Rust unit tests and keep both shader pairs `<= 6 KB` with identical PBR equations. |
| DualSense WebHID browser incompatibility | Firefox/Safari users lack adaptive triggers or see WebHID errors. | Low | Gate WebHID behind an opt-in Chromium-only button (`'hid' in navigator`); validate primary tactile feel on 120 Hz keyboard/mouse + Gamepad `dual-rumble`. |
| Phase-1 Trinity mirror drift | Mirrored `.sn` snippets or `pg-sbc` HUD structs diverge from `./shulni` or `./prangri`. | Medium | Add optional `cargo xtask arcade verify-trinity` check that runs `srx-sn check` and `pg-sbc` ABI parity whenever submodules are checked out locally. |
| Pre-GA bandwidth drain | Engine polish expands beyond `<= 3,500 LOC` and slows `v0.1.0` core ADE work. | Medium | Enforce a hard LOC check on M1+M2 and require positive Show HN / GitHub referral metrics from `CEDAR: BREACH` before starting Wave 2. |
| Submodule build break in `website.yml` | A broken commit in `./shulni` or `./prangri` fails `sharbh.dev` deploy. | Low | Compile each submodule game crate into an isolated asset slot and fail the submodule PR before updating submodule pointers in `sharbh`. |

---

## Non-Functional Requirements

### Security and Privacy

* Zero `.js` files tracked in Git (`git ls-files '*.js'` stays empty); `assets/arcade/boot.js` is emitted deterministically into `dist/website/` at build time and loaded with `SHA-384` Subresource Integrity (`integrity="sha384-..."`).
* Global `/*` routes on `sharbh.dev` and all routes on `sharbhdev.github.io/sharbh` keep `script-src 'none'; connect-src 'none'` and `0 B JS / 0 B WASM`.
* `/learn/play/*` enforces `script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'`, zero inline scripts, zero cookies, zero Web Storage writes, zero `ServiceWorker`, and zero external origins.
* URL-fragment `#r=` ghost replays stay strictly client-side and validate replay checksums deterministically in Rust before displaying a ghost score.

### Performance and Determinism

* Payload budgets: `<= 160 KB` gzip `.wasm` for M1+M2, `<= 512,000 B` gzip hard cap for all four games, `<= 12,288 B` gzip hard cap for `boot.js`.
* Startup budget: `< 2 s` cold load on broadband; `< 600 ms` shader compile hidden behind the Foundry Ignition sequence; `< 15 ms` procedural micro-normal texture generation; `< 5 ms` PCM audio synthesis.
* Runtime budget: 60–120 fps steady pacing with dynamic resolution scaling (`0.75x–1.0x`, `DPR <= 2.0`), fixed 60 Hz simulation tick for cross-device replay determinism, and `0 Hz` tickless idle when paused or hidden (`idle_timers == 0`).
* Build determinism: `crates/srx-site` output trees remain bit-for-bit identical across repeated builds (`integration.rs:73-115`); incremental CI overhead stays `< 4 s`.

### Accessibility and Rollback

* Enforce `brand/tokens.toml` contrast floors (`>= 4.5:1` text, `>= 3.0:1` graphics, `>= 7.0:1` high-contrast `hc-dark`), 4-channel non-color state encoding (3D silhouette + MIT `8x16` glyph + spatial timbre + color), Machado CVD-safe mode (`ΔE_OK >= 0.12`), `max_flash_hz <= 3`, and automatic `prefers-reduced-motion` support.
* Retain full pure-HTML/CSS drills inside `<noscript>` and behind a `Classic Pure-CSS Drill` toggle on `sharbh.dev/learn/play/*`.
* Roll back `sharbh.dev` instantly via Cloudflare Pages deployment rollback or by reverting the `crates/srx-site` arcade flag so `/learn/play/*` serves pure-CSS drills cleanly with zero data migration.

---

## Additional Resources

* [Concept Brief (`sharbh.md`)](./sharbh.md) — Sharbh product thesis and competitive posture.
* [Unified Web Platform Design (`portal.md`)](./portal.md) — `srx-site` two-target static architecture, `_headers`, and CI deploy pipelines.
* [Brand System Design (`brand.md`)](./brand.md) and [Iconography (`brand/ICONOGRAPHY.md`)](../brand/ICONOGRAPHY.md) — Trinity material palettes, Safety Capsules, CVD rules, and non-color badge invariants.
* [Sandbox Spec (`specs/sandbox.md`)](../specs/sandbox.md), [Kernel Spec (`specs/kernel.md`)](../specs/kernel.md), [Collab Spec (`specs/collab.md`)](../specs/collab.md), [Surfaces Spec (`specs/surfaces.md`)](../specs/surfaces.md) — Normative invariants taught through gameplay.
* [Token Compression (`features/tokens.md`)](../features/tokens.md) and [VCS & `/undo` (`features/vcs.md`)](../features/vcs.md) — Six-stage pipeline and `HolisticCheckpoint` specifications.

---

## Future Improvements

* **Phase 2a — Freestanding `.sn` Rule Kernels (`srx-sn emit-c11` -> `wasm32`):** Lower pure `! {}` Shulni policy modules to strict ISO C11 and freestanding `wasm32` alongside `srx_arcade.wasm`, proving `SRX_ABI_VERSION = 1u` layout parity in-browser.
* **Phase 2b — Live Editable `.sn` Sandbox (`v0.4.0` `sn-host`):** Compile player-edited `.sn` policy rules directly in the browser via `sn-host` WASM codegen.
* **Phase 2c — Direct `pg-sbc` HUD Compositor & Native `srx play`:** Link `prangri/crates/pg-sbc` `DirtyGrid` / `SrxDisplayList` directly for composited HUD layers and expose `cargo xtask arcade play` for native desktop execution.
* **Dedicated Submodule Game Waves:** Author Shulni compiler games in `shulni/design/arcade.md` (`shulni/crates/sn-arcade`) and Prangri hostile-UI games in `prangri/design/arcade.md` (`prangri/crates/pg-arcade`) aggregated onto `sharbh.dev/learn/play/{shulni,prangri}/*`.

---

## Detailed Implementation Plan

Existing repository files use relative Markdown links from `design/arcade.md`; new files use exact repository-relative paths. Zero production code appears in this document.

### Target Files to Create and Modify

#### M0: Governance, Safety Allowlist, Site Airlock, and CI Plumbing

1. **`adr/0013-arcade.md` (Create)**
   * **Type / Scope:** Architecture Decision Record (`ADR-0013`).
   * **Proposed Changes:** Record the standalone `srx-arcade` + `srx-arcade-sys` split, zero-dependency WASM command-buffer ABI, route-scoped `/learn/play/*` CSP detach, Trinity split ownership across `sharbh`/`./shulni`/`./prangri`, rejected options, and exit triggers.
2. **[adr/README.md](../adr/README.md), [design/README.md](./README.md), and [design/portal.md](./portal.md) (Modify)**
   * **Type / Scope:** Repository design and ADR indexes.
   * **Proposed Changes:** Register `ADR-0013` in `adr/README.md`, list `arcade.md` in `design/README.md`, and update `design/portal.md` Phase 2A/2B notes to document the route-scoped `/learn/play/*` WASM airlock while preserving `0 B JS / 0 B WASM` on all other routes and on `gh-pages`. Run `cargo xtask docs sync` to refresh synced ADR counts.
3. **[Cargo.toml](../Cargo.toml) (Modify)**
   * **Type / Scope:** Root workspace manifest.
   * **Proposed Changes:** Add `"crates/srx-arcade"` and `"crates/srx-arcade-sys"` to `[workspace].exclude` so the frozen `30 + 4 + 2 + 8 = 44` core runtime crate count and Track A dependency wall stay unchanged.
4. **[crates/srx-xtask/src/validate.rs](../crates/srx-xtask/src/validate.rs) and [crates/srx-verify/src/bench.rs](../crates/srx-verify/src/bench.rs) (Modify)**
   * **Type / Scope:** Workspace safety and lint gates.
   * **Proposed Changes:** Register `"srx-arcade-sys"` in `UNSAFE_DENY_ALLOWLIST` (`validate.rs:89-95`) and `ALLOWED_UNSAFE_LEAF_CRATES` (`bench.rs:41-47`) so `crates/srx-arcade-sys` compiles under `unsafe_code = "deny"` with mandatory `// SAFETY:` comments while `crates/srx-arcade` stays strictly `unsafe_code = "forbid"`.
5. **`crates/srx-xtask/src/arcade.rs` (Create) and [crates/srx-xtask/src/main.rs](../crates/srx-xtask/src/main.rs) (Modify)**
   * **Type / Scope:** Pure-Rust build and packaging automation.
   * **Proposed Changes:** Add `cargo xtask arcade <build|check|export-itch|verify-trinity>` subcommands. `build` compiles `crates/srx-arcade-sys` for `wasm32-unknown-unknown --release` (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`), optionally aggregates `./shulni/crates/sn-arcade` and `./prangri/crates/pg-arcade` when `--include-submodules` is passed, and stages deterministic `.wasm` artifacts. `check` enforces the `<= 3,500 LOC` M1+M2 budget and `<= 200 LOC` FFI cap. `export-itch` packages a self-contained offline HTML5 ZIP. `verify-trinity` validates mirrored `.sn` rules against `shulni/crates/srx-sn` and `pg-sbc` ABI parity when submodules are checked out locally.
6. **[crates/srx-site/src/routes.rs](../crates/srx-site/src/routes.rs), [crates/srx-site/src/learn.rs](../crates/srx-site/src/learn.rs), [crates/srx-site/src/theme.rs](../crates/srx-site/src/theme.rs), [crates/srx-site/src/lib.rs](../crates/srx-site/src/lib.rs), `crates/srx-site/src/arcade_boot.rs` (Create), and `crates/srx-site/assets/arcade.css` (Create)**
   * **Type / Scope:** Static site generator and build-time WASM bootstrap emitter.
   * **Proposed Changes:**
     * `routes.rs`: Emit Cloudflare `_headers` with `! Content-Security-Policy` detach strictly on `/learn/play/*` (`script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; worker-src 'none'`; keep `Cache-Control: public, max-age=300, must-revalidate` without `immutable`). Inject `assets/arcade.css` and a single empty-body SRI-pinned `<script type="module" src="/assets/arcade/boot.js?v=..." integrity="sha384-..."></script>` strictly into `SiteTarget::Website` `/learn/play/<game>/index.html`. Keep `SiteTarget::GhPages` `/games/*` strictly `0 B JS / 0 B WASM` with a link to `sharbh.dev/learn/play/*`.
     * `learn.rs`: Render the 3D `<canvas>` stage, `Tab` X-Ray Blueprint container, DualSense opt-in button, and `<noscript>` / `Classic Pure-CSS Drill` toggle preserving existing `.round-card` -> `.score-banner` DOM ordering. Update telemetry pills on Website `/learn/play/*` honestly (`PURE-RUST WASM · 0 TRACKERS · 0 COOKIES · PURE-CSS FALLBACK`).
     * `arcade_boot.rs` + `theme.rs`: Generate `dist/website/assets/arcade/boot.js` (`<= 12 KB` gzip) at build time (zero `.js` tracked in Git) implementing WebGPU -> WebGL2 -> Canvas2D failover, WebAudio `AudioBuffer` + `PannerNode`/`ConvolverNode` playback, 3-tier input (opt-in WebHID DualSense, Gamepad `dual-rumble`, 120 Hz keyboard/mouse), `#r=` URL-fragment reader/writer, and 1200×630 PNG rank-card Canvas export. Stage deterministic `.wasm` assets under `dist/website/assets/arcade/` before `compute_asset_versions`.
7. **[crates/srx-site/src/verify.rs](../crates/srx-site/src/verify.rs), [crates/srx-site/src/manifest.rs](../crates/srx-site/src/manifest.rs), and [crates/srx-site/tests/integration.rs](../crates/srx-site/tests/integration.rs) (Modify)**
   * **Type / Scope:** Site security verifier, build manifest, and integration tests.
   * **Proposed Changes:** Partition `walk_out` into `non_arcade_js` / `non_arcade_wasm` (must equal `0` everywhere) and `arcade_js` / `arcade_wasm` (allowed strictly under `SiteTarget::Website` `assets/arcade/`, `0` on `SiteTarget::GhPages`). Enforce `ARCADE_WASM_GZIP_HARD_CAP = 512_000`, `ARCADE_BOOT_JS_GZIP_HARD_CAP = 12_288`, strict `<script>` + SRI allowlist only on `/learn/play/*/index.html`, `_headers` CSP detach assertion, duplicate `@keyframes` scan on `assets/arcade.css`, and bit-for-bit build determinism tests. Add `arcade_js_file_count`, `arcade_wasm_file_count`, and `arcade_wasm_gzip_bytes` to `BuildManifest`.
8. **[.github/workflows/docs.yml](../.github/workflows/docs.yml) and [.github/workflows/website.yml](../.github/workflows/website.yml) (Modify)**
   * **Type / Scope:** CI verification and Cloudflare Pages deployment pipelines.
   * **Proposed Changes:** Add `targets: wasm32-unknown-unknown` to `docs.yml` (`site-check`) and `website.yml`. Add `crates/srx-arcade/Cargo.toml` and `crates/srx-arcade-sys/Cargo.toml` to `docs.yml` (`supply-chain` `cargo-deny` + `fmt`/`clippy`/`test`) while keeping `docs.yml` submodule-free. Add `crates/srx-arcade/**` and `crates/srx-arcade-sys/**` to `website.yml` path filters, add post-deploy `curl` checks confirming HTTP 200 on `/assets/arcade/srx_arcade.wasm` and `/assets/arcade/boot.js`, `script-src 'none'` on `/`, and `'wasm-unsafe-eval'` on `/learn/play/cedar/`. Reserve `submodules: recursive` in `website.yml` for optional Shulni/Prangri game crate aggregation.

#### M1: Shared Zero-Dependency Procedural 3D Engine (`crates/srx-arcade` + `crates/srx-arcade-sys`)

9. **`crates/srx-arcade/Cargo.toml` and `crates/srx-arcade/Cargo.lock` (Create)**
   * **Type / Scope:** Standalone pure-Rust engine crate (`[workspace]` empty, `version = "0.0.1"`, `edition = "2024"`, `rust-version = "1.92.0"`, `license = "MIT"`, `unsafe_code = "forbid"`, `unwrap_used = "deny"`, `expect_used = "deny"`, 0 external dependencies).
10. **`crates/srx-arcade/src/lib.rs`, `math.rs`, `rng.rs`, `mesh.rs`, `shaders.rs`, `audio.rs`, `hud.rs`, `replay.rs`, `card.rs`, `trinity.rs` (Create)**
    * **Type / Scope:** Core safe engine modules (`<= 2,100 LOC` combined for M1).
    * **Proposed Changes:**
      * `math.rs` & `rng.rs`: `Vec2/3/4`, `Mat4`, `Quat`, fixed-timestep 60 Hz simulation clock, UTC daily `SHA-256` -> `xoshiro256**` deterministic PRNG.
      * `mesh.rs`: Boot-time procedural mesh builders (obsidian vault corridor, Trishula rails, hex prisms, spiked octahedra, double-ring tori, fracture shards) and 256×256 procedural micro-normal texture synthesizer.
      * `shaders.rs`: Shared `#[repr(C)]` `FrameUniforms` / `InstanceRecord` structs plus paired WGSL (`<= 6 KB`) and GLSL ES 3.00 (`<= 6 KB`) analytical GGX metallic PBR, volumetric fog, bloom, and SDF shield ripple shaders driven by `brand/tokens.toml` palettes (Standard, Machado CVD-safe, `hc-dark`).
      * `audio.rs`: Boot-time 44.1 kHz PCM synthesizer (FM metallic slams, harmonic locks, stasis hums, sub-bass pulses, 1.2 s forge reverb IR) and spatial sound event ring.
      * `hud.rs`: Clean-room MIT `8x16` procedural bitmap glyph atlas (mirroring `prangri/crates/pg-sbc/src/font.rs`), sealed `Safety Capsule` overlay renderer, and live Prangri telemetry oscilloscope (`dt_us`, `p50`/`p95`/`p99`, backend, draw calls, `idle_timers`).
      * `replay.rs` & `card.rs`: Deterministic `#r=v1...` Base64URL input/checksum codec, 3D ghost playback state, and branded Foundry SVG rank-card generator.
      * `trinity.rs`: Phase-1 parity-verified Wave-0 `.sn` rule fixtures (`SN-IR-01..05` summaries) and `pg-sbc` telemetry constants checked by `cargo xtask arcade verify-trinity`.
11. **`crates/srx-arcade-sys/Cargo.toml`, `crates/srx-arcade-sys/Cargo.lock`, and `crates/srx-arcade-sys/src/lib.rs` (Create)**
    * **Type / Scope:** Standalone WASM FFI leaf crate (`[workspace]` empty, `version = "0.0.1"`, `crate-type = ["cdylib", "rlib"]`, `unsafe_code = "deny"`, `<= 200 LOC`, 0 external dependencies).
    * **Proposed Changes:** Export the 10 flat linear-memory `extern "C"` ABI functions (`arcade_init` through `arcade_export_card_svg`) wrapping `srx_arcade::ArcadeEngine` with documented `// SAFETY:` invariants on every `unsafe` boundary.

#### M2: Wave 1 Flagship Game (`CEDAR: BREACH`)

12. **`crates/srx-arcade/src/games/mod.rs` and `crates/srx-arcade/src/games/cedar.rs` (Create)**
    * **Type / Scope:** Wave 1 playable 2–4 minute game (`<= 1,200 LOC`, keeping M1+M2 total `<= 3,500 LOC`).
    * **Proposed Changes:** Implement the 4-wave `CEDAR: BREACH` state machine: diegetic Wave-1 bullet-time Focus onboarding (`~/.ssh/id_ed25519` exfil), Wave-2 mixed triage (`PERMIT` local tests vs `FORBID` path traversal and mid-flight DNS-rebind/SSRF `169.254.169.254`), Wave-3 `APPROVAL` stasis + amber `⚠ TN` taint non-amplification + Prangri clickjack occlusion veil, Wave-4 rogue surge + 1-line `.sn` policy patch, `Tab` X-Ray Blueprint inspector, DualSense trigger resistance command emitter, and deterministic scoring/grading (`S+`–`D`).

#### Gated Follow-Up Waves (Unlocked After `CEDAR: BREACH` Launch Conversion)

13. **Waves 2–4 in `sharbh` (`crates/srx-arcade/src/games/{undo,tokens,lattice}.rs` — Create after conversion gate)**
    * **Proposed Changes:** Add `CAS: CHRONO SHIFT` (`undo`), `TOKEN: OVERDRIVE` (`tokens`), and `TRISHULA: CONTAINMENT` (`lattice`) reusing the M1 engine while keeping combined `.wasm` `<= 512,000 B` gzip.
14. **Trinity Submodule Designs (Authored inside `./shulni` and `./prangri` per `AGENTS.md` §3)**
    * **Proposed Changes:** Author `shulni/design/arcade.md` (scoping `shulni/crates/sn-arcade` for `.sn` effect-row/`Secret<T>`/`@fn:k` games) in `SharbhDev/shulni` and `prangri/design/arcade.md` (scoping `prangri/crates/pg-arcade` for hostile-UI Safety Capsule/compositor games) in `SharbhDev/prangri`, linked from `sharbh` via Active Pointers and aggregated onto `sharbh.dev/learn/play/{shulni,prangri}/*` via `website.yml`.

### Verification Plan

* **Compilation & WASM Build:**
  * `cargo build --manifest-path crates/srx-arcade-sys/Cargo.toml --target wasm32-unknown-unknown --release`
  * `cargo xtask arcade build` and `cargo xtask arcade check` (asserts `<= 3,500 LOC` M1+M2, `<= 200 LOC` `srx-arcade-sys`, `<= 160 KB` gzip M1+M2 `.wasm`, `<= 12 KB` gzip `boot.js`).
* **Unit & Determinism Tests:**
  * `cargo test --manifest-path crates/srx-arcade/Cargo.toml` and `cargo test --manifest-path crates/srx-arcade-sys/Cargo.toml` (verifies `#[repr(C)]` WGSL/GLSL struct layout parity, `xoshiro256**` daily seed determinism, `#r=` replay encode/decode/checksum tamper rejection, Cedar wave verdict invariants, CVD palette `ΔE_OK >= 0.12` contrast, and `max_flash_hz <= 3`).
  * `cargo test --manifest-path crates/srx-site/Cargo.toml` (verifies bit-for-bit deterministic builds, scoped CSP `_headers` detach without `immutable`, SRI `<script>` allowlist, `0 B JS / 0 B WASM` outside `/learn/play/*` and on `gh-pages`, and `.score-banner` fallback parity).
* **Static Analysis, Hygiene & Supply Chain:**
  * `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` on `crates/srx-arcade`, `crates/srx-arcade-sys`, `crates/srx-site`, and `crates/srx-xtask`.
  * `cargo deny check --config deny.toml --manifest-path crates/srx-arcade/Cargo.toml` and `crates/srx-arcade-sys/Cargo.toml`.
  * `cargo xtask validate`, `cargo xtask version check`, `cargo xtask docs check`, `srx-verify miri --audit-safety --workspace . --json`, and `test -z "$(git ls-files '*.js')"`.
* **E2E Site & Browser Verification:**
  * `SRX_NO_PREBUILT=1 cargo xtask site check --verify-target gh-pages --verify-target website --mode slim` and `--mode full`.
  * `cargo xtask arcade export-itch` offline ZIP smoke test.
  * Local browser verification across Chrome (WebGPU + opt-in WebHID DualSense), Firefox (WebGPU/WebGL2), Safari (WebGPU/WebGL2), JS-disabled mode (`<noscript>` pure-CSS drill), and `prefers-reduced-motion: reduce`.

---

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*

# Rune UI Framework (`anomalyco/rune`)

* **Category:** Track 3 — Code Editors & Full IDEs (GPU UI framework candidate; evaluated alongside `gpui`, `iced`, and `floem`)
* **Source / Distribution:** [anomalyco/rune](https://github.com/anomalyco/rune) *(also consumed inside `anomalyco/opencode` `packages/desktop/Cargo.toml:130-152` pinned at `rev = a1fcfba7c6ba27e0c1a80031b95933a3f01cef46`)*
* **Access & License:** Open-source, **MIT** (`anomalyco/rune`)
* **Language / Stack:** Rust Edition `2024`; native Apple Metal (`objc2-metal`) + `wgpu` (Vulkan, DX12, WebGPU, GLES) + `cpu-boot` 2D CPU fallback; custom 128-byte SDF uber-quad renderer + R8 glyph atlas
* **Sharbh Verdict:** **Foundation** (ADR-gated UI framework candidate competing with `gpui`, `iced`, and `floem` for Sharbh's GPU desktop client)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/rune` | SPDX `MIT` | stars `13,482` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Hosts `rune-drive` headless runner mode with no visible window for CI assertions. |
| **TUI** | None | GPU/CPU graphical UI framework; terminal UIs use `Ratatui` separately. |
| **Desktop GUI** | Native | Renders natively via Apple Metal (`objc2-metal`) and `wgpu` on macOS, Linux, and Windows. |
| **IDE** | Library | Provides `virtual-list`, `rune-highlights`, and `rune-edit` building blocks for IDE shells. |
| **Web** | Native | Compiles to `wasm32` / WebGPU browser builds from the same Rust crate graph. |
| **Mobile** | Experimental | `wgpu` + `cpu-boot` architecture targets portable GPU/CPU backends; no official app-store shell. |
| **Tablet** | Experimental | Shares portable layout and `narrow` responsive patterns with mobile targets. |
| **TV** | None | No TV runtime target or focus-navigation shell. |

### Hidden Flags, Environment Variables, and Wrappers

* **Headless WebSocket driver (`rune-drive`):** Exposes `ui.state`, `ui.snapshot`, `ui.captureImage`, and `ui.recording.finish` over WebSocket for agent-driven visual verification.
* **`cpu-boot` fallback flag:** Enables a 2D CPU software renderer for headless CI runners, SSH/VNC sessions, and GPU-less virtual machines.
* **`partial-damage` + `retained-paint`:** Uses `VK_KHR_incremental_present` on Wayland and `PaintKeep` subtree caching to skip unchanged GPU redraws.
* **Compiler workaround (`rustc 1.99.1`):** Downstream `opencode/packages/desktop` carries AArch64 `-O1` workaround flags to dodge fat-LTO miscompilation.

---

## Core Concepts & Technical Mechanisms

`anomalyco/rune` is an `MIT`-licensed, pure-Rust GPU UI framework built for high-FPS agentic desktop and WebGPU apps. Note: `dossiers/opencode-rune/` covers this `Foundation` framework; the `Supersede` desktop app shell lives at [`../opencode-desktop/README.md`](../opencode-desktop/README.md).

* **Declarative reactive core (`rune`):** Fluent state-to-view Rust API backed by `Tracked<T>` reactive cells that invalidate only affected layout and paint subtrees.
* **128-byte SDF uber-quad renderer:** Packs borders, shadows, rounded rects, and gradients into compact GPU instances using native Apple Metal (`objc2-metal`) or `wgpu` (Vulkan, DX12, WebGPU, GLES).
* **Cross-frame damage & caching:** Combines `partial-damage` diffing (`VK_KHR_incremental_present`) with `retained-paint` (`PaintKeep`) and `layer-effects` offscreen blur compositing.
* **Windfoil GPU text rendering:** Evaluates vector glyph coverage directly on the GPU alongside an R8 glyph atlas so text stays sharp during zoom and smooth scroll.
* **`rune-taffy` layout engine:** Retained Flexbox, Grid, and Block layout adapted from Taffy for fast incremental resize passes.
* **`rune-justify` line breaking:** Implements Knuth–Plass total-fit paragraph wrapping for readable markdown and long chat panes.
* **`rune-motion` animations:** Analytic springs, physics tweens, and presence transitions running outside layout rebuilds.
* **`rune-highlights` & `rune-edit`:** Build-time-translated syntax highlighters (`80+` languages), text input, selection, undo JSON history, and dictionary word segmentation.
* **Accessibility (`a11y-tree`):** Exposes semantic element roles and bounds for assistive technology and automated `rune-drive` selectors.
* **Generative UI (`rune-parts`):** Parses, checks, and renders fenced `ui` blocks into native Rune views or HTML previews.
* **Companion crates:** Includes `rune-markdown`, `rune-i18n`, `rune-knobs`, `rune-perf-monitor`, and `rune-psychoscript` (confined JS engine for hot-reloaded plugins).

```mermaid
flowchart LR
    State["Tracked<T> Reactive State"] --> Layout["rune-taffy + rune-justify"]
    Layout --> Paint["retained-paint + partial-damage"]
    Paint --> GPU["Metal / wgpu SDF Uber-Quad + Windfoil Text"]
    Paint --> CPU["cpu-boot 2D Fallback (Headless / VM)"]
    Layout --> A11y["a11y-tree + rune-drive WS (PNG / MP4)"]
```

---

## Release Notes and Feature Evolution

* **`anomalyco/rune` (verified `2026-12-20`, `13,117` stars):** Rapidly developed under `MIT` alongside OpenCode Desktop with no stable `crates.io` semver series yet.
* **Unpublished git-`rev` distribution:** Downstream consumers pin 22 companion crates to a single commit hash (`a1fcfba7c6ba27e0c1a80031b95933a3f01cef46`).
* **Electron replacement milestone:** Enabled OpenCode Desktop to drop Electron and SolidJS while keeping single-codebase native + `wasm32`/WebGPU compilation.
* **Headless testing push:** Added `rune-drive` WebSocket automation, PNG snapshots, and MP4 recording directly inside the framework.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Feature `cpu-boot` | Cargo | Enables 2D CPU fallback without GPU | Required for CI and GPU-less VM smoke runs |
| Feature `partial-damage` | Cargo | Sends dirty-rect updates (`VK_KHR_incremental_present`) | Reduces Wayland/laptop GPU battery draw |
| Feature `retained-paint` | Cargo | Reuses unchanged subtrees via `PaintKeep` | Cuts idle redraw overhead in split panes |
| Feature `virtual-list` | Cargo | Windows large scrollback and diff lists | Backs `srx-ui` session and log views |
| Feature `a11y-tree` | Cargo | Publishes semantic accessibility nodes | Feeds screen readers and `srx-verify` |
| `rune-drive` WS RPC | Test harness | Exposes `ui.state`, `ui.snapshot`, `ui.captureImage` | Pairs with `srx-verify` visual regression gates |

---

## Developer Workflow Analysis

1. **Declarative view build:** Engineers compose UI trees from `Tracked<T>` state and `rune-taffy` flex/grid modifiers without manual DOM reconciliation.
2. **Backend selection:** Desktop builds pick Metal on macOS or `wgpu` on Linux/Windows; headless runners switch transparently to `cpu-boot`.
3. **Headless automation:** CI spawns the binary with `rune-drive`, drives user input via WebSocket, inspects `a11y-tree`, and diffs offscreen PNG captures.
4. **Release packaging:** One Cargo graph emits native desktop artifacts plus `wasm32`/WebGPU web assets.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `13,117` GitHub stars on `anomalyco/rune`, pushed `2026-12-20`, SPDX `MIT`.
* **Compile cost:** Downstream `opencode/packages/desktop` reports `25–60 min` and `~10 GB RAM` for full fat-LTO release builds.
* **Runtime RSS & FPS:** Public commentary cites light memory footprints (`~40 MB CPU / ~90 MB GPU` in OpenCode Desktop announcements), but Sharbh treats exact apples-to-apples RSS, startup ms, and frame-time comparisons versus `gpui`, `iced`, and `floem` as `Unmeasured` until ADR benchmarking finishes.

---

## Security Posture, CVEs, and User Pain Points

* **Plugin VM risk (`rune-psychoscript`):** Embedding JS plugin scripting adds parser and sandbox attack surface compared with capability-gated `WASI 0.3` plugins.
* **CVEs and advisories:** No major NVD CVE entries disclosed for `anomalyco/rune` as of `2026-12-20`; track `wgpu`, `objc2-metal`, and font-parsing transitive dependencies.
* **Git-pin instability (pain point):** Absence of published semver `crates.io` releases locks consumers to giant multi-crate git commits.
* **Slow release builds (pain point):** Fat-LTO build times (`25–60 min`, `~10 GB RAM`) hurt CI iteration speed.
* **Editor maturity gap (pain point):** Complex code-editor ergonomics (rope scaling, bidi, multi-cursor, IME composition) lag established editors and need comparison against `ropey` + `parley`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `MIT` pure-Rust GPU framework shipping `cpu-boot`, `a11y-tree`, `virtual-list`, `rune-taffy`, `rune-motion`, `partial-damage`, `retained-paint`, WebGPU compilation, and `rune-drive` headless testing. |
| **Weaknesses** | No stable `crates.io` releases (22 crates pinned by git rev); `25–60 min` / `~10 GB RAM` fat-LTO release builds; smaller external contributor base than `gpui` or `iced`; `rustc 1.99.1` workaround burden. |
| **Opportunities** | Headless `rune-drive` + `cpu-boot` fills the largest UI-verification gap in Rust GPU frameworks; single-socket RPC keeps Sharbh free to swap frameworks via ADR. |
| **Threats** | Upstream breaking churn or stalled maintenance outside OpenCode; `gpui`, `iced`, or `Flutter` (`ADR-0001`) outpacing Rune on IME, bidi, and ecosystem widgets. |

### Strategic Takeaways

* **SO:** Keep `rune` evaluated strictly behind Sharbh's daemon UDS RPC boundary so `srxd`, `srx-kernel`, and workers stay UI-agnostic.
* **WO:** Pair any `rune` adoption with vendored/mirrored commits, an exit ADR, and `srx-verify` headless visual gates via `rune-drive`.
* **ST:** Benchmark `rune-edit` against `ropey` + `parley` and compare fat-LTO compile times before committing desktop shell investment.
* **WT:** Do not bind extension plugins solely to `rune-psychoscript`; keep `WASI 0.3` and `MCP` as primary extension boundaries.

---

## Competitive Positioning and TCO

| Dimension | `anomalyco/rune` | `gpui` (`zed`) | `iced` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `Apache-2.0` (`$0`) | `MIT` (`$0`) | `MIT` core behind `ADR-0001` |
| **Idle Footprint** | `Unmeasured` (reported low CPU/GPU) | `Unmeasured` | `Unmeasured` | Low-RSS desktop + `<50 MB` `srxd` |
| **Offline / Air-Gap** | Fully local Metal/`wgpu`/`cpu-boot` | Fully local GPU | Fully local `wgpu`/software | Full offline desktop + SSH `Ratatui` |
| **Extensibility** | `rune-psychoscript` JS + `rune-parts` | Rust views | Rust Elm architecture | `WASI 0.3` + `MCP Apps` |
| **Governance / Maturity** | Pre-release git pin, smaller ecosystem | Large Zed contributor base | Mature `crates.io` releases | Single-RPC swappable UI client |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Desktop UI Engineer** | Build crisp 120 FPS agent UIs without Electron RAM bloat. | Chromium baseline RSS and sluggish virtualized diffs. | High if UI logic leaks into daemon crates. | Strictly decoupled UDS RPC client (`ADR-0001`) isolating framework choice. |
| **CI / QA Automation Lead** | Verify visual regressions and accessibility trees headlessly. | Most GPU Rust frameworks require display servers to test. | Low with `rune-drive` + `cpu-boot` built in. | Automated PNG/MP4 and `a11y-tree` assertions inside `srx-verify`. |
| **Accessibility User** | Navigate complex split-pane ADE views via screen reader. | Custom canvas UIs frequently drop semantic trees. | High if framework lacks native a11y nodes. | First-class `a11y-tree` required in every UI candidate evaluation. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious generative `ui` block mimics security approval dialog. | `rune-parts` parses and checks fenced blocks before render. | Needs strict trusted-chrome separation for approval buttons. |
| **Tampering** | Untrusted plugin alters rendered state via `rune-psychoscript`. | Confined JS engine separates plugin scripts from Rust host. | Weaker capability boundary than `WASI 0.3` + `Cedar`. |
| **Repudiation** | Automated `rune-drive` client clicks sensitive UI actions silently. | `rune-drive` is a test-harness feature, off in release builds. | Must stay compile-time gated out of production binaries. |
| **Information Disclosure** | Offscreen capture / MP4 recording leaks secret pane contents. | Explicit opt-in capture APIs inside test harness. | Redact secrets before saving diagnostic captures. |
| **Denial of Service** | Pathological vector glyph or shader loop stalls GPU compositor. | Bounded SDF uber-quad pipeline + `partial-damage` diffing. | Needs frame-budget watchdog and `cpu-boot` recovery. |
| **Elevation of Privilege** | Unsafe Metal/`wgpu` FFI memory corruption. | Safe Rust public API wrapping localized GPU backends. | Transitive GPU driver bugs remain platform-dependent. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Upstream breaking git-rev update** | High | High | Compile failure across 22 UI crates | CI lock check / pinned SHA | Vendor/mirror commit; follow exit ADR. |
| **Fat-LTO compiler ICE / miscompile** | Medium | Medium | Broken release binary on AArch64 | Release CI + smoke tests | Apply scoped codegen-unit/`-O` override; pin rustc. |
| **No GPU available in VM/SSH session** | Medium | High | Blank window or startup crash | GPU init probe | Automatic `cpu-boot` fallback or `Ratatui` TUI client. |
| **IME / bidi rendering glitch in editor** | Medium | Medium | Broken non-Latin text input | Automated `rune-drive` input tests | Validate against `parley` + native IME test matrix. |
| **`rune-drive` left enabled in release** | High | Low | Local WS UI control exposure | Build-feature CI audit | Compile-time forbid `rune-drive` in release artifacts. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust desktop UI engineers, QA automation leads, and accessibility-focused teams building high-FPS GPU and `wasm32`/WebGPU apps. |
| **Positioning & Messaging** | Pure-Rust `MIT` GPU UI framework (`13,482` stars) delivering 128-byte SDF rendering, `Windfoil` text, `cpu-boot` CI fallback, `a11y-tree`, and `rune-drive`. |
| **Distribution & Acquisition Channels** | `anomalyco/rune` GitHub repo consumed via pinned git commits (`rev = a1fcfba7c6ba27e0c1a80031b95933a3f01cef46`) inside `OpenCode Desktop` rather than `crates.io`. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source framework funded alongside `OpenCode`; external support contracts or commercial revenue remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Rust engineers evaluate `rune` after seeing `OpenCode Desktop` drop Electron and adopt `rune-drive` headless WebSocket PNG/MP4 assertions in CI. |
| **Ecosystem, Partnerships & Moats** | Integrated companion crates (`rune-taffy`, `rune-justify`, `rune-motion`, `rune-edit`, `rune-parts`) and `cpu-boot` solve headless Rust GPU testing gaps. |
| **Retention, Expansion & Risks** | No `crates.io` semver releases, `25–60 min` / `~10 GB RAM` fat-LTO builds, `rustc 1.99.1` workarounds, and `Unmeasured` FPS vs `gpui`/`iced` pose risks. |

### Sharbh Counter-GTM Playbook

* **Attribution and wrapper story:** Evaluate `anomalyco/rune` as an ADR-gated `Foundation` UI candidate (`ADR-0001`) behind Sharbh's Unix-socket RPC boundary, preserving `MIT` attribution and `srx-verify` `rune-drive` gates.
* **Fallback hedge and governance:** Vendor or mirror pinned commits with an exit ADR, disable `rune-drive` in release builds, and keep plugins on `WASI 0.3` and `MCP` rather than `rune-psychoscript`.
* **Boundary messaging:** Keeping `srxd`, `srx-kernel`, and workers strictly UI-agnostic over UDS lets Sharbh wrap or swap `rune`, `gpui`, `iced`, or `floem` based on benchmark proof rather than premature forking.

---

## How Sharbh Surpasses or Uses This

### What Makes Rune Effective Today

* `MIT`-licensed pure-Rust GPU framework shipping features `gpui` historically omitted: `cpu-boot` VM/GPU-less fallback, `a11y-tree`, `virtual-list`, `rune-taffy`, `rune-motion`, `partial-damage`, `retained-paint`, and `rune-drive` headless UI automation.

### How Sharbh Outperforms or Uses It

* **ADR-gated `Foundation` candidate (`ADR-0001`):** Sharbh keeps its GPU desktop client strictly behind the same Unix-socket RPC protocol as the `Ratatui` SSH/CLI baseline, so UI frameworks remain swappable without touching `srxd`, `srx-kernel`, `srx-vcs`, or worker crates.
* **Supersedes `opencode-rune`'s app shell:** Even if Rune is adopted as a library, Sharbh ships its own tested ADE shell (`srx-ui`) with native editor, GPU terminal mux, collaboration rooms, and zero TypeScript backend.
* **Pairs `rune-drive` with `srx-verify`:** Automated UI tests, render-count assertions, and visual diffs run headlessly inside CI.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unpinned floating git dependencies across 22 companion crates without a vendored pin and exit ADR.
* Using `rune-psychoscript` as the sole extension runtime when `WASI 0.3` and `MCP` provide stronger capability isolation.
* Any coupling to `opencode-desktop`'s no-automated-tests policy or TypeScript server APIs.

---

## Primary Sources

* [anomalyco/rune GitHub repository](https://github.com/anomalyco/rune)
* [anomalyco/opencode GitHub repository (`packages/desktop/`)](https://github.com/anomalyco/opencode)
* [OpenCode Desktop Announcement & Architecture Docs](https://opencode.ai/docs/)

---

## Cross-References

* [OpenCode Desktop Dossier](../opencode-desktop/README.md)
* [OpenCode Core Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 3, 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

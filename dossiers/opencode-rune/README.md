# Rune UI Framework (`anomalyco/rune`)

* **Category:** Track 3 — Code Editors & Full IDEs (GPU UI framework candidate; evaluated alongside `gpui`, `iced`, and `floem`)
* **Source Repository:** External GitHub repo `https://github.com/anomalyco/rune` (consumed in local `/Users/sarvex/Knowledge/sharbh/opencode/packages/desktop/Cargo.toml:130-152` pinned at `rev = a1fcfba7c6ba27e0c1a80031b95933a3f01cef46`). Note: `design/opencode-rune/` holds this `Foundation` framework dossier; the `Supersede` desktop app shell mirrored as `anomalyco/opencode-rune` lives at [`../opencode-desktop/README.md`](../opencode-desktop/README.md).
* **Access & License:** Open-source, **MIT** (`anomalyco/rune`)
* **Language / Stack:** Rust Edition `2024`; native Apple Metal (`objc2-metal`) + `wgpu` (Vulkan, DX12, WebGPU, GLES) + `cpu-boot` 2D CPU fallback; custom 128-byte SDF uber-quad renderer + R8 glyph atlas
* **Sharbh Verdict:** **Foundation** (ADR-gated UI framework candidate competing with `gpui`, `iced`, and `floem` for Sharbh's GPU desktop client)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/rune` | SPDX `MIT` | stars `13,117` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Modular Pure-Rust UI Stack
* **`rune` core:** Declarative state-to-view Rust API with fluent layout/style chaining, `Tracked<T>` reactive cells, `partial-damage` cross-frame diffing (`VK_KHR_incremental_present` on Wayland), `retained-paint` (`PaintKeep` subtree reuse), `layer-effects` offscreen blur/compositing, `uber-shaders`, and `virtual-list` windowing.
* **Custom sub-crates consumed directly:**
  * `rune-taffy`: retained Flexbox/Grid/Block layout engine.
  * `rune-justify`: Knuth–Plass style total-fit paragraph line breaking.
  * `rune-motion`: analytic springs, physics tweens, and presence transitions.
  * `rune-highlights`: build-time-translated syntax highlighters (80+ languages).
  * `rune-edit` / `rune-text`: text input, selection, undo history JSON, and dictionary word segmentation.
  * `rune-markdown`, `rune-i18n`, `rune-knobs`, `rune-perf-monitor`, `rune-psychoscript` (confined JS engine for hot-reloaded plugins).
* **Agent-first headless verification (`rune-drive` & `a11y-tree`):** Every Rune app runs headlessly without opening a window, exposing element trees/accessibility roles over WebSocket (`ui.state`, `ui.snapshot`), rendering offscreen PNGs (`ui.captureImage`), and capturing MP4 recordings (`ui.recording.finish`).
* **Generative UI (`rune-parts`):** Parser, checker, HTML renderer, and native Rune view renderer for fenced ```` ```ui ```` blocks.
* **Multi-target reach:** Compiles desktop native (macOS/Linux/Windows) and `wasm32`/WebGPU browser builds from one Rust crate graph.

---

## Architectural Trade-offs & Limitations

1. **Pre-release churn & git-`rev` pinning:** Not yet published as stable semver crates on `crates.io`; `opencode/packages/desktop` pins 22 companion crates to a single git commit hash, exposing downstream consumers to breaking API changes.
2. **Long release compile times:** Full fat-LTO builds in `opencode/packages/desktop` report 25–60 minutes and ~10 GB RAM (with specific compiler-flag workarounds for `rustc 1.99.1` AArch64 `-O1`).
3. **Smaller contributor base and widget set vs `gpui`:** Smaller external contributor base and fewer third-party examples than `gpui` (`zed-industries/gpui`) or `iced`; full code-editor widgets (rope/bidi/multi-cursor/IME edge cases) still require benchmarking against `ropey` + `parley`.
4. **Companion `opencode-rune` coupling:** While `rune` itself is framework-level MIT Rust, `opencode-rune` carries OpenCode's TypeScript-server client assumptions and desktop no-test policy.

---

## How Sharbh Surpasses or Uses This

### What Makes Rune Effective Today
* MIT-licensed pure-Rust GPU framework that ships **what `gpui` currently omits**: `cpu-boot` VM/GPU-less fallback, `a11y-tree` accessibility, `virtual-list`, `rune-taffy` layout, `rune-motion`, `partial-damage`, `retained-paint`, and built-in headless UI automation (`rune-drive`) for agent-driven visual verification.

### How Sharbh Outperforms and Replaces It (or Uses It as a Foundation)
* **ADR gate against `gpui`, `iced`, and `floem`:** Sharbh isolates its GPU desktop client behind the exact same Unix-socket RPC protocol as the `Ratatui` SSH/CLI baseline, so `rune` can be selected (or swapped out) via one UI Framework ADR without touching `srxd`, `srx-kernel`, `srx-vcs`, or any worker binary.
* **Supersedes `opencode-rune`'s app shell:** Even if Sharbh adopts `anomalyco/rune` as a `Foundation` UI crate, Sharbh builds its own fully tested, modular ADE shell (`srx-ui`) with native editor, GPU terminal mux, collaboration rooms, and zero TypeScript backend.
* **Pairs `rune-drive` with Sharbh's `srx-verify`:** Automated UI tests, render-count assertions, and visual diff gates execute headlessly inside CI without manual screenshots.

### Structural Weaknesses Sharbh Refuses to Inherit
* Unpinned floating git dependencies (any adopted `rune` commit must be vendored/mirrored or pinned with an exit ADR).
* Embedding `rune-psychoscript` as the sole extension runtime when `WASI 0.3` / `MCP` provides stronger capability isolation.
* Any coupling to `opencode-rune`'s no-automated-tests discipline or TypeScript server APIs.

---

## Cross-References

* [OpenCode Desktop](../opencode-desktop/README.md)
* [OpenCode Core](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 3, 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

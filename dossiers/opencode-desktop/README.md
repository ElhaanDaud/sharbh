# OpenCode Desktop (`anomalyco/opencode`, `packages/desktop/`)

* **Category:** Track 3 — Code Editors & Full IDEs (native GPU agent desktop shell)
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode)
* **Source Repository:** Local checkout `/Users/sarvex/Knowledge/sharbh/opencode/packages/desktop/` (also mirrored as `anomalyco/opencode-rune`)
* **Access & License:** Open-source, **MIT** (`packages/desktop/Cargo.toml:85`, `opencode/LICENSE`)
* **Language / Stack:** Rust Edition `2024`, Cargo resolver `3`, **76 workspace members** built on `anomalyco/rune` (`rev = a1fcfba7c6ba27e0c1a80031b95933a3f01cef46`), `rune-psychoscript` JS plugins, `libghostty-vt` terminal, CEF sidecar (`apps/browser-engine`), BetterOffice sidecar (`apps/office-engine`), `wasm32`/WebGPU web build (`apps/web`), Windows thin-launcher DLL split (`apps/desktop-thin` + `apps/desktop-library`)
* **Sharbh Verdict:** **Supersede** (native pure-Rust modular ADE shell with full testing, OS sandboxing, LSP/DAP, collaboration, and zero TypeScript server dependency)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode` | SPDX `MIT` | release `v2.6.6` | stars `234,617` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### 3-Lane / 4-Tier Progressive-Disclosure Layout (`ARCHITECTURE.md`)
* **Tier 1 (`plugins/`, Lane A):** 22 hot-reloadable Psychoscript CommonJS plugins targeting `opencode-plugin-spec` (`contract.json`), embedded via `build.rs` in release builds and watched live in debug builds (0 ms Rust recompile).
* **Tier 2 (`features/`, Lane B):** **39 decoupled `opencode-feature-*` crates** with **zero cross-feature dependencies**, communicating strictly through object-safe `&dyn *Host` / `&mut dyn *Host` traits. Almost all enforce `#![forbid(unsafe_code)]` (except allowlisted OS/GPU glue in `egg`, `office`, `open-in`, and `updater`). Notable features include `annotations`, `automations`, `browser`, `cold-pack` (transcript packing), `diag` (privacy-safe `.runecap` v1 offline time-travel capture), `dictation` (Hex client), `export-logs`, `find`, `history`, `inbox`, `mcp-apps` (sandboxed `io.modelcontextprotocol/ui` loopback host), `narrow` (`<768 px` responsive mode), `plugin-boot`, `plugin-dormancy`, `review`, `subagents`, `switcher`, `tab-preview`, `terminal-surface`, `tick-cadence`, and `workspace-tools`.
* **Tier 3 (`crates/`, Lane C):** **33 shared crates** including `opencode-kernel` (`StateSlots`/`Slot<T>` O(1) indexed tracked state, `OverlayDispatcher`, Kahn-sorted 4-phase `LifecycleScheduler`: `Ingest -> Derive -> React -> Persist`), `opencode-ui`, `session-view`, `opencode-code-view`, `opencode-pickers`, `opencode-search` (headless), `opencode-storage` (SQLite native / IndexedDB `wasm32`), `browser-extensions` (CRX3 verifier + bounded zip unpacker), `leveldb-ro`, `tar-zst` (8 MiB zstd window), `update-delta` (`ocpatch-v1` binary deltas), `otlp-lite`, `rune-drive` (headless WS UI automation + MP4 recording), and `rune-parts` (generative UI).
* **Tier 4 (`apps/`):** `desktop`, `web` (`wasm32`/WebGPU sharing `opencode-desktop` lib with zero duplicated feature deps), `installer`, `desktop-thin` + `desktop-library` (bypasses Windows Defender's 30–36 ms/MiB exe-scan latency), and excluded sidecars `browser-engine` (CEF) and `office-engine`.
* **`App` state ratchet:** `apps/desktop/src/app.rs` caps effective struct fields at `<= 94`.
* **Mobile pairing and shared pin order:** `plugins/pairing/init.js` integrates `opentunnel` remote pairing. `apps/desktop/src/shell/navigation/pin_drag.rs` mirrors `opencode-mobile/ios` (`DrawerPinDrag.swift`) so pins keep one order across desktop and mobile.

### Rendering & Memory Optimization (`Cargo.toml`)
* Explicit cross-target Rune features: `cpu-boot` (GPU-less/VM software fallback), `partial-damage` (`VK_KHR_incremental_present`), `retained-paint` (`PaintKeep` subtree reuse), `layer-effects`, `uber-shaders`, `virtual-list`, `text-edit`, `text-full`.
* Custom patched `libmimalloc-sys` sets Linux per-VMA `MADV_NOHUGEPAGE`, saving ~46 MB anonymous RSS on THP=`always` distros without leaking `PR_SET_THP_DISABLE` to child shells.

---

## Architectural Trade-offs & Limitations

1. **Zero automated tests policy:** `packages/desktop/AGENTS.md` and `arch-check.sh` Rule 7 explicitly forbid `#[test]`, `#[cfg(test)]`, mocks, and fuzzers in the desktop workspace, relying solely on manual inspection, Storybook fixtures, and structural checks.
2. **Tight upstream Rune pin & long release builds:** Pins `anomalyco/rune` and 22 companion crates to one git commit (`a1fcfba7...`), documents 25–60 min / ~10 GB RAM fat-LTO release builds, and carries workarounds for `rustc 1.99.1` AArch64 `-O1` miscompilation.
3. **Still depends on the TypeScript/Bun server:** Acts as a UI client talking HTTP/SSE/WS to `opencode` core rather than running a pure-Rust agent daemon.
4. **External browser/office sidecars:** `browser-engine` requires CEF builds (`anomalyco/cef-builds`) and `office-engine` pulls BetterOffice (`crates/office-preview`).
5. **No built-in multi-party A/V collaboration, formal verification lanes, blind-holdout Software Factory, or CNCF cluster scale-out.**

---

## How Sharbh Surpasses or Uses This

### What Makes OpenCode Desktop Effective Today
* Disciplined 3-lane progressive-disclosure architecture (`plugins/` -> zero-cross-dep `#![forbid(unsafe_code)]` `features/*` -> shared `crates/*`) with Kahn-sorted `Ingest -> Derive -> React -> Persist` scheduling, O(1) `StateSlots`, `.runecap` time-travel diagnostics, `plugin-dormancy`, and pure-Rust utility crates (`tar-zst`, `update-delta`, `leveldb-ro`, `browser-extensions`).
* Cross-target native + `wasm32`/WebGPU compilation with `cpu-boot` software fallback and `rune-drive` headless UI testing.

### How Sharbh Outperforms and Replaces It in Pure Rust
* **Pure-Rust end-to-end daemon + UI:** Replaces the TypeScript/Bun backend with Sharbh's `<50 MB` idle `srxd` and disposable workers (`srx-pty`, `srx-index`, `srx-agent`, `srx-llm`, `srx-verify`, `srx-voice`, `srx-collab`, `srx-wasm`, `srx-cluster`).
* **Full testability & DST:** Pairs `opencode-desktop`'s Kahn-sorted kernel boundaries with unit tests, render-count assertions, `proptest`, `tear`/`turmoil` DST, and headless UI verification — directly rejecting the no-tests ban.
* **Complete 16-track ADE scope:** Adds native full-featured editor (`ropey` + `Tree-sitter` + `SCIP` + LSP/DAP), Git 3.0 + `ChangeId` provenance, OS sandboxes (`Landlock`/microVM), `Cedar` policies, blind holdouts (`srx-oracle`), built-in `iroh`/`livekit` A/V/CRDT rooms, and CNCF scale-out.
* **Selective pure-crate reuse:** MIT leaf crates (`tar-zst`, `update-delta`, `leveldb-ro`, `browser-extensions`, headless `opencode-search`) can be adopted directly as `Foundation` crates if needed.

### Structural Weaknesses Sharbh Refuses to Inherit
* Prohibition on automated tests across 76 crates.
* Single-commit git lock-in to a pre-release UI framework with 25–60 min fat-LTO builds.
* Dependence on a TypeScript/Bun backend server.
* Bundled CEF browser binary size and build cost inside default builds (Sharbh keeps browser QA external via ephemeral Playwright/CDP/`anomalyco/browse` MCP).

---

## Cross-References

* [OpenCode Core](../opencode/README.md)
* [OpenChamber](../openchamber/README.md)
* [CodeNomad](../codenomad/README.md)
* [Anomaly Rune UI Framework](../opencode-rune/README.md)
* [OpenCode Mobile](../opencode-mobile/README.md)
* [OpenTunnel](../opentunnel/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 3, 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

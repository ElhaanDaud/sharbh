# Rio

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [raphamorim/rio](https://github.com/raphamorim/rio)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Rust, `sugarloaf` (`wgpu`), `rio-vt`
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Rio** (`raphamorim/rio`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `raphamorim/rio` | SPDX `MIT` | release `v0.5.32` | stars `7,837` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launch flags (`-e`/`--command`, `-w`/`--working-dir`) open terminal windows directly. |
| **TUI** | None | Desktop GPU emulator; delegates persistent multiplexing to `tmux` or `screen`. |
| **Desktop GUI** | Full | Pure-Rust `wgpu` terminal targeting macOS (Metal), Linux (Vulkan), and Windows (DX12). |
| **IDE** | None | Terminal emulator only; no integrated code editor or LSP client. |
| **Web** | Partial | `sugarloaf` targets WebGPU/WASM in browser experiments. |
| **Mobile** | None | No native mobile app ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV display surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Live TOML hot-reload:** Saving `$HOME/.config/rio/config.toml` re-renders colors, window chrome, and navigation immediately.
* **Custom `TERM` entry:** Advertises `xterm-rio` or `rio` by default, which requires matching terminfo on remote SSH hosts.
* **RetroArch shaders:** Optional `slang-shaders` post-processing runs on WebGPU paths only (not native Metal/Vulkan fast paths).

---

## Core Concepts and Technical Mechanisms

* **Cross-platform `sugarloaf` GPU engine:** Builds text shaping and glyph-atlas rendering on `wgpu` for `Metal`, `Vulkan`, `DX12`, and `WebGPU` (`WASM`).
* **Modular `rio-vt` and `librio` crates:** Separates the `vte`-derived ANSI parser and terminal state machine from desktop window chrome under `MIT`.
* **Direct CLI launch flags:** Opens configured terminal windows immediately via `-e` (`--command`) and `-w` (`--working-dir`) flags.
* **Live TOML configuration reload:** Watches `$HOME/.config/rio/config.toml` and applies `theme` and `confirm-before-quit` updates without restart.
* **Structured `[window]` and `[navigation]` tables:** Configures `width`, `height`, `opacity`, `blur`, and `Windowed` splits across `Native` OS tabs or `Rio` mode.
* **External `[editor]` launcher config:** Delegates file edits to external tools via `[editor]` `program` and `args` keys instead of an embedded editor.
* **Native splits and Kitty protocols:** Supports horizontal and vertical pane splits alongside `Kitty` graphics and keyboard protocol extensions.
* **WebGPU `slang-shaders` pipeline:** Runs optional RetroArch `slang-shaders` post-processing only on `WebGPU` paths rather than native `Metal` or `Vulkan` backends.
* **Custom `TERM` identity:** Advertises `xterm-rio` or `rio` by default, which requires matching `terminfo` entries on remote `SSH` hosts.
* **Window-bound PTY lifetime:** Ties child processes to the GUI window so users nest `tmux`, `screen`, or `mosh` for persistence across restarts.
* **Host-privileged shell execution:** Runs child commands with full user privileges and omits `OSC 133` command-block provenance in `v0.5.32`.

```mermaid
flowchart LR
    Cfg["~/.config/rio/config.toml (Live Reload)"] --> App["Rio Desktop Shell (MIT)"]
    App --> Vt["rio-vt / librio (vte Parser)"]
    Vt --> Sugar["sugarloaf GPU Engine (wgpu)"]
    Sugar --> Back["Metal / Vulkan / DX12 / WebGPU"]
```

---

## Release Notes and Feature Evolution

* **`v0.5.32` (`pushed 2026-12-20`, `7,832` stars, `MIT`):** Active pure-Rust GPU terminal release pairing `sugarloaf`, `rio-vt`, native splits, Kitty graphics/keyboard support, and optional WebGPU `slang-shaders`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Main config** | `$HOME/.config/rio/config.toml` | Live-reloaded on save (`theme`, `confirm-before-quit`) | Typed `.srx/config.toml` |
| **Window options** | `[window]` | `width`, `height`, `opacity`, `blur`, `mode` (`Windowed`) | `srx-ui` window config |
| **Navigation mode** | `[navigation]` | `Native` OS tabs or `Rio` built-in tabs/splits | `srx-ui` workspace splits |
| **Editor launch** | `[editor]` | `program` (for example `"nvim"`), `args` | Built-in `srx-editor` |
| **SSH `TERM` identity** | `xterm-rio` / `rio` | Requires matching remote terminfo DB | Standard `xterm-256color` |

---

## Developer Workflow Analysis

1. **Live TOML tuning:** Developer edits `~/.config/rio/config.toml` and watches themes, blur, and font shaping update live.
2. **Split workspace setup:** Developer configures `[navigation] mode = "Rio"` for GPU-accelerated horizontal and vertical splits.
3. **Rich TUI sessions:** Developer launches Neovim or coding agents using Kitty keyboard and graphics protocol support.
4. **Crash survival:** For persistent agent runs, developer wraps shells inside `tmux`, `zellij`, or `srx-pty` because closing Rio terminates child PTYs.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `7,832` GitHub stars (`raphamorim/rio`, release `v0.5.32`, pushed `2026-12-20`).
* **Idle RSS and frame pacing:** Exact `sugarloaf` GPU throughput and idle RSS comparisons against `srx-pty` (`<15 MB`) and `srx-ui` remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure terminal emulator; spawned shells inherit full host user privileges with zero `Cedar` or OS sandbox gates.
* **Custom `terminfo` SSH friction (pain point):** Advertising `xterm-rio` breaks capabilities on unconfigured remote hosts.
* **No daemon persistence (pain point):** Closing the window terminates every active child shell and agent.

---

## Architectural Trade-offs and Limitations

* **No persistent session daemon:** Closing the Rio window terminates child shells unless the user nests `tmux`, `screen`, or `mosh` inside it.
* **Shader backend asymmetry:** RetroArch `slang-shaders` filters depend on the `wgpu` WebGPU backend and do not run across native Metal or Vulkan fast paths.
* **Custom `terminfo` SSH friction:** Advertising custom `xterm-rio` or `rio` `TERM` entries causes capability errors on remote SSH hosts lacking the matching terminfo database installed.
* **Terminal-only scope:** Omits built-in code editing, semantic command blocks (`OSC 133`/`7501`/`7577`), multi-agent worktree orchestration, session persistence, and OS sandbox/policy governance.

---

## SWOT Analysis

* **Strengths:** Pure-Rust `wgpu` engine (`sugarloaf`) spanning Metal/Vulkan/DX12/WebGPU, clean `rio-vt`/`librio` crate split, live TOML reload, Kitty graphics/keyboard support, `MIT`, and `7,832` stars (`v0.5.32`).
* **Weaknesses:** Window-bound PTY lifetime (closing Rio kills child shells); custom `xterm-rio`/`rio` `TERM` SSH friction; `slang-shaders` WebGPU-only asymmetry; terminal-only scope.
* **Opportunities:** Informs `srx-ui` GPU glyph-atlas rendering while `srx-pty` adds daemon persistence and standard `xterm-256color` SSH compatibility ([ADR-0001](../../adr/0001-ui.md), [ADR-0005](../../adr/0005-vt.md)).
* **Threats:** Users running long agent jobs inside standalone window-bound emulators lose live state on crashes or GUI restarts.

---

## Competitive Positioning and TCO

| Dimension | Rio (`v0.5.32`) | Sharbh `srx-ui` + `srx-pty` |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Idle footprint | Pure-Rust `wgpu` (`unmeasured`) | Target `<15 MB` `srx-pty` base |
| PTY persistence | Window-bound (requires `tmux`) | Crash-isolated daemon (`ADR-0005`) |
| SSH `TERM` compat | Custom `xterm-rio` / `rio` | Standard `xterm-256color` + queries |
| Editor / VCS | External (`[editor] program`) | Built-in `ropey` + `srx-vcs` (`ADR-0001`) |
| Safety plane | Pure terminal (host privileges) | `Cedar` + `srx-sandbox` + `OSC 7501` |

* **Operational TCO:** Embedding daemon persistence and SSH-safe `TERM` defaults eliminates nested `tmux` setup and remote `terminfo` troubleshooting.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Cross-OS terminal engineer:** Wants fast pure-Rust GPU text rendering and live-reloaded TOML configs on macOS, Linux, and Windows.
* **Remote SSH operator:** Wants terminals that work on unconfigured hosts without installing custom `terminfo` entries.
* **Agent-workflow developer:** Wants GUI restarts that never terminate running child shells or coding agents.
* **Switching costs:** Low; migrating off `~/.config/rio/config.toml` keeps `MIT` Rust GPU speed with zero `tmux` nesting or lock-in.

---

## STRIDE Threat Model

| Category | Risk in Rio (`v0.5.32`) | Mitigation in Sharbh (`srx-pty` / `ADR-0005`) |
| --- | --- | --- |
| **Spoofing** | Malicious OSC sequence spoofs terminal state | Display-only `OSC 133/7501/7577` trust |
| **Tampering** | Unsanitized escape/paste injects commands | Paste protection + `4,096`-byte OSC cap |
| **Repudiation** | Plain emulator keeps zero command provenance | Log structured `OSC 133` blocks in `srx-audit.db` |
| **Information Disclosure** | Host-privileged shells read all user files | Optional `srx-sandbox` + `Cedar` per pane |
| **Denial of Service** | GUI crash kills all running agent work | Daemon-owned `srx-pty` survives crashes |
| **Elevation of Privilege** | No policy gate on spawned commands | `Cedar` spawn/signal authorization |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| GUI window closes / crashes | All child PTYs terminated | High | Process exit signal | Persistent `srx-pty` daemon (`ADR-0005`) |
| Remote host lacks `xterm-rio` | Garbled TUI / key errors | Medium | SSH terminfo warning | Advertise standard `xterm-256color` |
| Native path lacks `slang-shaders` | Feature mismatch across OS | Low | Backend capability probe | Keep core rendering portable across `wgpu`/`gpui` |
| Missing editor / VCS panes | Frequent window switching | Low | Terminal-only workflow | Unified `srx-ui` ADE surface (`ADR-0001`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cross-platform terminal power users and Neovim/agent developers who want fast pure-Rust `wgpu` rendering across macOS, Linux, and Windows. |
| **Positioning & Messaging** | Hardware-accelerated `MIT` Rust terminal powered by `sugarloaf` (`wgpu`), modular `rio-vt`/`librio` crates, live TOML config reload, and Kitty protocol support. |
| **Distribution & Acquisition Channels** | `raphamorim/rio` GitHub (`7,837` stars, `v0.5.32`), `rioterm.com` docs, OS package managers, and reusable `sugarloaf` crate interest. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source desktop terminal and `wgpu` rendering crates with zero commercial tiers or telemetry monetization. |
| **Sales Motion & Adoption Loop** | Grassroots OSS adoption driven by instant `~/.config/rio/config.toml` themes, native splits, and WebGPU `sugarloaf` demos spreads via community themes and shaders. |
| **Ecosystem, Partnerships & Moats** | Clean `sugarloaf` (`wgpu`) cross-OS portability (Metal/Vulkan/DX12/WebGPU) and `rio-vt` crate split, though standalone terminal emulators face commoditization. |
| **Retention, Expansion & Risks** | Window-bound PTYs die on GUI close/crash (requiring `tmux`), `xterm-rio` breaks unconfigured SSH hosts, `slang-shaders` is WebGPU-only, and ADE tools sit outside. |

### Sharbh Counter-GTM Playbook

* **Persistence and SSH wedge:** Target terminal-first agent developers who lose active shells on window crashes or fight missing `xterm-rio` terminfo on remote SSH servers.
* **Migration and PoV path:** Move from `~/.config/rio/config.toml` plus nested `tmux` to `.srx/config.toml`. Attach every pane to crash-isolated `srx-pty` (`<15 MB` base RSS, `ADR-0005`), standard `xterm-256color` + `OSC 133`/`7501`/`7577`, and unified `srx-ui` (`ADR-0001`).
* **Counter-messaging:** Deliver pure-Rust GPU text rendering alongside built-in `ropey` + Tree-sitter code editing, `srx-vcs` diffs, CoW worktrees, and `Cedar`/`srx-sandbox` governance inside one `MIT` ADE.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proves pure-Rust `wgpu` text rendering (`sugarloaf`) spans macOS, Linux, Windows, and browser/WASM targets from one codebase.
* Cleanly factors VT emulation (`rio-vt`, `librio`) away from presentation chrome under permissive `MIT` terms.
* Supports native GPU-accelerated pane splits with low per-frame rendering cost.

### How Sharbh Outperforms or Uses It
* **Unified ADE GPU surface:** Sharbh evaluates `MIT` `sugarloaf` glyph-atlas and shaping patterns alongside its ADR-gated GPU UI candidates (`gpui` Apache-2.0, `rune` MIT, `iced` MIT, [ADR-0001](../../adr/0001-ui.md)). Unlike Rio, Sharbh renders terminals, the `ropey` + Tree-sitter editor, structural diffs, command blocks, and agent controls inside one unified GPU surface without duplicating rendering engines.
* **Crash-isolated daemon persistence:** Every terminal pane attaches to `srx-pty` (`<15 MB` base RSS, surviving window/daemon restarts, [ADR-0005](../../adr/0005-vt.md)) rather than tying child shell lifetime to the GUI window.
* **Standard `terminfo` compatibility:** Sharbh advertises well-supported `TERM` values over SSH (`xterm-256color` / negotiated feature queries for Kitty keyboard/graphics and `OSC 133`/`7501`/`7577`) so remote hosts work without custom terminfo installation.
* **Full-stack security and orchestration:** Integrates CoW worktrees, `Cedar` authorization, `srx-sandbox` isolation, and `VerificationEnvelope` gates inside `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit
* Window-bound PTY lifetime where closing or crashing the GUI kills running shells and agents.
* Non-portable custom `TERM` identifiers (`xterm-rio`/`rio`) that break unconfigured remote SSH hosts.
* Backend-dependent shader features and terminal-only product boundaries lacking persistence, editor integration, or agent orchestration.
* Clean-room boundary: Sharbh may reference `MIT` `sugarloaf` GPU rendering ideas during the UI framework ADR without inheriting Rio's standalone terminal architecture.

---

## Primary Sources

* [raphamorim/rio GitHub Repository](https://github.com/raphamorim/rio)
* [Rio Official Documentation](https://rioterm.com/docs)
* [Rio Releases (`v0.5.32`)](https://github.com/raphamorim/rio/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Canario](../canario/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

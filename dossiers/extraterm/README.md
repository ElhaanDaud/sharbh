# Extraterm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [sedwards2009/extraterm](https://github.com/sedwards2009/extraterm)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript, `Qt 6` via `NodeGui` (post-`0.60.0`; legacy Electron builds deprecated), Python shell-integration helper scripts
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Extraterm**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sedwards2009/extraterm` | SPDX `MIT` | release `v0.82.0` | stars `2,838` | pushed `2026-12-12` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Extraterm (`v0.82.0`) is an MIT-licensed "maximalist" terminal emulator that pioneered framed command outputs and reusable shell buffers. Versions after `0.60.0` migrated from Electron to `Qt 6` plus `Node.js` via `NodeGui`, while remaining pre-1.0.

* **Framed command output:** Wraps individual `bash`, `zsh`, and `fish` executions inside discrete visual frames carrying exit status badges that collapse, delete, or pop out into tabs.
* **Output reuse (`from` / `show`):** Supplies helper commands allowing users to pipe previous frame outputs across tabs into new commands or display inline files and graphics.
* **Command palette:** Exposes keyboard-driven discovery and execution for terminal actions without leaving the home row.
* **Keyboard cursor mode:** Supports full scrollback navigation, text selection, and clipboard copy using keyboard controls alone.
* **Built-in `SSH` client:** Ships cross-platform remote `SSH` connectivity (including Windows) inside the desktop terminal app.
* **Inline file transfers:** Moves files up and down across shell integration hooks, including over remote `SSH` sessions.
* **Terminal mini-map:** Renders a scrollback overview bar along the right margin for fast navigation through long outputs.
* **Regex colorizer:** Highlights warning, error, or custom keyword patterns automatically across live terminal output.
* **Rich text rendering:** Supports 24-bit true color, color emoji, font ligatures, `iTerm2`-compatible inline images, and `iTerm2` themes.
* **Tabs, splits, and windows:** Provides tiling panes, movable windows, and tab organization inside `Qt 6` shells.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Helper shell commands (`from`, `show`, shell integration scripts) executed inside terminal panes. |
| TUI | None | Desktop graphical terminal emulator only; no standalone TUI multiplexer. |
| Desktop GUI | Full | `Qt 6` + `NodeGui` desktop app (`v0.82.0`); older Electron branch discontinued after `0.60.0`. |
| IDE | None | Not an IDE or code editor; lacks LSP, DAP, or worktree orchestration. |
| Web | None | No web client or browser-hosted terminal. |
| Mobile | None | No iOS or Android client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Side-by-side legacy installs:** Transition from Electron (`<0.60.0`) to `Qt 6` (`extratermqt`) lets users install old and new binaries concurrently during migration.
* **Shell integration helpers:** Requires sourcing Python/shell hooks in `bash`, `zsh`, or `fish` to emit proprietary command-frame markers and enable `from`/`show` transfers.
* **Extension ecosystem:** Loads TypeScript/JS extensions inside `Node.js` for themes, colorizers, and syntax helpers with full host process privileges.
* **Pre-1.0 cadence:** Active maintenance (`v0.82.0`, pushed `2026-12-12`) without a formal `1.0` API freeze.

---

## Architecture

```mermaid
flowchart LR
  Shell["Shell (bash / zsh / fish + Python Helpers)"] --> PTY["PTY Stream + Proprietary Frame Markers"]
  PTY --> Node["Node.js Runtime (TypeScript Core + Extensions)"]
  Node --> Qt["Qt 6 / NodeGui Desktop Frontend"]
  Qt --> UI["Framed Blocks + Mini-Map + SSH + File Transfer"]
```

* Coupling `Node.js`, `Qt 6`/`NodeGui`, and Python helper scripts inside one GUI process limits resilience and drives higher memory overhead than native Rust terminal daemons.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `2,838` GitHub stars, release `v0.82.0`, pushed `2026-12-12`, license `MIT`.
* **Runtime weight vs Sharbh budgets:** Pairing `Node.js` + `Qt 6`/`NodeGui` + Python helper scripts exceeds Sharbh's native pure-Rust budgets (`<50 MB` idle `srxd`, `<15 MB` base `srx-pty`).
* **Benchmark note:** Sharbh contains no measured idle-RSS or input-latency benchmark run against Extraterm `v0.82.0`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Multi-runtime stack weight:** Carrying TypeScript/`Node.js`, `Qt 6` (`NodeGui`), and Python shell helpers creates packaging complexity, slower startup, and higher RSS than native GPU Rust terminals.
* **Superseded frame protocol:** Bespoke command-frame shell integration trails modern standard wire protocols (`OSC 133`, `OSC 7501`, `OSC 7577`) adopted across newer terminals.
* **No crash-isolated daemon:** Frame state lives coupled to desktop GUI processes with no persistent headless daemon surviving window crashes or restarts.
* **Unsandboxed JS extensions:** Extensions execute inside `Node.js` without capability-bounded `WASI 0.3` isolation.
* **Zero agentic ADE primitives:** Lacks CoW worktree orchestration, integrated code editing, `Cedar` policy gates, OS sandboxing, and blind holdout verification.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Proved early that structured, collapsible, copyable command frames plus inline file/image viewers beat flat raw scrollback buffers.
* Bundles useful built-in `SSH`, file transfer, mini-map, and keyboard-cursor workflows under permissive `MIT` licensing.
* Migrated away from Electron toward `Qt 6` (`NodeGui`) to trim Chromium weight.

### How Sharbh Outperforms or Uses It
* **Status (`Disqualified`):** Despite `MIT` licensing, Extraterm's `Qt 6`/`NodeGui` + TypeScript + Python stack conflicts with Sharbh's pure-Rust architecture and memory budgets.
* **Zero bundling or linkage:** Excluded from Sharbh's Cargo graph, release archives, and default workflows.
* **Native pure-Rust successor:** Delivers structured, foldable command blocks inside `srx-pty` (`<15 MB` base RSS) and `srx-ui` using standard `OSC 133` (`A`/`B`/`C`/`D`), `OSC 7501` agent status badges, `OSC 7577` resume records, and prefix-sum height indexing at native GPU speed.

### Structural Weaknesses Sharbh Refuses to Inherit
* No `Qt 6`/`NodeGui` + `Node.js` + Python multi-runtime packaging bloat.
* No bespoke proprietary frame protocol replacing standard `OSC 133` / `7501` / `7577` sequences.
* No GUI-coupled terminal state lacking crash-isolated daemon persistence.

---

## Primary Sources

* [sedwards2009/extraterm GitHub repository](https://github.com/sedwards2009/extraterm)
* [Extraterm official website and features](https://extraterm.org/)
* [sedwards2009/extraterm releases (v0.82.0)](https://github.com/sedwards2009/extraterm/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

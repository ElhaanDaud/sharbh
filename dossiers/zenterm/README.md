# ZenTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [praxis-labs-io/zen-term](https://github.com/praxis-labs-io/zen-term)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Swift, AppKit, and SwiftUI (macOS Apple Silicon only) linking pinned Zig `libghostty` (`vendor/ghostty` submodule) C ABI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ZenTerm** (`praxis-labs-io/zen-term`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `praxis-labs-io/zen-term` | SPDX `MIT` | release `v2.1.0` | stars `51` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

ZenTerm (`v2.1.0`) is a macOS Apple Silicon developer terminal pairing Ghostty's `libghostty` core with directional tiling, hideable shell drawers, chord-triggered tool floats, and an agent-friendly `zen` CLI.

* **Directional pane tiling:** Splits panes horizontally or vertically and navigates/moves focus spatially by direction rather than creation order.
* **Two hideable shell drawers per tab:** Attaches persistent bottom and right-side collapsible shell drawers (keyboard-resizable) to each workspace tab for ad-hoc builds, logs, and git commands.
* **Hotkey tool floats:** Pops configured CLI apps (`lazygit`, `lazydocker`, `btop`, dev servers) as floating overlay cards over the active layout via custom key chords.
* **Directory-bound workspaces:** Pairs project folders with saved tiling layouts so returning to a repo restores spatial context automatically.
* **Bundled `zen` CLI and agent setup:** Ships `zen` inside the app bundle (linkable at `/usr/local/bin/zen`), providing `zen setup claude`, `zen setup codex`, and skills teaching agents to spawn helper panes and wait on tasks.
* **Pinned `libghostty` core:** Embeds `vendor/ghostty` via C ABI for VT parsing, font shaping, and Metal rendering while importing Ghostty theme files for cells and chrome.
* **Zero-telemetry companion suite:** Runs account-free locally alongside `zen-navigator.nvim` and separate companion apps (`ZenOcto`, `ZenReview`, `ZenLinear`).
* **Custom input routing:** Intercepts macOS chords cleanly before forwarding remaining sequences to `libghostty` so layout splits, drawers, and floating cards never collide with shell or `tmux` bindings.
* **Persistent session layout recall:** Serializes workspace tab geometry, active drawer heights, and tool-float definitions locally without cloud sync accounts.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Bundled `zen` CLI opens workspaces, tabs, panes, worktrees, and runs `zen setup claude` / `zen setup codex`. |
| TUI | None | Native macOS GUI terminal emulator only; no SSH/headless TUI client. |
| Desktop GUI | Full | Native Swift/AppKit/SwiftUI Apple Silicon application linking `libghostty`. |
| IDE | Partial | Companion `zen-navigator.nvim` Neovim bridge for directional pane traversal. |
| Web | None | No browser UI. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **CLI agent installers:** `zen setup claude` and `zen setup codex` write agent skill packs enabling AI assistants to orchestrate background panes cleanly.
* **Global CLI symlink:** Links the bundled executable to `/usr/local/bin/zen` for shell scripts and external orchestrators.
* **Ghostty theme import:** Reads standard Ghostty theme config files directly to style both terminal grid cells and window chrome.
* **Companion apps:** Splits review (`ZenReview`), issue tracking (`ZenLinear`), and auxiliary views (`ZenOcto`) into separate binaries outside the terminal process.
* **Layout shortcuts:** Dedicated keyboard chords toggle bottom/right drawers independently and pop configured tool floats without mutating the underlying split tree.

---

## Architecture

```mermaid
flowchart LR
  User["macOS / Linux Developer"] --> UI["srx-ui (taffy Tiling + 2 Drawers + Floats)"]
  UI --> IPC["srxd Partitioned UDS (Cap Token + Peer Creds)"]
  IPC --> Cedar["Cedar Policy Gate (forbid overrides permit)"]
  Cedar --> PTY["srx-pty (Pure-Rust alacritty_terminal, under 15 MB)"]
  PTY --> VCS["CoW Worktrees (clonefile / FICLONE)"]
  UI --> Theme["Ghostty Theme Importer"]
```

* Implementing directional tiling, dual drawers, and tool floats in pure Rust (`taffy`) brings ZenTerm's ergonomics to both macOS and Linux inside one unified ADE daemon.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `51` GitHub stars, release `v2.1.0`, pushed `2026-12-19`, SPDX license `MIT` (`praxis-labs-io/zen-term`).
* **Platform scope:** macOS Apple Silicon only; zero Linux or remote SSH terminal runtime.
* **Benchmark note:** Sharbh contains no measured latency or RSS comparison between ZenTerm's `libghostty` shell and `srx-ui` + `srx-pty`.

---

## Architectural Trade-offs, Security & User Pain Points

* **macOS Apple Silicon lock-in:** Swift/AppKit/SwiftUI excludes Linux developers, headless CI boxes, and cross-platform teams.
* **Fragmented companion binaries:** Splitting `ZenReview`, `ZenLinear`, and `ZenOcto` into separate executables breaks unified state, auth, and diff review flows.
* **No persistent multi-platform PTY daemon:** Lacks crash-isolated cross-platform PTY persistence surviving GUI restarts, plus `Cedar` policies, sandboxes, and holdout verification.
* **Pinned Zig toolchain:** Linking `vendor/ghostty` pins builds to an exact minor Zig compiler outside any stable C ABI guarantee.
* **Unconstrained CLI pane control:** Letting coding agents call `zen` without `Cedar` capability tokens widens local shell-spawn risk.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Thoughtful spatial UX pairing directory-bound directional tiling, two hideable per-tab shell drawers, and hotkey tool floats.
* Clean Ghostty theme reuse and zero-telemetry local-first CLI setup (`zen setup claude`, `zen setup codex`).

### How Sharbh Outperforms or Uses It
* **Cross-platform pure-Rust layout:** Implements directory-bound directional tiling, two collapsible drawers per tab, and chord-bound floating overlays inside `srx-ui` (`taffy`) on both macOS and Linux with Ghostty theme import.
* **Unified ADE instead of fragmented apps:** Unifies diffs, issue tracking, Kanban, worktree orchestration, and editor panes inside one daemon (`srxd` `<50 MB` idle, `srx-pty` `<15 MB` base).
* **Policy-gated control CLI:** Routes agent workspace, tab, and CoW worktree commands through `srxd` Unix sockets validated by peer credentials, capability tokens, and `Cedar` `forbid`-overrides-`permit` rules.
* **Zig-free default build:** Defaults `srx-pty` to pure-Rust `alacritty_terminal`, keeping optional `libghostty-vt` behind an ADR-gated `VtBackend` trait.

### Structural Weaknesses Sharbh Refuses to Inherit
* No macOS-only Swift/AppKit lock-in excluding Linux workstations and SSH flows.
* No fragmented companion apps lacking a single SQLite WAL kernel, checkpoints, or policy engine.
* No mandatory pinned Zig compiler on the default build path.

---

## Primary Sources

* [praxis-labs-io/zen-term GitHub repository](https://github.com/praxis-labs-io/zen-term)
* [Ghostty terminal documentation](https://ghostty.org/docs)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

# ZenTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [praxis-labs-io/zen-term](https://github.com/praxis-labs-io/zen-term)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Swift/AppKit (macOS-only) + Zig `libghostty-vt` C ABI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ZenTerm** (`praxis-labs-io/zen-term`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `praxis-labs-io/zen-term` | SPDX `MIT` | release `v2.1.0` | stars `51` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Directory-Bound Workspace Layouts:** Associates local project directories with saved pane and tab layouts using directional tiling rather than strictly creation-order splits, restoring the spatial working context whenever a user returns to a repo.
* **Shell Drawers & Floating Tool Overlays:** Provides up to two slide-out shell drawers per tab alongside key-chord-bound floating command overlays so ad-hoc builds, logs, and git commands stay accessible without rearranging primary splits.
* **Agent Pane Lifecycle & `zen` CLI:** Tracks dedicated panes for CLI coding agents (such as Claude Code and Codex) and exposes an internal `zen` CLI allowing agents and scripts to open workspaces, tabs, and git worktrees programmatically.
* **Embedded `libghostty-vt` & Theme Portability:** Links Zig's `libghostty-vt` C ABI for VT parsing, grid state, font handling, and GPU rendering inside a native Swift/AppKit/SwiftUI shell. Reads standard Ghostty theme files to style both grid cells and window chrome consistently.
* **Local-First Companion Ecosystem:** Operates locally with no accounts, analytics, or telemetry, paired with a Neovim navigation bridge (`zen-navigator.nvim`) and separate companion apps (`ZenOcto`, `ZenReview`, `ZenLinear`).

---

## Architectural Trade-offs & Limitations

* **macOS-Only Platform Lock:** Built in Swift/AppKit/SwiftUI with an Apple Silicon focus, leaving Linux developers without a native client.
* **Fragmented Companion Tooling:** Review (`ZenReview`), issue tracking (`ZenLinear`), and auxiliary workflows (`ZenOcto`) ship as separate companion binaries rather than sharing a single daemon, state store, or authorization boundary.
* **No Built-In Multi-Platform Persistence Daemon:** Lacks a cross-platform crash-isolated PTY daemon separating live child processes from GUI restarts across macOS and Linux, and omits formal `Cedar` policy enforcement, sandbox tiers, and holdout verification gates.
* **Zig Build-Time Coupling:** Direct linking of `libghostty-vt` pins builds to an exact minor Zig compiler version outside the runtime C ABI stability guarantee.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Binds directional pane/tab layouts directly to project directories so switching repositories restores muscle-memory geometry.
* Keeps ephemeral work out of the main tile tree via per-tab slide-out shell drawers and key-chord-bound floating overlays.
* Integrates Ghostty theme files and exposes a clean local CLI (`zen`) for opening workspaces, tabs, and git worktrees with zero accounts or telemetry.

### How Sharbh Outperforms or Uses It
* **Cross-platform pure-Rust layout engine:** Sharbh implements directory-bound directional tiling, up to two slide-out drawers per workspace tab, and chord-bound floating overlays inside `srx-ui` (backed by MIT `taffy` flexbox/grid layout) on both macOS and Linux — with optional Ghostty theme file import.
* **Unified ADE instead of companion apps:** Review, issue/Kanban tracking, diff inspection, worktree orchestration, and editor panes execute inside one coherent client attached to `srxd` (`<50 MB` idle RSS) and `srx-pty` (`<15 MB` base RSS), replacing separate companion executables.
* **Hardened workspace control CLI:** Rather than an unconstrained terminal-opening CLI, Sharbh routes agent workspace, tab, and CoW worktree requests (`clonefile` / `FICLONE`) through `srxd` Unix sockets protected by peer credentials, capability tokens, and `Cedar` `forbid`-overrides-`permit` rules.
* **Optional `libghostty-vt` backend:** Sharbh defaults to pure-Rust `alacritty_terminal` inside `srx-pty` (no Zig build requirement) while keeping `libghostty-vt` available behind an ADR-gated `VtBackend` trait for deployments that want it.

### Structural Weaknesses Sharbh Refuses to Inherit
* macOS-only Swift/AppKit frontend locking out Linux workstations and CI/remote SSH environments.
* Fragmentation across separate companion applications lacking a single SQLite WAL kernel, checkpoint hierarchy, or permission engine.
* Mandatory pinned Zig toolchain dependency in the default build path.
* Clean-room boundary: zero Swift or external source code copied; layout and drawer UX are independently authored in pure Rust.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

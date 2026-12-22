# ZenTerm

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [praxis-labs-io/zen-term](https://github.com/praxis-labs-io/zen-term)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Swift, AppKit, and SwiftUI (macOS Apple Silicon only) linking pinned Zig `libghostty` (`vendor/ghostty` submodule) C ABI
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ZenTerm** (`praxis-labs-io/zen-term`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `praxis-labs-io/zen-term` | SPDX `MIT` | release `v2.1.0` | stars `52` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Bundled `zen` CLI opens workspaces, tabs, panes, worktrees, and runs `zen setup claude` / `zen setup codex`. |
| **TUI** | None | Native macOS GUI terminal emulator only; no SSH or headless TUI ships. |
| **Desktop GUI** | Full | Native `Swift`/`AppKit`/`SwiftUI` Apple Silicon app linking `libghostty`. |
| **IDE** | Partial | Companion `zen-navigator.nvim` Neovim bridge for directional pane traversal. |
| **Web** | None | No browser UI ships. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet client ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **CLI agent installers:** `zen setup claude` and `zen setup codex` install agent skill packs to spawn and wait on helper panes.
* **Global CLI symlink:** Links bundled binary to `/usr/local/bin/zen` for scripts and external orchestrators.
* **Ghostty theme import:** Reads standard `Ghostty` theme files directly to style cells and window chrome.
* **Companion apps:** Splits review (`ZenReview`), issue tracking (`ZenLinear`), and auxiliary views (`ZenOcto`) into separate executables.

---

## Core Concepts & Technical Mechanisms

ZenTerm (`v2.1.0`) is a macOS Apple Silicon developer terminal pairing `Ghostty`'s `libghostty` core with directional tiling, hideable shell drawers, chord-triggered tool floats, and the `zen` CLI.

* **Directional pane tiling:** Splits panes horizontally or vertically and moves focus spatially instead of by creation order.
* **Two hideable shell drawers per tab:** Attaches collapsible bottom and right `shell` drawers (keyboard-resizable) for builds, logs, and `git`.
* **Hotkey tool floats:** Pops `lazygit`, `lazydocker`, `btop`, or dev servers as floating cards via custom key chords.
* **Directory-bound workspaces:** Saves tiling layouts per project folder so reopening restores spatial context.
* **Bundled `zen` CLI and agent setup:** Ships `zen` (`/usr/local/bin/zen`) with `zen setup claude` and `zen setup codex` skills.
* **Pinned `libghostty` core:** Embeds `vendor/ghostty` via `C ABI` for `VT` parsing, font shaping, and `Metal` rendering.
* **Zero-telemetry companion suite:** Runs locally with `zen-navigator.nvim`, `ZenOcto`, `ZenReview`, and `ZenLinear`.
* **Custom input routing:** Intercepts macOS chords before forwarding bytes to `libghostty` so bindings do not collide with `tmux`.
* **Persistent layout recall:** Serializes tab geometry, drawer heights, and tool-float configs locally with zero cloud account.
* **macOS-only `Swift`/`Zig` constraint:** Limits builds to `Apple Silicon` macOS and pins a minor `Zig` compiler outside any stable `C ABI`.

```mermaid
flowchart LR
  User["macOS / Linux Developer"] --> UI["srx-ui (taffy Tiling + 2 Drawers + Floats)"]
  UI --> IPC["srxd Partitioned UDS (Cap Token + Peer Creds)"]
  IPC --> Cedar["Cedar Policy Gate (forbid overrides permit)"]
  Cedar --> PTY["srx-pty (Pure-Rust alacritty_terminal, under 15 MB)"]
  PTY --> VCS["CoW Worktrees (clonefile / FICLONE)"]
  UI --> Theme["Ghostty Theme Importer"]
```

---

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Core `libghostty` terminal** | Wrapped `vendor/ghostty` in `Swift`/`AppKit`/`SwiftUI` with tiling and drawers. | Delivered fast Apple Silicon spatial terminal ergonomics. |
| **`zen` CLI & companion suite** | Added `zen setup claude`, `zen setup codex`, and separate `ZenReview`/`ZenLinear`/`ZenOcto`. | Enabled agent pane spawning while fragmenting review/issue state. |
| **`v2.1.0` (pushed `2026-12-19`)** | Current verified release at `51` GitHub stars (`MIT`). | Active macOS niche tool with zero Linux or SSH TUI support. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `/usr/local/bin/zen` | System symlink | Exposes bundled `zen` CLI for scripts and external agent harnesses. |
| `Ghostty` theme files | User-local | Styles both terminal grid cells and window chrome directly. |
| Drawer & float chords | App-local | Toggles bottom/right drawers and pops `lazygit`/`btop` floating cards. |
| **Full config schema** | Local | Exact JSON/TOML schema keys remain `Undisclosed` in this snapshot. |

---

## Developer Workflow Analysis

1. **Open directory workspace:** Developer launches a project folder and restores saved split geometry and drawers.
2. **Toggle drawers and floats:** User summons bottom/right shell drawers or `lazygit`/`btop` floats with dedicated chords.
3. **Wire agent skills:** Operator runs `zen setup claude` or `zen setup codex` to let agents spawn helper panes.
4. **Navigate from Neovim:** `zen-navigator.nvim` bridges directional focus between editor splits and terminal panes.
5. **Switch apps for reviews/issues:** Developer leaves the terminal for separate `ZenReview` or `ZenLinear` windows.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `51` GitHub stars, release `v2.1.0`, pushed `2026-12-19`, SPDX `MIT` (`praxis-labs-io/zen-term`).
* **Platform scope:** macOS Apple Silicon only; `0` Linux or remote SSH TUI runtimes.
* **Idle RSS & latency vs. `srx-pty`:** No measured comparison against `srx-ui` + `srx-pty` (`<15 MB` base) exists (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **macOS Apple Silicon lock-in:** `Swift`/`AppKit`/`SwiftUI` excludes Linux devs, CI hosts, and cross-platform teams.
* **Fragmented companion binaries:** Splitting `ZenReview`, `ZenLinear`, and `ZenOcto` breaks unified state, auth, and diff review.
* **No persistent multi-OS PTY daemon:** Lacks crash-isolated PTY persistence surviving GUI restarts across OSes.
* **Pinned `Zig` toolchain:** Linking `vendor/ghostty` pins builds to a specific minor Zig compiler with no stable C ABI.
* **Unconstrained CLI pane control:** Letting agents call `zen` without `Cedar` capability tokens widens shell-spawn risk.
* **CVE record:** No verified CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Clean spatial UX (directional tiling, 2 drawers/tab, tool floats); `Ghostty` theme reuse; zero telemetry; `MIT` license. |
| **Weaknesses** | Apple Silicon macOS only; fragmented companion apps; pinned Zig C ABI; no persistent cross-OS PTY daemon or `Cedar` tokens. |
| **Opportunities** | Developers love directory-bound spatial layouts, collapsible drawers, and floating tool cards. |
| **Threats** | Cross-platform pure-Rust `srx-ui` (`taffy`) + `srx-pty` (`alacritty_terminal`) brings the same UX to macOS, Linux, and SSH TUIs. |

### Strategic Takeaways

* Replicate directional tiling, two per-tab collapsible drawers, tool floats, and `Ghostty` theme import inside `srx-ui` (`taffy`).
* Keep the default build Zig-free using pure-Rust `alacritty_terminal` behind an optional `VtBackend` trait.

---

## Competitive Positioning and TCO

| Option | License & Platform | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **ZenTerm (`v2.1.0`)** | `MIT` Swift + `libghostty` (macOS ARM64) | Native Metal app (`Unmeasured` RSS); offline local-only | Zero license fee; Apple Silicon & Zig toolchain lock-in |
| **Tmux / Zellij** | Open-source cross-OS muxes | Headless TUI; lower GUI ergonomics | Extra terminal-emulator pairing cost |
| **Sharbh (`srx-ui` + `srx-pty`)** | Pure-Rust **`MIT`** 3-OS ADE | `<50 MB` `srxd` + `<15 MB` `srx-pty`; full `Airgap-Local` | Zero license cost; unified diffs, issues, Kanban & PTY |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **macOS terminal power user** | Organize builds, logs, and `lazygit` cleanly without `tmux` gymnastics. | Low switching cost: reuse `Ghostty` themes and drawer chords inside `srx-ui`. |
| **Cross-platform / Linux team** | Share one spatial workspace and PTY daemon across macOS and Linux. | Hard blocker in macOS-only ZenTerm; satisfied directly by `srx-ui` + `srx-pty`. |
| **Agentic ADE operator** | Gate agent pane-spawning CLI calls behind capability tokens. | Strong pull away from unscoped `zen` CLI to `srxd` UDS + `Cedar` rules. |

---

## STRIDE Threat Model

| Threat | Mechanism in ZenTerm | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Local callers invoke `/usr/local/bin/zen` without capability tokens. | Validate IPC via `SO_PEERCRED` peer credentials and cap tokens in `srxd`. |
| **Tampering** | Pinned `libghostty` C ABI bugs cross the Swift/Zig memory boundary. | Default `srx-pty` to safe pure-Rust `alacritty_terminal`. |
| **Repudiation** | Agent pane commands lack signed `ChangeId` task receipts. | Log pane spawns and mutations inside `srx-audit.db` + `ChangeId`. |
| **Information Disclosure** | Companion apps duplicate local caches and workspace paths. | Keep workspace state inside unified encrypted `srxd` storage. |
| **Denial of Service** | Uncapped agent calls to `zen` spawn runaway panes/shells. | Enforce `Cedar` rate/quota rules and crash-isolated `srx-pty` workers. |
| **Elevation of Privilege** | Unconstrained `zen setup claude`/`codex` skills run host shells. | Gate every spawned shell behind `forbid`-overrides-`permit` `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **GUI crash drops live build/agent shells** | High | Medium | Session reconnect | Persist shells inside crash-isolated `srx-pty` daemon. |
| **Zig minor bump breaks `libghostty` build** | Medium | High | Build error | Keep Zig optional behind `VtBackend`; default to `alacritty_terminal`. |
| **Agent spams helper panes via CLI** | Medium | Medium | Quota alert | Require `srxd` cap tokens + `Cedar` pane limits. |
| **Linux contributor cannot build app** | High | High | Platform check | Ship `srx-ui` + `srx-pty` natively on macOS, Linux, and Windows. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual `macOS` `Apple Silicon` terminal power users and `Neovim` developers who run `Claude` or `Codex` alongside `lazygit`, `lazydocker`, and `btop`. |
| **Positioning & Messaging** | Markets `ZenTerm` (`v2.1.0`) as a zero-telemetry native `macOS` spatial terminal with directional tiling, two per-tab shell drawers, and hotkey tool floats. |
| **Distribution & Acquisition Channels** | Open-source GitHub release (`praxis-labs-io/zen-term`, `52` stars, pushed `2026-12-19`), `/usr/local/bin/zen` CLI symlink, `zen-navigator.nvim`, and `zen setup claude`/`codex` skill packs. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source repository alongside separate companion binaries (`ZenReview`, `ZenLinear`, `ZenOcto`); commercial monetization `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer installs `ZenTerm`, imports `Ghostty` themes, binds directory-saved layouts and drawers, and runs `zen setup claude` or `zen setup codex` to spawn helper panes. |
| **Ecosystem, Partnerships & Moats** | Links `Ghostty`'s `libghostty` (`Metal` render pipeline, theme compatibility) into native `Swift`/`AppKit`/`SwiftUI` ergonomics and a `Neovim` navigation bridge. |
| **Retention, Expansion & Risks** | Saved spatial layouts build local habit, while `0` Linux or SSH TUI support, pinned `Zig` C ABI fragility, fragmented companion windows, and absent PTY persistence limit team adoption. |

### Sharbh Counter-GTM Playbook

* **Cross-platform unification wedge:** Target `ZenTerm` users on `Linux` workstations or SSH servers who lose live shells on GUI crashes. Remove context switches across `ZenReview`, `ZenLinear`, and `ZenOcto`.
* **Concrete `MIT` migration motion:** Import `Ghostty` themes into `srx-ui` (`taffy` tiling, drawers, floats, `FF-TRM-001`) over crash-isolated `srx-pty` (`alacritty_terminal`, `<15 MB`, `ADR-0001`, `ADR-0002`). Gate panes via `<50 MB` `srxd` UDS (`SO_PEERCRED`), `Cedar` rules (`ADR-0007`), `CoW` worktrees, and `srx-audit.db` (`ADR-0003`–`ADR-0008`).
* **Crisp counter-messaging:** Keep spatial terminal ergonomics and `Ghostty` themes across `macOS`, `Linux`, and `Windows` in one Zig-free pure-Rust `MIT` ADE. Gain persistent PTYs, unified diffs, and policy-gated agent panes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Thoughtful spatial UX pairing directory-bound directional tiling, two hideable per-tab shell drawers, and hotkey tool floats.
* Clean `Ghostty` theme reuse and zero-telemetry local-first CLI setup (`zen setup claude`, `zen setup codex`).

### How Sharbh Outperforms or Uses It

* **Cross-platform pure-Rust layout:** Implements directory-bound directional tiling, two collapsible drawers per tab, and chord-bound floats inside `srx-ui` (`taffy`) on macOS and Linux with `Ghostty` theme import (`ADR-0001`, `ADR-0002`, `FF-TRM-001`).
* **Unified ADE instead of fragmented apps:** Unifies diffs, issue tracking, Kanban, worktree orchestration, and editor panes inside one daemon (`srxd` `<50 MB` idle, `srx-pty` `<15 MB` base) (`ADR-0003`, `ADR-0006`).
* **Policy-gated control CLI & Zig-free default:** Routes agent pane/worktree commands through `srxd` UDS validated by `Cedar` `forbid`-overrides-`permit` rules, defaulting to `alacritty_terminal` (`ADR-0004`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never accept macOS-only Swift/AppKit lock-in excluding Linux workstations and SSH flows.
* Never ship fragmented companion apps lacking a single SQLite WAL kernel, checkpoints, or policy engine.
* Never require a pinned Zig compiler on the default pure-Rust build path.

---

## Primary Sources

* [praxis-labs-io/zen-term GitHub repository](https://github.com/praxis-labs-io/zen-term)
* [Ghostty terminal documentation](https://ghostty.org/docs)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)

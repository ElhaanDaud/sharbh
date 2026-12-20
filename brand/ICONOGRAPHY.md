# Sharbh Standardized Iconography Specification

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.1.0-alpha.2`
* **Status:** Active Standard
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design System](./DESIGN.md) | [Design Spec](../design/brand.md) | [Surfaces Spec](../specs/surfaces.md)
* **References:** [Design Index](../dossiers/README.md) | [Concept Brief](../design/sharbh.md) | [Plan Spec](../features/plan.md) | [ADR Index](../adr/README.md) | [Workspace Rules](../AGENTS.md) | [README](../README.md)

This document defines the canonical visual grammar for Sharbh. It covers brand artwork, vector marks, color tokens, UI icons, terminal glyphs, and accessibility labels.

---

## 1. Canonical Sharabheshwara Brand Iconography

Sharbh derives its visual identity from **Sharabheshwara** (Sharabha), the mythological form of Shiva that restrained the unchecked fury of Narasimha.

### Classical and Scriptural Sources

* *Mahabharata* and *Sharabha Upanishad*: describe Sharabha as an eight-legged (`Ashtapada`), winged lion-bird form stronger than a lion.
* *Kamikagama* and *Kalika Purana*: specify **eight clawed legs**—six front lion legs (two grounded forelegs and four uplifted forelegs, `utkshipta`) and two grounded hind legs—with two broad wings, a lion face with side tusks (`damstra`), and a crown (`jata-mukuta`).
* *Shiva Purana* and *Sritattvanidhi*: describe multi-armed cosmic forms (from eight-armed `Ashtabhuja` temple forms to thirty-armed and thousand-armed ritual forms) that hold divine Shaiva weapons while subduing Narasimha.
* Reference overview: [Sharabha on Wikipedia](https://en.wikipedia.org/wiki/Sharabha).

### Mandatory Symbolic Elements

| Element | Visual Specification | Design Meaning |
| :--- | :--- | :--- |
| **Lion head and crown** | Roaring dark-bronze lion head with a thick dark mane, amber eyes, side tusks (`damstra`), and an ornate golden horned `jata-mukuta` crown. | Sovereign strength of the immutable `srxd` kernel. |
| **Crescent moon (`Chandra`)** | Upright glowing silver-white crescent moon anchored on the top center of the crown and brow. | Calm precision, observability, and cold verification. |
| **Cobra serpent** | Dark coiled cobra framing the neck and shoulders with a flared hood. | Guarded trust boundaries and fail-closed security gates. |
| **Golden feathered wings** | Two broad glowing golden-amber wings (`Shoolini` and `Pratyangira`) sweeping outward. | High-throughput parallel worker execution and speed. |
| **Eight arms and hands (`Ashtabhuja`)** | Four muscular arms on each side (eight hands total) holding the `Trishula`, `Vajra`, `Parashu`, `Pasha`, sacred flame (`Agni`), sword (`Khadga`), `Abhaya mudra`, and `Varada mudra`. | Concurrent control across all planes and orthogonal security axes. |
| **Eight feline legs (`Ashtapada`) and tail** | Six front clawed lion legs (two grounded forelegs and four uplifted forelegs, `utkshipta`), two grounded hind legs, and one curved lion tail. Zero legs attach to the back or rear rump. | Supernatural speed and grounded native execution across hardware targets. |
| **Sacred halo (`prabhamandala`)** | Concentric golden halo behind the crown on dark obsidian stone. | Single calm, immutable kernel boundary. |
| **Narasimha motif (optional)** | Roaring lion-headed warrior in a crimson-and-gold dhoti with a fallen golden mace, pinned underfoot on the obsidian temple floor in `containment.jpg`. | Unbounded autonomous agents contained inside policy boundaries. |

### Hard Prohibitions

* Do not depict Sharabheshwara with fewer than eight hands or fewer than eight legs in full-body artwork.
* Do not depict Sharabheshwara with a bird head or a bird beak.
* Do not place text, letters, logos, watermarks, or UI badges inside raster artwork.
* Do not copy, trace, download, or redistribute third-party copyrighted artwork. Generate original first-party art only.
* Do not rotate the crescent moon downward or sideways on the primary crest.

---

## 2. Official Color Palette Tokens

Color tokens work in both dark-mode and light-mode shells. Contrast ratios meet WCAG AA (`4.5:1` for text, `3:1` for graphical icons).

<!-- srx:sync:start:brand_palette_table -->
| Token Name | Dark Hex | Light Hex | Semantic Role |
| :--- | :--- | :--- | :--- |
| `obsidian-slate` | `#0D1117` | `#FFFFFF` | Primary canvas, crest background, and desktop surface. |
| `deep-void` | `#070A0F` | `#F6F8FA` | Recessed panel, terminal frame, and status bar surface. |
| `forged-rust` | `#EA580C` | `#C2410C` | Primary brand accent, lion mane, and active selection. |
| `molten-amber` | `#F59E0B` | `#B45309` | Golden wings, warning state, and approval wait. |
| `luminous-gold` | `#FDE68A` | `#92400E` | Wing highlights, active focus ring, and `Tier 1` accent. |
| `crimson-fury` | `#F87171` | `#B91C1C` | `Fail`, `Blocked`, `Non-Reversible`, and breaker open (`#DC2626` for `>= 3:1` fills only). |
| `storm-cobalt` | `#38BDF8` | `#0369A1` | `Thinking`, `Running Tool`, network activity, and cluster burst. |
| `emerald-seal` | `#16A34A` | `#15803D` | `Pass`, `Completed`, `Local-Full`, and airgap seal. |
| `silver-crescent` | `#F8FAFC` | `#0F172A` | Primary ink, crescent moon, and Trishula steel. |
| `muted-ash` | `#94A3B8` | `#475569` | Secondary labels, `Skipped`, `Idle`, and inactive glyphs. |
<!-- srx:sync:end:brand_palette_table -->

---

## 3. Brand Asset Suite and Sizing Contract

Store all official brand assets in `brand/assets/`. Do not link external image hosts for core brand marks.

| Asset File | Format and Ratio | Role | Sizing and Clear-Space Rule |
| :--- | :--- | :--- | :--- |
| `./assets/hero.jpg` | JPEG, `16:9` | `README.md` hero banner and release headers. | Full container width (`100%`). Dark frame only. |
| `./assets/containment.jpg` | JPEG, `16:9` | Control-plane and security documentation banner. | Full container width (`100%`). Depicts Sharabheshwara and Narasimha. |
| `./assets/emblem.jpg` | JPEG, `1:1` | Detailed Sharabheshwara crest artwork and social cards. | Render at `96–160 px` with `20%` obsidian margin. |
| `./assets/icon.jpg` | JPEG, `1:1` | Sculpted macOS/Linux app icon and README primary mark. | Render at `16`, `32`, `64`, `112`, `128`, and `512 px`. |
| `./assets/mark.svg` | SVG, `256×256` | Minimalist geometric vector mark (Trishula, crescent, swept wing blades). | Scale cleanly at `16`, `24`, `32`, `64`, `128`, and `512 px`. |
| `./assets/mono.svg` | SVG, `256×256` | Monochrome `currentColor` tray, menu-bar, and CLI badge mark. | Transparent background with `20%` clear-space padding. |
| `./assets/terminal-dark.svg` | SVG, `880×410` | `README.md` dark-theme terminal workflow preview (`v0.1.0` design target). | Use inside `<picture>` with `prefers-color-scheme: dark`. |
| `./assets/terminal-light.svg` | SVG, `880×410` | `README.md` light-theme terminal workflow preview (`v0.1.0` design target). | Use inside `<picture>` with `prefers-color-scheme: light`. |
| `./assets/budgets-dark.svg` | SVG, `880×356` | `README.md` dark-theme resource and prompt budget bar chart. | Use inside `<picture>` with `prefers-color-scheme: dark`. |
| `./assets/budgets-light.svg` | SVG, `880×356` | `README.md` light-theme resource and prompt budget bar chart. | Use inside `<picture>` with `prefers-color-scheme: light`. |
| `./assets/topology-dark.svg` | SVG, `880×410` | `sharbh.dev` dark-theme three-surface web and native topology diagram. | Use inside `<picture>` with `prefers-color-scheme: dark`. |
| `./assets/topology-light.svg` | SVG, `880×410` | `sharbh.dev` light-theme three-surface web and native topology diagram. | Use inside `<picture>` with `prefers-color-scheme: light`. |

### Monochrome Tray Variant

* Render `mono.svg` in `currentColor` for the macOS menu bar and Linux system tray.
* Keep at least `20%` empty clear space around the outer silhouette.
* Do not apply drop shadows, glow filters, or gradients below `24 px`.

---

## 4. In-ADE UI Iconography System (`srx-ui` and `Ratatui`)

### Standard UI Library

Sharbh adopts **`Lucide`** (`ISC` license) as the sole third-party UI icon set. `ISC` satisfies the Sharbh license allowlist in [AGENTS.md](../AGENTS.md).

Do not mix icon sets with different stroke weights, corner radii, or non-allowlisted licenses.

### Optical Grid

| Property | Standard Value | Notes |
| :--- | :--- | :--- |
| ViewBox | `24×24 px` | Keep `2 px` live padding inside every glyph. |
| Stroke width | `1.5 px` | Drop to `1.25 px` at `16 px` display size. |
| Linecaps and joins | `round` | Matches `Lucide` optical geometry across all panes. |
| `16 px` display | Status bar, file tree, inline badges | Compact rows and diagnostic tags. |
| `20 px` display | Tabs, pane headers, toolbars | Primary interactive controls. |
| `24 px` display | Activity rail, command palette | Top-level workspace navigation. |
| `40–64 dp` (`10-Foot` TV) | `srx-kit::tv` wallboard tiles, D-pad rail | Use `2.5 px` stroke weight for 3 m viewing distance. |

### Custom First-Party Sharbh SVGs

Build domain icons that `Lucide` does not provide on the exact `24×24 px` / `1.5 px` stroke grid:

* `sharbh-trishula`: Represents `srxd` and the three-axis kernel posture.
* `sharbh-change-id`: Represents a Git 3.0 or `jj` `ChangeId` node in history views.
* `sharbh-checkpoint`: Represents a two-phase `HolisticCheckpoint` snapshot.
* `sharbh-oracle`: Represents the isolated `srx-oracle` holdout barrier.
* `sharbh-egress-lattice`: Represents the `Sandbox × Egress` posture badge.
* `sharbh-ste-lint`: Represents the `srx-lint` document compliance check.
* `sharbh-lease`: Represents a Host Resource Lease Broker slot.

### Terminal (`Ratatui` TUI) Fallback Contract

* Use pure Unicode Basic Multilingual Plane (BMP) symbols by default.
* Provide a strict ASCII fallback mode through `--ascii-icons`, `TERM=dumb`, or `NO_COLOR`.
* Do not require Nerd Fonts in the default build. Offer an opt-in `nerd-font` preset in user configuration.

### Accessibility (`AccessKit`) Contract

* Bind an ASD-STE100 `AccessKit` name and tooltip to every interactive or status icon.
* Never encode status by color alone. Pair a unique silhouette, a color token, and a short text label.
* Dark-mode text tokens meet `>= 4.5:1` contrast on `#0D1117`. `srx-icons` ships `hc-dark` and `hc-light` palettes (`>= 7:1` focus rings; `high-contrast-dark` and `high-contrast-light` stay deprecated aliases).
* Under `reduced_motion`, replace spinning `loader-circle` with a static hourglass glyph and elapsed counter. Disable shimmer and morph transitions.
* Flush `AccessKit` updates at `0 ms` for focus, typing, caret moves, and alerts. Throttle streaming badges to `10–15 Hz` per [ADR-0001](../adr/0001-ui.md).

---

## 5. Canonical Semantic Status Glyph Matrix

Every client (`gpui` desktop, `Ratatui` TUI, and future mobile clients) shares one semantic glyph mapping.

### 5.1 `OSC 7501` Agent Lifecycle States

| State | GPU UI Icon (`Lucide` / Custom) | TUI Unicode | TUI ASCII | Color Token | `AccessKit` Label |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `Idle` | `circle` | `○` | `o` | `muted-ash` | `Agent idle` |
| `Thinking` | `sparkles` | `◐` | `~` | `storm-cobalt` | `Agent thinks` |
| `Running Tool` | `loader-circle` | `⟳` | `*` | `storm-cobalt` | `Tool active` |
| `Awaiting Approval` | `hand` | `◈` | `?` | `molten-amber` | `Approval needed` |
| `Blocked` | `octagon-x` | `✖` | `!` | `crimson-fury` | `Agent blocked` |
| `Completed` | `check-circle-2` | `●` | `+` | `emerald-seal` | `Task complete` |
| `Crashed` | `skull` | `◆` | `X` | `crimson-fury` | `Worker crash` |

### 5.2 Three Orthogonal Control Axes

| Axis Value | GPU UI Icon (`Lucide` / Custom) | TUI Unicode | TUI ASCII | Color Token | `AccessKit` Label |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `Manual` | `user` | `M` | `M` | `silver-crescent` | `Autonomy manual` |
| `Pair/XP` | `users` | `P` | `P` | `storm-cobalt` | `Autonomy pair` |
| `Supervised Wave` | `layers` | `W` | `W` | `molten-amber` | `Autonomy wave` |
| `Dark Factory` | `factory` | `D` | `D` | `forged-rust` | `Autonomy dark factory` |
| `Tier 1` (microVM) | `shield-check` | `1` | `S1` | `emerald-seal` | `Sandbox tier 1 microVM` |
| `Tier 2` (OS LSM) | `shield` | `2` | `S2` | `storm-cobalt` | `Sandbox tier 2 OS` |
| `Tier 3` (worktree) | `shield-alert` | `3` | `S3` | `molten-amber` | `Sandbox tier 3 worktree` |
| `Airgap-Local` | `wifi-off` | `⊘` | `AG` | `emerald-seal` | `Egress airgap local` |
| `LAN/VPN-Mesh` | `network` | `◇` | `LN` | `storm-cobalt` | `Egress LAN mesh` |
| `Internet-Relay` | `globe` | `◎` | `IN` | `molten-amber` | `Egress internet relay` |
| `Tainted` | `alert-triangle` | `⚠` | `TN` | `crimson-fury` | `Context tainted` |

### 5.3 Eight `VerificationEnvelope` Statuses

| Status | GPU UI Icon (`Lucide` / Custom) | TUI Unicode | TUI ASCII | Color Token | `AccessKit` Label |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `Pass` | `check` | `✓` | `OK` | `emerald-seal` | `Check pass` |
| `Fail` | `x` | `✗` | `FL` | `crimson-fury` | `Check fail` |
| `Unknown` | `help-circle` | `?` | `UN` | `molten-amber` | `Check unknown` |
| `Timeout` | `clock-alert` | `◷` | `TO` | `molten-amber` | `Check timeout` |
| `ResourceExhausted` | `gauge` | `⊞` | `RE` | `crimson-fury` | `Resource limit hit` |
| `Cancelled` | `ban` | `⊗` | `CN` | `muted-ash` | `Check cancel` |
| `Skipped` | `minus-circle` | `–` | `SK` | `muted-ash` | `Check skip` |
| `NotApplicable` | `slash` | `·` | `NA` | `muted-ash` | `Not applicable` |

### 5.4 Safety, Voice, Collaboration, and Cluster Badges

| State | GPU UI Icon (`Lucide` / Custom) | TUI Unicode | TUI ASCII | Color Token | `AccessKit` Label |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `Circuit Breaker Open` | `zap-off` | `⚡` | `CB` | `crimson-fury` | `Breaker open` |
| `Non-Reversible` | `flame` | `▲` | `NR` | `crimson-fury` | `Action irreversible` |
| `Voice Off` | `mic-off` | `◌` | `OFF` | `muted-ash` | `Voice off` |
| `Voice VAD Standby` | `ear` / `audio-waveform` | `◎` | `VAD` | `storm-cobalt` | `Voice listening standby` |
| `Voice Waking Model` | `loader-circle` | `⟳` | `WK` | `molten-amber` | `Voice loading model` |
| `Voice Mic Live` | `mic` | `◉` | `MIC` | `forged-rust` | `Microphone live` |
| `Live A/V Collab` | `video` | `▶` | `AV` | `emerald-seal` | `Call active` |
| `Cluster Burst` | `cloud-upload` | `↑` | `CL` | `storm-cobalt` | `Cluster burst active` |
| `Degraded-Queued` | `cloud-off` | `◴` | `DQ` | `molten-amber` | `Offline queue mode` |
| `Local-Full` | `hard-drive` | `▣` | `LF` | `emerald-seal` | `Local full mode` |

### 5.5 Plan Task Status Glyphs ([features/plan.md](../features/plan.md))

These glyphs stay distinct from `OSC 7501` agent lifecycle glyphs so cards display plan status and live agent state without collision.

| Task Status | GPU UI Icon (`Lucide` / Custom) | TUI Unicode | TUI ASCII | Color Token | `AccessKit` Label |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `Backlog` | `inbox` | `☐` | `BKLG` | `muted-ash` | `Task status backlog` |
| `Todo` | `circle-dashed` | `□` | `TODO` | `silver-crescent` | `Task status todo` |
| `In Progress` | `loader` | `◔` | `WIP` | `storm-cobalt` | `Task status in progress` |
| `In Review` | `git-pull-request` | `◩` | `REV` | `molten-amber` | `Task status in review` |
| `Blocked` | `octagon-alert` | `⊠` | `BLK` | `crimson-fury` | `Task status blocked` |
| `Done` | `check-square` | `☑` | `DONE` | `emerald-seal` | `Task status done` |
| `Cancelled` | `x-square` | `☒` | `CANC` | `muted-ash` | `Task status cancelled` |

---

## 6. Iconography Rendering Pipeline

```mermaid
flowchart LR
    Tokens["brand/tokens.toml (Canonical Source)"] --> Docgen["srx-docgen (Zero-Dep Validator)"]
    Docgen --> Design["brand/DESIGN.md and ICONOGRAPHY.md"]
    Docgen --> GenRs["brand/generated/tokens.rs"]
    Lib["Lucide Icons (ISC License)"] --> Crate["srx-icons Crate (0B Leaf at 0B)"]
    Custom["First-Party Sharbh SVGs (24x24 Grid)"] --> Crate
    Glyphs["TUI Unicode and ASCII Tables"] --> Crate
    GenRs --> Crate
    Crate --> Gpu["gpui Desktop Client (srx-ui)"]
    Crate --> Tui["Ratatui TUI (srx-tui)"]
    Crate --> Mobile["CLI, Web, Mobile, and srx-kit::tv"]
    Crate --> A11y["AccessKit Tree (10-15 Hz STE-100 Labels)"]
```

Build steps embed approved SVGs into `srx-icons` at compile time. CI checks that every glyph holds a license tag, a dark/light color token, and an `AccessKit` label.

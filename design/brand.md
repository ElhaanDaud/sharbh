# Sharbh Dedicated Design System (`./brand/`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.1.0-alpha.1`
* **Status:** Proposed (Drafted via EGM; ready for /egm-review)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Concept Brief](./sharbh.md) | [Master Architecture](./architecture.md) | [GUI & Web Renderer](./renderer.md) | [Release Roadmap](./roadmap.md) | [Design Index](./INDEX.md) | [Surfaces Spec](../specs/surfaces.md) | [Verify Spec](../specs/verify.md) | [Sensible Defaults](../features/defaults.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

Sharbh ships six user interfaces from one pure-Rust workspace: `srx` CLI, `srx-tui`, `srx-ui`, `srx-web`, `srx-mobile`, and `srx-kit::tv`. All six surfaces must show consistent color semantics, readable typography, accessible contrast, and trustworthy security indicators.

This design establishes a dedicated design system inside `./brand/`. One machine-readable file (`brand/tokens.toml`) acts as the canonical source for visual tokens, themes, and font profiles. Zero-dependency `crates/srx-docgen` validates `brand/tokens.toml`, syncs `brand/DESIGN.md` and `brand/ICONOGRAPHY.md`, and emits hash-stamped artifacts under `brand/generated/`.

`brand/DESIGN.md` owns visual grammar, semantic palette intent, typography rules, and core ADE visual contracts. It cross-links [surfaces.md](../specs/surfaces.md) for responsive breakpoints, TV safe areas, `AccessKit` cadences, and `OverlayDispatcher` behavior instead of duplicating runtime specifications.

---

## The Problem

Sharbh has no unified visual token system today. Five concrete failures block multi-surface parity and safe contributor work:

1. **Incomplete token coverage:** [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) defines only 10 flat dark/light hex pairs. It omits elevation surfaces (`canvas`, `recessed`, `elevated`, `overlay`), borders, interactive states (`hover`, `active`, `disabled`, `focus`), diff/hunk tints, ANSI 16 terminal colors, and Tree-sitter syntax roles.
2. **Confirmed drift and WCAG AA failures:** Checked-in SVGs ([terminal-dark.svg](../brand/assets/terminal-dark.svg), [terminal-light.svg](../brand/assets/terminal-light.svg), [budgets-dark.svg](../brand/assets/budgets-dark.svg), [budgets-light.svg](../brand/assets/budgets-light.svg), [mark.svg](../brand/assets/mark.svg)) and [README.md](../README.md) contain 8+ undocumented hex values. Light `emerald-seal` (`#15803D`) and `molten-amber` (`#B45309`) measure `4.46:1` on elevated light `#EEF2F6` (below WCAG AA `4.5:1`). Dark solid fills `forged-rust` (`#EA580C`) and `emerald-seal` (`#16A34A`) with `#F8FAFC` text measure `3.40:1` and `3.15:1` (below AA `4.5:1`).
3. **No perceptual, CVD, or terminal degradation checks:** Sharabheshwara's warm anchors (`forged-rust`, `molten-amber`, `crimson-fury`) sit on the red-green confusion axis against `emerald-seal`. No build check tests color-vision deficiency (CVD) separation, alpha-composited diff contrast, or `TrueColor` -> `ANSI-256` -> `ANSI-16` -> `NO_COLOR`/`TERM=dumb` degradation.
4. **Font licensing drift and size caps:** Modern Google Fonts releases of `Roboto`, `Roboto Mono`, `Arimo`, `Cousine`, `Open Sans`, and `Noto` drifted to `OFL-1.1` (banned in [surfaces.md](../specs/surfaces.md)). `Victor Mono` and `Agave` binaries use `OFL-1.1`, `Hack` uses non-allowlisted `Bitstream-Vera`, and `Meslo LG` inherits unclear Vera provenance. Naive font bundling also breaches `srx-icons < 1 MB` and consumes 23–45% of `srx-web`'s `<= 2.0 MiB` gzip cap.
5. **Untrusted-repo chrome spoofing gap:** [surfaces.md](../specs/surfaces.md), [surfaces.md](../specs/surfaces.md), and [defaults.md](../features/defaults.md) currently allow project `.srx/config.toml` to set `[icons].theme` and style options. A hostile repository or careless user override could disguise `Cedar` approval sheets, `Tainted` warnings, or `Sandbox` tier indicators.

---

## Goals

* **Single canonical token source (`v0.0.1`):** Author `brand/tokens.toml` as the sole normative source driving synced YAML front matter and tables in `brand/DESIGN.md`, synced Section 2 palette tables in `brand/ICONOGRAPHY.md`, and hash-stamped `brand/generated/*` artifacts with zero drift in CI.
* **Perceptual OKLCH color system:** Preserve Sharabheshwara anchors (`forged-rust`, `molten-amber`, `luminous-gold`, `silver-crescent`) and expand into OKLCH ramps covering four elevation surfaces (`canvas`, `recessed`, `elevated`, `overlay`), borders, interactive states, Sealed Safety Capsules, diff/hunk tints, ANSI 16 terminal colors, 16–20 Tree-sitter semantic syntax roles, and `MermaidThemeTokens` (`INV-SURF-20`).
* **Seven built-in polarity themes plus orthogonal CVD mode (`v0.1.0`):** Ship `dark`, `light`, `hc-dark`, `hc-light`, `parchment`, `twilight`, and `oled` (plus `system` auto-resolver) in `< 16 KiB` static tables, amending [surfaces.md](../specs/surfaces.md). Lock canonical slugs `hc-dark` and `hc-light` (retaining `high-contrast-dark` / `high-contrast-light` as deprecated config aliases). Add an orthogonal `cvd_safe = true` modifier composable over every polarity (plus `cvd-safe` preset alias), and audit default `dark` and `light` themes for CVD separation.
* **Deterministic accessibility and degradation gates:** Verify in `srx-docgen check` that all declared foreground/composited-background pairs pass WCAG 2.1 (`>= 4.5:1` AA for text/syntax/ANSI/Mermaid; `>= 7.0:1` for `hc-*` text and focus rings; `>= 3.0:1` for borders, icons, and disabled text floor), Viénot/Machado CVD simulation (`ΔE_OK >= 0.12` for `cvd_safe` and Safety Capsules), and OKLab ANSI-256 (`16..=255`) / explicit ANSI-16 / `NO_COLOR` fallbacks. Enforce visual parity via the 3-tier CI verification pyramid without 240-PNG bloat.
* **License-safe typography and strict asset caps:** Default all six surfaces to native OS font stacks with monospace tabular numerals and `0 B` of font binaries inside `srx-icons`, `srx`, `srx-tui`, `srx-mobile`, and `srx-web`. Stage `Go Regular` + `Go Mono` (`BSD-3-Clause`) and optional `Monoid` (`MIT`) strictly as lazy desktop `srx-ui` sidecar installer assets. Audit every staged font via `brand/fonts/MANIFEST.toml`, root [NOTICE](../NOTICE), Gate 2 CycloneDX `1.6` SBOM ([verify.md](../specs/verify.md)), and a pure-Rust OpenType `name`-table `OFL` scanner in `srx-docgen check`.
* **Fail-closed theming security and telemetry:** Restrict `[theme]` and `[fonts]` strictly to `UserGlobal` / `OrgMdm` / `Cli` layers (`INV-SURF-02`), rejecting repo-local `.srx/config.toml` chrome-style keys and isolating workspace `DESIGN.md` inside `v0.2.0` `srx-design`. Seal `SafetyCapsuleStyle` via a type-state airlock. Emit non-PII theme, font-fallback, and rejected-key diagnostics in `srx doctor` and `.srxcap`.

---

## Non-Goals

* Do not add a 13th surface crate (`srx-theme`) or rename `srx-icons`. Preserve the 44-crate freeze in [surfaces.md](../specs/surfaces.md).
* Do not bundle `OFL-1.1`, `Bitstream-Vera`, or murky-provenance fonts. Do not download fonts at runtime.
* Do not embed font binaries inside `srx-icons`, `srx`, `srx-tui`, `srx-mobile`, or `srx-web` (zero external `srx-web` WOFF2 bundling in `v0.1.0`).
* Do not execute OKLCH or HSL color-space math or procedural theme generation at runtime.
* Do not scaffold `crates/srx-icons` or `crates/srx-web` before their roadmap checkpoints ([roadmap.md](./roadmap.md)).
* Do not build a visual theme editor, theme marketplace, or WASI theme plugin API in `v0.1.0`.
* Do not emit Figma JSON, W3C DTCG JSON, SwiftUI, or Jetpack Compose files in `v0.1.0` (`brand/generated/tokens.json` serves `srx-mobile` build-time consumption only if needed).
* Do not define 100+ language-specific TextMate scopes in `brand/tokens.toml`.
* Do not duplicate breakpoint, TV overscan, `AccessKit`, or `OverlayDispatcher` specifications inside `brand/DESIGN.md`.

---

## Open Questions

None open at the Overview stage. All brainstorm trade-offs from `concepts_brief.md` are resolved and locked. Exact TOML key names, OKLCH reference vectors, and `VER-SURF-62..65` test matrices lock in the Technical Plan and Detailed Implementation Plan sections.

---

## Critical User Journeys (CUJs)

### CUJ 1: Contributor Updates a Design Token Without Drift

* **Given:** A contributor edits one OKLCH anchor or semantic role inside `brand/tokens.toml` on a clean worktree.
* **When:** The contributor runs `SRX_NO_PREBUILT=1 ./scripts/docs.sh sync` and `SRX_NO_PREBUILT=1 ./scripts/docs.sh check`.
* **Then:** `srx-docgen` parses the strict TOML subset, reduces out-of-gamut chroma into sRGB without shifting hue or lightness, validates every WCAG 2.1 pair and CVD delta, updates `brand/DESIGN.md` front matter and tables, updates `brand/ICONOGRAPHY.md` Section 2, emits hash-stamped `brand/generated/*` files, and exits `0`. If any pair fails contrast, `srx-docgen` exits non-zero and prints `file:line`, token IDs, computed vs required ratio, and the exact `ΔL*` adjustment.

### CUJ 2: Untrusted Repository Attempts ADE Chrome or Safety Capsule Spoofing

* **Given:** A user opens an untrusted repository containing `.srx/config.toml` with `[theme]` and `[icons].theme` overrides plus a hostile root `DESIGN.md`.
* **When:** Sharbh loads configuration and renders a `Cedar` approval sheet and a `Tainted` banner across `srx-ui` or `srx-tui`.
* **Then:** Sharbh ignores all repository chrome-style keys, records the rejected key names in `srx doctor` and `.srxcap` (`K-INV-12` scrubbed), isolates `<workspace>/DESIGN.md` strictly to `v0.2.0` `srx-design` preview linting, and renders `Cedar` and `Tainted` indicators using immutable `SafetyCapsuleStyle` tokens (opaque background, foreground, border, outer halo, icon silhouette, and bracketed text markers in `srx-tui`).

### CUJ 3: User Switches Themes, CVD Mode, and Fonts Across Six Surfaces

* **Given:** A user configures `theme = "parchment"`, `cvd_safe = true`, and `font_profile = "sharbh-go"` in `~/.config/srx/config.toml`, then connects from macOS `srx-ui`, SSH `srx-tui` (`xterm-256color` and `NO_COLOR=1`), `srx-web`, `srx-mobile`, and `srx-kit::tv`.
* **When:** Each surface loads the active theme and font profile.
* **Then:** `srx-ui` renders `parchment` with orthogonal CVD-safe signal hues and lazily memory-maps desktop sidecar `Go Regular` + `Go Mono`. `srx-tui` renders pre-computed OKLab ANSI-256 colors in `xterm-256color` and strips all SGR colors under `NO_COLOR=1` while keeping glyph silhouettes and `+`/`-` gutters. `srx-web` and `srx-mobile` render with native OS stacks (`0 B` bundled font binaries). `srx-kit::tv` enforces `>= 24 sp` body text, `>= 40 sp` headers, and high-contrast D-pad focus rings.

### CUJ 4: User Applies a Partial Custom Theme Override Safely

* **Given:** A user creates `~/.config/srx/themes/slate.toml` (`extends = "hc-dark"`) that changes one non-safety background, lowers one text pair below `7.0:1`, and tries to override a `safety_locked` `Tainted` color.
* **When:** `srx-kit::theme` validates the override file at startup.
* **Then:** The valid non-safety override applies. The sub-`7.0:1` text override and the `safety_locked` key are rejected individually and fall back to `hc-dark` defaults. `srx doctor` reports the ignored keys, fallback reason, and active `tokens_schema_sha256`. A malformed or oversized (`> 128 KiB`) file rotates to `.bak` and falls back to `system` / `dark`.

---

## Technical Plan (Architecture)

### 1. System Architecture and Single-Source Pipeline

One canonical file (`brand/tokens.toml`) drives documentation sync, build-time validation, and static token emission across all six Sharbh surfaces. Zero-dependency `crates/srx-docgen` executes all color math, contrast checks, and license scans at sync and CI time so runtime binaries execute zero OKLCH math.

```mermaid
flowchart TD
    Tokens["brand/tokens.toml (Strict TOML Subset)"] --> Docgen["crates/srx-docgen (Zero-Dep Validator and Emitter)"]
    FontMan["brand/fonts/MANIFEST.toml (SHA-256 and SPDX)"] --> Docgen
    Docgen --> DesignMd["brand/DESIGN.md (Synced YAML + STE-100 Prose)"]
    Docgen --> IconMd["brand/ICONOGRAPHY.md (Synced Section 2 Palette)"]
    Docgen --> GenDir["brand/generated/ (tokens.rs, tokens.css, tokens.json)"]
    GenDir -->|"0B / 0C Promotion"| IconsCrate["srx-icons::theme (Feature-Sliced Leaf Crate)"]
    IconsCrate -->|"Re-Export"| KitCrate["srx-kit::theme (ThemeResolver and Safety Airlock)"]
    IconsCrate --> Cli["srx CLI (ANSI / NO_COLOR)"]
    IconsCrate --> Tui["srx-tui (Ratatui, TrueColor / 256 / 16)"]
    KitCrate --> Gui["srx-ui (gpui + Lazy Sidecar Go / Monoid Fonts)"]
    KitCrate --> Web["srx-web (CSS Tokens + Display-P3, 0 B Fonts)"]
    KitCrate --> Mobile["srx-mobile (8-Symbol C-ABI / tokens.json)"]
    KitCrate --> Tv["srx-kit::tv (10-Foot Kiosk Scale and Focus)"]
```

### 2. Strict `brand/tokens.toml` Schema and Token Taxonomy

To avoid adding `toml` or `serde` dependencies to [crates/srx-docgen](../crates/srx-docgen/Cargo.toml), `brand/tokens.toml` uses a fail-closed TOML 1.0 subset (`schema_version = 1`):

* **Accepted constructs:** `[a.b.c]` table headers, `[[array_tables]]`, double-quoted strings, `f64`/`i64`/`bool`, flat string arrays, `#` line comments, and `@ramp.<hue>.<step>` alias references (checked for cycles and dangling keys).
* **Rejected constructs:** Inline tables (`{ ... }`), multiline strings, dotted keys, dates, duplicate keys/tables, unquoted hex codes, and unknown keys. `srx-docgen` exits non-zero with `file:line` diagnostics (never `_ => {}` as in [glossary.rs](../crates/srx-docgen/src/glossary.rs)).
* **Token layer names:** Use ASD-STE100 Technical Names **`Primitive`**, **`Semantic`**, and **`Component`**. Do not use `Tier-1` or `Tier-2` for token layers because `Tier 1–3` designates Sandbox Isolation Tiers ([ICONOGRAPHY.md](../brand/ICONOGRAPHY.md)).

Illustrative `brand/tokens.toml` schema shape (pseudocode):

```toml
schema_version = 1

[meta]
default_theme = "dark"
polarity_themes = ["dark", "light", "hc-dark", "hc-light", "parchment", "twilight", "oled"]
system_resolver = "system"
deprecated_aliases = ["high-contrast-dark=hc-dark", "high-contrast-light=hc-light"]
cvd_preset_alias = "cvd-safe"

[anchors]
# Preserves all 10 ICONOGRAPHY.md tokens + 8 SVG surface/border/steel tones
forged-rust = [0.65, 0.19, 39.0] # pinned anchor hex #EA580C (dark)
elevated-slate = "#161D29" # promoted from terminal-dark.svg
iron-border = "#30363D"    # promoted from terminal-dark.svg
light-elevated = "#EEF2F6" # promoted from terminal-light.svg
light-border = "#D0D7DE"   # promoted from terminal-light.svg
# ... plus #1E293B, #64748B, #E2E8F0, #CBD5E1 and remaining anchors

[ramps.rust]
# Shared OKLCH stops 50..=950 authored once; themes bind by alias
500 = [0.65, 0.19, 39.0]

[themes.dark]
polarity = "dark"
contrast_floor = 4.5
graphics_floor = 3.0
disabled_floor = 3.0
ink_max_l = 0.98

[themes.dark.chrome]
bg_canvas = "@ramp.neutral.950"
bg_recessed = "@ramp.neutral.975"
bg_elevated = "@ramp.neutral.900"
bg_overlay = "@ramp.neutral.850"
bg_hover = "@ramp.neutral.800"
bg_selection = "@ramp.cobalt.900"
fg_primary = "@ramp.neutral.50"
fg_secondary = "@ramp.neutral.300"
fg_muted = "@ramp.neutral.400"
fg_inverse = "@ramp.neutral.950"
border_subtle = "@ramp.neutral.800"
border_default = "@ramp.neutral.700"
border_focus_inner = "@ramp.gold.200"
border_focus_outer = "@ramp.neutral.950"
accent_primary = "@ramp.rust.500"
accent_on_primary = "@ramp.neutral.950"
mermaid_bg = "@ramp.neutral.900"
mermaid_fg = "@ramp.neutral.50"
mermaid_edge = "@ramp.neutral.500"
mermaid_accent = "@ramp.cobalt.400"

[themes.dark.safety_capsule]
safety_locked = true
modal_scrim_min_alpha = 0.55
outer_halo_px = 2
# Immutable Cedar, Tainted, Tier 1-3, Egress, Non-Reversible, Breaker, Punycode, TV-ReadOnly capsules

[themes.dark.diff]
# add, del, change, conflict x (bg, fg, word_bg, gutter) + hunk (bg, fg)

[themes.dark.ansi]
# color_0..color_15 + terminal.{bg, fg, cursor_bg, cursor_fg, selection_bg}
# Explicit ansi16 role index map (0..=15 or "Reset")

[themes.dark.syntax]
# 20 canonical Tree-sitter captures; dot-prefix fallback (@keyword.return -> @keyword)
# Roles: keyword, keyword.control, function, function.builtin, type, type.builtin,
# string, string.escape, number, constant, comment, comment.doc, operator,
# punctuation, variable, variable.parameter, property, attribute, macro, tag
# Optional tm_scopes list per role for syntect fallback (zero .tmTheme files)

[cvd_overlay]
min_delta_e_ok = 0.12
# Orthogonal hue remaps applied when cvd_safe = true over any polarity

[typography.profiles.system-native]
source = "os"
# Cross-OS UI sans and monospace stacks; monospace required for tabular numerals

[typography.profiles.sharbh-go]
source = "desktop-sidecar"
spdx = "BSD-3-Clause"
ui_family = "Go"
mono_family = "Go Mono"

[spacing]
unit_px = 4

[radii]
sm_px = 4
md_px = 6
lg_px = 10

[motion]
reduced_motion_ms = 0

[surfaces.desktop]
hairline_min_px = 1

[surfaces.mobile]
touch_target_min_pt = 44

[surfaces.tv]
body_min_sp = 24
header_min_sp = 40
icon_stroke_px = 2.5
overscan_margin_pct = 5
```

Exact responsive breakpoint behavior and `AccessKit` commit cadence remain owned by [surfaces.md](../specs/surfaces.md); `brand/DESIGN.md` cross-links those sections.

### 3. Build-Time Color Math, WCAG Matrix, CVD Simulation, and Terminal Degradation

All color math executes inside zero-dependency `srx-docgen` using deterministic `f64` arithmetic pinned by cross-OS golden test vectors (avoiding 1-ULP drift between macOS `libSystem` and Linux `glibc`):

* **OKLCH to sRGB8:** Convert OKLCH to OKLab and linear sRGB via Ottosson (2020) `f64` matrices. Encode with IEC 61966-2-1 (`0.0031308` threshold) and round half away from zero to `u8`.
* **Out-of-gamut chroma reduction:** Do not clamp RGB channels directly. Run CSS Color 4 binary-search chroma reduction (`clamp_chroma_to_srgb`, fixed `L` and `H`, tolerance `1e-4`) until linear sRGB fits inside `[0.0, 1.0]`. Emit sRGB `#RRGGBB` as default and optional Display-P3 `color(display-p3 r g b)` inside `srx-web` `@supports (color: oklch(0 0 0))` blocks.
* **Alpha compositing:** Composite every translucent tint (`bg_hover`, `bg_selection`, `diff.*.bg`, `bg_overlay`) in sRGB over its concrete backing surface (`bg_canvas`, `bg_recessed`, `bg_elevated`) before computing WCAG 2.1 relative luminance (exact `0.04045` decode threshold).
* **Explicit WCAG 2.1 pair matrix:**

| Theme Class | Text, Syntax, ANSI `1..=15`, `on_*`, Mermaid (`INV-SURF-20`) | Borders, Icons, Focus Stroke | `disabled` Text Floor | CVD `ΔE_OK` Floor |
| :--- | :--- | :--- | :--- | :--- |
| Standard (`dark`, `light`, `parchment`, `twilight`, `oled`) | `>= 4.5:1` | `>= 3.0:1` | `>= 3.0:1` | Audited; advisory warning |
| High-Contrast (`hc-dark`, `hc-light`) | `>= 7.0:1` | `>= 4.5:1` | `>= 4.5:1` | Audited; advisory warning |
| `cvd_safe = true` & Safety Capsules (all polarities) | Polarity floor (`4.5:1` or `7.0:1`) | Polarity floor | Polarity floor | `>= 0.12` (hard fail) |

* **Actionable failure diagnostics:** On any contrast failure, `srx-docgen` prints `file:line [TOKEN_CONTRAST]`, theme ID, `(fg, bg)` keys, resolved hex codes, computed vs required ratio, and the exact minimal `ΔL*` shift needed to pass.
* **CVD simulation:** Apply Viénot/Machado `3×3` linear-RGB matrices for protanopia, deuteranopia, and tritanopia across semantic status pairs (`pass`/`fail`/`warn`/`info`/`tainted`) and diff add/del pairs.
* **Theme-specific guardrails:** `oled` (`#000000` canvas) enforces `ink_max_l <= 0.92` to prevent halation, separates elevation with `1 px` hairlines instead of shadows, and aligns with `srx-kit::tv` OLED pixel-shift (`VER-SURF-50`). `parchment` (`L_srgb ~ 0.90`) and `twilight` (`L_oklch ~ 0.22–0.25`) must pass the identical matrix across all four surface tiers.
* **Terminal degradation ladder (`srx` and `srx-tui`):**
  1. `TrueColor` (`COLORTERM=truecolor|24bit`): emit sRGB8.
  2. `ANSI-256`: emit pre-computed nearest OKLab Euclidean index strictly inside `16..=255` (never host-remappable `0..=15`).
  3. `ANSI-16`: emit explicit per-role `ansi16` index from `brand/tokens.toml`.
  4. `NO_COLOR` / `TERM=dumb`: emit zero SGR color codes; preserve bold, underline, reverse, BMP/ASCII silhouettes, and `+`/`-` diff gutters (`INV-SURF-13`).

### 4. Crate Ownership, Feature Slicing, and Surface Projection Contracts

Emitting tokens into `srx-kit::theme` for `srx-icons` to consume would create a Cargo dependency cycle (`srx-kit` depends on `srx-icons` and `srx-editor`). Staging outputs in `brand/generated/` at `v0.0.1` also respects the 44-crate freeze ([surfaces.md](../specs/surfaces.md)), avoids premature crate scaffolding ([roadmap.md](./roadmap.md)), and preserves the `crates/srx-web` guard in [web.rs](../crates/srx-xtask/src/package/web.rs).

| Checkpoint | Owner | Role |
| :--- | :--- | :--- |
| `v0.0.1` | `brand/generated/` | Committed hash-stamped `tokens.rs`, `tokens.css`, `tokens.json`. Zero new crates. |
| `0B` / `0C` | `srx-icons::theme` | Leaf crate (`default = []`) wrapping `tokens.rs`. Preserves 10-variant `ColorToken`. |
| `0D` | `srx-kit::theme` | Re-exports `srx_icons::theme`. Adds `ThemeResolver`, `~/.config/srx/` validator, and `breakpoints`/`tv` scaling. |

**Cargo feature slicing on `srx-icons`:**

| Feature | Payload | Approximate Static Size |
| :--- | :--- | :--- |
| `default = []` | Zero-alloc core types only | `0 KiB` extra |
| `tokens-core` | `dark`, `light`, `hc-dark`, `hc-light`, Sealed Safety Capsules, `ColorToken` map | `< 8 KiB` |
| `themes-curated` | `parchment`, `twilight`, `oled`, and `cvd_safe` delta tables | `< 8 KiB` |
| `syntax-tokens` | 20 Tree-sitter semantic capture roles + optional `tm_scopes` | `< 4 KiB` |
| `svg-assets` | `Lucide` (`ISC`) + custom first-party Sharbh SVGs (never fonts) | `< 350 KiB` |
| `css-export` | Static `--srx-*` CSS formatter for `srx-web` build tooling | `< 4 KiB` |

Illustrative Rust public API emitted into `brand/generated/tokens.rs` (`no_std`-friendly, zero heap allocations, zero `gpui`/`ratatui` dependencies):

```rust
pub const TOKENS_SCHEMA_SHA256: &str = "...";

pub struct Rgba8 { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }
pub struct Oklch { pub l: f32, pub c: f32, pub h: f32 }
pub enum AnsiColor { Index16(u8), Index256(u8), TrueColor(Rgba8), Reset }

pub enum ThemeId { Dark, Light, HcDark, HcLight, Parchment, Twilight, Oled }
pub struct ThemeSelection { pub id: ThemeId, pub cvd_safe: bool }

pub struct ChromeColor(Rgba8); // User-themable token wrapper

#[non_exhaustive]
pub struct SafetyCapsuleStyle {
    bg: Rgba8,
    fg: Rgba8,
    border: Rgba8,
    outer_halo: Rgba8,
    outer_halo_px: u8,
    scrim_min_alpha: u8,
    // Private fields and private constructor in srx-icons only
}

pub struct ThemeSpec { /* &'static const fields; O(1) pointer swap on switch */ }
```

**Six-surface projection contracts:**

| Surface | Token Delivery | Font Delivery (`v0.1.0`) | Adapter Location |
| :--- | :--- | :--- | :--- |
| `srx` CLI | `srx-icons::theme` (`tokens-core` + `themes-curated`) | Host terminal (`0 B`) | `srx` ANSI / `NO_COLOR` writer |
| `srx-tui` | `srx-icons::theme` (`tokens-core` + `themes-curated` + `syntax-tokens`) | Host terminal (`0 B`) | `From<AnsiColor>` to `ratatui::style::Color` |
| `srx-ui` | `srx-kit::theme` | OS stacks default; lazy `mmap` sidecar `Go`/`Monoid` | `From<Rgba8>` to `gpui::Hsla` |
| `srx-web` | `brand/generated/tokens.css` (`--srx-*` + `@supports` Display-P3) | Metric-adjusted OS stacks (`0 B`) | CSS custom properties |
| `srx-mobile` | `brand/generated/tokens.json` (or existing `postcard` frame) | Native OS UI/mono stacks (`0 B`) | Preserves 8-symbol `srx_mobile.h` C-ABI |
| `srx-kit::tv` | `srx-kit::theme` + `surfaces.tv` scale overrides | OS/TV stacks (`>= 24 sp` / `>= 40 sp`, `0 B`) | Shared kiosk projection |

### 5. Allowlisted Font Delivery, Manifest Schema, and OpenType Binary Audit

* **Zero bundled fonts in core crates and web:** `srx-icons`, `srx`, `srx-tui`, `srx-mobile`, and `srx-web` carry `0 B` of font binaries in `v0.1.0`. All surfaces default to native OS stacks (`system-ui`, `ui-monospace`, Linux fallbacks `Liberation Sans`, `Liberation Mono`, `DejaVu Sans Mono`). Users may choose any locally installed OS font (including `OFL-1.1` fonts) in `UserGlobal` config.
* **Desktop sidecar assets:** `scripts/{macos,linux,windows}.sh` stage `Go Regular` + `Go Mono` (`BSD-3-Clause`, ~148 KB / ~160 KB TTF) and optional `Monoid` (`MIT` branch of `MIT OR OFL-1.1`) as read-only desktop `srx-ui` sidecar resources. `srx-ui` loads them lazily with `mmap` only when `font_profile` selects them. Third-party fonts never enter `brand/assets/` (first-party art only per [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md)); store vendored binaries under `brand/fonts/<family>/` with a colocated `LICENSE` file (or cache fetched files in gitignored `.srx/font-cache/`).
* **Manifest and attribution contract (`brand/fonts/MANIFEST.toml`):** Pin `file`, `family`, `weight`, `upstream_version`, `upstream_commit`, `spdx` (`BSD-3-Clause`, `MIT`, or `Apache-2.0` only), `sha256`, `max_bytes`, and `notice_entry`. Add a `Third-party visual and typography assets` section to root [NOTICE](../NOTICE) (including missing `Lucide` `ISC` attribution). Register static assets in the Gate 2 CycloneDX `1.6` SBOM ([verify.md](../specs/verify.md)).
* **Pure-Rust OpenType `name`-table scanner:** `srx-docgen check` parses SFNT binary headers for the `name` table (Name IDs `13` License Description and `14` License URL). It fails closed if `OFL` or `Open Font License` appears in any staged font file, stopping silent license drift even when repository badges claim `Apache-2.0` or `MIT`.
* **Tabular numerals and scaling:** Require monospace for all numeric telemetry, diff line counts, timers, and RSS meters because several Linux sans fonts ignore OpenType `tnum`. Compose logical type scales with OS Dynamic Type up to `200%`.

### 6. `srx-docgen` YAML Front Matter, Sync Blocks, and Prebuilt Binary Guard

* **Leading YAML front-matter skipping:** `"brand"` is already in `HEADER_DIRS` ([check.rs](../crates/srx-docgen/src/check.rs)). Update `check_header` ([check.rs](../crates/srx-docgen/src/check.rs)), `sync_header_version` ([render.rs](../crates/srx-docgen/src/render.rs)), link/arXiv checks, and style checks to skip a line-1 `--- ... ---` block before counting the 20-line ASD-STE100 header window.
* **Deterministic YAML regeneration:** `srx-docgen` regenerates the entire `--- ... ---` front matter of `brand/DESIGN.md` from `brand/tokens.toml` with `# GENERATED FROM brand/tokens.toml` as a YAML comment (no illegal HTML `<!-- srx:sync -->` markers inside YAML) and rejects drift via `DESIGN_FRONTMATTER_DRIFT`.
* **Markdown sync and strict style checks:** Register `brand_palette_table`, `brand_themes_table`, and `brand_fonts_table` in [render.rs](../crates/srx-docgen/src/render.rs). Wrap [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) Section 2 in `<!-- srx:sync:start:brand_palette_table -->`. Add `brand/DESIGN.md` and `brand/ICONOGRAPHY.md` to `STYLE_STRICT_DOCS` ([check.rs](../crates/srx-docgen/src/check.rs)) and to `readme_research_drawer` / `support_docs` in `render.rs`.
* **`#RRGGBB` drift audit:** Scan non-fenced lines in `brand/DESIGN.md` and `brand/ICONOGRAPHY.md` plus `brand/assets/*.svg` (with a narrow allowlist for `mark.svg` gradient stops) and reject any hex absent from `brand/tokens.toml`.
* **Stale prebuilt binary guard and hook staging:** Check source mtime before [dispatch.rs](../crates/srx-xtask/src/dispatch.rs) (`cargo xtask docs`) invokes `~/.local/bin/srx-docgen` or `~/.cargo/bin/srx-docgen`. Keep `srx-docgen sync` / `check` separate from crate mutation, and stage `brand/generated/*` cleanly in [.githooks/pre-commit](../.githooks/pre-commit).

### 7. Security Boundary, Type-State Chromatic Airlock, and SRE Telemetry

```mermaid
flowchart TD
    RepoCfg["Repo .srx/config.toml (Untrusted)"] -->|"Chrome / Theme / Font Keys"| Reject["Reject Key + Log to srx doctor (INV-SURF-02)"]
    RepoDesign["Workspace DESIGN.md (RepoUnverified)"] -->|"Isolated Path"| SrxDesign["v0.2.0 srx-design Preview Audit (No AdeTheme Path)"]
    OsHc["OS High Contrast (prefers-contrast)"] --> Resolver["srx-kit::theme Resolver"]
    UserCfg["UserGlobal (~/.config/srx/) + themes/*.toml"] --> Guard["Typed Bounds + AA/AAA Guard (128 KiB Max)"]
    Guard -->|"Valid Non-Safety Keys"| Resolver
    Guard -->|"Locked Key or Low Contrast"| Fallback["Ignore Key + Fallback to extends Base"]
    Guard -->|"Malformed / Oversized"| Rotate["Rotate to .bak + Fallback to system/dark"]
    Resolver --> Chrome["ChromeColor (User-Themable)"]
    Sealed["Sealed SafetyPalette (Immutable)"] --> Capsule["SafetyCapsuleStyle (Auto Dark/Light/HC by Canvas L*)"]
    Chrome --> Surfaces["All Six Sharbh Surfaces"]
    Capsule --> Surfaces
```

* **Precedence order:** `OS High Contrast (unless auto_hc = false)` > `Safety Capsule lock` > `CLI (--theme) / Env (SRX_THEME, NO_COLOR, TERM=dumb)` > `UserGlobal ($XDG_CONFIG_HOME/srx/config.toml)` > `OrgMdm` > `OS Light/Dark (system)` > `dark`.
* **Config schema reconciliation:** Move theme and font selection out of `[icons]` into dedicated `UserGlobal`/`OrgMdm`/`Cli`-only `[theme]` and `[fonts]` tables (avoiding `[design]`, which belongs to `srx-design`). Remove repo-scope chrome styling permission from [surfaces.md](../specs/surfaces.md), `INV-SURF-02`, and [defaults.md](../features/defaults.md).
* **Type-state `SafetyCapsuleStyle` invariants:** Auto-select `SealedDark`, `SealedLight`, `SealedHcDark`, or `SealedHcLight` from active canvas luminance `L*`. Lock opaque `bg`, `fg`, `border`, `>= 2 px` neutral outer halo, `>= 0.55` modal scrim opacity floor, minimum font size (`>= 13 px` desktop, `>= 24 sp` TV), legible system/locked font, mandatory silhouette + text badge (`INV-SURF-13`), and TrueColor + bracketed text markers (`[NON-REVERSIBLE]`, `[TAINTED]`) in `srx-tui` immune to host `OSC 4` remapping. Cover all 12 locked elements: `Cedar` approval card (`bg`, `fg`, `border`, `non_reversible`, `deny`, `allow`), `Tainted`/`UntrustedExternal` banner, `Sandbox Tier 1–3` badges, `Egress` badges, `Non-Reversible` warning, `Circuit Breaker Open` banner, `INV-SURF-24` Punycode/Bidi warning, `ToolGate: OsSandboxOnly` badge, `TV Kiosk Read-Only`/`STALE` badge, and global `focus_ring`.
* **Safe user override files:** Deserialize `$XDG_CONFIG_HOME/srx/themes/<slug>.toml` (`<= 128 KiB`, `extends = "<builtin>"`, `#[serde(deny_unknown_fields)]`) strictly into typed `Rgba8` and clamped `f32` values (never raw CSS strings, zero URLs or `@import`). Rotate corrupt or oversized files to `.bak` (`VER-SURF-29`).
* **SRE telemetry and `srx config` introspection:** Extend `UiTelemetryEvent` / `.srxcap` / `srx doctor` with non-PII fields: `theme_id`, `theme_source`, `cvd_safe`, `tokens_schema_sha256`, `font_profile`, `font_fallback_reason`, `safety_capsule_lock_enforced`, and `rejected_repo_style_keys` (`K-INV-12` scrubbed). Expose resolved layers in `srx config show --defaults`.

---

## Alternatives Considered

### Alternative A: Standalone `brand/DESIGN.md`, Multi-File `brand/` Split, or Moving Visual Prose into `specs/surfaces.md`

* **Pros:** A standalone `brand/DESIGN.md` avoids a separate TOML parser. Moving prose into [surfaces.md](../specs/surfaces.md) reduces top-level document count.
* **Cons:** A Markdown-only token file drifts from `brand/ICONOGRAPHY.md` and compiled Rust/CSS tokens. A multi-file `brand/` split fragments ownership. Placing visual grammar inside `specs/surfaces.md` buries design intent inside runtime trait specifications.
* **Reason for Rejection:** Rejected by author: Sharbh requires one machine-readable token source (`brand/tokens.toml`) driving `brand/DESIGN.md` and `brand/ICONOGRAPHY.md` with zero drift while keeping visual grammar distinct from runtime specs.

### Alternative B: New `srx-theme` Crate, Renaming `srx-icons`, or Direct Codegen into `srx-kit::theme`

* **Pros:** A dedicated `srx-theme` crate isolates theme types cleanly. Direct codegen into `srx-kit::theme` places `ThemeResolver` and static tokens together.
* **Cons:** Adding `srx-theme` or renaming `srx-icons` breaks the frozen 12-surface / 44-crate partition in [surfaces.md](../specs/surfaces.md). Direct codegen into `srx-kit::theme` for `srx-icons` to consume creates a Cargo dependency cycle (`srx-kit` depends on `srx-icons`) and pulls `srx-editor` (`ropey`, `tree-sitter`) into CLI and TUI builds.
* **Reason for Rejection:** Rejected by author: preserve the 44-crate freeze and `srx-icons` name. Rejected during Goldfish review: emit static tokens into `brand/generated/` at `v0.0.1`, wrap them in feature-sliced leaf `srx-icons::theme` at `0B`/`0C`, and re-export from `srx-kit::theme` at `0D`.

### Alternative C: Bundling `OFL-1.1` / Drifted Fonts or Embedding TTFs in `srx-icons` and `srx-web`

* **Pros:** Bundling `JetBrains Mono`, `Inter`, `Roboto`, or `Hack` provides familiar developer typography on every host.
* **Cons:** Reopening `OFL-1.1` breaks [AGENTS.md](../AGENTS.md) and [surfaces.md](../specs/surfaces.md). Modern Google Fonts releases of `Roboto`, `Roboto Mono`, `Arimo`, `Cousine`, `Open Sans`, and `Noto` drifted to `OFL-1.1`. `Victor Mono` and `Agave` binaries use `OFL-1.1`. `Hack` uses non-allowlisted `Bitstream-Vera`, and `Meslo LG` carries unclear Vera provenance. Embedding ~900 KB of raw TTFs inside `srx-icons` breaches its `< 1 MB` cap and takes 23–45% of `srx-web`'s `<= 2.0 MiB` gzip cap.
* **Reason for Rejection:** Rejected by author: keep the `OFL-1.1` ban and zero-download rule. Rejected during Goldfish review: exclude drifted, `Bitstream-Vera`, and murky-provenance fonts, and keep `0 B` of font binaries inside `srx-icons` and `srx-web`.

### Alternative D: Zero Desktop Sidecar Fonts, External `srx-web` WOFF2 Subset, or Detached OS Font Metrics

* **Pros:** Zero sidecar fonts shrink desktop installers. An external WOFF2 subset gives identical web glyphs across browsers. Detached font metrics avoid shipping font outlines.
* **Cons:** Dropping desktop sidecars loses deterministic `srx-ui` rendering across Linux and headless `lavapipe` hosts. External WOFF2 consumes `srx-web` budget and adds static asset staging complexity. Detached metrics applied to different OS font outlines misalign carets, selections, and columns.
* **Reason for Rejection:** Rejected by author: stage `Go Regular` + `Go Mono` (`BSD-3-Clause`) and optional `Monoid` (`MIT`) strictly as lazy desktop `srx-ui` sidecar installer assets (`0 B` in `srx-icons`, CLI, TUI, mobile, and `srx-web`). Rejected during Goldfish review: never pair detached metrics with mismatched OS font outlines.

### Alternative E: Runtime OKLCH Math in Surface Crates or Adding `toml`/`serde` Crates to `srx-docgen`

* **Pros:** Runtime OKLCH conversion allows dynamic hue interpolation in the UI. Using `toml` and `serde` crates in `srx-docgen` avoids a subset parser.
* **Cons:** Runtime OKLCH math adds binary/WASM bloat and startup latency across six surfaces. Adding external crates to [crates/srx-docgen](../crates/srx-docgen/Cargo.toml) breaks zero-dependency build speed inside [.githooks/pre-commit](../.githooks/pre-commit).
* **Reason for Rejection:** Rejected during Goldfish review: pre-compute sRGB8, Display-P3, ANSI-256, and ANSI-16 values strictly at sync time inside zero-dependency `srx-docgen` using a fail-closed TOML 1.0 subset.

### Alternative F: Deferring Curated Themes, High-Contrast Modes, or Non-Desktop Surfaces to `v0.2.0`

* **Pros:** Shipping only `dark` and `light` on desktop reduces initial palette authoring work prior to Checkpoint `0D`.
* **Cons:** Deferring accessibility modes or TUI/mobile/TV leaves six-surface parity incomplete at GA.
* **Reason for Rejection:** Rejected by author: `< 16 KiB` static tables allow all seven polarity themes (`dark`, `light`, `hc-dark`, `hc-light`, `parchment`, `twilight`, `oled`, plus `system`) and all six surfaces to ship under one `v0.1.0` contract, gated by the 3-tier CI verification pyramid.

### Alternative G: Paired `cvd-dark` / `cvd-light` Themes and Retaining `high-contrast-*` Canonical Slugs

* **Pros:** Paired CVD themes need no orthogonal flag in config. Retaining `high-contrast-dark` / `high-contrast-light` matches older prose lines without updating docs.
* **Cons:** Paired themes duplicate definitions across `hc-*`, `parchment`, `twilight`, and `oled`. Long slugs add CLI and TOML friction.
* **Reason for Rejection:** Rejected by author: model CVD safety as an orthogonal composable modifier (`cvd_safe = true` plus `cvd-safe` preset alias), and standardize canonical slugs on `hc-dark` and `hc-light` (retaining `high-contrast-*` as deprecated aliases).

### Alternative H: Repo-Local Workspace Tinting, Foreground-Only Safety Locks, and HTML Sync Markers Inside YAML

* **Pros:** Repo-local accent tinting helps identify repositories visually. Foreground-only locks simplify override checks. Reusing `<!-- srx:sync -->` markers avoids a second sync path.
* **Cons:** Repo-local styling opens spoofing vectors against `Cedar`, `Tainted`, and `Sandbox` badges. Locking only foreground hexes lets a matching user `canvas.bg` or `0.0` scrim hide warnings. HTML comments are illegal YAML syntax inside `--- ... ---` front matter and break external `DESIGN.md` parsers.
* **Reason for Rejection:** Rejected by author: forbid repo-local chrome styling (`INV-SURF-02`). Rejected during Goldfish review: lock complete opaque `SafetyCapsuleStyle` tuples via a type-state airlock, and regenerate the full leading YAML front matter deterministically (`DESIGN_FRONTMATTER_DRIFT`).

### Alternative I: Full Multi-Screen GPU `pixeldiff` Across All Themes on Every PR

* **Pros:** Full per-PR screenshots catch subtle rendering differences across every theme and screen immediately.
* **Cons:** Eight themes across multiple screens and three GPU backends (`Metal`, `WARP`, `lavapipe`) generate 100–240+ slow, flaky PNG jobs per PR.
* **Reason for Rejection:** Rejected during Goldfish review: enforce the 3-tier CI verification pyramid (exhaustive CPU math + headless TUI text snapshots per PR; baseline GPU `pixeldiff` + 1 composite swatch/safety sheet per curated theme; full multi-screen matrix nightly/at release).

---

## Non-Functional Requirements

* **Security and Privacy:**
  * Reject all repository `.srx/config.toml` chrome-style keys (`INV-SURF-02`); isolate `<workspace>/DESIGN.md` to `v0.2.0` `srx-design` preview linting (`VER-SURF-57`).
  * Enforce Sealed `SafetyCapsuleStyle` invariants (opaque `bg`, `fg`, `border`, `>= 2 px` neutral outer halo, `>= 0.55` modal scrim, minimum font size, icon + text badge, TrueColor + bracketed text markers in `srx-tui`).
  * Bound user theme files to `<= 128 KiB`, `#[serde(deny_unknown_fields)]`, typed `Rgba8`/clamped `f32` values, zero raw CSS strings, and zero URLs or `@import`.
  * Scan every staged font binary OpenType `name` table (IDs `13` and `14`) in pure Rust and fail closed on `OFL` / `Open Font License`.
  * Scrub `srx doctor` and `.srxcap` theme telemetry via `K-INV-12` (non-PII fields only).
* **Performance, Size, and Latency Budgets:**
  * Execute zero OKLCH math at runtime. Switch built-in themes via `O(1)` `&'static ThemeSpec` pointer swap (`0 B` heap allocation).
  * Keep static theme tables `< 16 KiB` total (`tokens-core < 8 KiB`, `themes-curated < 8 KiB`, `syntax-tokens < 4 KiB`).
  * Keep `0 B` of font binaries inside `srx-icons` (`< 350 KiB` with `svg-assets`, `< 1 MB` cap), `srx` (`< 20 MB` RSS), `srx-tui` (`< 30 MB` RSS), `srx-mobile-nse` (`<= 12 MiB` RAM), and `srx-web` (`<= 2.0 MiB` gzip).
  * Memory-map desktop `srx-ui` sidecar fonts lazily only when selected. Keep `srx-docgen check` CPU math verification under `100 ms` per PR.
* **Rollout, Compatibility, and Rollback:**
  * Stage delivery across four checkpoints: `v0.0.1` (`brand/generated/`), `0B`/`0C` (feature-sliced leaf `srx-icons::theme`), `0D`/`0E` (`srx-kit::theme` + desktop sidecar fonts), and `v0.2.0`/`v0.3.0` (`srx-design` isolation + `srx-web` CSS).
  * Preserve the 10-variant `srx_icons::ColorToken` enum and accept `high-contrast-dark` / `high-contrast-light` as deprecated config aliases.
  * On malformed or oversized user theme files, rotate the file to `.bak` (`VER-SURF-29`), fall back to `system` / `dark`, and record `theme_fallback_reason`.

---

### Future Improvements

* **`v0.2.0` `srx-design` live token audit:** Compare target workspace `DESIGN.md` tokens against Sharbh anti-slop contrast rules without touching ADE chrome.
* **`v0.4.0` WASI theme packs:** Permit sandboxed user theme plugins through `srx-wasm` while keeping `SafetyCapsuleStyle` sealed at compile time.
* **First-party MIT typeface track:** Evaluate commissioning Sharbh-original `MIT` sans and monospace fonts if desktop sidecar coverage needs expand beyond `Go` and `Monoid`.

---

## Detailed Implementation Plan

### Target Files to Create and Modify

#### Stage 1 (`v0.0.1` — `brand/` System, Zero-Dep `srx-docgen`, Docs, and Spec Reconciliation)

1. **`brand/tokens.toml` (`[Create]`)**
   * **Type / Scope:** Canonical design-token data file (`schema_version = 1`, strict TOML 1.0 subset).
   * **Proposed Changes:** Define the 10 Sharabheshwara anchors and 8 promoted SVG surface/border/steel tones, shared OKLCH ramps, 7 polarity themes (`dark`, `light`, `hc-dark`, `hc-light`, `parchment`, `twilight`, `oled`, plus `system` and deprecated `high-contrast-*` aliases), orthogonal `cvd_overlay` (`cvd_safe = true` and `cvd-safe`), 12 `safety_locked` Safety Capsules, diff/hunk tints, ANSI 16 plus explicit `ansi16` role maps, 20 Tree-sitter captures plus optional `tm_scopes`, Mermaid tokens, OS/desktop font profiles (`system-native`, `sharbh-go`, `sharbh-monoid`), spacing, radii, motion (`reduced_motion_ms = 0`), and surface scale floors.

2. **`brand/DESIGN.md` (`[Create]`)**
   * **Type / Scope:** Normative visual design system specification (YAML front matter + ASD-STE100 Markdown).
   * **Proposed Changes:** Add auto-generated line-1 YAML front matter (`# GENERATED FROM brand/tokens.toml`), standardized Sharbh metadata header, visual grammar, core ADE visual contracts, explicit separation from `<workspace>/DESIGN.md`, cross-links to [surfaces.md](../specs/surfaces.md), and `brand_themes_table` / `brand_fonts_table` sync blocks.

3. **`brand/fonts/MANIFEST.toml` (`[Create]`)**
   * **Type / Scope:** Third-party font provenance manifest (outside `brand/assets/`).
   * **Proposed Changes:** Pin `file`, `family`, `weight`, `upstream_version`, `upstream_commit`, `spdx` (`BSD-3-Clause` for `Go Regular`/`Go Mono`, `MIT` for optional `Monoid`), `sha256`, `max_bytes`, and `notice_entry`.

4. **`brand/generated/tokens.rs`, `brand/generated/tokens.css`, `brand/generated/tokens.json` (`[Create — Generated]`)**
   * **Type / Scope:** Hash-stamped (`TOKENS_SCHEMA_SHA256`) compiled token artifacts.
   * **Proposed Changes:** Emit `no_std`-friendly Rust `const` tables (`Rgba8`, `Oklch`, `AnsiColor`, `ThemeId`, `ThemeSelection`, `ChromeColor`, sealed `SafetyCapsuleStyle`, `ThemeSpec`), CSS `--srx-*` custom properties plus `@supports (color: oklch(0 0 0))` Display-P3 overrides, and flat JSON for mobile build tooling.

5. **`brand/ICONOGRAPHY.md` (`[Modify]`)**
   * **Type / Scope:** Canonical brand and icon specification.
   * **Proposed Changes:** Wrap Section 2 palette table in `<!-- srx:sync:start:brand_palette_table -->`, update line 127 slugs to `hc-dark`/`hc-light` (noting deprecated `high-contrast-*` aliases), replace legacy `srx-tv` at line 103 with `srx-kit::tv`, and cross-link `./DESIGN.md`.

6. **`brand/assets/terminal-light.svg`, `brand/assets/budgets-light.svg`, `brand/assets/terminal-dark.svg`, `brand/assets/budgets-dark.svg` (`[Modify]`)**
   * **Type / Scope:** First-party documentation SVG previews.
   * **Proposed Changes:** Fix the `4.46:1` light-mode WCAG AA failures (`emerald-seal` and `molten-amber` on `#EEF2F6`) and align all hex values with `brand/tokens.toml`.

7. **`crates/srx-docgen/src/tokens.rs` (`[Create]`)**
   * **Type / Scope:** Zero-dependency Rust library module (`unsafe_code = "forbid"`, `unwrap_used`/`expect_used = "deny"`).
   * **Proposed Changes:** Implement the fail-closed TOML 1.0 subset parser (`file:line` errors, cycle/dangling `@ramp.*` checks, zero `_ => {}`), Ottosson `f64` OKLCH math, `clamp_chroma_to_srgb` (`1e-4` tolerance, round half away from zero), sRGB alpha compositing, WCAG 2.1 (`0.04045`) pair-matrix validator with minimal `ΔL*` remediation output, Viénot/Machado CVD `ΔE_OK >= 0.12` validator, OKLab ANSI-256 (`16..=255`) quantizer, and deterministic emitters for `brand/generated/tokens.{rs,css,json}` and `brand/DESIGN.md` YAML front matter.

8. **`crates/srx-docgen/src/fonts.rs` (`[Create]`)**
   * **Type / Scope:** Zero-dependency Rust license and binary-header audit module.
   * **Proposed Changes:** Validate `brand/fonts/MANIFEST.toml` (SHA-256, SPDX allowlist, byte cap, `NOTICE` parity) and parse SFNT OpenType `name` tables (Name IDs `13` and `14`) to fail closed on `OFL` or `Open Font License`.

9. **`crates/srx-docgen/src/lib.rs`, `crates/srx-docgen/src/main.rs`, `crates/srx-docgen/src/scan.rs` (`[Modify]`)**
   * **Type / Scope:** `srx-docgen` orchestration, CLI, and repository facts.
   * **Proposed Changes:** Wire `tokens` and `fonts` into `RepoFacts`, add `SRX_DOCGEN_SCHEMA_REV` and `--schema-rev`, expose the `emit-tokens` subcommand, and print modified `brand/generated/*` paths during `sync` so [.githooks/pre-commit](../.githooks/pre-commit) stages them.

10. **`crates/srx-docgen/src/render.rs` (`[Modify]`)**
    * **Type / Scope:** `srx-docgen` Markdown and YAML renderer.
    * **Proposed Changes:** Skip line-1 `--- ... ---` YAML front matter in `sync_header_version`, regenerate `brand/DESIGN.md` YAML front matter deterministically, register `brand_palette_table`, `brand_themes_table`, and `brand_fonts_table`, and list `brand/DESIGN.md` inside `readme_research_drawer` and `support_docs`.

11. **`crates/srx-docgen/src/check.rs` (`[Modify]`)**
    * **Type / Scope:** `srx-docgen` verification engine.
    * **Proposed Changes:** Skip leading YAML front matter in `check_header`, link/arXiv checks, and style checks. Add `brand/DESIGN.md` and `brand/ICONOGRAPHY.md` to `STYLE_STRICT_DOCS`. Emit `DESIGN_FRONTMATTER_DRIFT`, `TOKEN_PARSE`, `TOKEN_CONTRAST`, `TOKEN_CVD`, `TOKEN_DRIFT` (`#RRGGBB` scan across `brand/*.md` and `brand/assets/*.svg` with `mark.svg` gradient allowlist), `GENERATED_DRIFT`, and `FONT_LICENSE`.

12. **`crates/srx-xtask/src/dispatch.rs` and `.githooks/pre-commit` (`[Modify]`)**
    * **Type / Scope:** Pure-Rust tool dispatcher and Git commit hook trampoline.
    * **Proposed Changes:** Compare source mtime before trusting prebuilt `~/.local/bin/srx-docgen` or `~/.cargo/bin/srx-docgen` in [dispatch.rs](../crates/srx-xtask/src/dispatch.rs). Keep `pre-commit` delegating to `cargo xtask hook pre-commit` and staging printed `brand/generated/*` paths cleanly.

13. **`.srx/ste-glossary.toml` (`[Modify]`)**
    * **Type / Scope:** ASD-STE100 project glossary.
    * **Proposed Changes:** Register `OKLCH`, `WCAG`, `CVD`, `OLED`, `WOFF2`, `Safety Capsule`, `ANSI-256`, and `DESIGN.md` under `technical_names`.

14. **`specs/surfaces.md` and `features/defaults.md` (`[Modify]`)**
    * **Type / Scope:** Normative multi-surface specifications.
    * **Proposed Changes:** Remove repo-scope `[icons].theme` and style permission ([surfaces.md](../specs/surfaces.md), [defaults.md](../features/defaults.md)), adding `UserGlobal`/`OrgMdm`/`Cli`-only `[theme]` and `[fonts]` tables (`INV-SURF-02`). Update lines `936` and `1244` for 7 polarity themes plus orthogonal `cvd_safe = true` and `hc-dark`/`hc-light` slugs. Map `ColorToken` into `ThemeSpec` and `SafetyCapsuleStyle` in Section 2.7. Add non-PII theme/font fields to `UiTelemetryEvent` and define `VER-SURF-62..65`.

15. **`specs/verify.md` (`[Modify]`)**
    * **Type / Scope:** Normative verification and SBOM specification.
    * **Proposed Changes:** Register `brand/generated/tokens.css` and desktop sidecar font assets under the Gate 2 CycloneDX `1.6` SBOM ([verify.md](../specs/verify.md)).

16. **`NOTICE`, `AGENTS.md`, `design/INDEX.md`, `README.md` (`[Modify]`)**
    * **Type / Scope:** Attribution, workspace rules, index, and root overview.
    * **Proposed Changes:** Add `Third-party visual and typography assets` (`Lucide` `ISC`, `Go` `BSD-3-Clause`, `Monoid` `MIT`) to [NOTICE](../NOTICE). Add `brand/DESIGN.md` and `brand/tokens.toml` to [AGENTS.md](../AGENTS.md) §3. Link `brand/DESIGN.md` in [INDEX.md](./INDEX.md). Replace `#0EA5E9` (line `11`) and legacy `srx-tv` (line `101`) in [README.md](../README.md).

#### Stage 2 (Checkpoint `0B` / `0C` — CLI and TUI)

17. **`crates/srx-icons/Cargo.toml` and `crates/srx-icons/src/theme.rs` (`[Create at 0B/0C]`)**
    * **Type / Scope:** Feature-sliced leaf Rust crate (`0 B` fonts).
    * **Proposed Changes:** Declare features `default = []`, `tokens-core`, `themes-curated`, `syntax-tokens`, `svg-assets`, and `css-export`. Include `brand/generated/tokens.rs` and preserve the 10-variant `ColorToken` enum.

18. **`crates/srx/` and `crates/srx-tui/` (`[Modify at 0B/0C]`)**
    * **Type / Scope:** CLI and `Ratatui` terminal clients.
    * **Proposed Changes:** Consume `srx-icons::theme`, implement `TrueColor -> ANSI-256 -> ANSI-16 -> NO_COLOR/TERM=dumb`, and render TrueColor plus bracketed text markers (`[NON-REVERSIBLE]`, `[TAINTED]`) on Safety Capsules.

#### Stage 3 (Checkpoint `0D` / `0E` — Desktop, Mobile, TV, and Sidecar Packaging)

19. **`crates/srx-kit/src/theme.rs` (`[Create at 0D]`)**
    * **Type / Scope:** Headless `wasm32`-clean theme resolver module (`#![forbid(unsafe_code)]`).
    * **Proposed Changes:** Re-export `srx_icons::theme`. Implement precedence resolution, `<= 128 KiB` typed `~/.config/srx/themes/<slug>.toml` validation (`#[serde(deny_unknown_fields)]`, per-key AA/AAA fallback, `.bak` rotation per `VER-SURF-29`), and `breakpoints`/`tv` scaling.

20. **`crates/srx-ui/`, `crates/srx-mobile/`, and `scripts/{macos,linux,windows}.sh` (`[Modify at 0D/0E]`)**
    * **Type / Scope:** Native GPU client, mobile staticlib, and desktop packaging scripts.
    * **Proposed Changes:** Add `From<Rgba8>` to `gpui::Hsla` and lazy `mmap` sidecar loading (`Go Regular`/`Go Mono`, optional `Monoid`) in `srx-ui` and desktop packaging scripts. Deliver tokens to `srx-mobile` inside the 8-symbol `srx_mobile.h` freeze via `postcard` or build-time `brand/generated/tokens.json`.

#### Stage 4 (`v0.2.0` / `v0.3.0` — `srx-design` Isolation and `srx-web` CSS)

21. **`crates/srx-design/` (`[Create at v0.2.0]`)**
    * **Type / Scope:** Out-of-process design preview helper.
    * **Proposed Changes:** Parse `<workspace>/DESIGN.md` into `ProjectDesignTokens` with zero conversion trait into `AdeTheme` (`VER-SURF-57`).

22. **`crates/srx-web/` (`[Create at v0.3.0]`)**
    * **Type / Scope:** `wasm32` thin browser client (`<= 2.0 MiB` gzip).
    * **Proposed Changes:** Load `brand/generated/tokens.css` (`--srx-*` + `@supports` Display-P3) with native metric-adjusted OS font stacks and `0 B` font binaries.

### Verification Plan

* **Stage 1 (`v0.0.1`) unit tests and checks:**
  * Run `cargo test --manifest-path crates/srx-docgen/Cargo.toml`. Cover cross-OS golden Ottosson OKLCH/sRGB vectors, `clamp_chroma_to_srgb`, alpha-composited WCAG 2.1 pair matrix, Viénot/Machado CVD `ΔE_OK >= 0.12`, strict TOML rejection (`inline table`, `duplicate key`, `unknown key`, `cycle ref`), YAML front-matter skipping/drift (`DESIGN_FRONTMATTER_DRIFT`), and SFNT OpenType `name`-table `OFL` poison-pill rejection.
  * Run `SRX_NO_PREBUILT=1 ./scripts/docs.sh sync && SRX_NO_PREBUILT=1 ./scripts/docs.sh check`. Require exit code `0`, `< 100 ms` token check runtime, and zero drift across `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`, `brand/generated/*`, and `brand/assets/*.svg`.
* **Normative verification gates (`VER-SURF-62..65`):**
  * **`VER-SURF-62`:** Strict TOML schema, OKLCH gamut, WCAG 2.1 pair matrix, CVD `ΔE_OK >= 0.12`, and Markdown/SVG/generated drift gate across all 7 polarity themes plus `cvd_safe = true`.
  * **`VER-SURF-63`:** `brand/fonts/MANIFEST.toml` SHA-256, SPDX allowlist, OpenType `name`-table `OFL` poison-pill rejection, `NOTICE` parity, CycloneDX `1.6` SBOM registration, and `0 B` font-binary assertion in `srx-icons` and `srx-web`.
  * **`VER-SURF-64`:** Untrusted repo `.srx/config.toml` chrome-style rejection (`INV-SURF-02`), user override `SafetyCapsuleStyle` immutability, per-key AA/AAA fallback, `.bak` rotation (`VER-SURF-29`), and `srx doctor` telemetry verification (`K-INV-12` scrubbed).
  * **`VER-SURF-65`:** Terminal downgrade parity (`TrueColor`, `ANSI-256`, `ANSI-16`, `NO_COLOR`, `TERM=dumb`), `< 16 KiB` static theme table / `< 1 MB` `srx-icons` / `<= 2.0 MiB` `srx-web` size checks, and the 3-tier CI `pixeldiff` pyramid (every PR: math + headless `ratatui` text snapshots on all themes + GPU `pixeldiff` on baseline themes + 1 composite swatch/safety sheet per curated theme; nightly/release: full multi-screen matrix).

---

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*

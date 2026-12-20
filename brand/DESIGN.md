---
# GENERATED FROM brand/tokens.toml
schema_version: 1
version: "0.1.0-alpha.2"
tokens_schema_sha256: "c40409e68627bcbe80b3538fcf9aac2cc34e22ce202cef83fa4edd65dc5be8f1"
default_theme: "dark"
system_resolver: "system"
cvd_preset_alias: "cvd-safe"
polarity_themes:
  - "dark"
  - "light"
  - "hc-dark"
  - "hc-light"
  - "parchment"
  - "twilight"
  - "oled"
deprecated_aliases:
  "high-contrast-dark": "hc-dark"
  "high-contrast-light": "hc-light"
min_delta_e_ok: 0.12
font_profiles:
  - "sharbh-go"
  - "system-native"
spacing_unit_px: 4
reduced_motion_ms: 0
max_flash_hz: 3
---
# Sharbh Visual Design System (`./brand/`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.1.0-alpha.2`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Iconography](./ICONOGRAPHY.md) | [Design System Spec](../design/brand.md) | [Surfaces Spec](../specs/surfaces.md) | [Sensible Defaults](../features/defaults.md) | [Workspace Rules](../AGENTS.md)

This document defines the visual grammar, semantic colors, typography rules, and security contracts for all six Sharbh surfaces: `srx` CLI, `srx-tui`, `srx-ui`, `srx-web`, `srx-mobile`, and `srx-kit::tv`.

One canonical file, `brand/tokens.toml`, acts as the single source for all token values. Zero-dependency `crates/srx-docgen` checks `brand/tokens.toml`, updates the YAML front matter above, updates [ICONOGRAPHY.md](./ICONOGRAPHY.md) Section 2, and generates `brand/generated/tokens.rs`.

Responsive breakpoints, TV safe areas, `AccessKit` cadence, and `OverlayDispatcher` rules stay in [surfaces.md](../specs/surfaces.md).

---

## 1. Token Layers and Grammar

Sharbh uses three Technical Names for token layers:

* **`Primitive`:** Raw `OKLCH` ramps and anchor colors (`obsidian-slate`, `forged-rust`, `molten-amber`, `luminous-gold`, `crimson-fury`, `crimson-fill`, `storm-cobalt`, `emerald-seal`, `silver-crescent`, `muted-ash`, and 8 SVG tones).
* **`Semantic`:** Theme roles bound to elevation surfaces (`bg_canvas`, `bg_recessed`, `bg_elevated`, `bg_overlay`), borders, interactive states, status signals, and `MermaidThemeTokens`.
* **`Component`:** Sealed `Safety Capsule` styles, diff and hunk tints, `ANSI-16` terminal palettes, and 20 Tree-sitter syntax roles.

Do not use `Tier-1` or `Tier-2` for token layers. `Tier 1-3` names Sandbox Isolation Tiers in [ICONOGRAPHY.md](./ICONOGRAPHY.md).

---

## 2. Polarity Themes and `CVD` Mode

Sharbh ships four baseline themes (`dark`, `light`, `hc-dark`, `hc-light`) and three curated themes (`parchment`, `twilight`, `oled`), plus the `system` resolver. The `cvd_safe = true` modifier composes across all seven polarities (14 static states).

<!-- srx:sync:start:brand_themes_table -->
| Theme Slug | Class | Polarity | Text Floor | Focus Ring | `bg_canvas` | `fg_primary` | `accent_primary` |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `dark` | Baseline | `dark` | `>= 4.5:1` | `>= 3.0:1` | `#0D1117` | `#F8FAFC` | `#EA580C` |
| `light` | Baseline | `light` | `>= 4.5:1` | `>= 3.0:1` | `#FFFFFF` | `#0F172A` | `#C2410C` |
| `hc-dark` | Baseline | `dark` | `>= 7.0:1` | `>= 7.0:1` | `#000000` | `#FFFFFF` | `#FB923C` |
| `hc-light` | Baseline | `light` | `>= 7.0:1` | `>= 7.0:1` | `#FFFFFF` | `#000000` | `#7C2D12` |
| `parchment` | Curated | `light` | `>= 4.5:1` | `>= 3.0:1` | `#F7F1E3` | `#2B241C` | `#9A3412` |
| `twilight` | Curated | `dark` | `>= 4.5:1` | `>= 3.0:1` | `#1A1B2E` | `#F1F5F9` | `#FB923C` |
| `oled` | Curated | `dark` | `>= 4.5:1` | `>= 3.0:1` | `#000000` | `#CBD5E1` | `#EA580C` |
<!-- srx:sync:end:brand_themes_table -->

* Use `hc-dark` and `hc-light` as canonical slugs. `high-contrast-dark` and `high-contrast-light` remain deprecated aliases in `UserGlobal` config.
* The `cvd-safe` preset alias resolves to `system` with `cvd_safe = true`. An explicit `cvd_safe = false` flag overrides that preset.
* `oled` uses a `#000000` canvas and caps ink lightness at `OKLCH L <= 0.92`. Use `1 px` hairlines instead of drop shadows on `oled`.
* OS High Contrast overrides `oled` to `hc-dark` unless `auto_hc = false`.
* Standard themes require `>= 4.5:1` for text, syntax, `ANSI 0..=15`, and Mermaid. They require `>= 3.0:1` for borders, icons, focus rings, and disabled text.
* High-contrast themes require `>= 7.0:1` for text, syntax, `ANSI 0..=15`, Mermaid, and focus rings. They require `>= 4.5:1` for borders, icons, and disabled text.
* `cvd_safe = true` and `Safety Capsule` pairs require Machado (2009) `ΔE_OK >= 0.12` across protanopia, deuteranopia, and tritanopia.

---

## 3. Typography Profiles and Motion

All six surfaces default to native OS font stacks (`0 B` bundled font binaries in `srx-icons`, `srx`, `srx-tui`, `srx-mobile`, and `srx-web`).

<!-- srx:sync:start:brand_fonts_table -->
| Profile Slug | Source | SPDX | UI Family | Monospace Family |
| :--- | :--- | :--- | :--- | :--- |
| `sharbh-go` | `desktop-sidecar` | `BSD-3-Clause` | `Go` | `Go Mono` |
| `system-native` | `os` | `Host OS` | `system-ui` | `ui-monospace` |
<!-- srx:sync:end:brand_fonts_table -->

* Use monospace for numeric telemetry, diff line counts, timers, and RSS meters so tabular numerals align across Linux hosts.
* Scale logical text sizes with OS Dynamic Type up to `200%`.
* Under `reduced_motion`, set animation duration to `0 ms` (`reduced_motion_ms = 0`).
* Keep standard transitions inside `120 ms` (fast) and `200 ms` (normal). Limit flash rates to `<= 3 Hz` (`WCAG` 2.3.1).
* Do not bundle `OFL-1.1`, `Bitstream-Vera`, or unverified-provenance fonts. Do not download fonts at runtime.
* Stage `Go` and `Go Mono` (`BSD-3-Clause`) as desktop `srx-ui` sidecars at Checkpoint `0D` under `brand/fonts/go/`.

---

## 4. Security Boundary and Workspace Isolation

* Repo-local `.srx/config.toml` files must not set `[theme]`, `[fonts]`, `[icons].theme`, `reduced_motion` relaxations, or `nerd-font` opt-ins (`INV-SURF-02`).
* `<workspace>/DESIGN.md` stays isolated inside `v0.2.0` `srx-design` preview audits. It has zero conversion path into `ThemeSpec` (`VER-SURF-57`).
* `SafetyCapsuleStyle` seals private chromatic fields (`bg`, `fg`, `border`, `outer_halo`, `outer_halo_px`, `scrim_min_alpha`).
* In terminals, bracketed text markers (`[NON-REVERSIBLE]`, `[TAINTED]`), glyph silhouettes ([ICONOGRAPHY.md](./ICONOGRAPHY.md)), and bold or reverse attributes form the primary fail-closed guarantee.
* Terminal output follows Axis 3: `NO_COLOR` or `TERM=dumb` > `ANSI-16` > `ANSI-256` > `TrueColor`. Zero SGR color codes emit under `NO_COLOR`.
* `UiTelemetryEvent` records enum-only or `"custom"` `font_profile` values and never logs raw OS font names.

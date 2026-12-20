//! Theme projection helpers mapping `srx-icons::theme` onto Ratatui styles.
//!
//! Enforces the 3-axis terminal capability ladder (`NoColor` > `TrueColor` > `Ansi256` > `Ansi16`)
//! and guarantees zero chromatic overrides under `NO_COLOR` or `TERM=dumb`.

use crate::TuiError;
use ratatui::style::{Color, Modifier, Style};
use serde::{Deserialize, Serialize};
use srx_icons::IconMode;
use srx_icons::theme::{
    AnsiColor, AnsiTokens, OutputCapability, ResolveInput, ResolvedTheme, Rgba8, ThemeResolver,
    ThemeSpec, detect_output_capability,
};
use srx_kernel::parse_style_config_layers;
use std::env;
use std::fs;
use std::path::PathBuf;

/// Maximum accepted byte length for a data-only JSON theme document (`FF-064`).
pub const MAX_THEME_JSON_BYTES: usize = 65_536;

/// Minimum required WCAG 2.1 contrast ratio for foreground/background text pairs.
pub const MIN_THEME_CONTRAST_RATIO: f64 = 4.5;

/// Strict `#RRGGBB` palette section for data-only JSON themes (`FF-064`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeSchemaColors {
    pub bg: String,
    pub fg: String,
    pub accent: String,
    pub border: String,
    pub status_pass: String,
    pub status_warn: String,
    pub status_fail: String,
}

/// Strict data-only JSON theme schema with zero executable script fields (`FF-064`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeSchemaDocument {
    pub schema_version: u32,
    pub slug: String,
    pub name: String,
    pub is_dark: bool,
    pub cvd_safe: bool,
    pub colors: ThemeSchemaColors,
}

fn parse_hex_rgb(raw: &str) -> Result<Rgba8, TuiError> {
    let bytes = raw.as_bytes();
    if bytes.len() != 7 || bytes[0] != b'#' || !bytes[1..].iter().all(u8::is_ascii_hexdigit) {
        return Err(TuiError::InvalidThemeSchema {
            detail: format!("color `{raw}` must use #RRGGBB format"),
        });
    }
    let r = u8::from_str_radix(&raw[1..3], 16).map_err(|e| TuiError::InvalidThemeSchema {
        detail: format!("invalid red channel in `{raw}`: {e}"),
    })?;
    let g = u8::from_str_radix(&raw[3..5], 16).map_err(|e| TuiError::InvalidThemeSchema {
        detail: format!("invalid green channel in `{raw}`: {e}"),
    })?;
    let b = u8::from_str_radix(&raw[5..7], 16).map_err(|e| TuiError::InvalidThemeSchema {
        detail: format!("invalid blue channel in `{raw}`: {e}"),
    })?;
    Ok(Rgba8 { r, g, b, a: 255 })
}

fn srgb_channel_luminance(channel: u8) -> f64 {
    let s = f64::from(channel) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// Computes the WCAG 2.1 contrast ratio (`1.0..=21.0`) between two RGB colors.
pub fn wcag_contrast_ratio(a: Rgba8, b: Rgba8) -> f64 {
    let lum = |c: Rgba8| {
        0.2126 * srgb_channel_luminance(c.r)
            + 0.7152 * srgb_channel_luminance(c.g)
            + 0.0722 * srgb_channel_luminance(c.b)
    };
    let l1 = lum(a);
    let l2 = lum(b);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Validates a strict data-only JSON theme document with zero script fields and WCAG `>= 4.5:1`.
pub fn validate_theme_json(raw: &str) -> Result<ThemeSchemaDocument, TuiError> {
    if raw.len() > MAX_THEME_JSON_BYTES {
        return Err(TuiError::InvalidThemeSchema {
            detail: format!("theme JSON exceeds {MAX_THEME_JSON_BYTES} bytes"),
        });
    }
    let doc: ThemeSchemaDocument =
        serde_json::from_str(raw).map_err(|e| TuiError::InvalidThemeSchema {
            detail: format!("JSON rejected by strict schema: {e}"),
        })?;
    if doc.schema_version != 1 {
        return Err(TuiError::InvalidThemeSchema {
            detail: format!("unsupported schema_version {}", doc.schema_version),
        });
    }
    let slug_ok = !doc.slug.is_empty()
        && doc.slug.len() <= 32
        && !doc.slug.starts_with('-')
        && !doc.slug.ends_with('-')
        && doc
            .slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !slug_ok {
        return Err(TuiError::InvalidThemeSchema {
            detail: format!("invalid theme slug `{}`", doc.slug),
        });
    }
    if doc.name.trim().is_empty()
        || doc.name.chars().count() > 64
        || doc.name.chars().any(char::is_control)
    {
        return Err(TuiError::InvalidThemeSchema {
            detail: "theme name must be non-empty single-line text (max 64 chars)".to_owned(),
        });
    }
    let bg = parse_hex_rgb(&doc.colors.bg)?;
    let fg = parse_hex_rgb(&doc.colors.fg)?;
    let _ = parse_hex_rgb(&doc.colors.accent)?;
    let _ = parse_hex_rgb(&doc.colors.border)?;
    let _ = parse_hex_rgb(&doc.colors.status_pass)?;
    let _ = parse_hex_rgb(&doc.colors.status_warn)?;
    let _ = parse_hex_rgb(&doc.colors.status_fail)?;

    let ratio = wcag_contrast_ratio(fg, bg);
    if ratio < MIN_THEME_CONTRAST_RATIO {
        return Err(TuiError::InvalidThemeSchema {
            detail: format!(
                "fg/bg contrast ratio {ratio:.2} is below minimum {MIN_THEME_CONTRAST_RATIO:.1}"
            ),
        });
    }
    Ok(doc)
}

/// Converts a projected [`AnsiColor`] to a Ratatui [`Color`].
pub const fn ansi_to_ratatui(color: AnsiColor) -> Color {
    match color {
        AnsiColor::Reset => Color::Reset,
        AnsiColor::Index16(n) | AnsiColor::Index256(n) => Color::Indexed(n),
        AnsiColor::TrueColor(c) => Color::Rgb(c.r, c.g, c.b),
    }
}

/// Projects a semantic role onto the active [`OutputCapability`] and converts it to Ratatui [`Color`].
pub const fn project_color(role_idx: i8, rgb: Rgba8, idx256: u8, cap: OutputCapability) -> Color {
    ansi_to_ratatui(AnsiTokens::project_role(role_idx, rgb, idx256, cap))
}

/// Looks up the precomputed ANSI-256 index for a signed ANSI-16 role index.
pub const fn idx256_for_role(spec: &ThemeSpec, role_idx: i8) -> u8 {
    if role_idx >= 0 && (role_idx as usize) < spec.ansi().palette256_indices.len() {
        spec.ansi().palette256_indices[role_idx as usize]
    } else {
        0
    }
}

/// Returns a foreground [`Style`], or [`Style::default`] under [`OutputCapability::NoColor`].
pub fn fg_style(role_idx: i8, rgb: Rgba8, idx256: u8, cap: OutputCapability) -> Style {
    if cap == OutputCapability::NoColor {
        Style::default()
    } else {
        Style::default().fg(project_color(role_idx, rgb, idx256, cap))
    }
}

/// Returns the Safety Capsule modal border style.
///
/// Emits only [`Modifier::BOLD`] under [`OutputCapability::NoColor`].
pub fn safety_border_style(spec: &ThemeSpec, cap: OutputCapability) -> Style {
    if cap == OutputCapability::NoColor {
        Style::default().add_modifier(Modifier::BOLD)
    } else {
        let role = spec.ansi().role_warn;
        Style::default()
            .fg(project_color(
                role,
                spec.safety().cedar.border(),
                idx256_for_role(spec, role),
                cap,
            ))
            .add_modifier(Modifier::BOLD)
    }
}

/// Returns the Safety Capsule badge style for critical and non-critical markers.
///
/// Emits only [`Modifier::BOLD`] and [`Modifier::REVERSED`] under [`OutputCapability::NoColor`].
pub fn safety_badge_style(spec: &ThemeSpec, critical: bool, cap: OutputCapability) -> Style {
    if cap == OutputCapability::NoColor {
        Style::default().add_modifier(Modifier::BOLD | Modifier::REVERSED)
    } else {
        let (role, rgb) = if critical {
            (spec.ansi().role_fail, spec.safety().cedar_non_reversible)
        } else {
            (spec.ansi().role_pass, spec.safety().cedar_allow)
        };
        Style::default()
            .fg(project_color(role, rgb, idx256_for_role(spec, role), cap))
            .add_modifier(Modifier::BOLD)
    }
}

fn user_config_path() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("srx/config.toml"));
    }
    if let Ok(home) = env::var("HOME")
        && !home.is_empty()
    {
        return Some(PathBuf::from(home).join(".config/srx/config.toml"));
    }
    None
}

/// Resolves theme, terminal output capability, and icon mode from CLI flags, user config, and environment.
pub fn detect_runtime_theme(
    cli_theme: Option<&str>,
    cli_cvd_safe: Option<bool>,
    ascii_icons: bool,
) -> (ResolvedTheme, OutputCapability, IconMode) {
    let no_color = env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    let term = env::var("TERM").ok();
    let colorterm = env::var("COLORTERM").ok();
    let env_srx_theme = env::var("SRX_THEME").ok().filter(|s| !s.is_empty());
    let user_raw = user_config_path().and_then(|p| fs::read_to_string(p).ok());
    let style_cfg = parse_style_config_layers(None, user_raw.as_deref(), None);

    let output_cap = detect_output_capability(no_color, term.as_deref(), colorterm.as_deref());
    let icon_mode = IconMode::resolve(ascii_icons, term.as_deref(), no_color, false);
    let resolved = ThemeResolver::resolve(ResolveInput {
        org_mdm_locked: style_cfg.org_mdm_locked.as_deref(),
        org_mdm_locked_cvd_safe: style_cfg.org_mdm_locked_cvd_safe,
        org_mdm_locked_auto_hc: style_cfg.org_mdm_locked_auto_hc,
        auto_hc: style_cfg.auto_hc,
        cli_theme,
        env_srx_theme: env_srx_theme.as_deref(),
        user_global: style_cfg.user_global_theme.as_deref(),
        org_mdm_default: style_cfg.org_mdm_default.as_deref(),
        os_prefers_dark: Some(true),
        explicit_cvd_safe: cli_cvd_safe.or(style_cfg.user_cvd_safe),
        ..ResolveInput::default()
    });
    (resolved, output_cap, icon_mode)
}

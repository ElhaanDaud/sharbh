//! Theme projection helpers mapping `srx-icons::theme` onto Ratatui styles.
//!
//! Enforces the 3-axis terminal capability ladder (`NoColor` > `TrueColor` > `Ansi256` > `Ansi16`)
//! and guarantees zero chromatic overrides under `NO_COLOR` or `TERM=dumb`.

use ratatui::style::{Color, Modifier, Style};
use srx_icons::IconMode;
use srx_icons::theme::{
    AnsiColor, AnsiTokens, OutputCapability, ResolveInput, ResolvedTheme, Rgba8, ThemeResolver,
    ThemeSpec, detect_output_capability,
};
use std::env;

/// Converts a projected [`AnsiColor`] to a Ratatui [`Color`].
pub const fn ansi_to_ratatui(color: AnsiColor) -> Color {
    match color {
        AnsiColor::Reset => Color::Reset,
        AnsiColor::Index16(n) | AnsiColor::Index256(n) => Color::Indexed(n),
        AnsiColor::TrueColor(c) => Color::Rgb(c.r, c.g, c.b),
    }
}

/// Projects a semantic role onto the active [`OutputCapability`] and converts it to Ratatui [`Color`].
pub const fn project_color(
    role_idx: i8,
    rgb: Rgba8,
    idx256: u8,
    cap: OutputCapability,
) -> Color {
    ansi_to_ratatui(AnsiTokens::project_role(role_idx, rgb, idx256, cap))
}

/// Looks up the precomputed ANSI-256 index for a signed ANSI-16 role index.
pub const fn idx256_for_role(spec: &ThemeSpec, role_idx: i8) -> u8 {
    if role_idx >= 0 && (role_idx as usize) < spec.ansi.palette256_indices.len() {
        spec.ansi.palette256_indices[role_idx as usize]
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
        let role = spec.ansi.role_warn;
        Style::default()
            .fg(project_color(
                role,
                spec.safety.cedar.border(),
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
            (spec.ansi.role_fail, spec.safety.cedar_non_reversible)
        } else {
            (spec.ansi.role_pass, spec.safety.cedar_allow)
        };
        Style::default()
            .fg(project_color(role, rgb, idx256_for_role(spec, role), cap))
            .add_modifier(Modifier::BOLD)
    }
}

/// Resolves theme, terminal output capability, and icon mode from CLI flags and environment.
pub fn detect_runtime_theme(
    cli_theme: Option<&str>,
    cli_cvd_safe: Option<bool>,
    ascii_icons: bool,
) -> (ResolvedTheme, OutputCapability, IconMode) {
    let no_color = env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    let term = env::var("TERM").ok();
    let colorterm = env::var("COLORTERM").ok();
    let env_srx_theme = env::var("SRX_THEME").ok().filter(|s| !s.is_empty());

    let output_cap = detect_output_capability(no_color, term.as_deref(), colorterm.as_deref());
    let icon_mode = IconMode::resolve(ascii_icons, term.as_deref(), no_color, false);
    let resolved = ThemeResolver::resolve(ResolveInput {
        org_mdm_locked: None,
        os_high_contrast: false,
        auto_hc: true,
        cli_theme,
        env_srx_theme: env_srx_theme.as_deref(),
        user_global: None,
        org_mdm_default: None,
        os_prefers_dark: Some(true),
        explicit_cvd_safe: cli_cvd_safe,
    });
    (resolved, output_cap, icon_mode)
}

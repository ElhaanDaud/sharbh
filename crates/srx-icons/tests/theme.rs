//! Verification tests for `srx-icons::theme` static tables, 3-axis precedence, and ANSI helpers.

use srx_icons::ColorToken;
use srx_icons::theme::{
    AnsiColor, AnsiTokens, MOTION, OutputCapability, ResolveInput, Rgba8, THEMES,
    TOKENS_SCHEMA_SHA256, ThemeId, ThemeResolver, detect_output_capability, format_ansi_fg,
    format_safety_capsule_line, resolve_color_token, static_table_bytes,
};

#[test]
fn ver_surf_66_static_tables_fit_budget_and_schema_hash_is_valid() {
    let bytes = static_table_bytes();
    assert!(
        bytes < 20_480,
        "static theme tables exceeded 20 KiB budget: {bytes} bytes"
    );
    assert_eq!(TOKENS_SCHEMA_SHA256.len(), 64);
    assert!(TOKENS_SCHEMA_SHA256.bytes().all(|b| b.is_ascii_hexdigit()));
    assert_eq!(MOTION.reduced_motion_ms, 0);
    const { assert!(MOTION.max_flash_hz <= 3) };

    for (idx, pair) in THEMES.iter().enumerate() {
        assert_eq!(pair[0].id.index(), idx);
        assert_eq!(pair[1].id.index(), idx);
        assert!(!pair[0].cvd_safe);
        assert!(pair[1].cvd_safe);
        assert!(pair[0].safety.cedar.scrim_min_alpha() >= 140);
        assert!(pair[0].safety.cedar.outer_halo_px() >= 2);
    }
}

#[test]
fn ver_surf_65_three_axis_precedence_and_aliases() {
    let base = ResolveInput {
        org_mdm_locked: None,
        os_high_contrast: false,
        auto_hc: true,
        cli_theme: None,
        env_srx_theme: None,
        user_global: None,
        org_mdm_default: None,
        os_prefers_dark: Some(true),
        explicit_cvd_safe: None,
    };

    // OrgMdm locked overrides OS HC, CLI, env, and UserGlobal.
    let locked = ThemeResolver::resolve(ResolveInput {
        org_mdm_locked: Some("parchment"),
        os_high_contrast: true,
        cli_theme: Some("oled"),
        env_srx_theme: Some("twilight"),
        user_global: Some("light"),
        ..base
    });
    assert_eq!(locked.selection.id, ThemeId::Parchment);
    assert_eq!(locked.capsule_variant, ThemeId::Light);

    // OS High Contrast overrides OLED to HcDark when auto_hc = true.
    let hc_on = ThemeResolver::resolve(ResolveInput {
        os_high_contrast: true,
        auto_hc: true,
        user_global: Some("oled"),
        ..base
    });
    assert_eq!(hc_on.selection.id, ThemeId::HcDark);
    assert_eq!(hc_on.capsule_variant, ThemeId::HcDark);

    // auto_hc = false keeps user choice.
    let hc_off = ThemeResolver::resolve(ResolveInput {
        os_high_contrast: true,
        auto_hc: false,
        user_global: Some("oled"),
        ..base
    });
    assert_eq!(hc_off.selection.id, ThemeId::Oled);
    assert_eq!(hc_off.capsule_variant, ThemeId::Dark);

    // CLI > Env > UserGlobal > OrgMdm default > OS Light/Dark.
    let cli_wins = ThemeResolver::resolve(ResolveInput {
        cli_theme: Some("twilight"),
        env_srx_theme: Some("light"),
        user_global: Some("parchment"),
        org_mdm_default: Some("oled"),
        ..base
    });
    assert_eq!(cli_wins.selection.id, ThemeId::Twilight);

    let env_wins = ThemeResolver::resolve(ResolveInput {
        env_srx_theme: Some("light"),
        user_global: Some("parchment"),
        org_mdm_default: Some("oled"),
        ..base
    });
    assert_eq!(env_wins.selection.id, ThemeId::Light);

    let os_light = ThemeResolver::resolve(ResolveInput {
        os_prefers_dark: Some(false),
        ..base
    });
    assert_eq!(os_light.selection.id, ThemeId::Light);

    // cvd-safe preset resolves system + cvd_safe = true; explicit false overrides.
    let preset = ThemeResolver::resolve(ResolveInput {
        user_global: Some("cvd-safe"),
        os_prefers_dark: Some(false),
        ..base
    });
    assert_eq!(preset.selection.id, ThemeId::Light);
    assert!(preset.selection.cvd_safe);

    let preset_override = ThemeResolver::resolve(ResolveInput {
        user_global: Some("cvd-safe"),
        explicit_cvd_safe: Some(false),
        ..base
    });
    assert!(!preset_override.selection.cvd_safe);

    // Deprecated aliases resolve canonical HC themes with flag.
    let dep_dark = ThemeResolver::resolve(ResolveInput {
        user_global: Some("high-contrast-dark"),
        ..base
    });
    assert_eq!(dep_dark.selection.id, ThemeId::HcDark);
    assert!(dep_dark.deprecated_alias);

    let dep_light = ThemeResolver::resolve(ResolveInput {
        user_global: Some("high-contrast-light"),
        ..base
    });
    assert_eq!(dep_light.selection.id, ThemeId::HcLight);
    assert!(dep_light.deprecated_alias);

    // Unknown slug falls back safely with reason.
    let unknown = ThemeResolver::resolve(ResolveInput {
        user_global: Some("ocean"),
        os_prefers_dark: Some(false),
        ..base
    });
    assert_eq!(unknown.selection.id, ThemeId::Light);
    assert_eq!(unknown.fallback_reason, Some("unknown_theme_slug"));
}

#[test]
fn syntax_roles_color_token_projection_and_terminal_capability_ladder() {
    let dark = THEMES[ThemeId::Dark.index()][0];
    assert_eq!(dark.syntax.resolve_capture("keyword"), dark.syntax.keyword);
    assert_eq!(
        dark.syntax.resolve_capture("keyword.return"),
        dark.syntax.keyword
    );
    assert_eq!(
        dark.syntax.resolve_capture("unknown.nested"),
        dark.syntax.variable
    );

    for &token in ColorToken::ALL {
        let rgb = resolve_color_token(token, dark);
        assert_eq!(rgb.a, 255);
    }

    assert_eq!(
        detect_output_capability(true, Some("xterm-256color"), Some("truecolor")),
        OutputCapability::NoColor
    );
    assert_eq!(
        detect_output_capability(false, Some("dumb"), Some("truecolor")),
        OutputCapability::NoColor
    );
    assert_eq!(
        detect_output_capability(false, Some("xterm-256color"), Some("truecolor")),
        OutputCapability::TrueColor
    );
    assert_eq!(
        detect_output_capability(false, Some("xterm-256color"), None),
        OutputCapability::Ansi256
    );
    assert_eq!(
        detect_output_capability(false, Some("vt100"), None),
        OutputCapability::Ansi16
    );

    let fail_rgb = dark.chrome.status_fail;
    let c_no = AnsiTokens::project_role(
        dark.ansi.role_fail,
        fail_rgb,
        203,
        OutputCapability::NoColor,
    );
    let line_no = format_safety_capsule_line(
        "NON-REVERSIBLE",
        "!",
        "Blocked",
        c_no,
        OutputCapability::NoColor,
    );
    assert!(!line_no.contains('\x1b'));
    assert!(line_no.contains("[NON-REVERSIBLE]"));

    let c_tc = AnsiTokens::project_role(
        dark.ansi.role_fail,
        fail_rgb,
        203,
        OutputCapability::TrueColor,
    );
    let line_tc = format_safety_capsule_line(
        "TAINTED",
        "!",
        "Untrusted",
        c_tc,
        OutputCapability::TrueColor,
    );
    assert!(line_tc.contains("\x1b[38;2;"));
    assert!(line_tc.contains("[TAINTED]"));

    assert_eq!(format_ansi_fg(AnsiColor::Index16(1)), "\x1b[31m");
    assert_eq!(format_ansi_fg(AnsiColor::Index256(203)), "\x1b[38;5;203m");
    assert_eq!(
        format_ansi_fg(AnsiColor::TrueColor(Rgba8::rgb(10, 20, 30))),
        "\x1b[38;2;10;20;30m"
    );
    assert_eq!(format_ansi_fg(AnsiColor::Reset), "");
}

#[test]
fn icons_hardening_capsule_escape_sanitization_and_dumb_term() {
    assert_eq!(
        detect_output_capability(false, Some("DUMB"), Some("truecolor")),
        OutputCapability::NoColor
    );
    assert_eq!(
        detect_output_capability(false, Some(" dumb "), Some("truecolor")),
        OutputCapability::NoColor
    );

    let line_no = format_safety_capsule_line(
        "TAINT\x1b[31mED\n",
        "!\r",
        "msg\x1b[32mgreen\x07\nspoof",
        AnsiColor::Reset,
        OutputCapability::NoColor,
    );
    assert_eq!(line_no, "[TAINTED] ! msggreenspoof");
    assert!(!line_no.contains('\x1b'));
    assert!(!line_no.chars().any(char::is_control));

    let line_tc = format_safety_capsule_line(
        "WARN\x1b[2J",
        "!\n",
        "body\r\n\x1b[31mred",
        AnsiColor::TrueColor(Rgba8::rgb(255, 0, 0)),
        OutputCapability::TrueColor,
    );
    assert_eq!(line_tc, "\x1b[1m\x1b[38;2;255;0;0m[WARN] !\x1b[0m bodyred");
}

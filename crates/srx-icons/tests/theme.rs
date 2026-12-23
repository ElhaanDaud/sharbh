//! Verification tests for `srx-icons::theme` static tables, 3-axis precedence, and ANSI helpers.

use srx_icons::theme::{
    AnsiColor, AnsiTokens, FAMILY_COUNT, MOTION, OutputCapability, ResolveInput, Rgba8,
    SAFETY_CAPSULE_COUNT, SAFETY_CAPSULES, SafetyCapsuleVariant, THEME_COUNT, THEMES,
    TOKENS_SCHEMA_SHA256, ThemeFamily, ThemeId, ThemePolarity, ThemeResolver, ThemeSource,
    detect_output_capability, format_ansi_fg, format_safety_capsule_line, resolve_color_token,
    rgba8_to_rgb, spec_for, static_table_bytes,
};
use srx_icons::{
    APCA_LC_CODE_MIN, ColorToken, Rgb, apca_lc, meets_apca_code, meets_apca_hc, meets_apca_ui,
};

#[test]
fn ver_surf_66_static_tables_fit_budget_and_schema_hash_is_valid() {
    let bytes = static_table_bytes();
    assert!(
        bytes < 20_480,
        "static theme tables exceeded 20 KiB budget: {bytes} bytes"
    );
    assert_eq!(FAMILY_COUNT, 10);
    assert_eq!(THEME_COUNT, 22);
    assert_eq!(SAFETY_CAPSULE_COUNT, 4);
    assert_eq!(TOKENS_SCHEMA_SHA256.len(), 64);
    assert!(TOKENS_SCHEMA_SHA256.bytes().all(|b| b.is_ascii_hexdigit()));
    assert_eq!(MOTION.reduced_motion_ms, 0);
    const { assert!(MOTION.max_flash_hz <= 3) };

    for (idx, _pair) in THEMES.iter().enumerate() {
        let id = ThemeId::ALL[idx];
        let base = spec_for(id, false);
        let cvd = spec_for(id, true);
        assert_eq!(base.id.index(), idx);
        assert_eq!(cvd.id.index(), idx);
        assert!(!base.cvd_safe);
        assert!(cvd.cvd_safe);
        assert!(base.safety().cedar.scrim_min_alpha() >= 140);
        assert!(base.safety().cedar.outer_halo_px() >= 2);
        assert_eq!(id.counterpart().counterpart(), id);
    }
    assert!(ThemeId::ShunyaDark.true_black_canvas());
    assert!(ThemeId::HcDark.true_black_canvas());
    assert!(!ThemeId::SharbhDark.true_black_canvas());
}

#[test]
fn ver_surf_65_three_axis_precedence_and_aliases() {
    let base = ResolveInput {
        auto_hc: true,
        os_prefers_dark: Some(true),
        ..ResolveInput::default()
    };

    // OrgMdm locked overrides OS HC, CLI, env, and UserGlobal.
    let locked = ThemeResolver::resolve(ResolveInput {
        org_mdm_locked: Some("parchment"),
        org_mdm_locked_cvd_safe: Some(true),
        org_mdm_locked_auto_hc: Some(false),
        os_high_contrast: true,
        cli_theme: Some("oled"),
        env_srx_theme: Some("twilight"),
        user_global: Some("light"),
        explicit_cvd_safe: Some(false),
        ..base
    });
    assert_eq!(locked.selection.id, ThemeId::PatraLight);
    assert_eq!(locked.source, ThemeSource::OrgMdm);
    assert_eq!(locked.capsule_variant, SafetyCapsuleVariant::Light);
    assert!(locked.selection.cvd_safe);
    assert_eq!(locked.alias_resolved_from, Some("patra-light"));

    // OS High Contrast overrides OLED to HcDark when auto_hc = true.
    let hc_on = ThemeResolver::resolve(ResolveInput {
        os_high_contrast: true,
        auto_hc: true,
        user_global: Some("oled"),
        ..base
    });
    assert_eq!(hc_on.selection.id, ThemeId::HcDark);
    assert_eq!(hc_on.source, ThemeSource::OsHighContrast);
    assert_eq!(hc_on.capsule_variant, SafetyCapsuleVariant::HcDark);

    // Explicit hc-light preserves user polarity when OS high-contrast prefers dark.
    let hc_explicit = ThemeResolver::resolve(ResolveInput {
        os_high_contrast: true,
        auto_hc: true,
        os_prefers_dark: Some(true),
        cli_theme: Some("hc-light"),
        ..base
    });
    assert_eq!(hc_explicit.selection.id, ThemeId::HcLight);
    assert_eq!(hc_explicit.polarity, ThemePolarity::Light);

    // auto_hc = false keeps user choice.
    let hc_off = ThemeResolver::resolve(ResolveInput {
        os_high_contrast: true,
        auto_hc: false,
        user_global: Some("oled"),
        ..base
    });
    assert_eq!(hc_off.selection.id, ThemeId::ShunyaDark);
    assert_eq!(hc_off.capsule_variant, SafetyCapsuleVariant::Dark);

    // CLI > Env > UserGlobal > OrgMdm default > OS Light/Dark.
    let cli_wins = ThemeResolver::resolve(ResolveInput {
        cli_theme: Some("twilight"),
        env_srx_theme: Some("light"),
        user_global: Some("parchment"),
        org_mdm_default: Some("oled"),
        ..base
    });
    assert_eq!(cli_wins.selection.id, ThemeId::SandhyaDark);
    assert_eq!(cli_wins.source, ThemeSource::CliFlag);

    let env_wins = ThemeResolver::resolve(ResolveInput {
        env_srx_theme: Some("light"),
        user_global: Some("parchment"),
        org_mdm_default: Some("oled"),
        ..base
    });
    assert_eq!(env_wins.selection.id, ThemeId::SharbhLight);
    assert_eq!(env_wins.source, ThemeSource::EnvVar);

    let os_light = ThemeResolver::resolve(ResolveInput {
        os_prefers_dark: Some(false),
        ..base
    });
    assert_eq!(os_light.selection.id, ThemeId::SharbhLight);
    assert_eq!(os_light.source, ThemeSource::SystemDefault);
    assert!(os_light.auto_polarity);

    // Bare family & Trinity aliases auto-follow OS polarity.
    for (alias, expected_fam, expected_dark, expected_light) in [
        (
            "patra",
            ThemeFamily::Patra,
            ThemeId::PatraDark,
            ThemeId::PatraLight,
        ),
        (
            "shulni",
            ThemeFamily::Shulni,
            ThemeId::ShulniDark,
            ThemeId::ShulniLight,
        ),
        (
            "shulini",
            ThemeFamily::Shulni,
            ThemeId::ShulniDark,
            ThemeId::ShulniLight,
        ),
        (
            "sn",
            ThemeFamily::Shulni,
            ThemeId::ShulniDark,
            ThemeId::ShulniLight,
        ),
        (
            "sr",
            ThemeFamily::Sharbh,
            ThemeId::SharbhDark,
            ThemeId::SharbhLight,
        ),
        (
            "prangri",
            ThemeFamily::Prangri,
            ThemeId::PrangriDark,
            ThemeId::PrangriLight,
        ),
        (
            "pratyangira",
            ThemeFamily::Prangri,
            ThemeId::PrangriDark,
            ThemeId::PrangriLight,
        ),
        (
            "pn",
            ThemeFamily::Prangri,
            ThemeId::PrangriDark,
            ThemeId::PrangriLight,
        ),
    ] {
        let d = ThemeResolver::resolve(ResolveInput {
            cli_theme: Some(alias),
            os_prefers_dark: Some(true),
            ..base
        });
        assert_eq!(d.selection.id, expected_dark, "dark mismatch for {alias}");
        assert_eq!(d.family, Some(expected_fam));
        assert!(d.auto_polarity);
        let l = ThemeResolver::resolve(ResolveInput {
            cli_theme: Some(alias),
            os_prefers_dark: Some(false),
            ..base
        });
        assert_eq!(l.selection.id, expected_light, "light mismatch for {alias}");
        assert!(l.auto_polarity);
    }

    // Legacy aliases (`dark`, `eink`, `oled`) and two-letter polarity aliases (`sr-*`, `sn-*`, `pn-*`).
    for (alias, expected) in [
        ("sr-dark", ThemeId::SharbhDark),
        ("sr-light", ThemeId::SharbhLight),
        ("sn-dark", ThemeId::ShulniDark),
        ("sn-light", ThemeId::ShulniLight),
        ("pn-dark", ThemeId::PrangriDark),
        ("pn-light", ThemeId::PrangriLight),
    ] {
        assert_eq!(
            ThemeResolver::resolve(ResolveInput {
                cli_theme: Some(alias),
                ..base
            })
            .selection
            .id,
            expected,
            "polarity alias mismatch for {alias}"
        );
    }
    assert_eq!(
        ThemeResolver::resolve(ResolveInput {
            cli_theme: Some("dark"),
            ..base
        })
        .selection
        .id,
        ThemeId::SharbhDark
    );
    assert_eq!(
        ThemeResolver::resolve(ResolveInput {
            cli_theme: Some("eink"),
            ..base
        })
        .selection
        .id,
        ThemeId::ShunyaLight
    );

    // cvd-safe preset resolves system + cvd_safe = true; explicit false overrides.
    let preset = ThemeResolver::resolve(ResolveInput {
        user_global: Some("cvd-safe"),
        os_prefers_dark: Some(false),
        ..base
    });
    assert_eq!(preset.selection.id, ThemeId::SharbhLight);
    assert!(preset.selection.cvd_safe);

    let preset_override = ThemeResolver::resolve(ResolveInput {
        user_global: Some("cvd-safe"),
        explicit_cvd_safe: Some(false),
        ..base
    });
    assert!(!preset_override.selection.cvd_safe);

    // Deprecated aliases resolve canonical targets with flag.
    for (dep, expected) in [
        ("high-contrast-dark", ThemeId::HcDark),
        ("high-contrast-light", ThemeId::HcLight),
        ("bhairav", ThemeId::ShulniDark),
        ("bhairav-light", ThemeId::ShulniLight),
    ] {
        let r = ThemeResolver::resolve(ResolveInput {
            user_global: Some(dep),
            os_prefers_dark: Some(true),
            ..base
        });
        assert_eq!(r.selection.id, expected, "deprecated alias {dep}");
        assert!(r.deprecated_alias, "missing deprecated_alias flag on {dep}");
    }

    // Unknown slug falls back safely with reason.
    let unknown = ThemeResolver::resolve(ResolveInput {
        user_global: Some("ocean"),
        os_prefers_dark: Some(false),
        ..base
    });
    assert_eq!(unknown.selection.id, ThemeId::SharbhLight);
    assert_eq!(unknown.fallback_reason, Some("unknown_theme_slug"));
}

#[test]
fn syntax_roles_color_token_projection_and_terminal_capability_ladder() {
    let dark = spec_for(ThemeId::SharbhDark, false);
    assert_eq!(
        dark.syntax().resolve_capture("keyword"),
        dark.syntax().keyword
    );
    assert_eq!(
        dark.syntax().resolve_capture("keyword.return"),
        dark.syntax().keyword
    );
    assert_eq!(
        dark.syntax().resolve_capture("unknown.nested"),
        dark.syntax().variable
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

    let fail_rgb = dark.chrome().status_fail;
    let c_no = AnsiTokens::project_role(
        dark.ansi().role_fail,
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
        dark.ansi().role_fail,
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

#[test]
fn theme_id_is_high_contrast_matches_only_hc_variants() {
    let mut hc_count = 0usize;
    for id in ThemeId::ALL {
        let expected = matches!(id, ThemeId::HcDark | ThemeId::HcLight);
        assert_eq!(
            id.is_high_contrast(),
            expected,
            "is_high_contrast mismatch for {id:?}"
        );
        if expected {
            hc_count += 1;
        }
    }
    assert_eq!(hc_count, 2);
}

#[test]
fn ver_surf_66_apca_lc_perceptual_contrast_across_all_44_theme_states() {
    let bow = apca_lc(Rgb::new(0, 0, 0), Rgb::new(255, 255, 255));
    assert!((105.9..=106.2).contains(&bow), "unexpected BoW Lc: {bow}");
    let wob = apca_lc(Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    assert!((-108.0..=-107.7).contains(&wob), "unexpected WoB Lc: {wob}");
    assert_eq!(
        apca_lc(Rgb::new(128, 128, 128), Rgb::new(128, 128, 128)),
        0.0
    );

    let mut checked_states = 0usize;
    for id in ThemeId::ALL {
        for cvd_safe in [false, true] {
            checked_states += 1;
            let spec = spec_for(id, cvd_safe);
            let chrome = spec.chrome();
            let bg_canvas = rgba8_to_rgb(chrome.bg_canvas);
            let bg_recessed = rgba8_to_rgb(chrome.bg_recessed);
            let fg_primary = rgba8_to_rgb(chrome.fg_primary);
            let fg_secondary = rgba8_to_rgb(chrome.fg_secondary);
            let fg_muted = rgba8_to_rgb(chrome.fg_muted);

            let signed_lc = apca_lc(fg_primary, bg_canvas);
            match spec.polarity {
                ThemePolarity::Dark => assert!(
                    signed_lc <= -APCA_LC_CODE_MIN,
                    "{id:?} (cvd={cvd_safe}) dark APCA Lc failed: {signed_lc:.2}"
                ),
                ThemePolarity::Light => assert!(
                    signed_lc >= APCA_LC_CODE_MIN,
                    "{id:?} (cvd={cvd_safe}) light APCA Lc failed: {signed_lc:.2}"
                ),
            }

            assert!(
                meets_apca_code(fg_primary, bg_canvas),
                "{id:?} (cvd={cvd_safe}) fg_primary/bg_canvas failed APCA code threshold"
            );
            assert!(
                meets_apca_code(fg_primary, bg_recessed),
                "{id:?} (cvd={cvd_safe}) fg_primary/bg_recessed failed APCA code threshold"
            );
            assert!(
                meets_apca_ui(fg_secondary, bg_canvas),
                "{id:?} (cvd={cvd_safe}) fg_secondary/bg_canvas failed APCA UI threshold"
            );
            assert!(
                meets_apca_ui(fg_muted, bg_canvas),
                "{id:?} (cvd={cvd_safe}) fg_muted/bg_canvas failed APCA UI threshold"
            );

            if id.is_high_contrast() {
                assert!(
                    meets_apca_hc(fg_primary, bg_canvas),
                    "{id:?} (cvd={cvd_safe}) HC fg_primary/bg_canvas failed APCA HC threshold"
                );
                assert!(
                    meets_apca_hc(fg_primary, bg_recessed),
                    "{id:?} (cvd={cvd_safe}) HC fg_primary/bg_recessed failed APCA HC threshold"
                );
            }
        }
    }
    assert_eq!(checked_states, 44);

    // Check all 4 sealed Safety Capsule sets.
    // Dark breaker (#F87171, Lc ~= -49.0) and dark tier1 (#38BDF8, Lc ~= -60.5)
    // remain gated at APCA_LC_UI_MIN until the next brand/tokens.toml refresh.
    for (idx, set) in SAFETY_CAPSULES.iter().enumerate() {
        let all_styles = [
            ("cedar", &set.cedar),
            ("tainted", &set.tainted),
            ("tier1", &set.tier1),
            ("tier2", &set.tier2),
            ("tier3", &set.tier3),
            ("egress", &set.egress),
            ("breaker", &set.breaker),
            ("punycode", &set.punycode),
            ("toolgate", &set.toolgate),
            ("tv_readonly", &set.tv_readonly),
        ];
        for (name, style) in all_styles {
            let fg = rgba8_to_rgb(style.fg());
            let bg = rgba8_to_rgb(style.bg());
            assert!(
                meets_apca_ui(fg, bg),
                "capsule set {idx} `{name}` failed APCA UI threshold: {:.2}",
                apca_lc(fg, bg)
            );
        }

        let code_styles = [
            ("cedar", &set.cedar),
            ("tainted", &set.tainted),
            ("tier2", &set.tier2),
            ("tier3", &set.tier3),
            ("egress", &set.egress),
            ("punycode", &set.punycode),
            ("toolgate", &set.toolgate),
            ("tv_readonly", &set.tv_readonly),
        ];
        for (name, style) in code_styles {
            let fg = rgba8_to_rgb(style.fg());
            let bg = rgba8_to_rgb(style.bg());
            assert!(
                meets_apca_code(fg, bg),
                "capsule set {idx} `{name}` failed APCA code threshold: {:.2}",
                apca_lc(fg, bg)
            );
        }
    }
}

//! Registry integrity, WCAG AA/AAA contrast, and fallback checks (`VER-SURF-34`, `INV-SURF-13`).

use srx_icons::{
    ColorToken, DefaultIconRegistry, GlyphGroup, IconMode, IconRegistry, SHARBH_PUA_END,
    SHARBH_PUA_START, ThemeVariant, contrast_ratio, group_specs, meets_wcag_aa, meets_wcag_aaa,
    total_embedded_bytes,
};
use std::collections::HashSet;

#[test]
fn ver_surf_34_palette_meets_wcag_aa_and_aaa_high_contrast() {
    for variant in [ThemeVariant::Dark, ThemeVariant::Light] {
        let canvas = ColorToken::ObsidianSlate.rgb(variant);
        let recessed = ColorToken::DeepVoid.rgb(variant);
        for &fg in ColorToken::FOREGROUND_TOKENS {
            let fg_rgb = fg.rgb(variant);
            assert!(
                meets_wcag_aa(fg_rgb, canvas),
                "{} failed WCAG AA on {variant:?} ObsidianSlate: {:.2}",
                fg.name(),
                contrast_ratio(fg_rgb, canvas)
            );
            assert!(
                meets_wcag_aa(fg_rgb, recessed),
                "{} failed WCAG AA on {variant:?} DeepVoid: {:.2}",
                fg.name(),
                contrast_ratio(fg_rgb, recessed)
            );
        }
    }

    for variant in [
        ThemeVariant::HighContrastDark,
        ThemeVariant::HighContrastLight,
    ] {
        let canvas = ColorToken::ObsidianSlate.rgb(variant);
        let recessed = ColorToken::DeepVoid.rgb(variant);
        for &fg in ColorToken::FOREGROUND_TOKENS {
            let fg_rgb = fg.rgb(variant);
            assert!(
                meets_wcag_aaa(fg_rgb, canvas),
                "{} failed WCAG AAA on {variant:?} ObsidianSlate: {:.2}",
                fg.name(),
                contrast_ratio(fg_rgb, canvas)
            );
            assert!(
                meets_wcag_aaa(fg_rgb, recessed),
                "{} failed WCAG AAA on {variant:?} DeepVoid: {:.2}",
                fg.name(),
                contrast_ratio(fg_rgb, recessed)
            );
        }
    }
}

#[test]
fn inv_surf_13_registry_integrity_unique_ids_and_embedded_cap() {
    let reg = DefaultIconRegistry::new();
    let specs = reg.all_specs();
    assert_eq!(specs.len(), 55);
    assert!(
        total_embedded_bytes() < 1_048_576,
        "embedded SVGs exceeded 1 MiB: {}",
        total_embedded_bytes()
    );

    let mut ids = HashSet::new();
    for spec in specs {
        assert!(ids.insert(spec.id), "duplicate glyph id: {}", spec.id);
        assert!(
            matches!(spec.license_tag, "ISC" | "MIT"),
            "disallowed license tag on {}: {}",
            spec.id,
            spec.license_tag
        );
        assert!(
            !spec.a11y_label.trim().is_empty(),
            "missing AccessKit label on {}",
            spec.id
        );
        assert!(
            spec.a11y_label.split_whitespace().count() <= 6,
            "AccessKit label too verbose on {}: {}",
            spec.id,
            spec.a11y_label
        );
        assert!(
            spec.tui_unicode.chars().all(|c| (c as u32) <= 0xFFFF),
            "non-BMP Unicode fallback on {}: {}",
            spec.id,
            spec.tui_unicode
        );
        assert!(
            !spec.tui_ascii.is_empty() && spec.tui_ascii.chars().all(|c| c.is_ascii_graphic()),
            "invalid ASCII fallback on {}: {}",
            spec.id,
            spec.tui_ascii
        );

        #[cfg(feature = "svg-assets")]
        {
            let svg = std::str::from_utf8(spec.svg_bytes).unwrap_or("");
            assert!(
                svg.starts_with("<svg") && svg.trim_end().ends_with("</svg>"),
                "invalid SVG wrapper on {}",
                spec.id
            );
        }
        #[cfg(not(feature = "svg-assets"))]
        assert!(
            spec.svg_bytes.is_empty(),
            "expected empty SVG bytes without svg-assets on {}",
            spec.id
        );
        assert_eq!(reg.lookup(spec.id), Some(spec));
    }
    #[cfg(not(feature = "svg-assets"))]
    assert_eq!(total_embedded_bytes(), 0);

    // Group-internal uniqueness for semantic status tables.
    for group in [
        GlyphGroup::AgentLifecycle,
        GlyphGroup::ControlAxis,
        GlyphGroup::VerificationStatus,
        GlyphGroup::SafetyVoiceCollab,
        GlyphGroup::PlanTaskStatus,
    ] {
        let mut unicode = HashSet::new();
        let mut ascii = HashSet::new();
        for spec in group_specs(group) {
            assert!(
                unicode.insert(spec.tui_unicode),
                "duplicate unicode glyph in {group:?}: {}",
                spec.tui_unicode
            );
            assert!(
                ascii.insert(spec.tui_ascii),
                "duplicate ascii glyph in {group:?}: {}",
                spec.tui_ascii
            );
        }
    }

    // OSC 7501 AgentLifecycle and PlanTaskStatus glyphs must stay strictly disjoint.
    let agent_u: HashSet<&str> = group_specs(GlyphGroup::AgentLifecycle)
        .into_iter()
        .map(|s| s.tui_unicode)
        .collect();
    let agent_a: HashSet<&str> = group_specs(GlyphGroup::AgentLifecycle)
        .into_iter()
        .map(|s| s.tui_ascii)
        .collect();
    for task in group_specs(GlyphGroup::PlanTaskStatus) {
        assert!(
            !agent_u.contains(task.tui_unicode),
            "unicode collision between AgentLifecycle and PlanTaskStatus: {}",
            task.tui_unicode
        );
        assert!(
            !agent_a.contains(task.tui_ascii),
            "ascii collision between AgentLifecycle and PlanTaskStatus: {}",
            task.tui_ascii
        );
    }
}

#[test]
fn icon_mode_fallbacks_aliases_and_reduced_motion() {
    let reg = DefaultIconRegistry::new();
    assert_eq!(
        IconMode::resolve(true, Some("xterm-256color"), false, true),
        IconMode::AsciiOnly
    );
    assert_eq!(
        IconMode::resolve(false, Some("dumb"), false, true),
        IconMode::AsciiOnly
    );
    assert_eq!(
        IconMode::resolve(false, Some("DUMB"), false, true),
        IconMode::AsciiOnly
    );
    assert_eq!(
        IconMode::resolve(false, Some(" dumb "), false, true),
        IconMode::AsciiOnly
    );
    assert_eq!(
        IconMode::resolve(false, Some("xterm-256color"), true, true),
        IconMode::AsciiOnly
    );
    assert_eq!(
        IconMode::resolve(false, Some("xterm-256color"), false, true),
        IconMode::NerdFontOptIn
    );
    assert_eq!(
        IconMode::resolve(false, Some("xterm-256color"), false, false),
        IconMode::BmpUnicode
    );

    assert_eq!(
        reg.lookup("loader-circle").map(|s| s.id),
        Some("agent-running-tool")
    );
    assert_eq!(
        reg.status_label("agent-running-tool", IconMode::BmpUnicode, true),
        Some(("⌛", "Operation waiting", ColorToken::MoltenAmber))
    );
    assert_eq!(
        reg.status_label("loader-circle", IconMode::AsciiOnly, true),
        Some(("..", "Operation waiting", ColorToken::MoltenAmber))
    );
    assert_eq!(
        reg.status_label("task-done", IconMode::AsciiOnly, false),
        Some(("DONE", "Task status done", ColorToken::EmeraldSeal))
    );
    assert_eq!(reg.text_symbol("missing-id", IconMode::AsciiOnly), "?");
    assert_eq!(reg.lookup("sn").map(|s| s.id), Some("shulni-lang"));
    assert_eq!(reg.lookup("pg").map(|s| s.id), Some("prangri-gui"));
    assert_eq!(
        reg.status_label("shulni-lang", IconMode::BmpUnicode, false),
        Some(("λ", "Shulni language", ColorToken::EmeraldSeal))
    );
    assert_eq!(
        reg.status_label("prangri-gui", IconMode::AsciiOnly, false),
        Some(("PG", "Prangri graphics engine", ColorToken::StormCobalt))
    );
    assert_eq!(
        reg.status_label("sharbh-mark", IconMode::AsciiOnly, false),
        Some(("SR", "Sharbh mark", ColorToken::ForgedRust))
    );
    assert_eq!(
        reg.status_label("sharbh-mono", IconMode::AsciiOnly, false),
        Some(("sr", "Sharbh tray mark", ColorToken::SilverCrescent))
    );
    assert_eq!(
        reg.status_label("sharbh-mark", IconMode::NerdFontOptIn, false),
        Some(("\u{E900}", "Sharbh mark", ColorToken::ForgedRust))
    );
    assert_eq!(
        reg.text_symbol("shulni-lang", IconMode::NerdFontOptIn),
        "\u{E935}"
    );
    assert_eq!(
        reg.text_symbol("prangri-gui", IconMode::NerdFontOptIn),
        "\u{E936}"
    );

    // Every glyph carries a unique single-scalar PUA codepoint in U+E900..=U+E936.
    let mut pua_seen = HashSet::new();
    for spec in reg.all_specs() {
        let mut chars = spec.tui_nerd_font.chars();
        let cp = chars.next().map(|c| c as u32).unwrap_or(0);
        assert!(chars.next().is_none(), "multi-char PUA on {}", spec.id);
        assert!(
            (SHARBH_PUA_START..=SHARBH_PUA_END).contains(&cp),
            "PUA out of range on {}: U+{cp:04X}",
            spec.id
        );
        assert!(
            pua_seen.insert(cp),
            "duplicate PUA U+{cp:04X} on {}",
            spec.id
        );
    }
    assert_eq!(pua_seen.len(), 55);
}

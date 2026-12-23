//! Registry integrity, WCAG AA/AAA contrast, and fallback checks (`VER-SURF-34`, `INV-SURF-13`).

use srx_icons::{
    ColorToken, DefaultIconRegistry, FILE_ICON_SPECS, FileIcon, GlyphGroup, IconId, IconMode,
    IconRegistry, IconStyle, MAX_FILE_ICON_PATH_BYTES, NERD_V3_COMPAT_VECTORS, OpticalSize,
    ResolvedFileIcon, SHARBH_PUA_END, SHARBH_PUA_START, TRINITY_VECTORS, ThemeVariant, TrinityIcon,
    UI_ICON_SPECS, UiIcon, contrast_ratio, group_specs, is_bidi_control, lookup_any_vector,
    meets_wcag_aa, meets_wcag_aaa, render_svg_sprite, resolve_file_icon, resolve_file_tint,
    tessellate_icon, total_embedded_bytes, total_file_vector_bytes, total_trinity_vector_bytes,
    total_ui_vector_bytes, unique_nerd_vector_bytes, validate_bytecode, validate_repo_icon,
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
            matches!(spec.license_tag, "Apache-2.0" | "ISC" | "MIT"),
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
    assert_eq!(reg.lookup("pn").map(|s| s.id), Some("prangri-gui"));
    assert_eq!(
        reg.status_label("shulni-lang", IconMode::BmpUnicode, false),
        Some(("λ", "Shulni language", ColorToken::EmeraldSeal))
    );
    assert_eq!(
        reg.status_label("prangri-gui", IconMode::AsciiOnly, false),
        Some(("PN", "Prangri graphics engine", ColorToken::StormCobalt))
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

#[test]
fn vector_ir_parity_validation_and_optical_svg_rendering() {
    let reg = DefaultIconRegistry::new();
    let specs = reg.all_specs();
    assert_eq!(TRINITY_VECTORS.len(), 55);
    assert_eq!(specs.len(), TRINITY_VECTORS.len());
    assert!(
        total_trinity_vector_bytes() < 8_192,
        "packed IR exceeded 8 KiB budget: {}",
        total_trinity_vector_bytes()
    );

    for (idx, spec) in specs.iter().enumerate() {
        let (cp, id, vec_bytes) = TRINITY_VECTORS[idx];
        assert_eq!(cp, SHARBH_PUA_START + idx as u32);
        assert_eq!(spec.id, id);
        assert_eq!(spec.vector, vec_bytes);
        assert_eq!(
            spec.tui_nerd_font.chars().next().map(|c| c as u32),
            Some(cp)
        );
        let cmd_count = validate_bytecode(spec.vector)
            .unwrap_or_else(|e| panic!("IR validation failed for {id}: {e}"));
        assert!(cmd_count >= 1, "expected >= 1 IR command for {id}");

        for size in OpticalSize::ALL {
            for style in [IconStyle::Outline, IconStyle::Filled] {
                let svg = spec.render_svg(size, style);
                assert!(
                    svg.starts_with("<svg") && svg.ends_with("</svg>"),
                    "invalid rendered SVG wrapper for {id} {size:?} {style:?}"
                );
                let expected_sw = match size {
                    OpticalSize::Size16 => r#"stroke-width="1.875""#,
                    OpticalSize::Size20 => r#"stroke-width="1.65""#,
                    OpticalSize::Size24 => r#"stroke-width="1.5""#,
                    OpticalSize::Size48Tv => r#"stroke-width="1.25""#,
                };
                assert!(
                    svg.contains(expected_sw),
                    "missing {expected_sw} for {id} {size:?}: {svg}"
                );
                let name = format!("{id}.svg");
                let res = validate_repo_icon(&name, svg.as_bytes());
                assert!(
                    res.is_ok(),
                    "rendered SVG rejected by validate_repo_icon for {name} {size:?} {style:?}: {res:?}"
                );
            }
        }
    }

    assert!(reg.lookup("task-todo").is_some_and(|s| {
        s.render_svg(OpticalSize::Size24, IconStyle::Outline)
            .contains("stroke-dasharray=\"3 3\"")
    }));
    assert!(reg.lookup("sharbh-checkpoint").is_some_and(|s| {
        s.render_svg(OpticalSize::Size24, IconStyle::Outline)
            .contains("rx=\"2\"")
    }));
    assert!(reg.lookup("context-tainted").is_some_and(|s| {
        s.render_svg(OpticalSize::Size24, IconStyle::Outline)
            .contains("fill=\"currentColor\" stroke=\"none\"")
    }));
    assert!(reg.lookup("verify-pass").is_some_and(|s| {
        !s.render_svg(OpticalSize::Size24, IconStyle::Filled)
            .contains("fill-opacity=\"0.22\"")
    }));
    assert!(reg.lookup("agent-idle").is_some_and(|s| {
        s.render_svg(OpticalSize::Size24, IconStyle::Filled)
            .contains("fill-opacity=\"0.22\"")
    }));
}

#[test]
fn is_bidi_control_is_publicly_exported() {
    assert!(is_bidi_control('\u{202E}'));
    assert!(is_bidi_control('\u{2066}'));
    assert!(is_bidi_control('\u{061C}'));
    assert!(!is_bidi_control('a'));
}

#[test]
fn phase2_ui_icons_nerd_vectors_sprite_and_tessellator() {
    assert_eq!(TrinityIcon::ALL.len(), 55);
    assert_eq!(UiIcon::ALL.len(), 158);
    assert_eq!(UI_ICON_SPECS.len(), 158);
    assert_eq!(NERD_V3_COMPAT_VECTORS.len(), 421);

    let reg = DefaultIconRegistry::new();
    let mut trinity_ids = HashSet::new();
    for (idx, &ti) in TrinityIcon::ALL.iter().enumerate() {
        assert_eq!(ti.index(), idx);
        assert_eq!(ti.pua(), SHARBH_PUA_START + idx as u32);
        assert_eq!(ti.id(), reg.all_specs()[idx].id);
        assert!(trinity_ids.insert(ti.id()));
    }

    let mut ui_ids = HashSet::new();
    for (idx, spec) in UI_ICON_SPECS.iter().enumerate() {
        assert_eq!(spec.icon, UiIcon::ALL[idx]);
        assert!(ui_ids.insert(spec.id), "duplicate UI icon id: {}", spec.id);
        assert!(
            !trinity_ids.contains(spec.id),
            "UI icon collides with Trinity id: {}",
            spec.id
        );
        assert_eq!(spec.license_tag, "Apache-2.0");
        assert!(!spec.a11y_label.trim().is_empty());
        assert!(
            spec.a11y_label.split_whitespace().count() <= 6,
            "a11y_label too long on {}: {}",
            spec.id,
            spec.a11y_label
        );
        assert!(
            !spec.a11y_label.contains('\''),
            "contraction in a11y_label on {}: {}",
            spec.id,
            spec.a11y_label
        );
        let lower_lbl = spec.a11y_label.to_ascii_lowercase();
        for banned in ["utilize", "leverage", "ensure"] {
            assert!(
                !lower_lbl.contains(banned),
                "forbidden verb `{banned}` in a11y_label on {}",
                spec.id
            );
        }
        assert!(spec.tui_unicode.chars().all(|c| (c as u32) <= 0xFFFF));
        assert!(!spec.tui_ascii.is_empty() && spec.tui_ascii.chars().all(|c| c.is_ascii_graphic()));

        let cmds = validate_bytecode(spec.vector)
            .unwrap_or_else(|e| panic!("UI IR invalid for {}: {e}", spec.id));
        assert!(cmds >= 1);
        let tess = tessellate_icon(spec.vector, OpticalSize::Size24, IconStyle::Filled);
        assert!(
            !tess.strokes.is_empty() || !tess.fills.is_empty(),
            "empty tessellation for UI icon {}",
            spec.id
        );
        let svg = spec.render_svg(OpticalSize::Size24, IconStyle::Outline);
        assert!(
            validate_repo_icon(&format!("{}.svg", spec.id), svg.as_bytes()).is_ok(),
            "UI SVG rejected for {}: {svg}",
            spec.id
        );
    }

    for &(cp, name, bytecode) in NERD_V3_COMPAT_VECTORS {
        let cmds = validate_bytecode(bytecode)
            .unwrap_or_else(|e| panic!("Nerd v3 IR invalid for U+{cp:04X} ({name}): {e}"));
        assert!(cmds >= 1);
        let tess = tessellate_icon(bytecode, OpticalSize::Size24, IconStyle::Outline);
        assert!(
            !tess.strokes.is_empty() || !tess.fills.is_empty(),
            "empty tessellation for Nerd v3 U+{cp:04X} ({name})"
        );
        let svg = srx_icons::render_svg(bytecode, OpticalSize::Size24, IconStyle::Outline);
        assert!(
            validate_repo_icon(&format!("{name}.svg"), svg.as_bytes()).is_ok(),
            "Nerd v3 SVG rejected for {name}: {svg}"
        );
    }

    assert!(total_ui_vector_bytes() < 16_384);
    assert!(unique_nerd_vector_bytes() < 32_768);
    assert!(lookup_any_vector("sharbh-mark").is_some());
    assert!(lookup_any_vector("git-branch").is_some());
    assert!(lookup_any_vector("dev_git").is_some());
    assert!(lookup_any_vector("does-not-exist").is_none());

    let id = IconId::Ui(UiIcon::GitBranch);
    assert_eq!(id.id(), "git-branch");
    assert!(
        !id.tessellate(OpticalSize::Size16, IconStyle::Outline)
            .strokes
            .is_empty()
    );

    // Combined 205-symbol SVG sprite sheet passes validate_repo_icon with zero style=/URLs.
    let mut owned_ids: Vec<(String, &'static [u8])> = Vec::with_capacity(205);
    for spec in reg.all_specs() {
        owned_ids.push((format!("srx-i-{}", spec.id), spec.vector));
    }
    for spec in UI_ICON_SPECS {
        owned_ids.push((format!("srx-i-{}", spec.id), spec.vector));
    }
    let pairs: Vec<(&str, &[u8])> = owned_ids.iter().map(|(s, b)| (s.as_str(), *b)).collect();
    let sprite = render_svg_sprite(&pairs, OpticalSize::Size24, IconStyle::Outline);
    assert!(sprite.contains(r#"id="srx-i-sharbh-mark""#));
    assert!(sprite.contains(r#"id="srx-i-git-branch""#));
    assert!(!sprite.contains("style="));
    assert!(
        validate_repo_icon("icons.svg", sprite.as_bytes()).is_ok(),
        "combined sprite rejected by validate_repo_icon (len={})",
        sprite.len()
    );
}

#[test]
fn phase3_file_icons_uniqueness_resolver_bidi_tinting_and_mobile_vd() {
    use srx_icons::theme::{ThemeId, spec_for};

    assert_eq!(FileIcon::ALL.len(), 100);
    assert_eq!(FILE_ICON_SPECS.len(), 100);

    let reg = DefaultIconRegistry::new();
    let mut all_ids = HashSet::new();
    for spec in reg.all_specs() {
        assert!(all_ids.insert(spec.id), "duplicate Trinity id: {}", spec.id);
    }
    for spec in UI_ICON_SPECS {
        assert!(all_ids.insert(spec.id), "collision with UI id: {}", spec.id);
    }

    let dark_syn = spec_for(ThemeId::SharbhDark, false).syntax();
    let light_syn = spec_for(ThemeId::SharbhLight, false).syntax();
    for (idx, spec) in FILE_ICON_SPECS.iter().enumerate() {
        assert_eq!(spec.icon, FileIcon::ALL[idx]);
        assert!(
            all_ids.insert(spec.id),
            "collision or duplicate File id: {}",
            spec.id
        );
        assert_eq!(spec.license_tag, "Apache-2.0");
        assert!(!spec.a11y_label.trim().is_empty());
        assert!(spec.a11y_label.split_whitespace().count() <= 6);
        assert!(!spec.a11y_label.contains('\''));
        let lower_lbl = spec.a11y_label.to_ascii_lowercase();
        for banned in ["utilize", "leverage", "ensure"] {
            assert!(!lower_lbl.contains(banned));
        }
        assert!(spec.tui_unicode.chars().all(|c| (c as u32) <= 0xFFFF));
        assert!(!spec.tui_ascii.is_empty() && spec.tui_ascii.chars().all(|c| c.is_ascii_graphic()));

        let cmds = validate_bytecode(spec.vector)
            .unwrap_or_else(|e| panic!("File IR invalid for {}: {e}", spec.id));
        assert!(cmds >= 1);
        let tess = spec.tessellate(OpticalSize::Size16, IconStyle::Outline);
        assert!(!tess.strokes.is_empty() || !tess.fills.is_empty());
        let svg = spec.render_svg(OpticalSize::Size16, IconStyle::Outline);
        assert!(
            validate_repo_icon(&format!("{}.svg", spec.id), svg.as_bytes()).is_ok(),
            "File SVG rejected for {}: {svg}",
            spec.id
        );
        let vd = spec.render_android_vd(OpticalSize::Size24, IconStyle::Outline);
        assert!(
            vd.starts_with("<vector")
                && vd.ends_with("</vector>")
                && vd.contains("android:pathData=\""),
            "invalid Android VectorDrawable for {}: {vd}",
            spec.id
        );
        assert_eq!(lookup_any_vector(spec.id), Some(spec.vector));
        let _ = resolve_file_tint(spec.tint, dark_syn);
        let _ = resolve_file_tint(spec.tint, light_syn);
    }
    assert_eq!(all_ids.len(), 313);
    assert!(total_file_vector_bytes() < 16_384);

    // BiDi / control-char / length-overflow fail-closed demotion (`INV-SURF-02`).
    assert_eq!(
        resolve_file_icon("evil\u{202E}sr.exe", false),
        ResolvedFileIcon {
            icon: FileIcon::Generic,
            suspicious_name: true
        }
    );
    assert_eq!(
        resolve_file_icon("readme\u{2066}.rs", false),
        ResolvedFileIcon {
            icon: FileIcon::Generic,
            suspicious_name: true
        }
    );
    assert_eq!(
        resolve_file_icon("src\u{202E}", true),
        ResolvedFileIcon {
            icon: FileIcon::Folder,
            suspicious_name: true
        }
    );
    assert_eq!(
        resolve_file_icon("a\0.rs", false),
        ResolvedFileIcon {
            icon: FileIcon::Generic,
            suspicious_name: true
        }
    );
    let overlong = "a".repeat(MAX_FILE_ICON_PATH_BYTES + 1) + ".rs";
    assert_eq!(
        resolve_file_icon(&overlong, false),
        ResolvedFileIcon {
            icon: FileIcon::Generic,
            suspicious_name: true
        }
    );

    // Precedence rules: secrets -> exact filenames -> CI workflows -> compound ext -> single ext -> dirs.
    let cases = [
        (".env", false, FileIcon::Env),
        (".env.local", false, FileIcon::Env),
        ("prod.pem", false, FileIcon::KeyFile),
        ("id_ed25519", false, FileIcon::KeyFile),
        ("tls.crt", false, FileIcon::Certificate),
        ("Cargo.toml", false, FileIcon::CargoToml),
        ("Cargo.lock", false, FileIcon::CargoLock),
        ("Dockerfile", false, FileIcon::Dockerfile),
        (".github/workflows/ci.yml", false, FileIcon::CiWorkflow),
        ("bundle.tar.gz", false, FileIcon::Archive),
        ("types.d.ts", false, FileIcon::TypeScriptDts),
        ("crates/srx-icons/src/lib.rs", false, FileIcon::Rust),
        ("shulni/src/main.sn", false, FileIcon::Shulni),
        ("app.test.ts", false, FileIcon::TypeScript),
        ("README.md", false, FileIcon::Readme),
        ("LICENSE", false, FileIcon::License),
        ("src", true, FileIcon::FolderSrc),
        ("tests", true, FileIcon::FolderTests),
        ("crates", true, FileIcon::FolderCrates),
        ("design", true, FileIcon::FolderDesign),
        ("dossiers", true, FileIcon::FolderDossiers),
        (".github", true, FileIcon::FolderGithub),
        (".ssh", true, FileIcon::FolderSecret),
        ("unknown-dir", true, FileIcon::Folder),
    ];
    for (path, is_dir, expected) in cases {
        let got = resolve_file_icon(path, is_dir);
        assert_eq!(
            got,
            ResolvedFileIcon {
                icon: expected,
                suspicious_name: false
            },
            "path={path} is_dir={is_dir}"
        );
    }

    let id = IconId::File(FileIcon::Rust);
    assert_eq!(id.id(), "file-rust");
    assert!(
        !id.tessellate(OpticalSize::Size16, IconStyle::Outline)
            .strokes
            .is_empty()
    );
}

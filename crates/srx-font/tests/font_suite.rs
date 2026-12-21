use srx_font::latin::{FontStyle, FontWeight, build_latin_and_symbols, build_notdef};
use srx_font::sfnt::{
    FontMetadata, build_ttf, parse_cmap_map, parse_sfnt_tables, read_u16, table_slice, verify_ttf,
};
use srx_font::{
    FONT_VARIANTS, GlyphMetricMode, MONO_ADVANCE, NERD_V3_COMPAT_SPECS, NORMAL_ICON_ADVANCE,
    SHARBH_PUA_END, SHARBH_PUA_SPECS, SHARBH_PUA_START, build_all_variants, build_devanagari,
    build_extended_scripts, parse_manifest_hashes, patch_ttf_pair, render_manifest_toml,
    render_specimen_html,
};
use std::collections::HashSet;

#[test]
fn pua_catalog_has_300_plus_unique_codepoints() {
    let mut seen = HashSet::new();
    for &(cp, name, _) in SHARBH_PUA_SPECS {
        assert!(seen.insert(cp), "duplicate Sharbh PUA U+{cp:04X} ({name})");
    }
    for &(cp, name, _) in NERD_V3_COMPAT_SPECS {
        assert!(seen.insert(cp), "duplicate compat PUA U+{cp:04X} ({name})");
    }
    assert!(
        seen.len() >= 260,
        "expected >= 260 unique PUA entries, got {}",
        seen.len()
    );
}

#[test]
fn builds_all_14_variants_deterministically_with_mit_metadata() {
    let run1 = build_all_variants().unwrap_or_else(|e| panic!("build 1 failed: {e}"));
    let run2 = build_all_variants().unwrap_or_else(|e| panic!("build 2 failed: {e}"));
    assert_eq!(run1.len(), 14);
    assert_eq!(FONT_VARIANTS.len(), 14);

    for (a, b) in run1.iter().zip(run2.iter()) {
        assert_eq!(a.spec.filename, b.spec.filename);
        assert_eq!(
            a.audit.sha256, b.audit.sha256,
            "non-deterministic build for {}",
            a.spec.filename
        );
        assert_eq!(a.bytes, b.bytes);
        assert!(a.audit.checksum_valid);
        assert_eq!(a.audit.upem, 2048);
        assert_eq!(a.audit.sharbh_pua_present, 55);
        assert!(a.audit.pua_total_present >= 300);
        assert!(a.audit.astral_pua_present >= 50);
        assert!(a.audit.powerline_present >= 35);
        assert!(a.audit.pomicons_present == 11);
        assert!(a.audit.weather_present >= 20);
        assert!(a.audit.font_logos_present >= 20);
        assert_eq!(a.audit.is_italic, a.spec.style.is_italic());
        assert_eq!(a.audit.has_kern, a.spec.include_kern);
        assert!(
            a.audit.has_hinting,
            "missing hinting tables on {}",
            a.spec.filename
        );
        for tag in ["gasp", "cvt ", "fpgm", "prep"] {
            assert!(
                a.audit.table_tags.iter().any(|t| t == tag),
                "missing table `{tag}` on {}",
                a.spec.filename
            );
        }
        if a.spec.include_latin {
            assert!(
                a.audit.latin_ext_present >= 120,
                "{}: latin_ext_present={}",
                a.spec.filename,
                a.audit.latin_ext_present
            );
            assert!(
                a.audit.greek_math_present >= 80,
                "{}: greek_math_present={}",
                a.spec.filename,
                a.audit.greek_math_present
            );
            assert!(
                a.audit.devanagari_present >= 85,
                "{}: devanagari_present={}",
                a.spec.filename,
                a.audit.devanagari_present
            );
        }
        assert!(
            a.audit
                .license_records
                .iter()
                .any(|(_, id, txt)| *id == 13 && txt == "MIT License"),
            "missing MIT License name[13] on {}",
            a.spec.filename
        );
        for (_, _, txt) in &a.audit.license_records {
            let up = txt.to_ascii_uppercase();
            assert!(!up.contains("OFL") && !up.contains("OPEN FONT LICENSE"));
        }
    }

    // Verify Italic post.italicAngle is negative (-11 << 16).
    let italic = run1
        .iter()
        .find(|v| v.spec.filename == "SharbhNerdFont-Italic.ttf")
        .unwrap_or_else(|| panic!("missing SharbhNerdFont-Italic.ttf"));
    let t = parse_sfnt_tables(&italic.bytes).unwrap_or_else(|e| panic!("tables: {e}"));
    let post = table_slice(&italic.bytes, &t, b"post").unwrap_or(&[]);
    let angle = i32::from_be_bytes([post[4], post[5], post[6], post[7]]);
    assert_eq!(angle, (-11i32) << 16);

    // Manifest round-trip parity.
    let manifest = render_manifest_toml(&run1);
    let parsed = parse_manifest_hashes(&manifest).unwrap_or_else(|e| panic!("manifest parse: {e}"));
    assert_eq!(parsed.len(), 14);
    for v in &run1 {
        assert_eq!(parsed.get(v.spec.filename), Some(&v.audit.sha256));
    }

    // Specimen HTML includes all 14 filenames and U+E900..=U+E936.
    let html = render_specimen_html(&run1);
    for v in &run1 {
        assert!(
            html.contains(v.spec.filename),
            "specimen missing {}",
            v.spec.filename
        );
    }
    assert!(html.contains("U+E900") && html.contains("U+E936"));
    assert!(html.contains("शरभ") && html.contains("Śarabheśvara"));

    // Verify zero duplicate codepoints across latin + extended scripts + devanagari.
    let mut seen_cp = HashSet::new();
    for g in build_latin_and_symbols(
        FontWeight::Regular,
        FontStyle::Upright,
        GlyphMetricMode::Proportional,
    ) {
        for cp in g.codepoints {
            assert!(seen_cp.insert(cp), "dup latin cp U+{cp:04X}");
        }
    }
    for g in build_extended_scripts(
        FontWeight::Regular,
        FontStyle::Upright,
        GlyphMetricMode::Proportional,
    ) {
        for cp in g.codepoints {
            assert!(seen_cp.insert(cp), "dup extended script cp U+{cp:04X}");
        }
    }
    for g in build_devanagari(
        FontWeight::Regular,
        FontStyle::Upright,
        GlyphMetricMode::Proportional,
    ) {
        for cp in g.codepoints {
            assert!(seen_cp.insert(cp), "dup devanagari cp U+{cp:04X}");
        }
    }
    for ch in [
        'श', 'र', 'भ', 'ॐ', '।', '॥', '०', '९', 'Ś', 'ā', 'ṇ', 'ṛ', 'Ω', 'λ', '∀', '≠', '≤', '≥',
        '€',
    ] {
        assert!(
            seen_cp.contains(&(ch as u32)),
            "missing expected char '{ch}' (U+{:04X})",
            ch as u32
        );
    }

    // Verify Strict Mono preserves exact MONO_ADVANCE for every cmap-mapped spacing glyph
    // (combining marks stay 0, and unmapped multi-cell GSUB ligatures are 2*1200 / 3*1200).
    let strict = run1
        .iter()
        .find(|v| v.spec.filename == "SharbhMonoNerdFontMono-Regular.ttf")
        .unwrap_or_else(|| panic!("missing strict mono"));
    assert_eq!(strict.audit.min_advance, MONO_ADVANCE);
    let st = parse_sfnt_tables(&strict.bytes).unwrap_or_else(|e| panic!("strict tables: {e}"));
    let sc = parse_cmap_map(table_slice(&strict.bytes, &st, b"cmap").unwrap_or(&[]))
        .unwrap_or_else(|e| panic!("strict cmap: {e}"));
    let sh = table_slice(&strict.bytes, &st, b"hmtx").unwrap_or(&[]);
    for (&cp, &gid) in &sc {
        let adv = read_u16(sh, (gid as usize) * 4).unwrap_or(0);
        assert!(
            adv == 0 || adv == MONO_ADVANCE,
            "strict mono cp U+{cp:04X} has unexpected advance {adv}"
        );
    }
}

#[test]
fn normal_proportional_and_mono_metrics_are_distinct_and_accurate() {
    let variants = build_all_variants().unwrap_or_else(|e| panic!("build failed: {e}"));

    let normal = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhNerdFont-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhNerdFont-Regular.ttf"));
    assert!(!normal.audit.is_fixed_pitch);
    assert!(!normal.audit.has_gsub);
    assert!(normal.audit.has_kern && normal.audit.kern_pair_count >= 40);
    let tables = parse_sfnt_tables(&normal.bytes).unwrap_or_else(|e| panic!("tables: {e}"));
    let cmap = parse_cmap_map(table_slice(&normal.bytes, &tables, b"cmap").unwrap_or(&[]))
        .unwrap_or_else(|e| panic!("cmap: {e}"));
    let hmtx = table_slice(&normal.bytes, &tables, b"hmtx").unwrap_or(&[]);
    let adv_of = |cp: u32| -> u16 {
        let gid = *cmap.get(&cp).unwrap_or(&0) as usize;
        read_u16(hmtx, gid * 4).unwrap_or(0)
    };
    let adv_i = adv_of(b'i' as u32);
    let adv_n = adv_of(b'n' as u32);
    let adv_w = adv_of(b'W' as u32);
    assert!(adv_i < adv_n && adv_n < adv_w);
    assert_eq!(adv_of(0xE900), NORMAL_ICON_ADVANCE);
    assert_eq!(adv_of(0xF1617), NORMAL_ICON_ADVANCE);
    assert_eq!(normal.audit.box_drawing_present, 128);

    let mono_normal_icons = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhMonoNerdFont-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhMonoNerdFont-Regular.ttf"));
    assert!(mono_normal_icons.audit.has_gsub);
    assert!(!mono_normal_icons.audit.has_kern);
    let t2 = parse_sfnt_tables(&mono_normal_icons.bytes).unwrap_or_else(|e| panic!("tables: {e}"));
    let c2 = parse_cmap_map(table_slice(&mono_normal_icons.bytes, &t2, b"cmap").unwrap_or(&[]))
        .unwrap_or_else(|e| panic!("cmap: {e}"));
    let h2 = table_slice(&mono_normal_icons.bytes, &t2, b"hmtx").unwrap_or(&[]);
    for cp in 0x20u32..=0x7Eu32 {
        let gid = *c2.get(&cp).unwrap_or(&0) as usize;
        assert_eq!(read_u16(h2, gid * 4).unwrap_or(0), MONO_ADVANCE);
    }

    let strict_mono = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhMonoNerdFontMono-BoldItalic.ttf")
        .unwrap_or_else(|| panic!("missing SharbhMonoNerdFontMono-BoldItalic.ttf"));
    assert!(strict_mono.audit.is_fixed_pitch);
    assert!(strict_mono.audit.is_italic);
    assert_eq!(strict_mono.audit.weight_class, 700);
    assert!(strict_mono.audit.has_gsub);
    let t3 = parse_sfnt_tables(&strict_mono.bytes).unwrap_or_else(|e| panic!("tables: {e}"));
    let c3 = parse_cmap_map(table_slice(&strict_mono.bytes, &t3, b"cmap").unwrap_or(&[]))
        .unwrap_or_else(|e| panic!("cmap: {e}"));
    let h3 = table_slice(&strict_mono.bytes, &t3, b"hmtx").unwrap_or(&[]);
    for cp in 0x20u32..=0x7Eu32 {
        let gid = *c3.get(&cp).unwrap_or(&0) as usize;
        assert_eq!(read_u16(h3, gid * 4).unwrap_or(0), MONO_ADVANCE);
    }
    for cp in SHARBH_PUA_START..=SHARBH_PUA_END {
        let gid = *c3.get(&cp).unwrap_or(&0) as usize;
        assert_eq!(read_u16(h3, gid * 4).unwrap_or(0), MONO_ADVANCE);
    }
}

#[test]
fn patcher_emits_normal_and_mono_pair_and_rejects_ofl() {
    let mut glyphs = vec![build_notdef(FontWeight::Regular)];
    glyphs.extend(build_latin_and_symbols(
        FontWeight::Regular,
        FontStyle::Upright,
        GlyphMetricMode::Mono,
    ));

    let bsd_meta = FontMetadata {
        family: "Go Mono Test".to_owned(),
        subfamily: "Regular".to_owned(),
        full_name: "Go Mono Test Regular".to_owned(),
        postscript_name: "GoMonoTest-Regular".to_owned(),
        unique_id: "1.0;TEST;GoMonoTest-Regular".to_owned(),
        version_str: "Version 1.0".to_owned(),
        weight_class: 400,
        is_italic: false,
        is_fixed_pitch: true,
        panose_proportion: 9,
        copyright: "Copyright (c) Bigelow & Holmes".to_owned(),
        manufacturer: "Bigelow & Holmes".to_owned(),
        designer: "Bigelow & Holmes".to_owned(),
        description: "Test BSD-3-Clause base font.".to_owned(),
        vendor_url: "https://go.dev".to_owned(),
        license_desc: "BSD-3-Clause".to_owned(),
        license_url: "https://opensource.org/license/bsd-3-clause".to_owned(),
    };
    let base_bsd =
        build_ttf(&bsd_meta, &glyphs, &[], &[]).unwrap_or_else(|e| panic!("base bsd: {e}"));
    let pair = patch_ttf_pair(&base_bsd, true).unwrap_or_else(|e| panic!("patch failed: {e}"));
    assert_eq!(pair.normal_filename, "GoMonoTestNerdFont-Regular.ttf");
    assert_eq!(pair.mono_filename, "GoMonoTestNerdFontMono-Regular.ttf");

    let n_audit = verify_ttf(&pair.normal_bytes, true).unwrap_or_else(|e| panic!("verify n: {e}"));
    let m_audit = verify_ttf(&pair.mono_bytes, true).unwrap_or_else(|e| panic!("verify m: {e}"));
    assert_eq!(n_audit.sharbh_pua_present, 55);
    assert_eq!(m_audit.sharbh_pua_present, 55);
    assert!(m_audit.pua_total_present >= 300);
    assert!(m_audit.is_fixed_pitch);

    let mut ofl_meta = bsd_meta;
    ofl_meta.license_desc = "SIL Open Font License 1.1 (OFL-1.1)".to_owned();
    let base_ofl =
        build_ttf(&ofl_meta, &glyphs, &[], &[]).unwrap_or_else(|e| panic!("base ofl: {e}"));
    assert!(verify_ttf(&base_ofl, true).is_err());
    assert!(patch_ttf_pair(&base_ofl, true).is_err());
    assert!(verify_ttf(&base_ofl, false).is_ok());
}

use srx_font::latin::{FontWeight, build_latin_and_symbols, build_notdef};
use srx_font::sfnt::{
    FontMetadata, build_ttf, parse_cmap_map, parse_sfnt_tables, read_u16, table_slice, verify_ttf,
};
use srx_font::{
    FONT_VARIANTS, GlyphMetricMode, MONO_ADVANCE, NORMAL_ICON_ADVANCE, SHARBH_PUA_END,
    SHARBH_PUA_START, build_all_variants, parse_manifest_hashes, patch_ttf_pair,
    render_manifest_toml,
};

#[test]
fn builds_all_8_variants_deterministically_with_mit_metadata() {
    let run1 = build_all_variants().unwrap_or_else(|e| panic!("build 1 failed: {e}"));
    let run2 = build_all_variants().unwrap_or_else(|e| panic!("build 2 failed: {e}"));
    assert_eq!(run1.len(), 8);
    assert_eq!(FONT_VARIANTS.len(), 8);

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
        assert!(a.audit.astral_pua_present >= 30);
        assert!(a.audit.powerline_present >= 35);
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

    // Manifest round-trip parity.
    let manifest = render_manifest_toml(&run1);
    let parsed = parse_manifest_hashes(&manifest).unwrap_or_else(|e| panic!("manifest parse: {e}"));
    assert_eq!(parsed.len(), 8);
    for v in &run1 {
        assert_eq!(parsed.get(v.spec.filename), Some(&v.audit.sha256));
    }
}

#[test]
fn normal_proportional_and_mono_metrics_are_distinct_and_accurate() {
    let variants = build_all_variants().unwrap_or_else(|e| panic!("build failed: {e}"));

    // 1. Normal UI sans (proportional Latin + Normal-width icons)
    let normal = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhNerdFont-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhNerdFont-Regular.ttf"));
    assert!(!normal.audit.is_fixed_pitch);
    assert!(!normal.audit.has_gsub);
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
    assert!(
        adv_i < adv_n && adv_n < adv_w,
        "expected proportional advances i({adv_i}) < n({adv_n}) < W({adv_w})"
    );
    assert_eq!(adv_of(0xE900), NORMAL_ICON_ADVANCE);
    assert_eq!(adv_of(0xF1617), NORMAL_ICON_ADVANCE);
    assert_eq!(normal.audit.box_drawing_present, 128);

    // 2. Mono coding font with Normal-width icons and GSUB ligatures
    let mono_normal_icons = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhMonoNerdFont-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhMonoNerdFont-Regular.ttf"));
    assert!(mono_normal_icons.audit.has_gsub);
    assert!(mono_normal_icons.audit.gsub_lookup_count >= 1);
    let t2 = parse_sfnt_tables(&mono_normal_icons.bytes).unwrap_or_else(|e| panic!("tables: {e}"));
    let c2 = parse_cmap_map(table_slice(&mono_normal_icons.bytes, &t2, b"cmap").unwrap_or(&[]))
        .unwrap_or_else(|e| panic!("cmap: {e}"));
    let h2 = table_slice(&mono_normal_icons.bytes, &t2, b"hmtx").unwrap_or(&[]);
    for cp in 0x20u32..=0x7Eu32 {
        let gid = *c2.get(&cp).unwrap_or(&0) as usize;
        assert_eq!(read_u16(h2, gid * 4).unwrap_or(0), MONO_ADVANCE);
    }
    assert_eq!(
        read_u16(h2, (*c2.get(&0xE900).unwrap_or(&0) as usize) * 4).unwrap_or(0),
        NORMAL_ICON_ADVANCE
    );

    // 3. Strict 1-cell Mono coding font (isFixedPitch = 1, all single chars + PUA == 1200)
    let strict_mono = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhMonoNerdFontMono-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhMonoNerdFontMono-Regular.ttf"));
    assert!(strict_mono.audit.is_fixed_pitch);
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
    assert_eq!(
        read_u16(h3, (*c3.get(&0xF1617).unwrap_or(&0) as usize) * 4).unwrap_or(0),
        MONO_ADVANCE
    );

    // 4. Symbols-only fallback contains zero Latin ASCII letters.
    let sym = variants
        .iter()
        .find(|v| v.spec.filename == "SharbhSymbolsNerdFontMono-Regular.ttf")
        .unwrap_or_else(|| panic!("missing SharbhSymbolsNerdFontMono-Regular.ttf"));
    assert!(sym.audit.is_fixed_pitch);
    let t4 = parse_sfnt_tables(&sym.bytes).unwrap_or_else(|e| panic!("tables: {e}"));
    let c4 = parse_cmap_map(table_slice(&sym.bytes, &t4, b"cmap").unwrap_or(&[]))
        .unwrap_or_else(|e| panic!("cmap: {e}"));
    assert!(!c4.contains_key(&(b'A' as u32)));
    assert!(c4.contains_key(&0xE900));
    assert!(c4.contains_key(&0xE936));
    assert!(c4.contains_key(&0xF1617));
}

#[test]
fn patcher_emits_normal_and_mono_pair_and_rejects_ofl() {
    let mut glyphs = vec![build_notdef(FontWeight::Regular)];
    glyphs.extend(build_latin_and_symbols(
        FontWeight::Regular,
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
    let base_bsd = build_ttf(&bsd_meta, &glyphs, &[]).unwrap_or_else(|e| panic!("base bsd: {e}"));
    let pair = patch_ttf_pair(&base_bsd, true).unwrap_or_else(|e| panic!("patch failed: {e}"));
    assert_eq!(pair.normal_filename, "GoMonoTestNerdFont-Regular.ttf");
    assert_eq!(pair.mono_filename, "GoMonoTestNerdFontMono-Regular.ttf");

    let n_audit = verify_ttf(&pair.normal_bytes, true).unwrap_or_else(|e| panic!("verify n: {e}"));
    let m_audit = verify_ttf(&pair.mono_bytes, true).unwrap_or_else(|e| panic!("verify m: {e}"));
    assert_eq!(n_audit.sharbh_pua_present, 55);
    assert_eq!(m_audit.sharbh_pua_present, 55);
    assert!(m_audit.is_fixed_pitch);
    assert_eq!(
        m_audit.family.as_deref(),
        Some("Go Mono Test Nerd Font Mono")
    );
    assert_eq!(n_audit.family.as_deref(), Some("Go Mono Test Nerd Font"));

    // Negative test: OFL-1.1 font must fail closed under strict_license = true.
    let mut ofl_meta = bsd_meta;
    ofl_meta.license_desc = "SIL Open Font License 1.1 (OFL-1.1)".to_owned();
    let base_ofl = build_ttf(&ofl_meta, &glyphs, &[]).unwrap_or_else(|e| panic!("base ofl: {e}"));
    assert!(verify_ttf(&base_ofl, true).is_err());
    assert!(patch_ttf_pair(&base_ofl, true).is_err());
    assert!(verify_ttf(&base_ofl, false).is_ok());
}

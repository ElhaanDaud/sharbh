//! Canonical 14-variant Sharbh MIT Nerd Font suite builder and manifest verifier.

use crate::devanagari::{
    DEVA_ABOVE_MARKS, DEVA_BELOW_MARKS, build_devanagari, build_devanagari_conjuncts,
    build_devanagari_half_forms,
};
use crate::latin::{
    FontStyle, FontWeight, GeneratedGlyph, GlyphMetricMode, build_latin_and_symbols, build_notdef,
};
use crate::ligatures::build_coding_ligatures;
use crate::nerd::build_nerd_font_glyphs;
use crate::scripts::build_extended_scripts;
use crate::sfnt::{
    BaseAnchorSpec, FontAuditReport, FontMetadata, GsubLigatureRule, GsubTables, KernPair,
    MarkAnchorSpec, build_ttf_full, verify_ttf,
};
use crate::svg::IconWidthMode;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Canonical Latin kerning pairs `(left_char, right_char, value_funits)` for proportional Normal UI Sans.
pub const LATIN_KERN_PAIRS: &[(char, char, i16)] = &[
    ('A', 'T', -90),
    ('A', 'V', -110),
    ('A', 'W', -90),
    ('A', 'Y', -110),
    ('F', 'A', -80),
    ('L', 'T', -95),
    ('L', 'V', -100),
    ('L', 'W', -80),
    ('L', 'Y', -105),
    ('P', 'A', -85),
    ('P', '.', -115),
    ('P', ',', -115),
    ('T', 'A', -90),
    ('T', 'O', -55),
    ('T', 'o', -75),
    ('T', 'r', -60),
    ('T', 'u', -60),
    ('T', 'w', -55),
    ('T', 'y', -60),
    ('T', '.', -110),
    ('T', ',', -110),
    ('V', 'A', -110),
    ('V', 'a', -80),
    ('V', 'e', -75),
    ('V', 'o', -75),
    ('V', '.', -115),
    ('V', ',', -115),
    ('W', 'A', -90),
    ('W', 'a', -65),
    ('W', 'e', -60),
    ('W', 'o', -60),
    ('W', '.', -95),
    ('W', ',', -95),
    ('Y', 'A', -110),
    ('Y', 'a', -85),
    ('Y', 'e', -80),
    ('Y', 'o', -80),
    ('Y', '.', -120),
    ('Y', ',', -120),
    ('f', '.', -40),
    ('f', ',', -40),
    ('r', '.', -55),
    ('r', ',', -55),
    ('v', '.', -60),
    ('v', ',', -60),
    ('w', '.', -50),
    ('w', ',', -50),
    ('y', '.', -60),
    ('y', ',', -60),
];

/// Suite specification for one canonical Sharbh Nerd Font binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontVariantSpec {
    pub filename: &'static str,
    pub family: &'static str,
    pub weight: FontWeight,
    pub style: FontStyle,
    pub metric_mode: GlyphMetricMode,
    pub icon_mode: IconWidthMode,
    pub include_latin: bool,
    pub include_ligatures: bool,
    pub include_kern: bool,
    pub is_fixed_pitch: bool,
    pub panose_proportion: u8,
}

/// All 14 canonical Sharbh clean-room MIT Nerd Font binaries.
pub const FONT_VARIANTS: &[FontVariantSpec] = &[
    // 1-4: Normal proportional UI sans with Normal-width Nerd Font icons and kern table
    FontVariantSpec {
        filename: "SharbhNerdFont-Regular.ttf",
        family: "Sharbh Nerd Font",
        weight: FontWeight::Regular,
        style: FontStyle::Upright,
        metric_mode: GlyphMetricMode::Proportional,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: false,
        include_kern: true,
        is_fixed_pitch: false,
        panose_proportion: 3,
    },
    FontVariantSpec {
        filename: "SharbhNerdFont-Bold.ttf",
        family: "Sharbh Nerd Font",
        weight: FontWeight::Bold,
        style: FontStyle::Upright,
        metric_mode: GlyphMetricMode::Proportional,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: false,
        include_kern: true,
        is_fixed_pitch: false,
        panose_proportion: 3,
    },
    FontVariantSpec {
        filename: "SharbhNerdFont-Italic.ttf",
        family: "Sharbh Nerd Font",
        weight: FontWeight::Regular,
        style: FontStyle::Italic,
        metric_mode: GlyphMetricMode::Proportional,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: false,
        include_kern: true,
        is_fixed_pitch: false,
        panose_proportion: 3,
    },
    FontVariantSpec {
        filename: "SharbhNerdFont-BoldItalic.ttf",
        family: "Sharbh Nerd Font",
        weight: FontWeight::Bold,
        style: FontStyle::Italic,
        metric_mode: GlyphMetricMode::Proportional,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: false,
        include_kern: true,
        is_fixed_pitch: false,
        panose_proportion: 3,
    },
    // 5-8: Monospace coding font with Normal-width (1.5x) Nerd Font icons and GSUB ligatures
    FontVariantSpec {
        filename: "SharbhMonoNerdFont-Regular.ttf",
        family: "Sharbh Mono Nerd Font",
        weight: FontWeight::Regular,
        style: FontStyle::Upright,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: true,
        include_kern: false,
        is_fixed_pitch: false,
        panose_proportion: 9,
    },
    FontVariantSpec {
        filename: "SharbhMonoNerdFont-Bold.ttf",
        family: "Sharbh Mono Nerd Font",
        weight: FontWeight::Bold,
        style: FontStyle::Upright,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: true,
        include_kern: false,
        is_fixed_pitch: false,
        panose_proportion: 9,
    },
    FontVariantSpec {
        filename: "SharbhMonoNerdFont-Italic.ttf",
        family: "Sharbh Mono Nerd Font",
        weight: FontWeight::Regular,
        style: FontStyle::Italic,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: true,
        include_kern: false,
        is_fixed_pitch: false,
        panose_proportion: 9,
    },
    FontVariantSpec {
        filename: "SharbhMonoNerdFont-BoldItalic.ttf",
        family: "Sharbh Mono Nerd Font",
        weight: FontWeight::Bold,
        style: FontStyle::Italic,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: true,
        include_kern: false,
        is_fixed_pitch: false,
        panose_proportion: 9,
    },
    // 9-12: Strict single-cell monospace coding font with Mono icons and GSUB ligatures
    FontVariantSpec {
        filename: "SharbhMonoNerdFontMono-Regular.ttf",
        family: "Sharbh Mono Nerd Font Mono",
        weight: FontWeight::Regular,
        style: FontStyle::Upright,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Mono,
        include_latin: true,
        include_ligatures: true,
        include_kern: false,
        is_fixed_pitch: true,
        panose_proportion: 9,
    },
    FontVariantSpec {
        filename: "SharbhMonoNerdFontMono-Bold.ttf",
        family: "Sharbh Mono Nerd Font Mono",
        weight: FontWeight::Bold,
        style: FontStyle::Upright,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Mono,
        include_latin: true,
        include_ligatures: true,
        include_kern: false,
        is_fixed_pitch: true,
        panose_proportion: 9,
    },
    FontVariantSpec {
        filename: "SharbhMonoNerdFontMono-Italic.ttf",
        family: "Sharbh Mono Nerd Font Mono",
        weight: FontWeight::Regular,
        style: FontStyle::Italic,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Mono,
        include_latin: true,
        include_ligatures: true,
        include_kern: false,
        is_fixed_pitch: true,
        panose_proportion: 9,
    },
    FontVariantSpec {
        filename: "SharbhMonoNerdFontMono-BoldItalic.ttf",
        family: "Sharbh Mono Nerd Font Mono",
        weight: FontWeight::Bold,
        style: FontStyle::Italic,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Mono,
        include_latin: true,
        include_ligatures: true,
        include_kern: false,
        is_fixed_pitch: true,
        panose_proportion: 9,
    },
    // 13-14: Symbols-only MIT Nerd Font fallbacks (Normal & strict Mono)
    FontVariantSpec {
        filename: "SharbhSymbolsNerdFont-Regular.ttf",
        family: "Sharbh Symbols Nerd Font",
        weight: FontWeight::Regular,
        style: FontStyle::Upright,
        metric_mode: GlyphMetricMode::Proportional,
        icon_mode: IconWidthMode::Normal,
        include_latin: false,
        include_ligatures: false,
        include_kern: false,
        is_fixed_pitch: false,
        panose_proportion: 3,
    },
    FontVariantSpec {
        filename: "SharbhSymbolsNerdFontMono-Regular.ttf",
        family: "Sharbh Symbols Nerd Font Mono",
        weight: FontWeight::Regular,
        style: FontStyle::Upright,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Mono,
        include_latin: false,
        include_ligatures: false,
        include_kern: false,
        is_fixed_pitch: true,
        panose_proportion: 9,
    },
];

/// Compiled and independently audited font artifact.
#[derive(Debug, Clone)]
pub struct BuiltVariant {
    pub spec: FontVariantSpec,
    pub bytes: Vec<u8>,
    pub audit: FontAuditReport,
}

/// Builds and audits a single font variant.
///
/// # Errors
/// Returns an error if assembly or independent SFNT verification fails.
pub fn build_variant(spec: FontVariantSpec) -> Result<BuiltVariant, String> {
    let mut glyphs: Vec<GeneratedGlyph> = vec![build_notdef(spec.weight)];
    let mut cp_to_gid: BTreeMap<u32, u16> = BTreeMap::new();

    if spec.include_latin {
        for g in build_latin_and_symbols(spec.weight, spec.style, spec.metric_mode) {
            let gid = glyphs.len() as u16;
            for &cp in &g.codepoints {
                cp_to_gid.entry(cp).or_insert(gid);
            }
            glyphs.push(g);
        }
        for g in build_extended_scripts(spec.weight, spec.style, spec.metric_mode) {
            let gid = glyphs.len() as u16;
            for &cp in &g.codepoints {
                cp_to_gid.entry(cp).or_insert(gid);
            }
            glyphs.push(g);
        }
        for g in build_devanagari(spec.weight, spec.style, spec.metric_mode) {
            let gid = glyphs.len() as u16;
            for &cp in &g.codepoints {
                cp_to_gid.entry(cp).or_insert(gid);
            }
            glyphs.push(g);
        }
    }

    // Keep PUA icons upright even in italic fonts so terminal columns/separators align.
    for g in build_nerd_font_glyphs(spec.weight, spec.icon_mode) {
        let gid = glyphs.len() as u16;
        for &cp in &g.codepoints {
            cp_to_gid.entry(cp).or_insert(gid);
        }
        glyphs.push(g);
    }

    let mut lig_rules = Vec::new();
    if spec.include_ligatures && spec.include_latin {
        for lig in build_coding_ligatures(spec.weight, spec.style) {
            let mut inputs = Vec::with_capacity(lig.sequence.len());
            let mut ok = true;
            for ch in lig.sequence.chars() {
                if let Some(&gid) = cp_to_gid.get(&(ch as u32)) {
                    inputs.push(gid);
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && inputs.len() >= 2 {
                let out_gid = glyphs.len() as u16;
                glyphs.push(lig.glyph);
                lig_rules.push(GsubLigatureRule {
                    inputs,
                    output: out_gid,
                });
            }
        }
    }

    let mut deva_rules = Vec::new();
    let mut deva_half_rules = Vec::new();
    let mut mark_anchors: Vec<MarkAnchorSpec> = Vec::new();
    let mut base_anchors: Vec<BaseAnchorSpec> = Vec::new();
    if spec.include_latin {
        let mut conj_gids: Vec<(u16, u16)> = Vec::new();
        for conj in build_devanagari_conjuncts(spec.weight, spec.style, spec.metric_mode) {
            let mut inputs = Vec::with_capacity(conj.sequence.len());
            let mut ok = true;
            for &cp in conj.sequence {
                if let Some(&gid) = cp_to_gid.get(&cp) {
                    inputs.push(gid);
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && inputs.len() >= 2 {
                let out_gid = glyphs.len() as u16;
                let adv = conj.glyph.advance;
                glyphs.push(conj.glyph);
                conj_gids.push((out_gid, adv));
                deva_rules.push(GsubLigatureRule {
                    inputs,
                    output: out_gid,
                });
            }
        }
        for half in build_devanagari_half_forms(spec.weight, spec.style, spec.metric_mode) {
            let mut inputs = Vec::with_capacity(half.sequence.len());
            let mut ok = true;
            for &cp in half.sequence {
                if let Some(&gid) = cp_to_gid.get(&cp) {
                    inputs.push(gid);
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && inputs.len() >= 2 {
                let out_gid = glyphs.len() as u16;
                glyphs.push(half.glyph);
                deva_half_rules.push(GsubLigatureRule {
                    inputs,
                    output: out_gid,
                });
            }
        }
        for &(cp, x, y) in DEVA_ABOVE_MARKS {
            if let Some(&gid) = cp_to_gid.get(&cp) {
                mark_anchors.push(MarkAnchorSpec {
                    gid,
                    class: 0,
                    x,
                    y,
                });
            }
        }
        for &(cp, x, y) in DEVA_BELOW_MARKS {
            if let Some(&gid) = cp_to_gid.get(&cp) {
                mark_anchors.push(MarkAnchorSpec {
                    gid,
                    class: 1,
                    x,
                    y,
                });
            }
        }
        for cp in (0x0905u32..=0x0939)
            .chain(0x0958u32..=0x095F)
            .chain(std::iter::once(0x0972))
        {
            if let Some(&gid) = cp_to_gid.get(&cp) {
                let adv = glyphs[usize::from(gid)].advance;
                let cx = (adv / 2) as i16;
                base_anchors.push(BaseAnchorSpec {
                    gid,
                    anchors: [Some((cx, 1220)), Some((cx, 80))],
                });
            }
        }
        for (gid, adv) in conj_gids {
            let cx = (adv / 2) as i16;
            base_anchors.push(BaseAnchorSpec {
                gid,
                anchors: [Some((cx, 1220)), Some((cx, 80))],
            });
        }
    }

    let mut kern_pairs = Vec::new();
    if spec.include_kern && spec.include_latin {
        for &(l, r, val) in LATIN_KERN_PAIRS {
            if let (Some(&lg), Some(&rg)) = (cp_to_gid.get(&(l as u32)), cp_to_gid.get(&(r as u32)))
            {
                kern_pairs.push(KernPair {
                    left: lg,
                    right: rg,
                    value: val,
                });
            }
        }
    }

    let subfamily = spec.style.subfamily(spec.weight);
    let file_suffix = spec.style.file_suffix(spec.weight);
    let full_name = format!("{} {subfamily}", spec.family);
    let ps_name = format!("{}-{file_suffix}", spec.family.replace(' ', ""));
    let version = env!("CARGO_PKG_VERSION");

    let meta = FontMetadata {
        family: spec.family.to_owned(),
        subfamily: subfamily.to_owned(),
        full_name: full_name.clone(),
        postscript_name: ps_name.clone(),
        unique_id: format!("{version};SRX ;{ps_name}"),
        version_str: format!("Version {version}"),
        weight_class: spec.weight.os2_weight_class(),
        is_italic: spec.style.is_italic(),
        is_fixed_pitch: spec.is_fixed_pitch,
        panose_proportion: spec.panose_proportion,
        copyright: "Copyright (c) 2026 Sarvex Jatasra and Sharbh Contributors".to_owned(),
        manufacturer: "Sharbh".to_owned(),
        designer: "Sarvex Jatasra".to_owned(),
        description: "Clean-room pure-Rust MIT Nerd Font suite with Sharbh Trinity PUA glyphs."
            .to_owned(),
        vendor_url: "https://github.com/SharbhDev/sharbh".to_owned(),
        license_desc: "MIT License".to_owned(),
        license_url: "https://opensource.org/license/mit".to_owned(),
    };

    let bytes = build_ttf_full(
        &meta,
        &glyphs,
        GsubTables {
            coding: &lig_rules,
            deva_conjuncts: &deva_rules,
            deva_half: &deva_half_rules,
        },
        &kern_pairs,
        &mark_anchors,
        &base_anchors,
    )?;
    let audit = verify_ttf(&bytes, true)?;

    if audit.sharbh_pua_present != 55 {
        return Err(format!(
            "{}: expected 55 Sharbh PUA glyphs, found {}",
            spec.filename, audit.sharbh_pua_present
        ));
    }
    if audit.pua_total_present < 500 {
        return Err(format!(
            "{}: expected >= 500 total PUA glyphs, found {}",
            spec.filename, audit.pua_total_present
        ));
    }
    if audit.is_fixed_pitch != spec.is_fixed_pitch {
        return Err(format!(
            "{}: post.isFixedPitch mismatch (got {}, expected {})",
            spec.filename, audit.is_fixed_pitch, spec.is_fixed_pitch
        ));
    }
    if audit.is_italic != spec.style.is_italic() {
        return Err(format!(
            "{}: head.macStyle italic mismatch (got {}, expected {})",
            spec.filename,
            audit.is_italic,
            spec.style.is_italic()
        ));
    }
    if spec.include_latin {
        if audit.hinted_glyph_count < 250 {
            return Err(format!(
                "{}: expected >= 250 per-glyph hinted glyphs, found {}",
                spec.filename, audit.hinted_glyph_count
            ));
        }
        if !audit.has_gsub
            || !audit.gsub_scripts.iter().any(|s| s == "dev2")
            || !audit.gsub_scripts.iter().any(|s| s == "deva")
        {
            return Err(format!(
                "{}: expected Devanagari GSUB scripts (dev2, deva), found {:?}",
                spec.filename, audit.gsub_scripts
            ));
        }
        let expected_min_gsub = if spec.include_ligatures { 3 } else { 2 };
        if audit.gsub_lookup_count < expected_min_gsub {
            return Err(format!(
                "{}: expected >= {expected_min_gsub} GSUB lookups, found {}",
                spec.filename, audit.gsub_lookup_count
            ));
        }
        if !audit.has_gpos || !audit.gpos_features.iter().any(|f| f == "mark") {
            return Err(format!(
                "{}: expected GPOS mark positioning table, found {:?}",
                spec.filename, audit.gpos_features
            ));
        }
    }
    if spec.include_ligatures
        && (audit.gsub_lookup_count < 3 || !audit.gsub_scripts.iter().any(|s| s == "latn"))
    {
        return Err(format!(
            "{}: expected coding + Devanagari GSUB lookups (>= 3, latn), found {} ({:?})",
            spec.filename, audit.gsub_lookup_count, audit.gsub_scripts
        ));
    }
    if spec.include_kern
        && (audit.gpos_lookup_count < 2 || !audit.gpos_features.iter().any(|f| f == "kern"))
    {
        return Err(format!(
            "{}: expected GPOS kern + mark lookups (>= 2), found {} ({:?})",
            spec.filename, audit.gpos_lookup_count, audit.gpos_features
        ));
    }
    if !audit.has_hinting {
        return Err(format!(
            "{}: expected TrueType hinting tables (gasp, cvt , fpgm, prep)",
            spec.filename
        ));
    }
    if spec.include_latin {
        if audit.latin_ext_present < 120 {
            return Err(format!(
                "{}: expected >= 120 Extended Latin glyphs, found {}",
                spec.filename, audit.latin_ext_present
            ));
        }
        if audit.greek_math_present < 80 {
            return Err(format!(
                "{}: expected >= 80 Greek/Math glyphs, found {}",
                spec.filename, audit.greek_math_present
            ));
        }
        if audit.devanagari_present < 85 {
            return Err(format!(
                "{}: expected >= 85 Devanagari glyphs, found {}",
                spec.filename, audit.devanagari_present
            ));
        }
    }
    if spec.include_kern && audit.kern_pair_count == 0 {
        return Err(format!("{}: expected kern pairs table", spec.filename));
    }

    Ok(BuiltVariant { spec, bytes, audit })
}

/// Builds and verifies all 14 canonical Sharbh Nerd Font binaries.
///
/// # Errors
/// Returns the first build or verification error encountered.
pub fn build_all_variants() -> Result<Vec<BuiltVariant>, String> {
    let mut out = Vec::with_capacity(FONT_VARIANTS.len());
    for &spec in FONT_VARIANTS {
        out.push(build_variant(spec)?);
    }
    Ok(out)
}

/// Renders deterministic TOML manifest for `brand/fonts/sharbh/MANIFEST.toml`.
#[must_use]
pub fn render_manifest_toml(variants: &[BuiltVariant]) -> String {
    let version = env!("CARGO_PKG_VERSION");
    let mut out = String::new();
    let _ = writeln!(out, "# Sharbh clean-room MIT Nerd Font build manifest.");
    let _ = writeln!(
        out,
        "# Generated deterministically by `cargo xtask font sync-manifest`."
    );
    let _ = writeln!(
        out,
        "# Font binaries are emitted into gitignored `dist/fonts/`."
    );
    let _ = writeln!(out, "schema_version = 1");
    let _ = writeln!(out, "version = \"{version}\"");
    let _ = writeln!(out, "spdx = \"MIT\"");
    let _ = writeln!(out, "generator = \"crates/srx-font\"");
    let _ = writeln!(out, "sharbh_pua_range = \"U+E900..=U+E936\"");
    let _ = writeln!(out, "variant_count = {}", variants.len());

    for v in variants {
        let _ = writeln!(out);
        let _ = writeln!(out, "[[fonts]]");
        let _ = writeln!(out, "file = \"{}\"", v.spec.filename);
        let _ = writeln!(out, "family = \"{}\"", v.spec.family);
        let _ = writeln!(out, "weight = {}", v.spec.weight.os2_weight_class());
        let _ = writeln!(out, "italic = {}", v.audit.is_italic);
        let _ = writeln!(
            out,
            "subfamily = \"{}\"",
            v.spec.style.subfamily(v.spec.weight)
        );
        let _ = writeln!(out, "fixed_pitch = {}", v.audit.is_fixed_pitch);
        let _ = writeln!(out, "hinted_glyphs = {}", v.audit.hinted_glyph_count);
        let _ = writeln!(out, "has_gsub = {}", v.audit.has_gsub);
        let _ = writeln!(out, "gsub_lookups = {}", v.audit.gsub_lookup_count);
        let _ = writeln!(out, "has_gpos = {}", v.audit.has_gpos);
        let _ = writeln!(out, "gpos_lookups = {}", v.audit.gpos_lookup_count);
        let _ = writeln!(out, "has_kern = {}", v.audit.has_kern);
        let _ = writeln!(out, "kern_pairs = {}", v.audit.kern_pair_count);
        let _ = writeln!(out, "spdx = \"MIT\"");
        let _ = writeln!(out, "bytes = {}", v.audit.byte_len);
        let _ = writeln!(out, "glyphs = {}", v.audit.glyph_count);
        let _ = writeln!(out, "codepoints = {}", v.audit.codepoint_count);
        let _ = writeln!(out, "pua_total = {}", v.audit.pua_total_present);
        let _ = writeln!(out, "sharbh_pua = {}", v.audit.sharbh_pua_present);
        let _ = writeln!(out, "astral_pua = {}", v.audit.astral_pua_present);
        let _ = writeln!(out, "powerline = {}", v.audit.powerline_present);
        let _ = writeln!(out, "pomicons = {}", v.audit.pomicons_present);
        let _ = writeln!(out, "weather = {}", v.audit.weather_present);
        let _ = writeln!(out, "font_logos = {}", v.audit.font_logos_present);
        let _ = writeln!(out, "box_drawing = {}", v.audit.box_drawing_present);
        let _ = writeln!(out, "sha256 = \"{}\"", v.audit.sha256);
    }
    out
}

/// Parses `(file -> sha256)` entries from `brand/fonts/sharbh/MANIFEST.toml`.
///
/// # Errors
/// Returns an error if the manifest fails basic validation or contains `OFL`.
pub fn parse_manifest_hashes(text: &str) -> Result<BTreeMap<String, String>, String> {
    let upper = text.to_ascii_uppercase();
    if upper.contains("OFL") || upper.contains("OPEN FONT LICENSE") {
        return Err("Manifest references forbidden OFL license.".to_owned());
    }
    let mut map = BTreeMap::new();
    let mut cur_file: Option<String> = None;
    let mut cur_sha: Option<String> = None;
    let flush = |f: &mut Option<String>,
                 s: &mut Option<String>,
                 out: &mut BTreeMap<String, String>|
     -> Result<(), String> {
        match (f.take(), s.take()) {
            (None, None) => Ok(()),
            (Some(file), Some(sha)) => {
                if file.is_empty()
                    || file.len() > 128
                    || file.contains('/')
                    || file.contains('\\')
                    || file.contains("..")
                    || file.contains('\0')
                    || file.chars().any(char::is_control)
                {
                    return Err(format!("Manifest contains invalid font filename `{file}`."));
                }
                if sha.len() != 64
                    || !sha.bytes().all(|b| b.is_ascii_hexdigit())
                    || sha.bytes().all(|b| b == b'0')
                {
                    return Err(format!("Manifest contains invalid sha256 for `{file}`."));
                }
                if out.insert(file.clone(), sha).is_some() {
                    return Err(format!("Manifest contains duplicate entry for `{file}`."));
                }
                Ok(())
            }
            (Some(file), None) => Err(format!("Manifest entry `{file}` is missing sha256.")),
            (None, Some(_)) => Err("Manifest entry is missing file field.".to_owned()),
        }
    };
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line == "[[fonts]]" {
            flush(&mut cur_file, &mut cur_sha, &mut map)?;
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let val = v.trim().trim_matches('"');
            if key == "file" {
                cur_file = Some(val.to_owned());
            } else if key == "sha256" {
                cur_sha = Some(val.to_owned());
            }
        }
    }
    flush(&mut cur_file, &mut cur_sha, &mut map)?;
    Ok(map)
}

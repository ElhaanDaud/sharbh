//! Canonical 8-variant Sharbh MIT Nerd Font suite builder and manifest verifier.

use crate::latin::{
    FontWeight, GeneratedGlyph, GlyphMetricMode, build_latin_and_symbols, build_notdef,
};
use crate::ligatures::build_coding_ligatures;
use crate::nerd::build_nerd_font_glyphs;
use crate::sfnt::{FontAuditReport, FontMetadata, GsubLigatureRule, build_ttf, verify_ttf};
use crate::svg::IconWidthMode;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Suite specification for one canonical Sharbh Nerd Font binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontVariantSpec {
    pub filename: &'static str,
    pub family: &'static str,
    pub weight: FontWeight,
    pub metric_mode: GlyphMetricMode,
    pub icon_mode: IconWidthMode,
    pub include_latin: bool,
    pub include_ligatures: bool,
    pub is_fixed_pitch: bool,
    pub panose_proportion: u8,
}

/// All 8 canonical Sharbh clean-room MIT Nerd Font binaries (Normal, Mono, Strict Mono, Symbols).
pub const FONT_VARIANTS: &[FontVariantSpec] = &[
    // 1-2: Normal proportional UI sans with Normal-width Nerd Font icons
    FontVariantSpec {
        filename: "SharbhNerdFont-Regular.ttf",
        family: "Sharbh Nerd Font",
        weight: FontWeight::Regular,
        metric_mode: GlyphMetricMode::Proportional,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: false,
        is_fixed_pitch: false,
        panose_proportion: 3, // Modern proportional
    },
    FontVariantSpec {
        filename: "SharbhNerdFont-Bold.ttf",
        family: "Sharbh Nerd Font",
        weight: FontWeight::Bold,
        metric_mode: GlyphMetricMode::Proportional,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: false,
        is_fixed_pitch: false,
        panose_proportion: 3,
    },
    // 3-4: Monospace coding font with Normal-width (1.5x) Nerd Font icons and ligatures
    FontVariantSpec {
        filename: "SharbhMonoNerdFont-Regular.ttf",
        family: "Sharbh Mono Nerd Font",
        weight: FontWeight::Regular,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: true,
        is_fixed_pitch: false,
        panose_proportion: 9,
    },
    FontVariantSpec {
        filename: "SharbhMonoNerdFont-Bold.ttf",
        family: "Sharbh Mono Nerd Font",
        weight: FontWeight::Bold,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Normal,
        include_latin: true,
        include_ligatures: true,
        is_fixed_pitch: false,
        panose_proportion: 9,
    },
    // 5-6: Strict single-cell monospace coding font with Mono Nerd Font icons and ligatures
    FontVariantSpec {
        filename: "SharbhMonoNerdFontMono-Regular.ttf",
        family: "Sharbh Mono Nerd Font Mono",
        weight: FontWeight::Regular,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Mono,
        include_latin: true,
        include_ligatures: true,
        is_fixed_pitch: true,
        panose_proportion: 9,
    },
    FontVariantSpec {
        filename: "SharbhMonoNerdFontMono-Bold.ttf",
        family: "Sharbh Mono Nerd Font Mono",
        weight: FontWeight::Bold,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Mono,
        include_latin: true,
        include_ligatures: true,
        is_fixed_pitch: true,
        panose_proportion: 9,
    },
    // 7-8: Symbols-only MIT Nerd Font fallback (Normal & strict Mono)
    FontVariantSpec {
        filename: "SharbhSymbolsNerdFont-Regular.ttf",
        family: "Sharbh Symbols Nerd Font",
        weight: FontWeight::Regular,
        metric_mode: GlyphMetricMode::Proportional,
        icon_mode: IconWidthMode::Normal,
        include_latin: false,
        include_ligatures: false,
        is_fixed_pitch: false,
        panose_proportion: 3,
    },
    FontVariantSpec {
        filename: "SharbhSymbolsNerdFontMono-Regular.ttf",
        family: "Sharbh Symbols Nerd Font Mono",
        weight: FontWeight::Regular,
        metric_mode: GlyphMetricMode::Mono,
        icon_mode: IconWidthMode::Mono,
        include_latin: false,
        include_ligatures: false,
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
        for g in build_latin_and_symbols(spec.weight, spec.metric_mode) {
            let gid = glyphs.len() as u16;
            for &cp in &g.codepoints {
                cp_to_gid.entry(cp).or_insert(gid);
            }
            glyphs.push(g);
        }
    }

    for g in build_nerd_font_glyphs(spec.weight, spec.icon_mode) {
        let gid = glyphs.len() as u16;
        for &cp in &g.codepoints {
            cp_to_gid.entry(cp).or_insert(gid);
        }
        glyphs.push(g);
    }

    let mut lig_rules = Vec::new();
    if spec.include_ligatures && spec.include_latin {
        for lig in build_coding_ligatures(spec.weight) {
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

    let subfamily = spec.weight.subfamily();
    let full_name = format!("{} {subfamily}", spec.family);
    let ps_name = format!("{}-{subfamily}", spec.family.replace(' ', ""));
    let version = env!("CARGO_PKG_VERSION");

    let meta = FontMetadata {
        family: spec.family.to_owned(),
        subfamily: subfamily.to_owned(),
        full_name: full_name.clone(),
        postscript_name: ps_name.clone(),
        unique_id: format!("{version};SRX ;{ps_name}"),
        version_str: format!("Version {version}"),
        weight_class: spec.weight.os2_weight_class(),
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

    let bytes = build_ttf(&meta, &glyphs, &lig_rules)?;
    let audit = verify_ttf(&bytes, true)?;

    // Enforce core invariants on every emitted binary.
    if audit.sharbh_pua_present != 55 {
        return Err(format!(
            "{}: expected 55 Sharbh PUA glyphs, found {}",
            spec.filename, audit.sharbh_pua_present
        ));
    }
    if audit.astral_pua_present < 30 {
        return Err(format!(
            "{}: expected >= 30 Plane-15 MDI glyphs, found {}",
            spec.filename, audit.astral_pua_present
        ));
    }
    if audit.is_fixed_pitch != spec.is_fixed_pitch {
        return Err(format!(
            "{}: post.isFixedPitch mismatch (got {}, expected {})",
            spec.filename, audit.is_fixed_pitch, spec.is_fixed_pitch
        ));
    }
    if spec.include_ligatures && audit.gsub_lookup_count < 1 {
        return Err(format!(
            "{}: expected GSUB ligature lookup table",
            spec.filename
        ));
    }

    Ok(BuiltVariant { spec, bytes, audit })
}

/// Builds and verifies all 8 canonical Sharbh Nerd Font binaries.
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
        let _ = writeln!(out, "subfamily = \"{}\"", v.spec.weight.subfamily());
        let _ = writeln!(out, "fixed_pitch = {}", v.audit.is_fixed_pitch);
        let _ = writeln!(out, "has_gsub = {}", v.audit.has_gsub);
        let _ = writeln!(out, "spdx = \"MIT\"");
        let _ = writeln!(out, "bytes = {}", v.audit.byte_len);
        let _ = writeln!(out, "glyphs = {}", v.audit.glyph_count);
        let _ = writeln!(out, "codepoints = {}", v.audit.codepoint_count);
        let _ = writeln!(out, "sharbh_pua = {}", v.audit.sharbh_pua_present);
        let _ = writeln!(out, "astral_pua = {}", v.audit.astral_pua_present);
        let _ = writeln!(out, "powerline = {}", v.audit.powerline_present);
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
    if text.to_ascii_uppercase().contains("OFL-1.1") {
        return Err("Manifest references forbidden OFL-1.1 license.".to_owned());
    }
    let mut map = BTreeMap::new();
    let mut cur_file: Option<String> = None;
    let mut cur_sha: Option<String> = None;
    let flush =
        |f: &mut Option<String>, s: &mut Option<String>, out: &mut BTreeMap<String, String>| {
            if let (Some(file), Some(sha)) = (f.take(), s.take()) {
                out.insert(file, sha);
            }
        };
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line == "[[fonts]]" {
            flush(&mut cur_file, &mut cur_sha, &mut map);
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
    flush(&mut cur_file, &mut cur_sha, &mut map);
    Ok(map)
}

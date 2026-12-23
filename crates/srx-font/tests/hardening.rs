use srx_font::latin::{FontWeight, build_latin_and_symbols, build_notdef};
use srx_font::sfnt::{
    FontMetadata, MAX_CMAP_CODEPOINTS, MAX_CMAP_SUBTABLES, MAX_NAME_RECORDS, MAX_OTL_RECORDS,
    MAX_SFNT_TABLES, assemble_sfnt, build_ttf, parse_cmap_codepoints, parse_cmap_map,
    parse_name_records, parse_sfnt_tables, sanitize_terminal_display, table_slice, verify_ttf,
};
use srx_font::{FontStyle, GlyphMetricMode, parse_manifest_hashes, patch_ttf_pair};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static DIR_SEQ: AtomicU64 = AtomicU64::new(1);

fn temp_dir(label: &str) -> PathBuf {
    let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
    let base = fs::canonicalize(std::env::temp_dir()).unwrap_or_else(|_| std::env::temp_dir());
    let dir = base.join(format!(
        "srx-font-hard-{label}-{}-{seq}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

fn sample_meta(family: &str, subfamily: &str) -> FontMetadata {
    FontMetadata {
        family: family.to_owned(),
        subfamily: subfamily.to_owned(),
        full_name: format!("{family} {subfamily}"),
        postscript_name: "Sample-Regular".to_owned(),
        unique_id: "1.0;TEST;Sample-Regular".to_owned(),
        version_str: "Version 1.0".to_owned(),
        weight_class: 400,
        is_italic: false,
        is_fixed_pitch: true,
        panose_proportion: 9,
        copyright: "Copyright (c) Test".to_owned(),
        manufacturer: "Test".to_owned(),
        designer: "Test".to_owned(),
        description: "Test BSD font".to_owned(),
        vendor_url: "https://example.com".to_owned(),
        license_desc: "BSD-3-Clause".to_owned(),
        license_url: "https://opensource.org/license/bsd-3-clause".to_owned(),
    }
}

fn build_base_font(meta: &FontMetadata) -> Vec<u8> {
    let mut glyphs = vec![build_notdef(FontWeight::Regular)];
    glyphs.extend(build_latin_and_symbols(
        FontWeight::Regular,
        FontStyle::Upright,
        GlyphMetricMode::Mono,
    ));
    build_ttf(meta, &glyphs, &[], &[]).unwrap_or_else(|e| panic!("build_ttf failed: {e}"))
}

fn reassemble_with_mutated_table(
    base_ttf: &[u8],
    target_tag: [u8; 4],
    mutate: impl FnOnce(&mut Vec<u8>),
) -> Vec<u8> {
    let tables_map =
        parse_sfnt_tables(base_ttf).unwrap_or_else(|e| panic!("parse_sfnt_tables failed: {e}"));
    let mut mutate = Some(mutate);
    let mut out_tables = Vec::new();
    for &tag in tables_map.keys() {
        let mut data = table_slice(base_ttf, &tables_map, &tag)
            .unwrap_or_else(|e| panic!("table_slice failed: {e}"))
            .to_vec();
        if tag == target_tag
            && let Some(f) = mutate.take()
        {
            f(&mut data);
        }
        out_tables.push((tag, data));
    }
    assemble_sfnt(&mut out_tables)
}

#[test]
fn patcher_sanitizes_traversal_and_escape_injection_in_font_names() {
    let meta = sample_meta(
        "../../.ssh/authorized_keys\x1b[31mEvil\u{202E}",
        "../Bold\\Italic\x07\u{2066}",
    );
    let base = build_base_font(&meta);
    let pair = patch_ttf_pair(&base, true).unwrap_or_else(|e| panic!("patch failed: {e}"));

    for name in [&pair.normal_filename, &pair.mono_filename] {
        assert!(!name.contains('/'));
        assert!(!name.contains('\\'));
        assert!(!name.contains(".."));
        assert!(!name.contains('\x1b'));
        assert!(!name.contains('\u{202E}'));
        assert!(!name.contains('\u{2066}'));
        assert!(name.ends_with(".ttf"));
    }

    let n_audit = verify_ttf(&pair.normal_bytes, true).unwrap_or_else(|e| panic!("verify n: {e}"));
    let m_audit = verify_ttf(&pair.mono_bytes, true).unwrap_or_else(|e| panic!("verify m: {e}"));
    for audit in [n_audit, m_audit] {
        let fam = audit.family.unwrap_or_default();
        assert!(!fam.contains('\x1b'));
        assert!(!fam.contains('\u{202E}'));
        let ps = audit.postscript_name.unwrap_or_default();
        assert!(!ps.contains('/'));
        assert!(!ps.contains('\\'));
        assert!(!ps.contains(".."));
        assert!(ps.len() <= 63);
    }
}

#[test]
fn verify_and_patch_reject_malformed_sfnt_headers_and_loca() {
    let base = build_base_font(&sample_meta("Good", "Regular"));

    // upem = 0
    let zero_upem = reassemble_with_mutated_table(&base, *b"head", |head| {
        head[18..20].copy_from_slice(&0u16.to_be_bytes());
    });
    assert!(verify_ttf(&zero_upem, false).is_err());
    assert!(patch_ttf_pair(&zero_upem, false).is_err());

    // indexToLocFormat = 2
    let bad_loc_fmt = reassemble_with_mutated_table(&base, *b"head", |head| {
        head[50..52].copy_from_slice(&2u16.to_be_bytes());
    });
    assert!(verify_ttf(&bad_loc_fmt, false).is_err());
    assert!(patch_ttf_pair(&bad_loc_fmt, false).is_err());

    // Inverted loca range
    let bad_loca = reassemble_with_mutated_table(&base, *b"loca", |loca| {
        loca[0..4].copy_from_slice(&100u32.to_be_bytes());
        loca[4..8].copy_from_slice(&10u32.to_be_bytes());
    });
    assert!(patch_ttf_pair(&bad_loca, false).is_err());

    // Out-of-bounds loca range
    let oob_loca = reassemble_with_mutated_table(&base, *b"loca", |loca| {
        loca[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
    });
    assert!(patch_ttf_pair(&oob_loca, false).is_err());

    // Truncated required tables
    for tag in [*b"head", *b"hhea", *b"maxp", *b"post"] {
        let trunc = reassemble_with_mutated_table(&base, tag, |tbl| {
            tbl.truncate(4);
        });
        assert!(verify_ttf(&trunc, false).is_err());
    }

    // Duplicate table tag in SFNT directory
    let mut dup_sfnt = Vec::new();
    dup_sfnt.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    dup_sfnt.extend_from_slice(&2u16.to_be_bytes());
    dup_sfnt.extend_from_slice(&32u16.to_be_bytes());
    dup_sfnt.extend_from_slice(&1u16.to_be_bytes());
    dup_sfnt.extend_from_slice(&0u16.to_be_bytes());
    for _ in 0..2 {
        dup_sfnt.extend_from_slice(b"head");
        dup_sfnt.extend_from_slice(&0u32.to_be_bytes());
        dup_sfnt.extend_from_slice(&44u32.to_be_bytes());
        dup_sfnt.extend_from_slice(&4u32.to_be_bytes());
    }
    dup_sfnt.extend_from_slice(&[0u8; 4]);
    assert!(parse_sfnt_tables(&dup_sfnt).is_err());

    // Excessive table count
    let mut too_many = Vec::new();
    too_many.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    too_many.extend_from_slice(&((MAX_SFNT_TABLES as u16) + 1).to_be_bytes());
    too_many.extend_from_slice(&[0u8; 6]);
    assert!(parse_sfnt_tables(&too_many).is_err());
}

#[test]
fn name_and_cmap_parsers_reject_dos_bombs_and_overflows() {
    // Excessive name records
    let mut bad_name = Vec::new();
    bad_name.extend_from_slice(&0u16.to_be_bytes());
    bad_name.extend_from_slice(&((MAX_NAME_RECORDS as u16) + 1).to_be_bytes());
    bad_name.extend_from_slice(&6u16.to_be_bytes());
    assert!(parse_name_records(&bad_name).is_err());

    // Truncated name string offset past EOF
    let mut oob_name = Vec::new();
    oob_name.extend_from_slice(&0u16.to_be_bytes());
    oob_name.extend_from_slice(&1u16.to_be_bytes());
    oob_name.extend_from_slice(&18u16.to_be_bytes());
    oob_name.extend_from_slice(&3u16.to_be_bytes()); // platform
    oob_name.extend_from_slice(&1u16.to_be_bytes()); // encoding
    oob_name.extend_from_slice(&0x0409u16.to_be_bytes()); // lang
    oob_name.extend_from_slice(&1u16.to_be_bytes()); // name_id
    oob_name.extend_from_slice(&100u16.to_be_bytes()); // len
    oob_name.extend_from_slice(&0u16.to_be_bytes()); // off
    assert!(parse_name_records(&oob_name).is_err());

    // Too many cmap subtables
    let mut many_cmap = Vec::new();
    many_cmap.extend_from_slice(&0u16.to_be_bytes());
    many_cmap.extend_from_slice(&((MAX_CMAP_SUBTABLES as u16) + 1).to_be_bytes());
    assert!(parse_cmap_codepoints(&many_cmap).is_err());
    assert!(parse_cmap_map(&many_cmap).is_err());

    // Format 4 odd segCountX2
    let mut odd_f4 = Vec::new();
    odd_f4.extend_from_slice(&0u16.to_be_bytes()); // version
    odd_f4.extend_from_slice(&1u16.to_be_bytes()); // numTables
    odd_f4.extend_from_slice(&3u16.to_be_bytes()); // platform
    odd_f4.extend_from_slice(&1u16.to_be_bytes()); // enc
    odd_f4.extend_from_slice(&12u32.to_be_bytes()); // offset
    odd_f4.extend_from_slice(&4u16.to_be_bytes()); // fmt 4
    odd_f4.extend_from_slice(&24u16.to_be_bytes()); // len
    odd_f4.extend_from_slice(&0u16.to_be_bytes()); // lang
    odd_f4.extend_from_slice(&3u16.to_be_bytes()); // odd segCountX2
    assert!(parse_cmap_codepoints(&odd_f4).is_err());
    assert!(parse_cmap_map(&odd_f4).is_err());

    // Format 12 excessive group count
    let mut huge_f12 = Vec::new();
    huge_f12.extend_from_slice(&0u16.to_be_bytes());
    huge_f12.extend_from_slice(&1u16.to_be_bytes());
    huge_f12.extend_from_slice(&3u16.to_be_bytes());
    huge_f12.extend_from_slice(&10u16.to_be_bytes());
    huge_f12.extend_from_slice(&12u32.to_be_bytes());
    huge_f12.extend_from_slice(&12u16.to_be_bytes()); // fmt 12
    huge_f12.extend_from_slice(&0u16.to_be_bytes()); // reserved
    huge_f12.extend_from_slice(&16u32.to_be_bytes()); // length
    huge_f12.extend_from_slice(&0u32.to_be_bytes()); // lang
    huge_f12.extend_from_slice(&((MAX_CMAP_CODEPOINTS as u32) + 1).to_be_bytes());
    assert!(parse_cmap_codepoints(&huge_f12).is_err());
    assert!(parse_cmap_map(&huge_f12).is_err());

    // Format 12 invalid Unicode range (end > 0x10FFFF)
    let mut oob_f12 = Vec::new();
    oob_f12.extend_from_slice(&0u16.to_be_bytes());
    oob_f12.extend_from_slice(&1u16.to_be_bytes());
    oob_f12.extend_from_slice(&3u16.to_be_bytes());
    oob_f12.extend_from_slice(&10u16.to_be_bytes());
    oob_f12.extend_from_slice(&12u32.to_be_bytes());
    oob_f12.extend_from_slice(&12u16.to_be_bytes());
    oob_f12.extend_from_slice(&0u16.to_be_bytes());
    oob_f12.extend_from_slice(&28u32.to_be_bytes());
    oob_f12.extend_from_slice(&0u32.to_be_bytes());
    oob_f12.extend_from_slice(&1u32.to_be_bytes()); // numGroups
    oob_f12.extend_from_slice(&0x10_FFF0u32.to_be_bytes());
    oob_f12.extend_from_slice(&0x11_0000u32.to_be_bytes());
    oob_f12.extend_from_slice(&1u32.to_be_bytes());
    assert!(parse_cmap_codepoints(&oob_f12).is_err());
    assert!(parse_cmap_map(&oob_f12).is_err());

    // Format 12 start > end
    let mut rev_f12 = oob_f12;
    rev_f12[28..32].copy_from_slice(&100u32.to_be_bytes());
    rev_f12[32..36].copy_from_slice(&50u32.to_be_bytes());
    assert!(parse_cmap_codepoints(&rev_f12).is_err());
    assert!(parse_cmap_map(&rev_f12).is_err());
}

#[test]
fn strict_license_scans_all_name_ids_including_family_and_compact_ofl() {
    let family_ofl = build_base_font(&sample_meta("Foo OFL Sans", "Regular"));
    assert!(verify_ttf(&family_ofl, true).is_err());
    assert!(patch_ttf_pair(&family_ofl, true).is_err());

    let mut spaced = sample_meta("Clean Sans", "Regular");
    spaced.family = "Open-Font-License Sans".to_owned();
    let compact_ofl = build_base_font(&spaced);
    assert!(verify_ttf(&compact_ofl, true).is_err());
    assert!(verify_ttf(&compact_ofl, false).is_ok());

    let mut id9 = sample_meta("Clean Designer", "Regular");
    id9.designer = "Licensed under SIL Open Font License".to_owned();
    let id9_ttf = build_base_font(&id9);
    assert!(verify_ttf(&id9_ttf, true).is_err());
}

#[test]
fn manifest_parser_rejects_ofl_traversal_duplicates_and_bad_digests() {
    let valid_sha = "a".repeat(64);
    assert!(
        parse_manifest_hashes(&format!(
            "[[fonts]]\nfile = \"Sharbh.ttf\"\nsha256 = \"{valid_sha}\"\n"
        ))
        .is_ok()
    );

    // OFL mention
    assert!(parse_manifest_hashes("spdx = \"OFL\"\n").is_err());
    assert!(parse_manifest_hashes("desc = \"Open Font License\"\n").is_err());

    // Traversal filename
    assert!(
        parse_manifest_hashes(&format!(
            "[[fonts]]\nfile = \"../evil.ttf\"\nsha256 = \"{valid_sha}\"\n"
        ))
        .is_err()
    );

    // Duplicate entry
    assert!(parse_manifest_hashes(&format!(
        "[[fonts]]\nfile = \"A.ttf\"\nsha256 = \"{valid_sha}\"\n[[fonts]]\nfile = \"A.ttf\"\nsha256 = \"{valid_sha}\"\n"
    ))
    .is_err());

    // All-zero or short digest
    assert!(
        parse_manifest_hashes(&format!(
            "[[fonts]]\nfile = \"A.ttf\"\nsha256 = \"{}\"\n",
            "0".repeat(64)
        ))
        .is_err()
    );
    assert!(parse_manifest_hashes("[[fonts]]\nfile = \"A.ttf\"\nsha256 = \"deadbeef\"\n").is_err());

    // Incomplete block
    assert!(parse_manifest_hashes("[[fonts]]\nfile = \"A.ttf\"\n").is_err());
    assert!(parse_manifest_hashes(&format!("[[fonts]]\nsha256 = \"{valid_sha}\"\n")).is_err());
}

#[test]
fn cli_rejects_symlinks_and_sanitizes_inspect_output() {
    let bin = env!("CARGO_BIN_EXE_srx-font");
    let dir = temp_dir("cli");
    let out_dir = dir.join("out");
    fs::create_dir_all(&out_dir).unwrap_or_else(|e| panic!("mkdir out: {e}"));

    let font_bytes = build_base_font(&sample_meta(
        "Cli\x1b[31mTest\u{202E}",
        "Regular\x1b]0;pwn\x07",
    ));
    let font_path = dir.join("base.ttf");
    fs::write(&font_path, &font_bytes).unwrap_or_else(|e| panic!("write base: {e}"));

    // Inspect strips ANSI and bidi controls.
    let inspect_ok = Command::new(bin)
        .args(["inspect", &font_path.to_string_lossy()])
        .output()
        .unwrap_or_else(|e| panic!("run inspect: {e}"));
    assert!(inspect_ok.status.success());
    let stdout = String::from_utf8_lossy(&inspect_ok.stdout);
    assert!(!stdout.contains('\x1b'));
    assert!(!stdout.contains('\u{202E}'));
    assert!(stdout.contains("CliTest"));

    assert_eq!(
        sanitize_terminal_display("a\x1b[31m\x1b]52;c;abc\x07b\x1bP1;2\x1b\\c\u{202E}d\x7f"),
        "abcd"
    );

    #[cfg(unix)]
    {
        let link_in = dir.join("link.ttf");
        std::os::unix::fs::symlink(&font_path, &link_in)
            .unwrap_or_else(|e| panic!("symlink in: {e}"));

        let inspect_sym = Command::new(bin)
            .args(["inspect", &link_in.to_string_lossy()])
            .output()
            .unwrap_or_else(|e| panic!("inspect symlink: {e}"));
        assert!(!inspect_sym.status.success());

        let patch_sym_in = Command::new(bin)
            .args([
                "patch",
                "--input",
                &link_in.to_string_lossy(),
                "--out-dir",
                &out_dir.to_string_lossy(),
            ])
            .output()
            .unwrap_or_else(|e| panic!("patch symlink in: {e}"));
        assert!(!patch_sym_in.status.success());

        // Symlink at output target filename must fail closed.
        let pair = patch_ttf_pair(&font_bytes, true).unwrap_or_else(|e| panic!("patch: {e}"));
        let victim = dir.join("victim.ttf");
        fs::write(&victim, b"keep-me").unwrap_or_else(|e| panic!("write victim: {e}"));
        let link_out = out_dir.join(&pair.normal_filename);
        std::os::unix::fs::symlink(&victim, &link_out)
            .unwrap_or_else(|e| panic!("symlink out: {e}"));

        let patch_sym_out = Command::new(bin)
            .args([
                "patch",
                "--input",
                &font_path.to_string_lossy(),
                "--out-dir",
                &out_dir.to_string_lossy(),
            ])
            .output()
            .unwrap_or_else(|e| panic!("patch symlink out: {e}"));
        assert!(!patch_sym_out.status.success());
        assert_eq!(
            fs::read(&victim).unwrap_or_else(|e| panic!("read victim: {e}")),
            b"keep-me"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

fn append_sfnt_table(base_ttf: &[u8], tag: [u8; 4], table_bytes: Vec<u8>) -> Vec<u8> {
    let tables_map =
        parse_sfnt_tables(base_ttf).unwrap_or_else(|e| panic!("parse_sfnt_tables failed: {e}"));
    let mut out_tables = Vec::new();
    for &t in tables_map.keys() {
        let data = table_slice(base_ttf, &tables_map, &t)
            .unwrap_or_else(|e| panic!("table_slice failed: {e}"))
            .to_vec();
        if t != tag {
            out_tables.push((t, data));
        }
    }
    out_tables.push((tag, table_bytes));
    assemble_sfnt(&mut out_tables)
}

fn build_otl_table(
    major: u16,
    minor: u16,
    script_tag: [u8; 4],
    feat_tag: [u8; 4],
    lookup_type: u16,
    truncate_lookup: bool,
) -> Vec<u8> {
    // Header: 10 bytes
    // ScriptList @ 10: count(1) + tag(4) + off(2) = 8 bytes
    // FeatureList @ 18: count(1) + tag(4) + off(2) = 8 bytes
    // LookupList @ 26: count(1) + off(2 -> 4) + Lookup(type, flag, subCount=0) = 4 + 6 = 10 bytes
    let mut buf = Vec::new();
    buf.extend_from_slice(&major.to_be_bytes());
    buf.extend_from_slice(&minor.to_be_bytes());
    buf.extend_from_slice(&10u16.to_be_bytes()); // scriptListOffset
    buf.extend_from_slice(&18u16.to_be_bytes()); // featureListOffset
    buf.extend_from_slice(&26u16.to_be_bytes()); // lookupListOffset

    // ScriptList
    buf.extend_from_slice(&1u16.to_be_bytes());
    buf.extend_from_slice(&script_tag);
    buf.extend_from_slice(&0u16.to_be_bytes());

    // FeatureList
    buf.extend_from_slice(&1u16.to_be_bytes());
    buf.extend_from_slice(&feat_tag);
    buf.extend_from_slice(&0u16.to_be_bytes());

    // LookupList
    buf.extend_from_slice(&1u16.to_be_bytes());
    buf.extend_from_slice(&4u16.to_be_bytes());
    if truncate_lookup {
        buf.extend_from_slice(&lookup_type.to_be_bytes());
    } else {
        buf.extend_from_slice(&lookup_type.to_be_bytes());
        buf.extend_from_slice(&0u16.to_be_bytes()); // lookupFlag
        buf.extend_from_slice(&0u16.to_be_bytes()); // subTableCount
    }
    buf
}

#[test]
fn gsub_gpos_loca_and_cli_inspect_hardening() {
    let base = build_base_font(&sample_meta("OtlGood", "Regular"));

    // 1. Truncated loca table rejected.
    let trunc_loca = reassemble_with_mutated_table(&base, *b"loca", |loca| {
        loca.truncate(2);
    });
    assert!(verify_ttf(&trunc_loca, false).is_err());

    // 2. GSUB validation: truncated, bad version, script_count > cap/len, OOB FeatureList, bad lookup type.
    assert!(verify_ttf(&append_sfnt_table(&base, *b"GSUB", vec![0; 4]), false).is_err());
    let bad_gsub_ver = append_sfnt_table(
        &base,
        *b"GSUB",
        build_otl_table(2, 0, *b"latn", *b"liga", 4, false),
    );
    assert!(verify_ttf(&bad_gsub_ver, false).is_err());

    let mut gsub_huge_scripts = build_otl_table(1, 0, *b"latn", *b"liga", 4, false);
    gsub_huge_scripts[10..12].copy_from_slice(&((MAX_OTL_RECORDS as u16) + 1).to_be_bytes());
    assert!(
        verify_ttf(
            &append_sfnt_table(&base, *b"GSUB", gsub_huge_scripts),
            false
        )
        .is_err()
    );

    let mut gsub_oob_scripts = build_otl_table(1, 0, *b"latn", *b"liga", 4, false);
    gsub_oob_scripts[10..12].copy_from_slice(&100u16.to_be_bytes());
    assert!(verify_ttf(&append_sfnt_table(&base, *b"GSUB", gsub_oob_scripts), false).is_err());

    let mut gsub_oob_feat = build_otl_table(1, 0, *b"latn", *b"liga", 4, false);
    gsub_oob_feat[6..8].copy_from_slice(&999u16.to_be_bytes());
    assert!(verify_ttf(&append_sfnt_table(&base, *b"GSUB", gsub_oob_feat), false).is_err());

    assert!(
        verify_ttf(
            &append_sfnt_table(
                &base,
                *b"GSUB",
                build_otl_table(1, 0, *b"latn", *b"liga", 0, false)
            ),
            false
        )
        .is_err()
    );
    assert!(
        verify_ttf(
            &append_sfnt_table(
                &base,
                *b"GSUB",
                build_otl_table(1, 0, *b"latn", *b"liga", 9, false)
            ),
            false
        )
        .is_err()
    );

    // 3. GPOS validation: feat_count > cap/len, OOB ScriptList, truncated lookup, bad lookup type.
    let mut gpos_huge_feats = build_otl_table(1, 0, *b"latn", *b"kern", 2, false);
    gpos_huge_feats[18..20].copy_from_slice(&((MAX_OTL_RECORDS as u16) + 1).to_be_bytes());
    assert!(verify_ttf(&append_sfnt_table(&base, *b"GPOS", gpos_huge_feats), false).is_err());

    let mut gpos_oob_feats = build_otl_table(1, 0, *b"latn", *b"kern", 2, false);
    gpos_oob_feats[18..20].copy_from_slice(&100u16.to_be_bytes());
    assert!(verify_ttf(&append_sfnt_table(&base, *b"GPOS", gpos_oob_feats), false).is_err());

    let mut gpos_oob_script = build_otl_table(1, 0, *b"latn", *b"kern", 2, false);
    gpos_oob_script[4..6].copy_from_slice(&999u16.to_be_bytes());
    assert!(verify_ttf(&append_sfnt_table(&base, *b"GPOS", gpos_oob_script), false).is_err());

    assert!(
        verify_ttf(
            &append_sfnt_table(
                &base,
                *b"GPOS",
                build_otl_table(1, 0, *b"latn", *b"kern", 2, true)
            ),
            false
        )
        .is_err()
    );
    assert!(
        verify_ttf(
            &append_sfnt_table(
                &base,
                *b"GPOS",
                build_otl_table(1, 0, *b"latn", *b"kern", 0, false)
            ),
            false
        )
        .is_err()
    );
    assert!(
        verify_ttf(
            &append_sfnt_table(
                &base,
                *b"GPOS",
                build_otl_table(1, 0, *b"latn", *b"kern", 10, false)
            ),
            false
        )
        .is_err()
    );

    // 4. Obfuscated OFL (zero-width / NUL) rejected under strict clean-room license check.
    let mut zwsp_meta = sample_meta("Clean", "Regular");
    zwsp_meta.license_desc = "O\u{200B}FL-1.1".to_owned();
    assert!(verify_ttf(&build_base_font(&zwsp_meta), true).is_err());

    let mut nul_meta = sample_meta("Clean", "Regular");
    nul_meta.license_desc = "O\0F\0L-1.1".to_owned();
    assert!(verify_ttf(&build_base_font(&nul_meta), true).is_err());

    // 5. CLI `inspect` escapes control/ANSI bytes inside GSUB script and GPOS feature tags.
    let with_gsub = append_sfnt_table(
        &base,
        *b"GSUB",
        build_otl_table(1, 0, *b"\x1b[31", *b"liga", 4, false),
    );
    let with_both = append_sfnt_table(
        &with_gsub,
        *b"GPOS",
        build_otl_table(1, 0, *b"latn", *b"m\x07rk", 2, false),
    );
    let dir = temp_dir("otl-inspect");
    let path = dir.join("esc.ttf");
    fs::write(&path, &with_both).unwrap_or_else(|e| panic!("write esc.ttf: {e}"));
    let out = Command::new(env!("CARGO_BIN_EXE_srx-font"))
        .args(["inspect", &path.to_string_lossy()])
        .output()
        .unwrap_or_else(|e| panic!("run srx-font inspect: {e}"));
    let _ = fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains('\x1b'));
    assert!(!stdout.contains('\x07'));
}

use srx_docgen::sha256::{sha256_hex, sha256_lf_normalized_hex};
use srx_docgen::tokens::{
    CvdKind, Rgb8, blend_srgb, clamp_chroma_to_srgb, contrast_ratio, cvd_delta_e_ok,
    parse_tokens_toml, quantize_ansi256,
};
use srx_docgen::{check_all, sync_repo};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_repo(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-docgen-brand-{name}-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).ok();
    dir
}

#[test]
fn sha256_matches_nist_vectors_and_normalizes_crlf() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_lf_normalized_hex("a\r\nb\r\n"),
        sha256_lf_normalized_hex("a\nb\n")
    );
}

#[test]
fn oklch_golden_vectors_round_trip_exactly() {
    let vectors = [
        ("obsidian-slate", [0.176, 0.014, 258.4], (13, 17, 23)),
        ("forged-rust", [0.646, 0.194, 41.1], (234, 88, 13)),
        ("emerald-seal", [0.627, 0.170, 149.2], (22, 163, 74)),
        ("storm-cobalt", [0.754, 0.139, 232.7], (56, 189, 248)),
        ("silver-crescent", [0.984, 0.003, 247.9], (248, 250, 252)),
        ("gamut-clamp", [0.650, 0.350, 41.1], (238, 87, 0)),
    ];
    for (name, lch, expected) in vectors {
        let got = clamp_chroma_to_srgb(lch[0], lch[1], lch[2]);
        assert_eq!(
            got.to_array_tuple(),
            expected,
            "vector mismatch for {name}: got {got:?}, expected {expected:?}"
        );
    }
}

#[test]
fn wcag_contrast_and_srgb_alpha_blend_match_reference() {
    let emerald_lt = Rgb8 {
        r: 0x15,
        g: 0x80,
        b: 0x3D,
    };
    let elev_lt = Rgb8 {
        r: 0xEE,
        g: 0xF2,
        b: 0xF6,
    };
    let void_lt = Rgb8 {
        r: 0xF6,
        g: 0xF8,
        b: 0xFA,
    };
    let forged = Rgb8 {
        r: 0xEA,
        g: 0x58,
        b: 0x0C,
    };
    let silver = Rgb8 {
        r: 0xF8,
        g: 0xFA,
        b: 0xFC,
    };
    let black = Rgb8 { r: 0, g: 0, b: 0 };
    let white = Rgb8 {
        r: 255,
        g: 255,
        b: 255,
    };

    assert!((contrast_ratio(emerald_lt, elev_lt) - 4.46).abs() < 0.02);
    assert!((contrast_ratio(emerald_lt, void_lt) - 4.71).abs() < 0.02);
    assert!((contrast_ratio(forged, silver) - 3.40).abs() < 0.02);
    assert!((contrast_ratio(black, white) - 21.0).abs() < 0.01);

    let blended = blend_srgb(white, 0.5, black);
    assert_eq!(
        blended,
        Rgb8 {
            r: 128,
            g: 128,
            b: 128
        }
    );
}

#[test]
fn machado_cvd_and_ansi256_quantizer_behave_deterministically() {
    let blue = Rgb8 {
        r: 0x38,
        g: 0xBD,
        b: 0xF8,
    };
    let orange = Rgb8 {
        r: 0xF5,
        g: 0x9E,
        b: 0x0B,
    };
    let red = Rgb8 {
        r: 0xCC,
        g: 0x22,
        b: 0x22,
    };
    let green = Rgb8 {
        r: 0x22,
        g: 0xAA,
        b: 0x22,
    };

    assert!(cvd_delta_e_ok(blue, orange, CvdKind::Protan) >= 0.12);
    assert!(cvd_delta_e_ok(blue, orange, CvdKind::Deutan) >= 0.12);
    assert!(cvd_delta_e_ok(red, green, CvdKind::Deutan) < 0.12);

    let q_blue = quantize_ansi256(blue);
    let q_black = quantize_ansi256(Rgb8 { r: 0, g: 0, b: 0 });
    assert!(q_blue >= 16);
    assert_eq!(q_black, 16);
}

#[test]
fn strict_toml_subset_rejects_forbidden_constructs() {
    let cases = [
        (
            "inline-table",
            "schema_version = 1\n[meta]\nfoo = { a = 1 }\n",
        ),
        ("duplicate-key", "schema_version = 1\nschema_version = 1\n"),
        ("duplicate-table", "schema_version = 1\n[meta]\n[meta]\n"),
        (
            "unknown-section",
            "schema_version = 1\n[bogus]\nkey = \"val\"\n",
        ),
        (
            "unquoted-hex",
            "schema_version = 1\n[anchors.hex]\na = #EA580C\n",
        ),
        (
            "nan-float",
            "schema_version = 1\n[ramps.rust]\n\"500\" = [NaN, 0.1, 40.0]\n",
        ),
        (
            "inf-float",
            "schema_version = 1\n[ramps.rust]\n\"500\" = [inf, 0.1, 40.0]\n",
        ),
        (
            "multiline-str",
            "schema_version = 1\n[meta]\nx = \"\"\"hi\"\"\"\n",
        ),
        ("dotted-key", "schema_version = 1\n[meta]\na.b = \"c\"\n"),
        ("date-value", "schema_version = 1\n[meta]\nd = 2026-12-20\n"),
    ];
    for (name, input) in cases {
        let res = parse_tokens_toml(input);
        assert!(res.is_err(), "expected `{name}` to fail strict TOML parse");
    }
}

#[test]
fn frontmatter_skipping_preserves_one_based_line_numbers() {
    let dir = temp_repo("frontmatter");
    fs::create_dir_all(dir.join("brand")).ok();
    fs::create_dir_all(dir.join("design")).ok();
    fs::write(dir.join("VERSION"), "0.1.0-alpha.1\n").ok();
    fs::write(
        dir.join("design/roadmap.md"),
        "# Roadmap\n\n* **Author:** Test\n* **Version:** `0.1.0-alpha.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n## 3. Partition\n\n| Release | Checkpoint | Count | Crates | Scope |\n| :--- | :--- | ---: | :--- | :--- |\n| **`v0.1.0`** | `0C` | 30 | `a` | All |\n| **`v0.2.0`** | `D` | 4 | `b` | All |\n| **`v0.3.0`** | `E` | 2 | `c` | All |\n| **`v0.4.0`** | `F` | 8 | `d` | All |\n",
    )
    .ok();
    fs::write(
        dir.join("brand/DESIGN.md"),
        "---\nschema_version: 1\ntitle: \"test\"\n---\n# Brand\n\n* **Author:** Test\n* **Version:** `0.1.0-alpha.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\n[Missing](./nope.md)\n",
    )
    .ok();

    let (_facts, violations) = check_all(&dir).unwrap_or_else(|e| panic!("check failed: {e}"));
    let broken = violations.iter().find(|v| v.code == "BROKEN_LINK");
    assert!(broken.is_some(), "expected BROKEN_LINK: {violations:?}");
    let line = broken.map(|v| v.line).unwrap_or(0);
    assert_eq!(
        line, 12,
        "expected 1-based line 12 after 4-line front matter"
    );

    // Version sync must preserve front matter intact.
    let _ = sync_repo(&dir);
    let after = fs::read_to_string(dir.join("brand/DESIGN.md"))
        .unwrap_or_else(|e| panic!("read failed: {e}"));
    assert!(after.starts_with("---\nschema_version: 1\ntitle: \"test\"\n---\n# Brand"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn live_brand_tokens_validate_and_generated_rs_compiles() {
    use srx_docgen::check::Severity;
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .unwrap_or(&manifest_dir);
    let tokens_path = root.join("brand/tokens.toml");
    assert!(tokens_path.is_file(), "brand/tokens.toml must exist");
    let raw = fs::read_to_string(&tokens_path).unwrap_or_else(|e| panic!("read failed: {e}"));
    let tokens = parse_tokens_toml(&raw).unwrap_or_else(|errs| panic!("parse failed: {errs:?}"));
    let errors: Vec<_> = tokens
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert!(errors.is_empty(), "brand token errors: {errors:?}");

    let gen_rs = root.join("brand/generated/tokens.rs");
    assert!(gen_rs.is_file(), "brand/generated/tokens.rs must exist");
    let out_dir = temp_repo("rustc-lib");
    let status = std::process::Command::new("rustc")
        .args(["--crate-type", "lib", "--edition", "2024", "-D", "warnings"])
        .arg("--out-dir")
        .arg(&out_dir)
        .arg(&gen_rs)
        .status()
        .unwrap_or_else(|e| panic!("rustc failed to spawn: {e}"));
    let _ = fs::remove_dir_all(&out_dir);
    assert!(
        status.success(),
        "generated brand/generated/tokens.rs failed rustc check"
    );
}

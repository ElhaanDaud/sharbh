#![forbid(unsafe_code)]

//! Hardening integration tests for `srx-icons`.

use srx_icons::theme::{AnsiColor, OutputCapability, Rgba8, format_safety_capsule_line};
use srx_icons::{
    DefaultIconRegistry, FILE_ICON_SPECS, IconRegistry, IconStyle, MAX_JPEG_SEGMENTS,
    MAX_REPO_ICON_SVG_DEPTH, MAX_REPO_ICON_SVG_ELEMENTS, OpticalSize, RepoIconError,
    RepoIconFormat, UI_ICON_SPECS, validate_repo_icon,
};

fn make_png(width: u32, height: u32, ihdr_len: u32) -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    out.extend_from_slice(&ihdr_len.to_be_bytes());
    out.extend_from_slice(b"IHDR");
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&[8, 6, 0, 0, 0]);
    out
}

fn make_webp(chunk: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let riff_size = (4 + 8 + payload.len()) as u32;
    let mut out = Vec::with_capacity(12 + 8 + payload.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WEBP");
    out.extend_from_slice(chunk);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    out
}

#[test]
fn svg_hardening_rejects_namespace_cdata_pi_entities_schemes_urls_and_bombs() {
    for bad in [
        br#"<svg xmlns:s="http://www.w3.org/2000/svg"><s:script>alert(1)</s:script></svg>"#
            .as_slice(),
        br#"<svg><svg:foreignObject></svg:foreignObject></svg>"#.as_slice(),
        br#"<svg><x:animate attributeName="x"/></svg>"#.as_slice(),
        br#"<svg><![CDATA[<script>alert(1)</script>]]></svg>"#.as_slice(),
        br#"<?xml-model href="evil.rng"?><svg></svg>"#.as_slice(),
        br#"<svg><a href="javascript&colon;alert(1)"/></svg>"#.as_slice(),
        br#"<svg><a href="java	script:alert(1)"/></svg>"#.as_slice(),
        br#"<svg><a href="ht	tp://evil.example/x"/></svg>"#.as_slice(),
        br#"<svg><a href="blob:https://evil.example/id"/></svg>"#.as_slice(),
        br#"<svg><a href="ws://evil.example/ws"/></svg>"#.as_slice(),
        br#"<svg><a href="wss://evil.example/ws"/></svg>"#.as_slice(),
        br#"<svg style="fill:url(evil.svg#a)"></svg>"#.as_slice(),
        br#"<svg style="fill:url(\68 ttps://evil.example/a)"></svg>"#.as_slice(),
        br#"<svgx></svgx>"#.as_slice(),
        b"<svg>\x00</svg>".as_slice(),
        "<svg>\u{202E}</svg>".as_bytes(),
    ] {
        assert!(
            validate_repo_icon("logo.svg", bad).is_err(),
            "expected rejection for {}",
            String::from_utf8_lossy(bad)
        );
    }

    // Valid SVG comment + XML declaration + fragment url() + standard entities pass.
    let ok_svg = br#"<?xml version="1.0" encoding="UTF-8"?><svg xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="g"/></defs><!-- ok --><rect fill="url(#g)"/><title>A &amp; B</title></svg>"#;
    assert!(validate_repo_icon("logo.svg", ok_svg).is_ok());

    // Nesting depth bomb (> MAX_REPO_ICON_SVG_DEPTH).
    let mut deep = String::from("<svg>");
    for _ in 0..=MAX_REPO_ICON_SVG_DEPTH {
        deep.push_str("<g>");
    }
    for _ in 0..=MAX_REPO_ICON_SVG_DEPTH {
        deep.push_str("</g>");
    }
    deep.push_str("</svg>");
    assert!(matches!(
        validate_repo_icon("deep.svg", deep.as_bytes()),
        Err(RepoIconError::UnsafeSvg { .. })
    ));

    // Element count bomb (> MAX_REPO_ICON_SVG_ELEMENTS).
    let mut many = String::from("<svg>");
    for _ in 0..MAX_REPO_ICON_SVG_ELEMENTS {
        many.push_str("<g/>");
    }
    many.push_str("</svg>");
    assert!(matches!(
        validate_repo_icon("many.svg", many.as_bytes()),
        Err(RepoIconError::UnsafeSvg { .. })
    ));

    // Bidi path spoof and extension/magic mismatch.
    assert!(matches!(
        validate_repo_icon("lo\u{202E}go.svg", br#"<svg></svg>"#),
        Err(RepoIconError::UnsafePath { .. })
    ));
    assert!(matches!(
        validate_repo_icon(" logo.svg", br#"<svg></svg>"#),
        Err(RepoIconError::UnsafePath { .. })
    ));
    assert!(matches!(
        validate_repo_icon("fake.png", br#"<svg></svg>"#),
        Err(RepoIconError::InvalidHeader)
    ));
    assert!(matches!(
        validate_repo_icon("icon.html", br#"<svg></svg>"#),
        Err(RepoIconError::InvalidHeader)
    ));
    let png = make_png(16, 16, 13);
    assert!(matches!(
        validate_repo_icon("logo.jpg", &png),
        Err(RepoIconError::InvalidHeader)
    ));
}

#[test]
fn all_ir_rendered_svgs_pass_repo_icon_validator() {
    let reg = DefaultIconRegistry::new();
    let specs = reg.all_specs();
    assert_eq!(specs.len(), 55);
    assert_eq!(UI_ICON_SPECS.len(), 158);
    assert_eq!(FILE_ICON_SPECS.len(), 100);

    let mut checked = 0usize;
    for style in [IconStyle::Outline, IconStyle::Filled] {
        let style_tag = match style {
            IconStyle::Outline => "outline",
            IconStyle::Filled => "filled",
        };
        for spec in specs {
            let name = format!("{}-{style_tag}.svg", spec.id);
            let svg = spec.render_svg(OpticalSize::Size24, style);
            let res = validate_repo_icon(&name, svg.as_bytes());
            assert!(res.is_ok(), "Trinity IR SVG {name} rejected: {res:?}");
            checked += 1;
        }
        for spec in UI_ICON_SPECS {
            let name = format!("ui-{}-{style_tag}.svg", spec.id);
            let svg = spec.render_svg(OpticalSize::Size24, style);
            let res = validate_repo_icon(&name, svg.as_bytes());
            assert!(res.is_ok(), "UI IR SVG {name} rejected: {res:?}");
            checked += 1;
        }
        for spec in FILE_ICON_SPECS {
            let name = format!("{}-{style_tag}.svg", spec.id);
            let svg = spec.render_svg(OpticalSize::Size24, style);
            let res = validate_repo_icon(&name, svg.as_bytes());
            assert!(res.is_ok(), "File IR SVG {name} rejected: {res:?}");
            checked += 1;
        }
    }
    assert_eq!(checked, 626);
}

#[test]
fn raster_hardening_png_jpeg_webp_and_ico_png_bomb() {
    // PNG rejects invalid IHDR chunk length.
    let bad_png = make_png(16, 16, 12);
    assert!(matches!(
        validate_repo_icon("bad.png", &bad_png),
        Err(RepoIconError::InvalidHeader)
    ));

    // JPEG accepts fill bytes + SOF3 and rejects segment bomb.
    let mut sof3_jpg = vec![0xFF, 0xD8, 0xFF, 0xFF, 0xFF, 0xC3, 0x00, 0x0B, 0x08];
    sof3_jpg.extend_from_slice(&24u16.to_be_bytes());
    sof3_jpg.extend_from_slice(&32u16.to_be_bytes());
    sof3_jpg.extend_from_slice(&[0x01, 0x01, 0x11, 0x00]);
    let jpg_ok = validate_repo_icon("ok.jpeg", &sof3_jpg);
    assert_eq!(
        jpg_ok.as_ref().map(|i| (i.format, i.width, i.height)),
        Ok((RepoIconFormat::Jpeg, 32, 24))
    );
    let mut seg_bomb = vec![0xFF, 0xD8];
    for _ in 0..=MAX_JPEG_SEGMENTS {
        seg_bomb.extend_from_slice(&[0xFF, 0xD0]);
    }
    assert!(matches!(
        validate_repo_icon("bomb.jpg", &seg_bomb),
        Err(RepoIconError::InvalidHeader)
    ));

    // WebP valid VP8X / VP8L / VP8  and invalid magic/sync rejection.
    let vp8x = make_webp(b"VP8X", &[0, 0, 0, 0, 15, 0, 0, 31, 0, 0]);
    assert_eq!(
        validate_repo_icon("x.webp", &vp8x)
            .as_ref()
            .map(|i| (i.format, i.width, i.height)),
        Ok((RepoIconFormat::Webp, 16, 32))
    );
    let vp8l = make_webp(
        b"VP8L",
        &[0x2F, 0x0F, 0x40, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    );
    assert!(matches!(
        validate_repo_icon("l.webp", &vp8l),
        Ok(i) if i.format == RepoIconFormat::Webp && i.width == 16
    ));
    let bad_vp8l = make_webp(
        b"VP8L",
        &[0x00, 0x0F, 0x40, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    );
    assert!(matches!(
        validate_repo_icon("bl.webp", &bad_vp8l),
        Err(RepoIconError::InvalidHeader)
    ));
    let vp8 = make_webp(
        b"VP8 ",
        &[
            0x00, 0x00, 0x00, 0x9D, 0x01, 0x2A, 0x20, 0x00, 0x10, 0x00, 0x00, 0x00,
        ],
    );
    assert_eq!(
        validate_repo_icon("k.webp", &vp8)
            .as_ref()
            .map(|i| (i.format, i.width, i.height)),
        Ok((RepoIconFormat::Webp, 32, 16))
    );
    let bad_vp8 = make_webp(
        b"VP8 ",
        &[
            0x00, 0x00, 0x00, 0x00, 0x01, 0x2A, 0x20, 0x00, 0x10, 0x00, 0x00, 0x00,
        ],
    );
    assert!(matches!(
        validate_repo_icon("bk.webp", &bad_vp8),
        Err(RepoIconError::InvalidHeader)
    ));

    // ICO out-of-bounds offset/size rejected.
    let mut oob_ico = vec![0x00, 0x00, 0x01, 0x00, 0x01, 0x00];
    oob_ico.extend_from_slice(&[16, 16, 0, 0, 1, 0, 32, 0]);
    oob_ico.extend_from_slice(&100u32.to_le_bytes());
    oob_ico.extend_from_slice(&22u32.to_le_bytes());
    assert!(matches!(
        validate_repo_icon("oob.ico", &oob_ico),
        Err(RepoIconError::InvalidHeader)
    ));

    // ICO wrapping a 4097x64 PNG dimension bomb must be rejected.
    let bomb_png = make_png(4097, 64, 13);
    let mut bomb_ico = vec![0x00, 0x00, 0x01, 0x00, 0x01, 0x00];
    bomb_ico.extend_from_slice(&[16, 16, 0, 0, 1, 0, 32, 0]);
    bomb_ico.extend_from_slice(&(bomb_png.len() as u32).to_le_bytes());
    bomb_ico.extend_from_slice(&22u32.to_le_bytes());
    bomb_ico.extend_from_slice(&bomb_png);
    assert!(matches!(
        validate_repo_icon("bomb.ico", &bomb_ico),
        Err(RepoIconError::DimensionsOutOfBounds {
            width: 4097,
            height: 64
        })
    ));
}

#[test]
fn capsule_sanitizer_strips_osc_dcs_c1_csi_ris_charset_and_bidi() {
    let payload = concat!(
        "A",
        "\x1b]52;c;ZXZpbA==\x07",
        "\x1b]8;;https://evil.example\x1b\\link\x1b]8;;\x1b\\",
        "\x1bP+q436f\x1b\\",
        "\u{009B}31m",
        "\x1bc",
        "\x1b(0",
        "\u{202E}",
        "Z"
    );
    let line_no = format_safety_capsule_line(
        "TAINTED",
        "!",
        payload,
        AnsiColor::Reset,
        OutputCapability::NoColor,
    );
    assert_eq!(line_no, "[TAINTED] ! AlinkZ");
    assert!(!line_no.contains('\x1b'));
    assert!(!line_no.contains('\u{202E}'));
    assert!(!line_no.chars().any(char::is_control));

    let line_tc = format_safety_capsule_line(
        "WARN\u{009D}0;spoof\u{009C}",
        "!\x1b_apc\x07",
        payload,
        AnsiColor::TrueColor(Rgba8::rgb(255, 0, 0)),
        OutputCapability::TrueColor,
    );
    assert_eq!(line_tc, "\x1b[1m\x1b[38;2;255;0;0m[WARN] !\x1b[0m AlinkZ");
}

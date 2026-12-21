//! Unit tests for repository icon auto-detection security guards (`FF-009`).

use srx_icons::{
    MAX_REPO_ICON_RASTER_BYTES, RepoIconError, RepoIconFormat, select_repo_icon, validate_repo_icon,
};

fn make_png(width: u32, height: u32) -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    out.extend_from_slice(&13u32.to_be_bytes());
    out.extend_from_slice(b"IHDR");
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&[8, 6, 0, 0, 0]);
    out
}

#[test]
fn rejects_svg_dtd_entity_bomb_script_and_external_refs() {
    let dtd = br#"<!DOCTYPE svg><svg></svg>"#;
    assert!(matches!(
        validate_repo_icon("logo.svg", dtd),
        Err(RepoIconError::UnsafeSvg { .. })
    ));

    let entity = br#"<svg><!ENTITY lol "lol"></svg>"#;
    assert!(matches!(
        validate_repo_icon("logo.svg", entity),
        Err(RepoIconError::UnsafeSvg { .. })
    ));

    let script = br#"<svg><script>alert(1)</script></svg>"#;
    assert!(matches!(
        validate_repo_icon("logo.svg", script),
        Err(RepoIconError::UnsafeSvg { .. })
    ));

    let external = br#"<svg><image href="https://evil.example/p.png"/></svg>"#;
    assert!(matches!(
        validate_repo_icon("logo.svg", external),
        Err(RepoIconError::UnsafeSvg { .. })
    ));

    let onload = br#"<svg onload="alert(1)"></svg>"#;
    assert!(matches!(
        validate_repo_icon("logo.svg", onload),
        Err(RepoIconError::UnsafeSvg { .. })
    ));
}

#[test]
fn rejects_traversal_oversized_raster_and_4097_png() {
    assert!(matches!(
        validate_repo_icon("../logo.svg", br#"<svg></svg>"#),
        Err(RepoIconError::UnsafePath { .. })
    ));
    let huge = vec![0u8; MAX_REPO_ICON_RASTER_BYTES + 1];
    assert!(matches!(
        validate_repo_icon("logo.png", &huge),
        Err(RepoIconError::TooLarge { .. })
    ));
    let big_png = make_png(4097, 64);
    assert!(matches!(
        validate_repo_icon("logo.png", &big_png),
        Err(RepoIconError::DimensionsOutOfBounds {
            width: 4097,
            height: 64
        })
    ));
}

#[test]
fn selects_highest_priority_valid_icon_skipping_malicious() {
    let bad_svg = br#"<!DOCTYPE svg><svg></svg>"#;
    let good_svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"></svg>"#;
    let good_png = make_png(64, 64);
    let selected = select_repo_icon(&[
        ("favicon.svg", bad_svg),
        ("assets/logo.svg", good_svg),
        ("favicon.png", &good_png),
    ]);
    assert_eq!(
        selected.as_ref().map(|i| (i.path.as_str(), i.format)),
        Some(("assets/logo.svg", RepoIconFormat::Svg))
    );

    let mut ico = vec![0x00, 0x00, 0x01, 0x00, 0x01, 0x00];
    ico.extend_from_slice(&[32, 32, 0, 0, 1, 0, 32, 0, 0, 0, 0, 0, 22, 0, 0, 0]);
    let ico_ok =
        validate_repo_icon("favicon.ico", &ico).unwrap_or_else(|e| panic!("ico failed: {e}"));
    assert_eq!(ico_ok.format, RepoIconFormat::Ico);
    assert_eq!((ico_ok.width, ico_ok.height), (32, 32));
}

#[test]
fn rejects_svg_sanitizer_bypasses_and_control_paths() {
    for bad in [
        br#"<svg><image href="http://www.w3.org/2000/svg.evil.com/p.png"/></svg>"#.as_slice(),
        br#"<svg/onload="alert(1)"></svg>"#.as_slice(),
        br#"<svg onload = "alert(1)"></svg>"#.as_slice(),
        br#"<svg><image href="data:image/svg+xml;base64,PHN2Zz4="/></svg>"#.as_slice(),
        br#"<svg><a href="&#x6a;avascript:alert(1)"></a></svg>"#.as_slice(),
        br#"<svg><animate attributeName="href"/></svg>"#.as_slice(),
        br#"<?xml-stylesheet type="text/xsl" href="evil.xsl"?><svg></svg>"#.as_slice(),
        br#"<svg style="background:url( //evil.com/a.svg )"></svg>"#.as_slice(),
    ] {
        assert!(
            matches!(
                validate_repo_icon("logo.svg", bad),
                Err(RepoIconError::UnsafeSvg { .. })
            ),
            "expected UnsafeSvg for {}",
            String::from_utf8_lossy(bad)
        );
    }

    assert!(matches!(
        validate_repo_icon("logo\n.svg", br#"<svg></svg>"#),
        Err(RepoIconError::UnsafePath { .. })
    ));
    assert!(matches!(
        validate_repo_icon("./logo.svg", br#"<svg></svg>"#),
        Err(RepoIconError::UnsafePath { .. })
    ));

    let clean = br#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 16 16"><path d="M0 0h16v16H0z"/></svg>"#;
    assert!(validate_repo_icon("logo.svg", clean).is_ok());

    let too_many_ico = vec![0x00, 0x00, 0x01, 0x00, 65, 0x00];
    assert!(matches!(
        validate_repo_icon("favicon.ico", &too_many_ico),
        Err(RepoIconError::InvalidHeader)
    ));
}

use srx_drive::{
    ALL_THEME_IDS, DriveError, DriveOpcode, DriveRequest, DriveRunner, DriveTransportGuard,
    MAX_DRIVE_REQUEST_BYTES, PixelDiffConfig, RgbaImage, diff_images, render_swatch_sheet,
};
use srx_icons::theme::{THEMES, ThemeId};
use srx_ui::{DesktopShell, HeadlessDesktopBackend};

#[test]
fn inv_gui_10_transport_guard_and_opcode_range() {
    let guard = DriveTransportGuard::new();
    assert!(guard.validate_endpoint("tcp://127.0.0.1:9000").is_err());
    assert!(
        guard
            .validate_endpoint("ws://localhost:8080/drive")
            .is_err()
    );
    assert!(guard.validate_endpoint("wss://example.com").is_err());
    assert!(guard.validate_endpoint("http://127.0.0.1:3000").is_err());
    assert!(guard.validate_endpoint("https://example.com").is_err());
    assert!(
        guard
            .validate_endpoint("unix:///tmp/srx-drive.sock")
            .is_ok()
    );
    assert!(guard.validate_endpoint("/tmp/srx-drive.sock").is_ok());

    assert!(guard.validate_unix_mode(0o644).is_err());
    assert!(guard.validate_unix_mode(0o660).is_err());
    assert!(guard.validate_unix_mode(0o600).is_ok());

    assert!(guard.authorize_opcode(0x0DFF).is_err());
    assert!(guard.authorize_opcode(0x0F00).is_err());
    assert_eq!(
        guard.authorize_opcode(DriveOpcode::Ping.as_u16()),
        Ok(DriveOpcode::Ping)
    );
    assert_eq!(
        guard.authorize_opcode(DriveOpcode::SubmitSyntheticReceipt.as_u16()),
        Err(DriveError::SyntheticReceiptForbidden)
    );

    let req = DriveRequest {
        opcode: DriveOpcode::MorphWorkspace.as_u16(),
        payload: vec![1, 2, 3],
    };
    let encoded = req.encode().unwrap_or_else(|e| panic!("encode: {e}"));
    let decoded = DriveRequest::decode(&encoded).unwrap_or_else(|e| panic!("decode: {e}"));
    assert_eq!(decoded, req);

    let bad = DriveRequest {
        opcode: 0x0100,
        payload: vec![],
    };
    let bad_bytes = bad.encode().unwrap_or_else(|e| panic!("encode bad: {e}"));
    assert!(matches!(
        DriveRequest::decode(&bad_bytes),
        Err(DriveError::InvalidOpcode(0x0100))
    ));
}

#[test]
fn ver_surf_26_and_66_morph_stability_and_seven_theme_swatches() {
    let runner = DriveRunner::new();
    let mut shell = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::default()),
        false,
        ThemeId::Dark,
    );
    let morph = runner
        .run_morph_stability(&mut shell, 50)
        .unwrap_or_else(|e| panic!("morph: {e}"));
    assert_eq!(morph.cycles, 50);
    assert!(morph.mode_diff_ratio > 0.0);
    assert_eq!(morph.webviews, 0);

    let swatches = runner
        .run_swatch_audit()
        .unwrap_or_else(|e| panic!("swatches: {e}"));
    assert_eq!(swatches.theme_count, 7);
    assert_eq!(swatches.distinct_sheets, 7);

    // Identical swatch sheets diff at 0%; dark vs light differs clearly.
    let dark = render_swatch_sheet(THEMES[ALL_THEME_IDS[0].index()][0]);
    let light = render_swatch_sheet(THEMES[ALL_THEME_IDS[1].index()][0]);
    let same = diff_images(&dark, &dark, PixelDiffConfig::default())
        .unwrap_or_else(|e| panic!("same diff: {e}"));
    assert!(same.passed);
    assert_eq!(same.changed_pixels, 0);

    let contrast = diff_images(&dark, &light, PixelDiffConfig::default())
        .unwrap_or_else(|e| panic!("contrast diff: {e}"));
    assert!(!contrast.passed);
    assert!(contrast.changed_pixels > 0);

    let mismatched = RgbaImage {
        width: 1,
        height: 1,
        pixels: vec![0, 0, 0, 255],
    };
    assert!(matches!(
        diff_images(&dark, &mismatched, PixelDiffConfig::default()),
        Err(DriveError::DimensionMismatch { .. })
    ));
}

#[test]
fn drive_hardening_decode_caps_socket_validation_mode_bits_and_truncated_pixels() {
    // Oversize frame rejected before decode.
    assert!(DriveRequest::decode(&vec![0u8; MAX_DRIVE_REQUEST_BYTES + 1]).is_err());

    // Synthetic receipt and unknown opcodes rejected by DriveRequest::decode.
    let synth = DriveRequest {
        opcode: DriveOpcode::SubmitSyntheticReceipt.as_u16(),
        payload: vec![],
    };
    let synth_bytes = synth.encode().unwrap_or_else(|e| panic!("encode: {e}"));
    assert!(matches!(
        DriveRequest::decode(&synth_bytes),
        Err(DriveError::SyntheticReceiptForbidden)
    ));
    let unknown = DriveRequest {
        opcode: 0x0E99,
        payload: vec![],
    };
    let unknown_bytes = unknown.encode().unwrap_or_else(|e| panic!("encode: {e}"));
    assert!(matches!(
        DriveRequest::decode(&unknown_bytes),
        Err(DriveError::InvalidOpcode(0x0E99))
    ));

    // Socket endpoint path and special mode bit validation.
    let guard = DriveTransportGuard::new();
    for bad in [
        "unix://host/sock",
        "//unc/sock",
        "/tmp/../etc/sock",
        "/tmp/bad\nsock",
        "/tmp/",
        "",
    ] {
        assert!(
            guard.validate_endpoint(bad).is_err(),
            "expected forbidden endpoint: {bad}"
        );
    }
    assert!(guard.validate_unix_mode(0o4600).is_err());
    assert!(guard.validate_unix_mode(0o2600).is_err());
    assert!(guard.validate_unix_mode(0o1600).is_err());

    // Zero morph cycles and zero bench frames rejected.
    let runner = DriveRunner::new();
    let mut shell = DesktopShell::new(
        Box::new(HeadlessDesktopBackend::default()),
        false,
        ThemeId::Dark,
    );
    assert!(runner.run_morph_stability(&mut shell, 0).is_err());
    assert!(runner.run_bench(0, ThemeId::Dark).is_err());

    // Truncated matching RGBA buffers rejected.
    let trunc = RgbaImage {
        width: 4,
        height: 4,
        pixels: vec![0u8; 4],
    };
    assert!(matches!(
        diff_images(&trunc, &trunc, PixelDiffConfig::default()),
        Err(DriveError::Surface(_))
    ));
}

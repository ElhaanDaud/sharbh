//! Unit tests for the shared 10-foot `TvFocusProfile` (`FF-080`, `INV-SURF-10`, `INV-SURF-11`).

use srx_kit::{
    DpadDir, NormalizedTileGrid, SurfaceError, TvFocusProfile, canonical_wallboard_grid,
};

#[test]
fn canonical_wallboard_profile_is_strongly_connected_and_read_only() {
    let mut profile = TvFocusProfile::wallboard_1080p();
    assert!(profile.is_fully_navigable());
    assert_eq!(profile.active_tile, 1);

    let safe = profile.safe_viewport();
    assert_eq!(
        (safe.x, safe.y, safe.width, safe.height),
        (96, 54, 1728, 972)
    );

    let n1 = profile.neighbors(1);
    assert_eq!(n1.up, None);
    assert_eq!(n1.left, None);
    assert_eq!(n1.right, Some(2));
    assert_eq!(n1.down, Some(3));

    assert_eq!(profile.step(DpadDir::Right), Some(2));
    assert_eq!(profile.active_tile, 2);
    assert_eq!(profile.step(DpadDir::Down), Some(4));
    assert_eq!(profile.active_tile, 4);
    assert_eq!(profile.step(DpadDir::Left), Some(3));
    assert_eq!(profile.active_tile, 3);
    assert_eq!(profile.step(DpadDir::Up), Some(1));
    assert_eq!(profile.active_tile, 1);
    assert_eq!(profile.step(DpadDir::Up), None);
    assert_eq!(profile.active_tile, 1);

    assert!(!profile.focus_tile(999));
    assert_eq!(profile.active_tile, 1);
    assert!(profile.focus_tile(4));
    assert_eq!(profile.active_tile, 4);

    assert_eq!(
        TvFocusProfile::parse_dpad_dir("RIGHT"),
        Some(DpadDir::Right)
    );
    assert_eq!(
        TvFocusProfile::parse_dpad_dir(" down "),
        Some(DpadDir::Down)
    );
    assert_eq!(TvFocusProfile::parse_dpad_dir("diag"), None);

    for tick in 0..20 {
        profile.minute_tick = tick;
        let (dx, dy) = profile.oled_offset();
        assert!((-4..=4).contains(&dx));
        assert!((-4..=4).contains(&dy));
        assert_eq!((dx, dy), NormalizedTileGrid::oled_shift_px(tick));
    }

    assert!(profile.authorize_action(false).is_ok());
    assert_eq!(
        profile.authorize_action(true),
        Err(SurfaceError::TvKioskReadOnly)
    );
}

#[test]
fn tv_focus_profile_falls_back_on_invalid_initial_tile() {
    let profile = TvFocusProfile::new(canonical_wallboard_grid(), 42, 3840, 2160);
    assert_eq!(profile.active_tile, 1);
    let safe = profile.safe_viewport();
    assert_eq!(
        (safe.x, safe.y, safe.width, safe.height),
        (192, 108, 3456, 1944)
    );
}

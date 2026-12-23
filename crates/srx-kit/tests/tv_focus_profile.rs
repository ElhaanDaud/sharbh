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

#[test]
fn tv_focus_profile_remembers_last_focused_tile_per_rail() {
    use srx_kit::TileSlot;
    let grid = NormalizedTileGrid {
        cols: 3,
        rows: 3,
        tiles: vec![
            TileSlot {
                id: 1,
                row: 0,
                col: 0,
                row_span: 1,
                col_span: 3,
            },
            TileSlot {
                id: 2,
                row: 1,
                col: 0,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 3,
                row: 1,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 4,
                row: 1,
                col: 2,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 5,
                row: 2,
                col: 0,
                row_span: 1,
                col_span: 2,
            },
            TileSlot {
                id: 6,
                row: 2,
                col: 2,
                row_span: 1,
                col_span: 1,
            },
        ],
    };

    let mut profile = TvFocusProfile::new(grid, 1, 1920, 1080);
    assert_eq!(profile.active_row(), Some(0));
    assert_eq!(profile.step(DpadDir::Down), Some(2));
    assert_eq!(profile.step(DpadDir::Right), Some(3));
    assert_eq!(profile.step(DpadDir::Right), Some(4));
    assert_eq!(profile.row_memory.get(&1), Some(&4));

    assert_eq!(profile.step(DpadDir::Up), Some(1));
    assert_eq!(profile.active_row(), Some(0));

    // Vertical rail step restores tile 4 rather than leftmost tile 2.
    assert_eq!(profile.step_rail(DpadDir::Down), Some(4));
    assert_eq!(profile.step_rail(DpadDir::Down), Some(6));
    assert_eq!(profile.focus_row(1), Some(4));
    assert_eq!(profile.focus_row(2), Some(6));

    profile.clear_row_memory();
    assert_eq!(profile.last_focused_in_row(1), Some(2));
    assert_eq!(profile.last_focused_in_row(2), Some(6));
}
